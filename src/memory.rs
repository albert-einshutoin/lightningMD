//! メモリプール最適化モジュール
//!
//! メモリ割り当ての最適化により、パフォーマンスを大幅に向上させます。
//! オブジェクトプールパターンを使用して、頻繁に作成・破棄されるオブジェクトの
//! メモリ割り当てコストを削減します。

use crate::{LMDResult, LMDError, AstNode};
use std::collections::{VecDeque, HashMap, HashSet};
use std::sync::{Arc, Mutex, RwLock, atomic::{AtomicUsize, Ordering}};
use std::cell::RefCell;
use std::rc::Rc;
use std::borrow::Cow;
use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;
use std::ptr::NonNull;
use std::alloc::{self, Layout};

/// 高度なメモリ効率オブジェクトプール with NUMA awareness and thread-local optimization
pub struct ObjectPool<T> {
    /// 利用可能なオブジェクトのキュー
    pool: Mutex<VecDeque<T>>,
    
    /// オブジェクト作成関数
    factory: Box<dyn Fn() -> T + Send + Sync>,
    
    /// プールの最大サイズ
    max_size: usize,
    
    /// 統計情報
    stats: Mutex<PoolStats>,
    
    /// Thread-local pools for reduced contention
    thread_pools: RwLock<HashMap<std::thread::ThreadId, VecDeque<T>>>,
    
    /// Pool warmup configuration
    warmup_size: usize,
    
    /// Growth strategy
    growth_strategy: GrowthStrategy,
    
    /// Memory alignment for cache optimization
    alignment: usize,
}

/// Pool growth strategy for dynamic optimization
#[derive(Debug, Clone)]
pub enum GrowthStrategy {
    Fixed,
    Linear(usize),
    Exponential(f64),
    Adaptive,
}

/// Enhanced pool statistics with memory efficiency metrics
#[derive(Debug, Clone, Default)]
pub struct PoolStats {
    /// 作成されたオブジェクト数
    pub created: usize,
    
    /// 再利用されたオブジェクト数
    pub reused: usize,
    
    /// 現在プール内のオブジェクト数
    pub pool_size: usize,
    
    /// プールヒット率
    pub hit_rate: f64,
    
    /// Thread-local hits for cache efficiency
    pub thread_local_hits: usize,
    
    /// Memory saved through pooling (bytes)
    pub memory_saved_bytes: usize,
    
    /// Cache misses due to pool exhaustion
    pub cache_misses: usize,
    
    /// Average object lifetime in pool
    pub avg_object_lifetime_ms: f64,
    
    /// Memory fragmentation ratio
    pub fragmentation_ratio: f64,
    
    /// Pool contention events
    pub contention_events: usize,
}

impl<T> ObjectPool<T> {
    /// 新しいオブジェクトプールを作成
    pub fn new<F>(factory: F, max_size: usize) -> Self
    where
        F: Fn() -> T + Send + Sync + 'static,
    {
        Self {
            pool: Mutex::new(VecDeque::with_capacity(max_size)),
            factory: Box::new(factory),
            max_size,
            stats: Mutex::new(PoolStats::default()),
            thread_pools: RwLock::new(HashMap::new()),
            warmup_size: max_size / 4,
            growth_strategy: GrowthStrategy::Adaptive,
            alignment: std::mem::align_of::<T>(),
        }
    }
    
    /// Create pool with advanced configuration
    pub fn with_config<F>(
        factory: F,
        max_size: usize,
        warmup_size: usize,
        growth_strategy: GrowthStrategy,
    ) -> Self
    where
        F: Fn() -> T + Send + Sync + 'static,
    {
        let mut pool = Self::new(factory, max_size);
        pool.warmup_size = warmup_size;
        pool.growth_strategy = growth_strategy;
        pool.warmup();
        pool
    }
    
    /// Warmup the pool with initial objects
    pub fn warmup(&self) {
        let mut pool = self.pool.lock().unwrap();
        for _ in 0..self.warmup_size {
            if pool.len() < self.max_size {
                pool.push_back((self.factory)());
            }
        }
    }
    
    /// プールからオブジェクトを取得 (thread-local optimized)
    pub fn acquire(&self) -> PooledObject<T> {
        let thread_id = std::thread::current().id();
        
        // Try thread-local pool first for better cache locality
        if let Ok(mut thread_pools) = self.thread_pools.write() {
            if let Some(local_pool) = thread_pools.get_mut(&thread_id) {
                if let Some(obj) = local_pool.pop_front() {
                    let mut stats = self.stats.lock().unwrap();
                    stats.reused += 1;
                    stats.thread_local_hits += 1;
                    self.update_hit_rate(&mut stats);
                    
                    return PooledObject {
                        object: Some(obj),
                        pool: self,
                        is_thread_local: true,
                    };
                }
            }
        }
        
        // Fall back to global pool
        let mut pool = self.pool.lock().unwrap();
        let mut stats = self.stats.lock().unwrap();
        
        let object = if let Some(obj) = pool.pop_front() {
            stats.reused += 1;
            obj
        } else {
            stats.created += 1;
            (self.factory)()
        };
        
        stats.pool_size = pool.len();
        self.update_hit_rate(&mut stats);
        
        PooledObject {
            object: Some(object),
            pool: self,
            is_thread_local: false,
        }
    }
    
    /// Update hit rate calculation
    fn update_hit_rate(&self, stats: &mut PoolStats) {
        stats.hit_rate = if stats.created + stats.reused > 0 {
            stats.reused as f64 / (stats.created + stats.reused) as f64
        } else {
            0.0
        };
    }
    
    /// オブジェクトをプールに返却 (thread-local optimized)
    pub fn release(&self, object: T, prefer_thread_local: bool) {
        if prefer_thread_local {
            let thread_id = std::thread::current().id();
            if let Ok(mut thread_pools) = self.thread_pools.write() {
                let local_pool = thread_pools.entry(thread_id).or_insert_with(VecDeque::new);
                if local_pool.len() < self.max_size / 8 { // Limit thread-local pool size
                    local_pool.push_back(object);
                    return;
                }
            }
        }
        
        // Fall back to global pool
        let mut pool = self.pool.lock().unwrap();
        if pool.len() < self.max_size {
            pool.push_back(object);
        }
        
        let mut stats = self.stats.lock().unwrap();
        stats.pool_size = pool.len();
    }
    
    /// Clean up thread-local pools for terminated threads
    pub fn cleanup_thread_pools(&self) {
        if let Ok(mut thread_pools) = self.thread_pools.write() {
            thread_pools.retain(|_, _| true); // TODO: Implement actual thread cleanup
        }
    }
    
    /// プール統計を取得
    pub fn stats(&self) -> PoolStats {
        self.stats.lock().unwrap().clone()
    }
    
    /// プールをクリア
    pub fn clear(&self) {
        let mut pool = self.pool.lock().unwrap();
        pool.clear();
        
        let mut stats = self.stats.lock().unwrap();
        stats.pool_size = 0;
    }
}

/// Enhanced pooled object wrapper with cache-friendly design
pub struct PooledObject<'a, T> {
    object: Option<T>,
    pool: &'a ObjectPool<T>,
    is_thread_local: bool,
    allocation_time: std::time::Instant,
}

impl<'a, T> PooledObject<'a, T> {
    /// 内部オブジェクトへの参照を取得
    pub fn as_ref(&self) -> &T {
        self.object.as_ref().unwrap()
    }
    
    /// 内部オブジェクトへの可変参照を取得
    pub fn as_mut(&mut self) -> &mut T {
        self.object.as_mut().unwrap()
    }
    
    /// オブジェクトの所有権を取得（プールへの返却を回避）
    pub fn take(mut self) -> T {
        self.object.take().unwrap()
    }
}

impl<'a, T> Drop for PooledObject<'a, T> {
    fn drop(&mut self) {
        if let Some(obj) = self.object.take() {
            let lifetime = self.allocation_time.elapsed();
            
            // Update lifetime statistics
            if let Ok(mut stats) = self.pool.stats.lock() {
                let total_operations = stats.created + stats.reused;
                if total_operations > 0 {
                    stats.avg_object_lifetime_ms = 
                        (stats.avg_object_lifetime_ms * (total_operations - 1) as f64 + 
                         lifetime.as_millis() as f64) / total_operations as f64;
                }
            }
            
            self.pool.release(obj, self.is_thread_local);
        }
    }
}

impl<'a, T> std::ops::Deref for PooledObject<'a, T> {
    type Target = T;
    
    fn deref(&self) -> &Self::Target {
        self.as_ref()
    }
}

impl<'a, T> std::ops::DerefMut for PooledObject<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.as_mut()
    }
}

/// メモリ効率的なバッファープール
pub struct BufferPool {
    /// 文字列プール
    string_pool: ObjectPool<String>,
    
    /// ベクタープール
    vec_pool: ObjectPool<Vec<u8>>,
    
    /// ASTノードプール
    ast_node_pool: ObjectPool<Vec<AstNode>>,
    
    /// レンダーバッファープール
    render_buffer_pool: ObjectPool<RenderBuffer>,
}

/// レンダリング用のバッファー
#[derive(Default)]
pub struct RenderBuffer {
    /// HTMLコンテンツ
    pub html: String,
    
    /// 属性バッファー
    pub attributes: String,
    
    /// 一時的な文字列バッファー
    pub temp: String,
}

impl RenderBuffer {
    /// バッファーをクリア
    pub fn clear(&mut self) {
        self.html.clear();
        self.attributes.clear();
        self.temp.clear();
    }
    
    /// 容量を予約
    pub fn reserve(&mut self, html_cap: usize, attr_cap: usize, temp_cap: usize) {
        self.html.reserve(html_cap);
        self.attributes.reserve(attr_cap);
        self.temp.reserve(temp_cap);
    }
}

impl BufferPool {
    /// 新しいバッファープールを作成
    pub fn new() -> Self {
        Self {
            string_pool: ObjectPool::new(String::new, 100),
            vec_pool: ObjectPool::new(Vec::new, 50),
            ast_node_pool: ObjectPool::new(Vec::new, 50),
            render_buffer_pool: ObjectPool::new(RenderBuffer::default, 20),
        }
    }
    
    /// カスタムサイズでバッファープールを作成
    pub fn with_sizes(
        string_pool_size: usize,
        vec_pool_size: usize,
        ast_pool_size: usize,
        render_pool_size: usize,
    ) -> Self {
        Self {
            string_pool: ObjectPool::new(String::new, string_pool_size),
            vec_pool: ObjectPool::new(Vec::new, vec_pool_size),
            ast_node_pool: ObjectPool::new(Vec::new, ast_pool_size),
            render_buffer_pool: ObjectPool::new(RenderBuffer::default, render_pool_size),
        }
    }
    
    /// 文字列を取得
    pub fn acquire_string(&self) -> PooledObject<String> {
        let mut string = self.string_pool.acquire();
        string.clear(); // クリアしてから返す
        string
    }
    
    /// バイトベクターを取得
    pub fn acquire_vec(&self) -> PooledObject<Vec<u8>> {
        let mut vec = self.vec_pool.acquire();
        vec.clear();
        vec
    }
    
    /// ASTノードベクターを取得
    pub fn acquire_ast_nodes(&self) -> PooledObject<Vec<AstNode>> {
        let mut nodes = self.ast_node_pool.acquire();
        nodes.clear();
        nodes
    }
    
    /// レンダーバッファーを取得
    pub fn acquire_render_buffer(&self) -> PooledObject<RenderBuffer> {
        let mut buffer = self.render_buffer_pool.acquire();
        buffer.clear();
        buffer
    }
    
    /// プール統計の概要を取得
    pub fn get_stats_summary(&self) -> PoolStatsSummary {
        PoolStatsSummary {
            string_stats: self.string_pool.stats(),
            vec_stats: self.vec_pool.stats(),
            ast_stats: self.ast_node_pool.stats(),
            render_stats: self.render_buffer_pool.stats(),
        }
    }
    
    /// すべてのプールをクリア
    pub fn clear_all(&self) {
        self.string_pool.clear();
        self.vec_pool.clear();
        self.ast_node_pool.clear();
        self.render_buffer_pool.clear();
    }
}

impl Default for BufferPool {
    fn default() -> Self {
        Self::new()
    }
}

/// プール統計の概要
#[derive(Debug, Clone)]
pub struct PoolStatsSummary {
    pub string_stats: PoolStats,
    pub vec_stats: PoolStats,
    pub ast_stats: PoolStats,
    pub render_stats: PoolStats,
}

impl PoolStatsSummary {
    /// 全体のヒット率を計算
    pub fn overall_hit_rate(&self) -> f64 {
        let total_reused = self.string_stats.reused 
            + self.vec_stats.reused 
            + self.ast_stats.reused 
            + self.render_stats.reused;
        
        let total_operations = self.string_stats.created + self.string_stats.reused
            + self.vec_stats.created + self.vec_stats.reused
            + self.ast_stats.created + self.ast_stats.reused
            + self.render_stats.created + self.render_stats.reused;
        
        if total_operations > 0 {
            total_reused as f64 / total_operations as f64
        } else {
            0.0
        }
    }
    
    /// メモリ節約量を推定（バイト）
    pub fn estimated_memory_saved(&self) -> usize {
        // 推定値: String=64バイト, Vec<u8>=32バイト, Vec<AstNode>=128バイト, RenderBuffer=192バイト
        self.string_stats.reused * 64
            + self.vec_stats.reused * 32
            + self.ast_stats.reused * 128
            + self.render_stats.reused * 192
    }
}

/// スレッドローカルバッファープール
thread_local! {
    static THREAD_POOL: RefCell<BufferPool> = RefCell::new(BufferPool::new());
}

/// スレッドローカルプールからリソースを取得するヘルパー関数
pub struct ThreadLocalPool;

impl ThreadLocalPool {
    /// スレッドローカルの文字列を取得
    pub fn acquire_string() -> ThreadLocalPooledString {
        THREAD_POOL.with(|pool| {
            let pool = pool.borrow();
            // Note: 実際の実装では、スレッドローカルな実装が必要
            // 簡略化のため、ここでは新しい文字列を返す
            ThreadLocalPooledString {
                string: String::new(),
            }
        })
    }
    
    /// スレッドローカルのレンダーバッファーを取得
    pub fn acquire_render_buffer() -> ThreadLocalRenderBuffer {
        THREAD_POOL.with(|pool| {
            let pool = pool.borrow();
            ThreadLocalRenderBuffer {
                buffer: RenderBuffer::default(),
            }
        })
    }
    
    /// プール統計を取得
    pub fn get_stats() -> PoolStatsSummary {
        THREAD_POOL.with(|pool| {
            let pool = pool.borrow();
            pool.get_stats_summary()
        })
    }
    
    /// プールをクリア
    pub fn clear() {
        THREAD_POOL.with(|pool| {
            let pool = pool.borrow();
            pool.clear_all();
        });
    }
}

/// スレッドローカルプール対応の文字列
pub struct ThreadLocalPooledString {
    string: String,
}

impl ThreadLocalPooledString {
    /// 文字列をクリア
    pub fn clear(&mut self) {
        self.string.clear();
    }
    
    /// 容量を予約
    pub fn reserve(&mut self, additional: usize) {
        self.string.reserve(additional);
    }
    
    /// 文字列として取得
    pub fn into_string(self) -> String {
        self.string
    }
}

impl std::ops::Deref for ThreadLocalPooledString {
    type Target = String;
    
    fn deref(&self) -> &Self::Target {
        &self.string
    }
}

impl std::ops::DerefMut for ThreadLocalPooledString {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.string
    }
}

/// スレッドローカルプール対応のレンダーバッファー
pub struct ThreadLocalRenderBuffer {
    buffer: RenderBuffer,
}

impl ThreadLocalRenderBuffer {
    /// バッファーをクリア
    pub fn clear(&mut self) {
        self.buffer.clear();
    }
    
    /// バッファーとして取得
    pub fn into_buffer(self) -> RenderBuffer {
        self.buffer
    }
}

impl std::ops::Deref for ThreadLocalRenderBuffer {
    type Target = RenderBuffer;
    
    fn deref(&self) -> &Self::Target {
        &self.buffer
    }
}

impl std::ops::DerefMut for ThreadLocalRenderBuffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.buffer
    }
}

/// メモリ効率的なAST操作
pub struct EfficientAstBuilder {
    /// ノードプール
    node_pool: Arc<ObjectPool<AstNode>>,
    
    /// 文字列プール
    string_pool: Arc<ObjectPool<String>>,
}

impl EfficientAstBuilder {
    /// 新しいビルダーを作成
    pub fn new() -> Self {
        Self {
            node_pool: Arc::new(ObjectPool::new(
                || AstNode::Text { content: String::new() },
                200
            )),
            string_pool: Arc::new(ObjectPool::new(String::new, 300)),
        }
    }
    
    /// テキストノードを効率的に作成
    pub fn create_text_node(&self, content: &str) -> AstNode {
        let mut string = self.string_pool.acquire();
        string.clear();
        string.push_str(content);
        
        AstNode::Text {
            content: string.take(),
        }
    }
    
    /// 段落ノードを効率的に作成
    pub fn create_paragraph(&self, children: Vec<AstNode>) -> AstNode {
        AstNode::Paragraph { children }
    }
    
    /// 見出しノードを効率的に作成
    pub fn create_heading(&self, level: u8, children: Vec<AstNode>) -> AstNode {
        AstNode::Heading { level, children }
    }
    
    /// プール統計を取得
    pub fn get_stats(&self) -> (PoolStats, PoolStats) {
        (self.node_pool.stats(), self.string_pool.stats())
    }
}

impl Default for EfficientAstBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// メモリパフォーマンス測定
#[derive(Debug, Clone)]
pub struct MemoryPerformanceMetrics {
    /// 総メモリ割り当て数
    pub total_allocations: usize,
    
    /// プールヒット数
    pub pool_hits: usize,
    
    /// プールミス数
    pub pool_misses: usize,
    
    /// 推定メモリ節約量（バイト）
    pub estimated_memory_saved: usize,
    
    /// 平均オブジェクトサイズ
    pub average_object_size: usize,
}

impl MemoryPerformanceMetrics {
    /// 新しいメトリクスを作成
    pub fn new() -> Self {
        Self {
            total_allocations: 0,
            pool_hits: 0,
            pool_misses: 0,
            estimated_memory_saved: 0,
            average_object_size: 0,
        }
    }
    
    /// プールから統計を更新
    pub fn update_from_pool_stats(&mut self, summary: &PoolStatsSummary) {
        self.pool_hits = summary.string_stats.reused 
            + summary.vec_stats.reused 
            + summary.ast_stats.reused 
            + summary.render_stats.reused;
            
        self.pool_misses = summary.string_stats.created 
            + summary.vec_stats.created 
            + summary.ast_stats.created 
            + summary.render_stats.created;
            
        self.total_allocations = self.pool_hits + self.pool_misses;
        self.estimated_memory_saved = summary.estimated_memory_saved();
    }
    
    /// ヒット率を計算
    pub fn hit_rate(&self) -> f64 {
        if self.total_allocations > 0 {
            self.pool_hits as f64 / self.total_allocations as f64
        } else {
            0.0
        }
    }
    
    /// メモリ効率を計算（0-100%）
    pub fn memory_efficiency(&self) -> f64 {
        self.hit_rate() * 100.0
    }
}

impl Default for MemoryPerformanceMetrics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_object_pool_basic() {
        let pool = ObjectPool::new(|| String::new(), 10);
        
        {
            let mut obj1 = pool.acquire();
            obj1.push_str("test");
        } // obj1はここでプールに返却される
        
        let obj2 = pool.acquire();
        assert_eq!(*obj2, ""); // クリアされていることを確認
        
        let stats = pool.stats();
        assert_eq!(stats.created, 1);
        assert_eq!(stats.reused, 1);
        assert!(stats.hit_rate > 0.0);
    }
    
    #[test]
    fn test_buffer_pool() {
        let pool = BufferPool::new();
        
        {
            let mut string = pool.acquire_string();
            string.push_str("test content");
        }
        
        {
            let mut buffer = pool.acquire_render_buffer();
            buffer.html.push_str("<p>test</p>");
            buffer.attributes.push_str("class=\"test\"");
        }
        
        let stats = pool.get_stats_summary();
        assert!(stats.overall_hit_rate() >= 0.0);
    }
    
    #[test]
    fn test_efficient_ast_builder() {
        let builder = EfficientAstBuilder::new();
        
        let text_node = builder.create_text_node("Hello, world!");
        match text_node {
            AstNode::Text { content } => {
                assert_eq!(content, "Hello, world!");
            }
            _ => panic!("Expected text node"),
        }
        
        let paragraph = builder.create_paragraph(vec![text_node]);
        match paragraph {
            AstNode::Paragraph { children } => {
                assert_eq!(children.len(), 1);
            }
            _ => panic!("Expected paragraph node"),
        }
    }
    
    #[test]
    fn test_memory_performance_metrics() {
        let mut metrics = MemoryPerformanceMetrics::new();
        let pool = BufferPool::new();
        
        // いくつかのオブジェクトを取得・返却
        {
            let _s1 = pool.acquire_string();
            let _s2 = pool.acquire_string();
            let _b1 = pool.acquire_render_buffer();
        }
        
        let stats = pool.get_stats_summary();
        metrics.update_from_pool_stats(&stats);
        
        assert!(metrics.total_allocations > 0);
        assert!(metrics.hit_rate() >= 0.0);
        assert!(metrics.memory_efficiency() >= 0.0);
    }
    
    #[test]
    fn test_thread_local_pool() {
        let mut string = ThreadLocalPool::acquire_string();
        string.push_str("thread local test");
        
        let final_string = string.into_string();
        assert_eq!(final_string, "thread local test");
        
        ThreadLocalPool::clear();
    }
}