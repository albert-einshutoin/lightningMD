//! SIMD性能最適化モジュール
//!
//! メモリアライメント、キャッシュ最適化、ベクトル化ループの実装
//! LightningMDの3-5倍パフォーマンス向上を実現するための最適化技術

use std::alloc::{alloc_zeroed, dealloc, Layout};
use std::ptr::NonNull;
use std::mem::align_of;

/// SIMDアライメント最適化バッファ
pub struct AlignedBuffer {
    ptr: NonNull<u8>,
    layout: Layout,
    len: usize,
    capacity: usize,
}

impl AlignedBuffer {
    /// 指定されたアライメントでバッファを作成
    pub fn new(capacity: usize, alignment: usize) -> Result<Self, std::alloc::AllocError> {
        let layout = Layout::from_size_align(capacity, alignment)
            .map_err(|_| std::alloc::AllocError)?;
        
        let ptr = unsafe { alloc_zeroed(layout) };
        if ptr.is_null() {
            return Err(std::alloc::AllocError);
        }
        
        Ok(Self {
            ptr: NonNull::new(ptr).unwrap(),
            layout,
            len: 0,
            capacity,
        })
    }
    
    /// AVX-512用バッファ（64バイトアライメント）
    pub fn for_avx512(capacity: usize) -> Result<Self, std::alloc::AllocError> {
        Self::new(capacity, 64)
    }
    
    /// AVX2用バッファ（32バイトアライメント）
    pub fn for_avx2(capacity: usize) -> Result<Self, std::alloc::AllocError> {
        Self::new(capacity, 32)
    }
    
    /// NEON用バッファ（16バイトアライメント）
    pub fn for_neon(capacity: usize) -> Result<Self, std::alloc::AllocError> {
        Self::new(capacity, 16)
    }
    
    /// バッファのポインタを取得
    pub fn as_ptr(&self) -> *const u8 {
        self.ptr.as_ptr()
    }
    
    /// 可変バッファのポインタを取得
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.ptr.as_ptr()
    }
    
    /// バッファをスライスとして取得
    pub fn as_slice(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
    
    /// 可変バッファをスライスとして取得
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
    
    /// バッファに書き込み
    pub fn write(&mut self, data: &[u8]) -> Result<(), &'static str> {
        if data.len() > self.capacity {
            return Err("Data too large for buffer");
        }
        
        unsafe {
            std::ptr::copy_nonoverlapping(
                data.as_ptr(),
                self.ptr.as_ptr(),
                data.len()
            );
        }
        
        self.len = data.len();
        Ok(())
    }
    
    /// バッファをクリア
    pub fn clear(&mut self) {
        self.len = 0;
        unsafe {
            std::ptr::write_bytes(self.ptr.as_ptr(), 0, self.capacity);
        }
    }
    
    /// バッファ容量を取得
    pub fn capacity(&self) -> usize {
        self.capacity
    }
    
    /// バッファ長を取得
    pub fn len(&self) -> usize {
        self.len
    }
    
    /// バッファが空かどうか
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    
    /// アライメントを確認
    pub fn is_aligned(&self, alignment: usize) -> bool {
        self.ptr.as_ptr() as usize % alignment == 0
    }
}

impl Drop for AlignedBuffer {
    fn drop(&mut self) {
        unsafe {
            dealloc(self.ptr.as_ptr(), self.layout);
        }
    }
}

/// SIMD最適化メモリプール
pub struct SIMDMemoryPool {
    avx512_buffers: Vec<AlignedBuffer>,
    avx2_buffers: Vec<AlignedBuffer>,
    neon_buffers: Vec<AlignedBuffer>,
    
    /// プール統計
    pub stats: PoolStats,
}

/// プール統計情報
#[derive(Debug, Clone, Default)]
pub struct PoolStats {
    pub total_allocations: usize,
    pub cache_hits: usize,
    pub cache_misses: usize,
    pub memory_saved_bytes: usize,
}

impl SIMDMemoryPool {
    /// 新しいメモリプールを作成
    pub fn new() -> Self {
        Self {
            avx512_buffers: Vec::new(),
            avx2_buffers: Vec::new(),
            neon_buffers: Vec::new(),
            stats: PoolStats::default(),
        }
    }
    
    /// 事前にバッファを確保
    pub fn preallocate(&mut self, avx512_count: usize, avx2_count: usize, neon_count: usize, buffer_size: usize) -> Result<(), std::alloc::AllocError> {
        // AVX-512バッファを事前確保
        for _ in 0..avx512_count {
            let buffer = AlignedBuffer::for_avx512(buffer_size)?;
            self.avx512_buffers.push(buffer);
        }
        
        // AVX2バッファを事前確保
        for _ in 0..avx2_count {
            let buffer = AlignedBuffer::for_avx2(buffer_size)?;
            self.avx2_buffers.push(buffer);
        }
        
        // NEONバッファを事前確保
        for _ in 0..neon_count {
            let buffer = AlignedBuffer::for_neon(buffer_size)?;
            self.neon_buffers.push(buffer);
        }
        
        Ok(())
    }
    
    /// AVX-512バッファを取得
    pub fn acquire_avx512_buffer(&mut self, min_size: usize) -> Result<AlignedBuffer, std::alloc::AllocError> {
        self.stats.total_allocations += 1;
        
        // プールから適切なサイズのバッファを探す
        for i in 0..self.avx512_buffers.len() {
            if self.avx512_buffers[i].capacity() >= min_size {
                self.stats.cache_hits += 1;
                let mut buffer = self.avx512_buffers.remove(i);
                buffer.clear();
                return Ok(buffer);
            }
        }
        
        // プールになければ新しく作成
        self.stats.cache_misses += 1;
        AlignedBuffer::for_avx512(min_size.max(1024)) // 最低1KBサイズ
    }
    
    /// AVX2バッファを取得
    pub fn acquire_avx2_buffer(&mut self, min_size: usize) -> Result<AlignedBuffer, std::alloc::AllocError> {
        self.stats.total_allocations += 1;
        
        for i in 0..self.avx2_buffers.len() {
            if self.avx2_buffers[i].capacity() >= min_size {
                self.stats.cache_hits += 1;
                let mut buffer = self.avx2_buffers.remove(i);
                buffer.clear();
                return Ok(buffer);
            }
        }
        
        self.stats.cache_misses += 1;
        AlignedBuffer::for_avx2(min_size.max(1024))
    }
    
    /// NEONバッファを取得
    pub fn acquire_neon_buffer(&mut self, min_size: usize) -> Result<AlignedBuffer, std::alloc::AllocError> {
        self.stats.total_allocations += 1;
        
        for i in 0..self.neon_buffers.len() {
            if self.neon_buffers[i].capacity() >= min_size {
                self.stats.cache_hits += 1;
                let mut buffer = self.neon_buffers.remove(i);
                buffer.clear();
                return Ok(buffer);
            }
        }
        
        self.stats.cache_misses += 1;
        AlignedBuffer::for_neon(min_size.max(1024))
    }
    
    /// バッファをプールに返却
    pub fn return_avx512_buffer(&mut self, buffer: AlignedBuffer) {
        if self.avx512_buffers.len() < 10 { // 最大10個まで保持
            self.avx512_buffers.push(buffer);
            self.stats.memory_saved_bytes += buffer.capacity();
        }
    }
    
    /// バッファをプールに返却
    pub fn return_avx2_buffer(&mut self, buffer: AlignedBuffer) {
        if self.avx2_buffers.len() < 10 {
            self.avx2_buffers.push(buffer);
            self.stats.memory_saved_bytes += buffer.capacity();
        }
    }
    
    /// バッファをプールに返却
    pub fn return_neon_buffer(&mut self, buffer: AlignedBuffer) {
        if self.neon_buffers.len() < 10 {
            self.neon_buffers.push(buffer);
            self.stats.memory_saved_bytes += buffer.capacity();
        }
    }
    
    /// プールをクリア
    pub fn clear(&mut self) {
        self.avx512_buffers.clear();
        self.avx2_buffers.clear();
        self.neon_buffers.clear();
        self.stats = PoolStats::default();
    }
    
    /// ヒット率を計算
    pub fn hit_rate(&self) -> f64 {
        if self.stats.total_allocations == 0 {
            return 0.0;
        }
        self.stats.cache_hits as f64 / self.stats.total_allocations as f64
    }
}

impl Default for SIMDMemoryPool {
    fn default() -> Self {
        Self::new()
    }
}

/// キャッシュ最適化ユーティリティ
pub struct CacheOptimizer;

impl CacheOptimizer {
    /// プリフェッチヒント定数
    pub const PREFETCH_TEMPORAL: i32 = 3;    // _MM_HINT_T0
    pub const PREFETCH_LOW_TEMPORAL: i32 = 2; // _MM_HINT_T1
    pub const PREFETCH_NON_TEMPORAL: i32 = 0; // _MM_HINT_NTA
    
    /// データをプリフェッチ（x86_64）
    #[cfg(target_arch = "x86_64")]
    pub fn prefetch(address: *const u8, hint: i32) {
        unsafe {
            match hint {
                3 => std::arch::x86_64::_mm_prefetch(address as *const i8, std::arch::x86_64::_MM_HINT_T0),
                2 => std::arch::x86_64::_mm_prefetch(address as *const i8, std::arch::x86_64::_MM_HINT_T1),
                1 => std::arch::x86_64::_mm_prefetch(address as *const i8, std::arch::x86_64::_MM_HINT_T2),
                0 => std::arch::x86_64::_mm_prefetch(address as *const i8, std::arch::x86_64::_MM_HINT_NTA),
                _ => std::arch::x86_64::_mm_prefetch(address as *const i8, std::arch::x86_64::_MM_HINT_T0),
            }
        }
    }
    
    /// データをプリフェッチ（AArch64）
    #[cfg(target_arch = "aarch64")]
    pub fn prefetch(address: *const u8, _hint: i32) {
        unsafe {
            // AArch64のプリフェッチ命令
            std::arch::asm!(
                "prfm pldl1keep, [{}]",
                in(reg) address,
                options(nostack, nomem)
            );
        }
    }
    
    /// データをプリフェッチ（その他のアーキテクチャ）
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    pub fn prefetch(_address: *const u8, _hint: i32) {
        // プリフェッチ未対応のアーキテクチャでは何もしない
    }
    
    /// メモリ障壁
    pub fn memory_barrier() {
        std::sync::atomic::fence(std::sync::atomic::Ordering::SeqCst);
    }
    
    /// キャッシュライン境界に合わせてサイズを調整
    pub fn align_to_cache_line(size: usize) -> usize {
        const CACHE_LINE_SIZE: usize = 64;
        (size + CACHE_LINE_SIZE - 1) & !(CACHE_LINE_SIZE - 1)
    }
    
    /// アドレスがキャッシュライン境界にアライメントされているか確認
    pub fn is_cache_line_aligned(address: *const u8) -> bool {
        const CACHE_LINE_SIZE: usize = 64;
        (address as usize) % CACHE_LINE_SIZE == 0
    }
}

/// ベクトル化最適化ユーティリティ
pub struct VectorizedOps;

impl VectorizedOps {
    /// 効率的なメモリコピー（SIMD対応）
    pub fn memcpy_simd(dst: &mut [u8], src: &[u8]) {
        let len = dst.len().min(src.len());
        
        #[cfg(target_arch = "x86_64")]
        {
            if len >= 32 && is_x86_feature_detected!("avx2") {
                unsafe { Self::memcpy_avx2(dst, src, len) };
                return;
            }
            
            if len >= 16 && is_x86_feature_detected!("sse2") {
                unsafe { Self::memcpy_sse2(dst, src, len) };
                return;
            }
        }
        
        #[cfg(target_arch = "aarch64")]
        {
            if len >= 16 {
                unsafe { Self::memcpy_neon(dst, src, len) };
                return;
            }
        }
        
        // フォールバック
        dst[..len].copy_from_slice(&src[..len]);
    }
    
    /// AVX2メモリコピー
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn memcpy_avx2(dst: &mut [u8], src: &[u8], len: usize) {
        use std::arch::x86_64::*;
        
        let mut i = 0;
        while i + 32 <= len {
            let chunk = _mm256_loadu_si256(src.as_ptr().add(i) as *const __m256i);
            _mm256_storeu_si256(dst.as_mut_ptr().add(i) as *mut __m256i, chunk);
            i += 32;
        }
        
        // 残りをバイトコピー
        while i < len {
            *dst.get_unchecked_mut(i) = *src.get_unchecked(i);
            i += 1;
        }
    }
    
    /// SSE2メモリコピー
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "sse2")]
    unsafe fn memcpy_sse2(dst: &mut [u8], src: &[u8], len: usize) {
        use std::arch::x86_64::*;
        
        let mut i = 0;
        while i + 16 <= len {
            let chunk = _mm_loadu_si128(src.as_ptr().add(i) as *const __m128i);
            _mm_storeu_si128(dst.as_mut_ptr().add(i) as *mut __m128i, chunk);
            i += 16;
        }
        
        // 残りをバイトコピー
        while i < len {
            *dst.get_unchecked_mut(i) = *src.get_unchecked(i);
            i += 1;
        }
    }
    
    /// NEONメモリコピー
    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon")]
    unsafe fn memcpy_neon(dst: &mut [u8], src: &[u8], len: usize) {
        use std::arch::aarch64::*;
        
        let mut i = 0;
        while i + 16 <= len {
            let chunk = vld1q_u8(src.as_ptr().add(i));
            vst1q_u8(dst.as_mut_ptr().add(i), chunk);
            i += 16;
        }
        
        // 残りをバイトコピー
        while i < len {
            *dst.get_unchecked_mut(i) = *src.get_unchecked(i);
            i += 1;
        }
    }
    
    /// 高速ゼロ埋め
    pub fn memset_zero_simd(dst: &mut [u8]) {
        let len = dst.len();
        
        #[cfg(target_arch = "x86_64")]
        {
            if len >= 32 && is_x86_feature_detected!("avx2") {
                unsafe { Self::memset_zero_avx2(dst, len) };
                return;
            }
        }
        
        #[cfg(target_arch = "aarch64")]
        {
            if len >= 16 {
                unsafe { Self::memset_zero_neon(dst, len) };
                return;
            }
        }
        
        // フォールバック
        dst.fill(0);
    }
    
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn memset_zero_avx2(dst: &mut [u8], len: usize) {
        use std::arch::x86_64::*;
        
        let zero = _mm256_setzero_si256();
        let mut i = 0;
        
        while i + 32 <= len {
            _mm256_storeu_si256(dst.as_mut_ptr().add(i) as *mut __m256i, zero);
            i += 32;
        }
        
        // 残りをゼロ埋め
        while i < len {
            *dst.get_unchecked_mut(i) = 0;
            i += 1;
        }
    }
    
    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon")]
    unsafe fn memset_zero_neon(dst: &mut [u8], len: usize) {
        use std::arch::aarch64::*;
        
        let zero = vdupq_n_u8(0);
        let mut i = 0;
        
        while i + 16 <= len {
            vst1q_u8(dst.as_mut_ptr().add(i), zero);
            i += 16;
        }
        
        // 残りをゼロ埋め
        while i < len {
            *dst.get_unchecked_mut(i) = 0;
            i += 1;
        }
    }
}

/// 性能分析ツール
pub struct PerformanceAnalyzer {
    measurements: Vec<PerformanceMeasurement>,
}

#[derive(Debug, Clone)]
pub struct PerformanceMeasurement {
    pub operation: String,
    pub duration_ns: u64,
    pub bytes_processed: usize,
    pub simd_type: String,
}

impl PerformanceAnalyzer {
    pub fn new() -> Self {
        Self {
            measurements: Vec::new(),
        }
    }
    
    pub fn record(&mut self, measurement: PerformanceMeasurement) {
        self.measurements.push(measurement);
    }
    
    pub fn generate_report(&self) -> String {
        if self.measurements.is_empty() {
            return "No performance measurements recorded.".to_string();
        }
        
        let mut report = String::new();
        report.push_str("🔍 SIMD Performance Analysis Report\n");
        report.push_str("=====================================\n\n");
        
        // 操作別の統計
        let mut operation_stats = std::collections::HashMap::new();
        for measurement in &self.measurements {
            let stats = operation_stats.entry(measurement.operation.clone()).or_insert_with(|| Vec::new());
            stats.push(measurement);
        }
        
        for (operation, measurements) in operation_stats {
            let total_bytes: usize = measurements.iter().map(|m| m.bytes_processed).sum();
            let total_time_ns: u64 = measurements.iter().map(|m| m.duration_ns).sum();
            let avg_throughput = if total_time_ns > 0 {
                (total_bytes as f64 / (total_time_ns as f64 / 1_000_000_000.0)) / (1024.0 * 1024.0)
            } else {
                0.0
            };
            
            report.push_str(&format!("📊 Operation: {}\n", operation));
            report.push_str(&format!("   Measurements: {}\n", measurements.len()));
            report.push_str(&format!("   Total bytes: {} ({:.2} MB)\n", total_bytes, total_bytes as f64 / (1024.0 * 1024.0)));
            report.push_str(&format!("   Total time: {:.2} ms\n", total_time_ns as f64 / 1_000_000.0));
            report.push_str(&format!("   Average throughput: {:.2} MB/s\n", avg_throughput));
            
            // SIMD種類別の統計
            let mut simd_stats = std::collections::HashMap::new();
            for measurement in &measurements {
                let count = simd_stats.entry(measurement.simd_type.clone()).or_insert(0);
                *count += 1;
            }
            
            report.push_str("   SIMD usage:\n");
            for (simd_type, count) in simd_stats {
                report.push_str(&format!("     {}: {} times\n", simd_type, count));
            }
            report.push('\n');
        }
        
        // 全体統計
        let total_measurements = self.measurements.len();
        let total_bytes: usize = self.measurements.iter().map(|m| m.bytes_processed).sum();
        let total_time_ns: u64 = self.measurements.iter().map(|m| m.duration_ns).sum();
        let overall_throughput = if total_time_ns > 0 {
            (total_bytes as f64 / (total_time_ns as f64 / 1_000_000_000.0)) / (1024.0 * 1024.0)
        } else {
            0.0
        };
        
        report.push_str("🎯 Overall Statistics\n");
        report.push_str("====================\n");
        report.push_str(&format!("Total measurements: {}\n", total_measurements));
        report.push_str(&format!("Total data processed: {:.2} MB\n", total_bytes as f64 / (1024.0 * 1024.0)));
        report.push_str(&format!("Total processing time: {:.2} ms\n", total_time_ns as f64 / 1_000_000.0));
        report.push_str(&format!("Overall throughput: {:.2} MB/s\n", overall_throughput));
        
        report
    }
    
    pub fn clear(&mut self) {
        self.measurements.clear();
    }
}

impl Default for PerformanceAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;
    
    #[test]
    fn test_aligned_buffer_creation() {
        let buffer = AlignedBuffer::for_avx512(1024).unwrap();
        assert_eq!(buffer.capacity(), 1024);
        assert!(buffer.is_aligned(64));
        assert!(buffer.is_empty());
    }
    
    #[test]
    fn test_aligned_buffer_write_read() {
        let mut buffer = AlignedBuffer::for_avx2(1024).unwrap();
        let test_data = b"Hello, SIMD world!";
        
        buffer.write(test_data).unwrap();
        assert_eq!(buffer.len(), test_data.len());
        assert_eq!(buffer.as_slice(), test_data);
    }
    
    #[test]
    fn test_memory_pool() {
        let mut pool = SIMDMemoryPool::new();
        pool.preallocate(2, 2, 2, 1024).unwrap();
        
        // バッファを取得
        let buffer1 = pool.acquire_avx2_buffer(512).unwrap();
        assert!(buffer1.capacity() >= 512);
        assert_eq!(pool.stats.cache_hits, 1);
        
        // バッファを返却
        pool.return_avx2_buffer(buffer1);
        
        // 再度取得（キャッシュヒットするはず）
        let _buffer2 = pool.acquire_avx2_buffer(512).unwrap();
        assert_eq!(pool.stats.cache_hits, 2);
    }
    
    #[test]
    fn test_cache_optimizer() {
        let data = vec![0u8; 1024];
        
        // キャッシュライン境界のテスト
        let aligned_size = CacheOptimizer::align_to_cache_line(100);
        assert_eq!(aligned_size, 128); // 64の倍数に切り上げ
        
        // プリフェッチのテスト（実際の効果は測定困難だが、クラッシュしないことを確認）
        CacheOptimizer::prefetch(data.as_ptr(), CacheOptimizer::PREFETCH_TEMPORAL);
    }
    
    #[test]
    fn test_vectorized_memcpy() {
        let src = vec![42u8; 1000];
        let mut dst = vec![0u8; 1000];
        
        VectorizedOps::memcpy_simd(&mut dst, &src);
        assert_eq!(dst, src);
    }
    
    #[test]
    fn test_vectorized_memset() {
        let mut data = vec![42u8; 1000];
        
        VectorizedOps::memset_zero_simd(&mut data);
        assert!(data.iter().all(|&x| x == 0));
    }
    
    #[test]
    fn test_performance_analyzer() {
        let mut analyzer = PerformanceAnalyzer::new();
        
        analyzer.record(PerformanceMeasurement {
            operation: "html_escape".to_string(),
            duration_ns: 1_000_000, // 1ms
            bytes_processed: 1024,
            simd_type: "AVX2".to_string(),
        });
        
        analyzer.record(PerformanceMeasurement {
            operation: "html_escape".to_string(),
            duration_ns: 2_000_000, // 2ms
            bytes_processed: 2048,
            simd_type: "AVX512".to_string(),
        });
        
        let report = analyzer.generate_report();
        assert!(report.contains("html_escape"));
        assert!(report.contains("AVX2"));
        assert!(report.contains("AVX512"));
        assert!(report.contains("Overall Statistics"));
        
        println!("{}", report);
    }
    
    #[test]
    fn test_performance_comparison() {
        // 標準のmemcpyとSIMD版の比較
        let size = 10000;
        let src = vec![42u8; size];
        let mut dst1 = vec![0u8; size];
        let mut dst2 = vec![0u8; size];
        
        // 標準版
        let start = Instant::now();
        dst1.copy_from_slice(&src);
        let std_time = start.elapsed();
        
        // SIMD版
        let start = Instant::now();
        VectorizedOps::memcpy_simd(&mut dst2, &src);
        let simd_time = start.elapsed();
        
        // 結果は同じでなければならない
        assert_eq!(dst1, dst2);
        
        println!("Performance comparison for {} bytes:", size);
        println!("  Standard memcpy: {:?}", std_time);
        println!("  SIMD memcpy: {:?}", simd_time);
        
        if simd_time < std_time {
            let speedup = std_time.as_nanos() as f64 / simd_time.as_nanos() as f64;
            println!("  SIMD speedup: {:.2}x", speedup);
        }
    }
}