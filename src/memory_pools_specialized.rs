//! Specialized memory pools for different object types with NUMA awareness
//!
//! This module provides highly optimized memory pools tailored for specific
//! object types to achieve maximum memory efficiency and cache performance.

use crate::{LMDResult, LMDError, AstNode};
use crate::memory_advanced::{AdvancedMemoryManager, StringInterner};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, RwLock, atomic::{AtomicUsize, AtomicBool, Ordering}};
use std::cell::RefCell;
use std::alloc::{Layout, alloc, dealloc};
use std::ptr::NonNull;
use std::time::Instant;

/// Specialized memory pool manager with type-specific optimizations
pub struct SpecializedPoolManager {
    /// String pool for text content
    string_pool: Arc<StringPool>,
    
    /// AST node pool
    ast_node_pool: Arc<AstNodePool>,
    
    /// Buffer pool for rendering
    buffer_pool: Arc<BufferPool>,
    
    /// Vector pool for collections
    vector_pool: Arc<VectorPool>,
    
    /// HTML attribute pool
    attribute_pool: Arc<AttributePool>,
    
    /// Memory statistics
    stats: Arc<RwLock<PoolManagerStats>>,
    
    /// NUMA topology awareness
    numa_config: NumaConfig,
}

#[derive(Debug, Clone)]
pub struct NumaConfig {
    /// Number of NUMA nodes
    pub numa_nodes: usize,
    
    /// CPU-to-NUMA mapping
    pub cpu_to_numa: HashMap<usize, usize>,
    
    /// Enable NUMA-aware allocation
    pub enable_numa_awareness: bool,
    
    /// Preferred NUMA node for this thread
    pub preferred_node: Option<usize>,
}

impl Default for NumaConfig {
    fn default() -> Self {
        Self {
            numa_nodes: 1,
            cpu_to_numa: HashMap::new(),
            enable_numa_awareness: false,
            preferred_node: None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PoolManagerStats {
    /// Total memory allocated across all pools
    pub total_allocated: usize,
    
    /// Total memory saved through pooling
    pub total_saved: usize,
    
    /// Overall hit rate across all pools
    pub overall_hit_rate: f64,
    
    /// Memory fragmentation ratio
    pub fragmentation_ratio: f64,
    
    /// NUMA locality hits
    pub numa_locality_hits: usize,
    
    /// Cross-NUMA accesses
    pub cross_numa_accesses: usize,
}

impl SpecializedPoolManager {
    /// Create new specialized pool manager
    pub fn new(numa_config: NumaConfig) -> Self {
        Self {
            string_pool: Arc::new(StringPool::new(2048, numa_config.clone())),
            ast_node_pool: Arc::new(AstNodePool::new(1024, numa_config.clone())),
            buffer_pool: Arc::new(BufferPool::new(512, numa_config.clone())),
            vector_pool: Arc::new(VectorPool::new(1024, numa_config.clone())),
            attribute_pool: Arc::new(AttributePool::new(256, numa_config.clone())),
            stats: Arc::new(RwLock::new(PoolManagerStats::default())),
            numa_config,
        }
    }
    
    /// Get optimized string from pool
    pub fn get_string(&self) -> PooledString {
        let string = self.string_pool.acquire();
        self.update_stats_for_acquisition();
        string
    }
    
    /// Get optimized AST node from pool
    pub fn get_ast_node(&self, node_type: AstNodeType) -> PooledAstNode {
        let node = self.ast_node_pool.acquire(node_type);
        self.update_stats_for_acquisition();
        node
    }
    
    /// Get optimized buffer from pool
    pub fn get_buffer(&self, buffer_type: BufferType) -> PooledBuffer {
        let buffer = self.buffer_pool.acquire(buffer_type);
        self.update_stats_for_acquisition();
        buffer
    }
    
    /// Get optimized vector from pool
    pub fn get_vector<T>(&self) -> PooledVector<T> {
        let vector = self.vector_pool.acquire();
        self.update_stats_for_acquisition();
        vector
    }
    
    /// Get optimized HTML attribute from pool
    pub fn get_attribute(&self) -> PooledAttribute {
        let attr = self.attribute_pool.acquire();
        self.update_stats_for_acquisition();
        attr
    }
    
    /// Update statistics for pool acquisition
    fn update_stats_for_acquisition(&self) {
        if let Ok(mut stats) = self.stats.write() {
            // Calculate overall hit rate
            let total_hits = self.string_pool.get_stats().hits +
                           self.ast_node_pool.get_stats().hits +
                           self.buffer_pool.get_stats().hits +
                           self.vector_pool.get_stats().hits +
                           self.attribute_pool.get_stats().hits;
            
            let total_accesses = self.string_pool.get_stats().total_accesses +
                               self.ast_node_pool.get_stats().total_accesses +
                               self.buffer_pool.get_stats().total_accesses +
                               self.vector_pool.get_stats().total_accesses +
                               self.attribute_pool.get_stats().total_accesses;
            
            stats.overall_hit_rate = if total_accesses > 0 {
                total_hits as f64 / total_accesses as f64
            } else {
                0.0
            };
        }
    }
    
    /// Get comprehensive pool statistics
    pub fn get_comprehensive_stats(&self) -> ComprehensivePoolStats {
        ComprehensivePoolStats {
            manager_stats: self.stats.read().unwrap().clone(),
            string_pool_stats: self.string_pool.get_stats(),
            ast_node_pool_stats: self.ast_node_pool.get_stats(),
            buffer_pool_stats: self.buffer_pool.get_stats(),
            vector_pool_stats: self.vector_pool.get_stats(),
            attribute_pool_stats: self.attribute_pool.get_stats(),
        }
    }
    
    /// Optimize pool sizes based on usage patterns
    pub fn optimize_pool_sizes(&self) {
        self.string_pool.optimize_size();
        self.ast_node_pool.optimize_size();
        self.buffer_pool.optimize_size();
        self.vector_pool.optimize_size();
        self.attribute_pool.optimize_size();
    }
    
    /// Clear all pools and reset statistics
    pub fn clear_all_pools(&self) {
        self.string_pool.clear();
        self.ast_node_pool.clear();
        self.buffer_pool.clear();
        self.vector_pool.clear();
        self.attribute_pool.clear();
        
        if let Ok(mut stats) = self.stats.write() {
            *stats = PoolManagerStats::default();
        }
    }
}

/// Specialized string pool with length-based segregation
pub struct StringPool {
    /// Small strings (≤16 chars)
    small_strings: RwLock<VecDeque<String>>,
    
    /// Medium strings (17-64 chars)
    medium_strings: RwLock<VecDeque<String>>,
    
    /// Large strings (65+ chars)
    large_strings: RwLock<VecDeque<String>>,
    
    /// Pool statistics
    stats: RwLock<PoolStats>,
    
    /// Maximum pool size
    max_size: usize,
    
    /// NUMA configuration
    numa_config: NumaConfig,
    
    /// Pre-allocated string cache
    string_cache: RwLock<HashMap<usize, String>>,
}

impl StringPool {
    pub fn new(max_size: usize, numa_config: NumaConfig) -> Self {
        Self {
            small_strings: RwLock::new(VecDeque::with_capacity(max_size / 3)),
            medium_strings: RwLock::new(VecDeque::with_capacity(max_size / 3)),
            large_strings: RwLock::new(VecDeque::with_capacity(max_size / 3)),
            stats: RwLock::new(PoolStats::default()),
            max_size,
            numa_config,
            string_cache: RwLock::new(HashMap::with_capacity(128)),
        }
    }
    
    pub fn acquire(&self) -> PooledString {
        self.acquire_with_capacity(0)
    }
    
    pub fn acquire_with_capacity(&self, min_capacity: usize) -> PooledString {
        let mut stats = self.stats.write().unwrap();
        stats.total_accesses += 1;
        
        let string = if min_capacity <= 16 {
            if let Ok(mut pool) = self.small_strings.write() {
                if let Some(mut s) = pool.pop_front() {
                    s.clear();
                    if s.capacity() < min_capacity {
                        s.reserve(min_capacity - s.capacity());
                    }
                    stats.hits += 1;
                    s
                } else {
                    stats.misses += 1;
                    String::with_capacity(min_capacity.max(16))
                }
            } else {
                stats.misses += 1;
                String::with_capacity(min_capacity.max(16))
            }
        } else if min_capacity <= 64 {
            if let Ok(mut pool) = self.medium_strings.write() {
                if let Some(mut s) = pool.pop_front() {
                    s.clear();
                    if s.capacity() < min_capacity {
                        s.reserve(min_capacity - s.capacity());
                    }
                    stats.hits += 1;
                    s
                } else {
                    stats.misses += 1;
                    String::with_capacity(min_capacity.max(64))
                }
            } else {
                stats.misses += 1;
                String::with_capacity(min_capacity.max(64))
            }
        } else {
            if let Ok(mut pool) = self.large_strings.write() {
                if let Some(mut s) = pool.pop_front() {
                    s.clear();
                    if s.capacity() < min_capacity {
                        s.reserve(min_capacity - s.capacity());
                    }
                    stats.hits += 1;
                    s
                } else {
                    stats.misses += 1;
                    String::with_capacity(min_capacity.max(128))
                }
            } else {
                stats.misses += 1;
                String::with_capacity(min_capacity.max(128))
            }
        };
        
        PooledString {
            string: Some(string),
            pool: self,
            category: if min_capacity <= 16 { StringCategory::Small }
                     else if min_capacity <= 64 { StringCategory::Medium }
                     else { StringCategory::Large },
        }
    }
    
    fn return_string(&self, mut string: String, category: StringCategory) {
        // Optimize string before returning
        if string.capacity() > string.len() * 4 && string.len() > 0 {
            string.shrink_to_fit();
        }
        
        match category {
            StringCategory::Small => {
                if let Ok(mut pool) = self.small_strings.write() {
                    if pool.len() < self.max_size / 3 {
                        pool.push_back(string);
                    }
                }
            }
            StringCategory::Medium => {
                if let Ok(mut pool) = self.medium_strings.write() {
                    if pool.len() < self.max_size / 3 {
                        pool.push_back(string);
                    }
                }
            }
            StringCategory::Large => {
                if let Ok(mut pool) = self.large_strings.write() {
                    if pool.len() < self.max_size / 3 {
                        pool.push_back(string);
                    }
                }
            }
        }
    }
    
    pub fn get_stats(&self) -> PoolStats {
        self.stats.read().unwrap().clone()
    }
    
    pub fn clear(&self) {
        if let Ok(mut small) = self.small_strings.write() {
            small.clear();
        }
        if let Ok(mut medium) = self.medium_strings.write() {
            medium.clear();
        }
        if let Ok(mut large) = self.large_strings.write() {
            large.clear();
        }
    }
    
    pub fn optimize_size(&self) {
        let stats = self.get_stats();
        
        // Adjust pool sizes based on hit rates
        if stats.hit_rate < 0.5 {
            // Low hit rate - reduce pool sizes
            if let Ok(mut small) = self.small_strings.write() {
                small.truncate(small.len() / 2);
            }
            if let Ok(mut medium) = self.medium_strings.write() {
                medium.truncate(medium.len() / 2);
            }
            if let Ok(mut large) = self.large_strings.write() {
                large.truncate(large.len() / 2);
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum StringCategory {
    Small,  // ≤16 chars
    Medium, // 17-64 chars
    Large,  // 65+ chars
}

/// Pooled string wrapper
pub struct PooledString<'a> {
    string: Option<String>,
    pool: &'a StringPool,
    category: StringCategory,
}

impl<'a> PooledString<'a> {
    pub fn as_mut(&mut self) -> &mut String {
        self.string.as_mut().unwrap()
    }
    
    pub fn as_str(&self) -> &str {
        self.string.as_ref().unwrap()
    }
    
    pub fn take(mut self) -> String {
        self.string.take().unwrap()
    }
}

impl<'a> Drop for PooledString<'a> {
    fn drop(&mut self) {
        if let Some(string) = self.string.take() {
            self.pool.return_string(string, self.category);
        }
    }
}

impl<'a> std::ops::Deref for PooledString<'a> {
    type Target = String;
    
    fn deref(&self) -> &Self::Target {
        self.string.as_ref().unwrap()
    }
}

impl<'a> std::ops::DerefMut for PooledString<'a> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.string.as_mut().unwrap()
    }
}

/// Specialized AST node pool with type segregation
pub struct AstNodePool {
    /// Text nodes
    text_nodes: RwLock<VecDeque<AstNode>>,
    
    /// Container nodes (paragraphs, headings, etc.)
    container_nodes: RwLock<VecDeque<AstNode>>,
    
    /// Inline nodes (strong, emphasis, etc.)
    inline_nodes: RwLock<VecDeque<AstNode>>,
    
    /// Pool statistics
    stats: RwLock<PoolStats>,
    
    /// Maximum pool size
    max_size: usize,
    
    /// NUMA configuration
    numa_config: NumaConfig,
}

#[derive(Debug, Clone, Copy)]
pub enum AstNodeType {
    Text,
    Paragraph,
    Heading,
    Strong,
    Emphasis,
    Code,
    Link,
    Image,
    List,
    BlockQuote,
}

impl AstNodePool {
    pub fn new(max_size: usize, numa_config: NumaConfig) -> Self {
        Self {
            text_nodes: RwLock::new(VecDeque::with_capacity(max_size / 2)),
            container_nodes: RwLock::new(VecDeque::with_capacity(max_size / 3)),
            inline_nodes: RwLock::new(VecDeque::with_capacity(max_size / 6)),
            stats: RwLock::new(PoolStats::default()),
            max_size,
            numa_config,
        }
    }
    
    pub fn acquire(&self, node_type: AstNodeType) -> PooledAstNode {
        let mut stats = self.stats.write().unwrap();
        stats.total_accesses += 1;
        
        let (node, category) = match node_type {
            AstNodeType::Text => {
                if let Ok(mut pool) = self.text_nodes.write() {
                    if let Some(node) = pool.pop_front() {
                        stats.hits += 1;
                        (node, AstNodeCategory::Text)
                    } else {
                        stats.misses += 1;
                        (AstNode::Text { content: String::new() }, AstNodeCategory::Text)
                    }
                } else {
                    stats.misses += 1;
                    (AstNode::Text { content: String::new() }, AstNodeCategory::Text)
                }
            }
            AstNodeType::Paragraph => {
                if let Ok(mut pool) = self.container_nodes.write() {
                    if let Some(mut node) = pool.pop_front() {
                        // Clear children vector
                        if let Some(children) = node.children_mut() {
                            children.clear();
                        }
                        stats.hits += 1;
                        (node, AstNodeCategory::Container)
                    } else {
                        stats.misses += 1;
                        (AstNode::Paragraph { children: Vec::new() }, AstNodeCategory::Container)
                    }
                } else {
                    stats.misses += 1;
                    (AstNode::Paragraph { children: Vec::new() }, AstNodeCategory::Container)
                }
            }
            AstNodeType::Strong => {
                if let Ok(mut pool) = self.inline_nodes.write() {
                    if let Some(mut node) = pool.pop_front() {
                        if let Some(children) = node.children_mut() {
                            children.clear();
                        }
                        stats.hits += 1;
                        (node, AstNodeCategory::Inline)
                    } else {
                        stats.misses += 1;
                        (AstNode::Strong { children: Vec::new() }, AstNodeCategory::Inline)
                    }
                } else {
                    stats.misses += 1;
                    (AstNode::Strong { children: Vec::new() }, AstNodeCategory::Inline)
                }
            }
            _ => {
                stats.misses += 1;
                (AstNode::Text { content: String::new() }, AstNodeCategory::Text)
            }
        };
        
        PooledAstNode {
            node: Some(node),
            pool: self,
            category,
        }
    }
    
    fn return_node(&self, node: AstNode, category: AstNodeCategory) {
        match category {
            AstNodeCategory::Text => {
                if let Ok(mut pool) = self.text_nodes.write() {
                    if pool.len() < self.max_size / 2 {
                        pool.push_back(node);
                    }
                }
            }
            AstNodeCategory::Container => {
                if let Ok(mut pool) = self.container_nodes.write() {
                    if pool.len() < self.max_size / 3 {
                        pool.push_back(node);
                    }
                }
            }
            AstNodeCategory::Inline => {
                if let Ok(mut pool) = self.inline_nodes.write() {
                    if pool.len() < self.max_size / 6 {
                        pool.push_back(node);
                    }
                }
            }
        }
    }
    
    pub fn get_stats(&self) -> PoolStats {
        self.stats.read().unwrap().clone()
    }
    
    pub fn clear(&self) {
        if let Ok(mut text) = self.text_nodes.write() {
            text.clear();
        }
        if let Ok(mut container) = self.container_nodes.write() {
            container.clear();
        }
        if let Ok(mut inline) = self.inline_nodes.write() {
            inline.clear();
        }
    }
    
    pub fn optimize_size(&self) {
        // Similar optimization logic as StringPool
        let stats = self.get_stats();
        if stats.hit_rate < 0.5 {
            if let Ok(mut text) = self.text_nodes.write() {
                text.truncate(text.len() / 2);
            }
            if let Ok(mut container) = self.container_nodes.write() {
                container.truncate(container.len() / 2);
            }
            if let Ok(mut inline) = self.inline_nodes.write() {
                inline.truncate(inline.len() / 2);
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum AstNodeCategory {
    Text,
    Container,
    Inline,
}

/// Pooled AST node wrapper
pub struct PooledAstNode<'a> {
    node: Option<AstNode>,
    pool: &'a AstNodePool,
    category: AstNodeCategory,
}

impl<'a> PooledAstNode<'a> {
    pub fn as_mut(&mut self) -> &mut AstNode {
        self.node.as_mut().unwrap()
    }
    
    pub fn as_ref(&self) -> &AstNode {
        self.node.as_ref().unwrap()
    }
    
    pub fn take(mut self) -> AstNode {
        self.node.take().unwrap()
    }
}

impl<'a> Drop for PooledAstNode<'a> {
    fn drop(&mut self) {
        if let Some(node) = self.node.take() {
            self.pool.return_node(node, self.category);
        }
    }
}

/// Specialized buffer pool for different buffer types
pub struct BufferPool {
    /// HTML buffers
    html_buffers: RwLock<VecDeque<Vec<u8>>>,
    
    /// Attribute buffers
    attribute_buffers: RwLock<VecDeque<Vec<u8>>>,
    
    /// Temporary buffers
    temp_buffers: RwLock<VecDeque<Vec<u8>>>,
    
    /// Pool statistics
    stats: RwLock<PoolStats>,
    
    /// Maximum pool size
    max_size: usize,
    
    /// NUMA configuration
    numa_config: NumaConfig,
}

#[derive(Debug, Clone, Copy)]
pub enum BufferType {
    Html,
    Attribute,
    Temporary,
}

impl BufferPool {
    pub fn new(max_size: usize, numa_config: NumaConfig) -> Self {
        Self {
            html_buffers: RwLock::new(VecDeque::with_capacity(max_size / 2)),
            attribute_buffers: RwLock::new(VecDeque::with_capacity(max_size / 3)),
            temp_buffers: RwLock::new(VecDeque::with_capacity(max_size / 6)),
            stats: RwLock::new(PoolStats::default()),
            max_size,
            numa_config,
        }
    }
    
    pub fn acquire(&self, buffer_type: BufferType) -> PooledBuffer {
        let mut stats = self.stats.write().unwrap();
        stats.total_accesses += 1;
        
        let (buffer, category) = match buffer_type {
            BufferType::Html => {
                if let Ok(mut pool) = self.html_buffers.write() {
                    if let Some(mut buffer) = pool.pop_front() {
                        buffer.clear();
                        stats.hits += 1;
                        (buffer, BufferType::Html)
                    } else {
                        stats.misses += 1;
                        (Vec::with_capacity(4096), BufferType::Html)
                    }
                } else {
                    stats.misses += 1;
                    (Vec::with_capacity(4096), BufferType::Html)
                }
            }
            BufferType::Attribute => {
                if let Ok(mut pool) = self.attribute_buffers.write() {
                    if let Some(mut buffer) = pool.pop_front() {
                        buffer.clear();
                        stats.hits += 1;
                        (buffer, BufferType::Attribute)
                    } else {
                        stats.misses += 1;
                        (Vec::with_capacity(1024), BufferType::Attribute)
                    }
                } else {
                    stats.misses += 1;
                    (Vec::with_capacity(1024), BufferType::Attribute)
                }
            }
            BufferType::Temporary => {
                if let Ok(mut pool) = self.temp_buffers.write() {
                    if let Some(mut buffer) = pool.pop_front() {
                        buffer.clear();
                        stats.hits += 1;
                        (buffer, BufferType::Temporary)
                    } else {
                        stats.misses += 1;
                        (Vec::with_capacity(2048), BufferType::Temporary)
                    }
                } else {
                    stats.misses += 1;
                    (Vec::with_capacity(2048), BufferType::Temporary)
                }
            }
        };
        
        PooledBuffer {
            buffer: Some(buffer),
            pool: self,
            buffer_type: category,
        }
    }
    
    fn return_buffer(&self, mut buffer: Vec<u8>, buffer_type: BufferType) {
        // Optimize buffer before returning
        if buffer.capacity() > buffer.len() * 4 && buffer.len() > 0 {
            buffer.shrink_to_fit();
        }
        
        match buffer_type {
            BufferType::Html => {
                if let Ok(mut pool) = self.html_buffers.write() {
                    if pool.len() < self.max_size / 2 {
                        pool.push_back(buffer);
                    }
                }
            }
            BufferType::Attribute => {
                if let Ok(mut pool) = self.attribute_buffers.write() {
                    if pool.len() < self.max_size / 3 {
                        pool.push_back(buffer);
                    }
                }
            }
            BufferType::Temporary => {
                if let Ok(mut pool) = self.temp_buffers.write() {
                    if pool.len() < self.max_size / 6 {
                        pool.push_back(buffer);
                    }
                }
            }
        }
    }
    
    pub fn get_stats(&self) -> PoolStats {
        self.stats.read().unwrap().clone()
    }
    
    pub fn clear(&self) {
        if let Ok(mut html) = self.html_buffers.write() {
            html.clear();
        }
        if let Ok(mut attr) = self.attribute_buffers.write() {
            attr.clear();
        }
        if let Ok(mut temp) = self.temp_buffers.write() {
            temp.clear();
        }
    }
    
    pub fn optimize_size(&self) {
        let stats = self.get_stats();
        if stats.hit_rate < 0.5 {
            if let Ok(mut html) = self.html_buffers.write() {
                html.truncate(html.len() / 2);
            }
            if let Ok(mut attr) = self.attribute_buffers.write() {
                attr.truncate(attr.len() / 2);
            }
            if let Ok(mut temp) = self.temp_buffers.write() {
                temp.truncate(temp.len() / 2);
            }
        }
    }
}

/// Pooled buffer wrapper
pub struct PooledBuffer<'a> {
    buffer: Option<Vec<u8>>,
    pool: &'a BufferPool,
    buffer_type: BufferType,
}

impl<'a> PooledBuffer<'a> {
    pub fn as_mut(&mut self) -> &mut Vec<u8> {
        self.buffer.as_mut().unwrap()
    }
    
    pub fn as_slice(&self) -> &[u8] {
        self.buffer.as_ref().unwrap()
    }
    
    pub fn take(mut self) -> Vec<u8> {
        self.buffer.take().unwrap()
    }
}

impl<'a> Drop for PooledBuffer<'a> {
    fn drop(&mut self) {
        if let Some(buffer) = self.buffer.take() {
            self.pool.return_buffer(buffer, self.buffer_type);
        }
    }
}

/// Generic vector pool for collections
pub struct VectorPool {
    /// Small vectors (≤16 elements)
    small_vectors: RwLock<VecDeque<Vec<u8>>>,
    
    /// Medium vectors (17-64 elements)
    medium_vectors: RwLock<VecDeque<Vec<u8>>>,
    
    /// Large vectors (65+ elements)
    large_vectors: RwLock<VecDeque<Vec<u8>>>,
    
    /// Pool statistics
    stats: RwLock<PoolStats>,
    
    /// Maximum pool size
    max_size: usize,
    
    /// NUMA configuration
    numa_config: NumaConfig,
}

impl VectorPool {
    pub fn new(max_size: usize, numa_config: NumaConfig) -> Self {
        Self {
            small_vectors: RwLock::new(VecDeque::with_capacity(max_size / 3)),
            medium_vectors: RwLock::new(VecDeque::with_capacity(max_size / 3)),
            large_vectors: RwLock::new(VecDeque::with_capacity(max_size / 3)),
            stats: RwLock::new(PoolStats::default()),
            max_size,
            numa_config,
        }
    }
    
    pub fn acquire<T>(&self) -> PooledVector<T> {
        let mut stats = self.stats.write().unwrap();
        stats.total_accesses += 1;
        
        // For now, always use small vector pool
        if let Ok(mut pool) = self.small_vectors.write() {
            if let Some(mut vec) = pool.pop_front() {
                vec.clear();
                stats.hits += 1;
                PooledVector {
                    vector: Some(unsafe { std::mem::transmute(vec) }),
                    pool: self,
                    _phantom: std::marker::PhantomData,
                }
            } else {
                stats.misses += 1;
                PooledVector {
                    vector: Some(Vec::new()),
                    pool: self,
                    _phantom: std::marker::PhantomData,
                }
            }
        } else {
            stats.misses += 1;
            PooledVector {
                vector: Some(Vec::new()),
                pool: self,
                _phantom: std::marker::PhantomData,
            }
        }
    }
    
    pub fn get_stats(&self) -> PoolStats {
        self.stats.read().unwrap().clone()
    }
    
    pub fn clear(&self) {
        if let Ok(mut small) = self.small_vectors.write() {
            small.clear();
        }
        if let Ok(mut medium) = self.medium_vectors.write() {
            medium.clear();
        }
        if let Ok(mut large) = self.large_vectors.write() {
            large.clear();
        }
    }
    
    pub fn optimize_size(&self) {
        // Similar optimization logic
    }
}

/// Pooled vector wrapper
pub struct PooledVector<'a, T> {
    vector: Option<Vec<T>>,
    pool: &'a VectorPool,
    _phantom: std::marker::PhantomData<T>,
}

impl<'a, T> PooledVector<'a, T> {
    pub fn as_mut(&mut self) -> &mut Vec<T> {
        self.vector.as_mut().unwrap()
    }
    
    pub fn as_slice(&self) -> &[T] {
        self.vector.as_ref().unwrap()
    }
    
    pub fn take(mut self) -> Vec<T> {
        self.vector.take().unwrap()
    }
}

impl<'a, T> Drop for PooledVector<'a, T> {
    fn drop(&mut self) {
        if let Some(vector) = self.vector.take() {
            // Convert back to bytes and return to pool
            let byte_vec = unsafe { std::mem::transmute::<Vec<T>, Vec<u8>>(vector) };
            if let Ok(mut pool) = self.pool.small_vectors.write() {
                if pool.len() < self.pool.max_size / 3 {
                    pool.push_back(byte_vec);
                }
            }
        }
    }
}

/// HTML attribute pool for common attributes
pub struct AttributePool {
    /// Attribute key-value pairs
    attributes: RwLock<VecDeque<(String, String)>>,
    
    /// Pool statistics
    stats: RwLock<PoolStats>,
    
    /// Maximum pool size
    max_size: usize,
    
    /// NUMA configuration
    numa_config: NumaConfig,
}

impl AttributePool {
    pub fn new(max_size: usize, numa_config: NumaConfig) -> Self {
        Self {
            attributes: RwLock::new(VecDeque::with_capacity(max_size)),
            stats: RwLock::new(PoolStats::default()),
            max_size,
            numa_config,
        }
    }
    
    pub fn acquire(&self) -> PooledAttribute {
        let mut stats = self.stats.write().unwrap();
        stats.total_accesses += 1;
        
        if let Ok(mut pool) = self.attributes.write() {
            if let Some((mut key, mut value)) = pool.pop_front() {
                key.clear();
                value.clear();
                stats.hits += 1;
                PooledAttribute {
                    attribute: Some((key, value)),
                    pool: self,
                }
            } else {
                stats.misses += 1;
                PooledAttribute {
                    attribute: Some((String::new(), String::new())),
                    pool: self,
                }
            }
        } else {
            stats.misses += 1;
            PooledAttribute {
                attribute: Some((String::new(), String::new())),
                pool: self,
            }
        }
    }
    
    fn return_attribute(&self, attr: (String, String)) {
        if let Ok(mut pool) = self.attributes.write() {
            if pool.len() < self.max_size {
                pool.push_back(attr);
            }
        }
    }
    
    pub fn get_stats(&self) -> PoolStats {
        self.stats.read().unwrap().clone()
    }
    
    pub fn clear(&self) {
        if let Ok(mut pool) = self.attributes.write() {
            pool.clear();
        }
    }
    
    pub fn optimize_size(&self) {
        let stats = self.get_stats();
        if stats.hit_rate < 0.5 {
            if let Ok(mut pool) = self.attributes.write() {
                pool.truncate(pool.len() / 2);
            }
        }
    }
}

/// Pooled attribute wrapper
pub struct PooledAttribute<'a> {
    attribute: Option<(String, String)>,
    pool: &'a AttributePool,
}

impl<'a> PooledAttribute<'a> {
    pub fn set(&mut self, key: &str, value: &str) {
        if let Some((ref mut k, ref mut v)) = self.attribute {
            k.clear();
            k.push_str(key);
            v.clear();
            v.push_str(value);
        }
    }
    
    pub fn get(&self) -> (&str, &str) {
        if let Some((ref k, ref v)) = self.attribute {
            (k, v)
        } else {
            ("", "")
        }
    }
    
    pub fn take(mut self) -> (String, String) {
        self.attribute.take().unwrap()
    }
}

impl<'a> Drop for PooledAttribute<'a> {
    fn drop(&mut self) {
        if let Some(attr) = self.attribute.take() {
            self.pool.return_attribute(attr);
        }
    }
}

/// Common pool statistics structure
#[derive(Debug, Clone, Default)]
pub struct PoolStats {
    pub hits: usize,
    pub misses: usize,
    pub total_accesses: usize,
    pub hit_rate: f64,
    pub memory_saved_bytes: usize,
}

impl PoolStats {
    pub fn update_hit_rate(&mut self) {
        self.hit_rate = if self.total_accesses > 0 {
            self.hits as f64 / self.total_accesses as f64
        } else {
            0.0
        };
    }
}

/// Comprehensive statistics for all pools
#[derive(Debug, Clone)]
pub struct ComprehensivePoolStats {
    pub manager_stats: PoolManagerStats,
    pub string_pool_stats: PoolStats,
    pub ast_node_pool_stats: PoolStats,
    pub buffer_pool_stats: PoolStats,
    pub vector_pool_stats: PoolStats,
    pub attribute_pool_stats: PoolStats,
}

impl ComprehensivePoolStats {
    pub fn format_report(&self) -> String {
        format!(
            "Specialized Pool Manager Report\n\
             ================================\n\
             Overall Hit Rate: {:.2}%\n\
             Total Memory Saved: {} bytes\n\
             NUMA Locality Hits: {}\n\
             Cross-NUMA Accesses: {}\n\n\
             String Pool:\n\
             - Hits: {} | Misses: {} | Hit Rate: {:.2}%\n\n\
             AST Node Pool:\n\
             - Hits: {} | Misses: {} | Hit Rate: {:.2}%\n\n\
             Buffer Pool:\n\
             - Hits: {} | Misses: {} | Hit Rate: {:.2}%\n\n\
             Vector Pool:\n\
             - Hits: {} | Misses: {} | Hit Rate: {:.2}%\n\n\
             Attribute Pool:\n\
             - Hits: {} | Misses: {} | Hit Rate: {:.2}%\n",
            self.manager_stats.overall_hit_rate * 100.0,
            self.manager_stats.total_saved,
            self.manager_stats.numa_locality_hits,
            self.manager_stats.cross_numa_accesses,
            self.string_pool_stats.hits,
            self.string_pool_stats.misses,
            self.string_pool_stats.hit_rate * 100.0,
            self.ast_node_pool_stats.hits,
            self.ast_node_pool_stats.misses,
            self.ast_node_pool_stats.hit_rate * 100.0,
            self.buffer_pool_stats.hits,
            self.buffer_pool_stats.misses,
            self.buffer_pool_stats.hit_rate * 100.0,
            self.vector_pool_stats.hits,
            self.vector_pool_stats.misses,
            self.vector_pool_stats.hit_rate * 100.0,
            self.attribute_pool_stats.hits,
            self.attribute_pool_stats.misses,
            self.attribute_pool_stats.hit_rate * 100.0
        )
    }
}

/// Thread-local specialized pool manager
thread_local! {
    static THREAD_POOL_MANAGER: RefCell<Option<SpecializedPoolManager>> = RefCell::new(None);
}

/// Get thread-local pool manager
pub fn get_thread_pool_manager() -> SpecializedPoolManager {
    THREAD_POOL_MANAGER.with(|manager| {
        let mut manager_ref = manager.borrow_mut();
        if manager_ref.is_none() {
            *manager_ref = Some(SpecializedPoolManager::new(NumaConfig::default()));
        }
        manager_ref.as_ref().unwrap().clone()
    })
}

impl Clone for SpecializedPoolManager {
    fn clone(&self) -> Self {
        Self {
            string_pool: Arc::clone(&self.string_pool),
            ast_node_pool: Arc::clone(&self.ast_node_pool),
            buffer_pool: Arc::clone(&self.buffer_pool),
            vector_pool: Arc::clone(&self.vector_pool),
            attribute_pool: Arc::clone(&self.attribute_pool),
            stats: Arc::clone(&self.stats),
            numa_config: self.numa_config.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_specialized_pool_manager() {
        let numa_config = NumaConfig::default();
        let manager = SpecializedPoolManager::new(numa_config);
        
        // Test string pool
        let mut string1 = manager.get_string();
        string1.push_str("Hello, world!");
        drop(string1);
        
        let string2 = manager.get_string();
        assert!(string2.is_empty()); // Should be cleared when reused
        
        // Test AST node pool
        let node1 = manager.get_ast_node(AstNodeType::Text);
        let node2 = manager.get_ast_node(AstNodeType::Paragraph);
        
        // Test buffer pool
        let buffer1 = manager.get_buffer(BufferType::Html);
        let buffer2 = manager.get_buffer(BufferType::Attribute);
        
        // Get comprehensive stats
        let stats = manager.get_comprehensive_stats();
        assert!(stats.string_pool_stats.total_accesses > 0);
    }
    
    #[test]
    fn test_string_pool_categorization() {
        let numa_config = NumaConfig::default();
        let pool = StringPool::new(100, numa_config);
        
        // Test small string
        let small = pool.acquire_with_capacity(10);
        assert!(matches!(small.category, StringCategory::Small));
        
        // Test medium string
        let medium = pool.acquire_with_capacity(32);
        assert!(matches!(medium.category, StringCategory::Medium));
        
        // Test large string
        let large = pool.acquire_with_capacity(128);
        assert!(matches!(large.category, StringCategory::Large));
    }
    
    #[test]
    fn test_ast_node_pool_reuse() {
        let numa_config = NumaConfig::default();
        let pool = AstNodePool::new(100, numa_config);
        
        // Acquire and drop a text node
        {
            let _node = pool.acquire(AstNodeType::Text);
        }
        
        // Acquire another - should reuse
        let node = pool.acquire(AstNodeType::Text);
        match node.as_ref() {
            AstNode::Text { content } => assert!(content.is_empty()),
            _ => panic!("Expected text node"),
        }
        
        let stats = pool.get_stats();
        assert!(stats.hits > 0);
    }
    
    #[test]
    fn test_buffer_pool_types() {
        let numa_config = NumaConfig::default();
        let pool = BufferPool::new(100, numa_config);
        
        let html_buffer = pool.acquire(BufferType::Html);
        let attr_buffer = pool.acquire(BufferType::Attribute);
        let temp_buffer = pool.acquire(BufferType::Temporary);
        
        // Verify different buffer types
        assert!(matches!(html_buffer.buffer_type, BufferType::Html));
        assert!(matches!(attr_buffer.buffer_type, BufferType::Attribute));
        assert!(matches!(temp_buffer.buffer_type, BufferType::Temporary));
    }
    
    #[test]
    fn test_attribute_pool() {
        let numa_config = NumaConfig::default();
        let pool = AttributePool::new(50, numa_config);
        
        let mut attr = pool.acquire();
        attr.set("class", "test-class");
        
        let (key, value) = attr.get();
        assert_eq!(key, "class");
        assert_eq!(value, "test-class");
    }
    
    #[test]
    fn test_pool_optimization() {
        let numa_config = NumaConfig::default();
        let manager = SpecializedPoolManager::new(numa_config);
        
        // Generate some activity
        for _ in 0..10 {
            let _string = manager.get_string();
            let _node = manager.get_ast_node(AstNodeType::Text);
            let _buffer = manager.get_buffer(BufferType::Html);
        }
        
        // Test optimization
        manager.optimize_pool_sizes();
        
        let stats = manager.get_comprehensive_stats();
        let report = stats.format_report();
        assert!(report.contains("Specialized Pool Manager Report"));
    }
    
    #[test]
    fn test_thread_local_pool_manager() {
        let manager = get_thread_pool_manager();
        
        let _string = manager.get_string();
        let _node = manager.get_ast_node(AstNodeType::Paragraph);
        
        let stats = manager.get_comprehensive_stats();
        assert!(stats.manager_stats.overall_hit_rate >= 0.0);
    }
}