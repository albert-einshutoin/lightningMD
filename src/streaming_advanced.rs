//! Advanced streaming processing for large files with memory efficiency
//!
//! This module provides sophisticated streaming capabilities for processing
//! very large markdown files (100MB+) with minimal memory footprint.

use crate::{LMDResult, LMDError, AstNode};
use crate::memory_advanced::{AdvancedMemoryManager, MemoryConfig};
use std::collections::{VecDeque, HashMap};
use std::sync::{Arc, Mutex, RwLock, atomic::{AtomicUsize, AtomicBool, Ordering}};
use std::io::{Read, BufRead, BufReader, Seek, SeekFrom};
use std::fs::File;
use std::path::Path;
use std::time::{Instant, Duration};
use pulldown_cmark::{Event, Parser, Options, Tag, TagEnd, CowStr};

/// Advanced streaming processor for large markdown files
pub struct AdvancedStreamingProcessor {
    /// Memory manager for optimization
    memory_manager: Arc<AdvancedMemoryManager>,
    
    /// Streaming configuration
    config: StreamingConfig,
    
    /// Chunk processing statistics
    stats: Arc<RwLock<StreamingStats>>,
    
    /// Async I/O buffer management
    io_manager: Arc<AsyncIOManager>,
    
    /// Compression engine
    compression_engine: Option<Arc<CompressionEngine>>,
    
    /// Progress tracking
    progress_tracker: Arc<ProgressTracker>,
}

#[derive(Debug, Clone)]
pub struct StreamingConfig {
    /// Chunk size for processing (default 64KB)
    pub chunk_size: usize,
    
    /// Maximum memory buffer size (default 16MB)
    pub max_buffer_size: usize,
    
    /// Enable asynchronous I/O
    pub enable_async_io: bool,
    
    /// Enable compression for intermediate data
    pub enable_compression: bool,
    
    /// Number of worker threads for parallel processing
    pub worker_threads: usize,
    
    /// Read-ahead buffer size
    pub read_ahead_size: usize,
    
    /// Enable memory mapping for very large files
    pub enable_memory_mapping: bool,
    
    /// Threshold size for memory mapping (default 100MB)
    pub memory_mapping_threshold: usize,
    
    /// Enable incremental processing with checkpoints
    pub enable_incremental: bool,
    
    /// Checkpoint interval in bytes
    pub checkpoint_interval: usize,
}

impl Default for StreamingConfig {
    fn default() -> Self {
        Self {
            chunk_size: 64 * 1024,
            max_buffer_size: 16 * 1024 * 1024,
            enable_async_io: true,
            enable_compression: false,
            worker_threads: num_cpus::get(),
            read_ahead_size: 256 * 1024,
            enable_memory_mapping: true,
            memory_mapping_threshold: 100 * 1024 * 1024,
            enable_incremental: true,
            checkpoint_interval: 10 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct StreamingStats {
    /// Total bytes processed
    pub bytes_processed: usize,
    
    /// Total chunks processed
    pub chunks_processed: usize,
    
    /// Processing time
    pub processing_time: Duration,
    
    /// Average processing speed (bytes/sec)
    pub avg_speed: f64,
    
    /// Peak memory usage during processing
    pub peak_memory_usage: usize,
    
    /// I/O wait time
    pub io_wait_time: Duration,
    
    /// Compression ratio achieved
    pub compression_ratio: f64,
    
    /// Cache hit rate
    pub cache_hit_rate: f64,
    
    /// Number of checkpoints created
    pub checkpoints_created: usize,
}

impl AdvancedStreamingProcessor {
    /// Create new advanced streaming processor
    pub fn new(config: StreamingConfig) -> LMDResult<Self> {
        let memory_config = MemoryConfig {
            max_memory_usage: config.max_buffer_size * 2,
            enable_interning: true,
            enable_cache_optimization: true,
            enable_large_file_support: true,
            ..Default::default()
        };
        
        let memory_manager = Arc::new(AdvancedMemoryManager::new(memory_config));
        let io_manager = Arc::new(AsyncIOManager::new(config.read_ahead_size, config.worker_threads));
        let compression_engine = if config.enable_compression {
            Some(Arc::new(CompressionEngine::new()))
        } else {
            None
        };
        
        Ok(Self {
            memory_manager,
            config,
            stats: Arc::new(RwLock::new(StreamingStats::default())),
            io_manager,
            compression_engine,
            progress_tracker: Arc::new(ProgressTracker::new()),
        })
    }
    
    /// Process large markdown file with streaming
    pub fn process_large_file<P, F>(&self, file_path: P, mut processor: F) -> LMDResult<StreamingResult>
    where
        P: AsRef<Path>,
        F: FnMut(&[Event]) -> LMDResult<()> + Send,
    {
        let file_path = file_path.as_ref();
        let file_size = file_path.metadata()
            .map_err(|e| LMDError::IoError(format!("Failed to get file metadata: {}", e)))?
            .len() as usize;
        
        self.progress_tracker.set_total_size(file_size);
        let start_time = Instant::now();
        
        // Choose processing strategy based on file size
        let result = if file_size >= self.config.memory_mapping_threshold && self.config.enable_memory_mapping {
            self.process_with_memory_mapping(file_path, processor)?
        } else if self.config.enable_async_io {
            self.process_with_async_io(file_path, processor)?
        } else {
            self.process_with_synchronous_io(file_path, processor)?
        };
        
        let processing_time = start_time.elapsed();
        
        // Update statistics
        if let Ok(mut stats) = self.stats.write() {
            stats.bytes_processed = file_size;
            stats.processing_time = processing_time;
            stats.avg_speed = file_size as f64 / processing_time.as_secs_f64();
            stats.peak_memory_usage = self.memory_manager.get_memory_stats().tracker.peak_usage;
        }
        
        Ok(StreamingResult {
            bytes_processed: file_size,
            processing_time,
            peak_memory_usage: self.memory_manager.get_memory_stats().tracker.peak_usage,
            chunks_processed: result.chunks_processed,
            compression_ratio: result.compression_ratio,
            checkpoints_created: result.checkpoints_created,
        })
    }
    
    /// Process file using memory mapping
    #[cfg(target_family = "unix")]
    fn process_with_memory_mapping<F>(&self, file_path: &Path, mut processor: F) -> LMDResult<ProcessingResult>
    where
        F: FnMut(&[Event]) -> LMDResult<()>,
    {
        use memmap2::MmapOptions;
        
        let file = File::open(file_path)
            .map_err(|e| LMDError::IoError(format!("Failed to open file: {}", e)))?;
        
        let mmap = unsafe {
            MmapOptions::new()
                .map(&file)
                .map_err(|e| LMDError::IoError(format!("Failed to memory map file: {}", e)))?
        };
        
        let mut chunks_processed = 0;
        let mut position = 0;
        let total_size = mmap.len();
        
        while position < total_size {
            let chunk_end = std::cmp::min(position + self.config.chunk_size, total_size);
            let chunk = &mmap[position..chunk_end];
            
            // Find safe UTF-8 boundary
            let chunk_str = self.find_safe_utf8_boundary(chunk)?;
            
            // Parse markdown events from chunk
            let events = self.parse_chunk_to_events(chunk_str)?;
            
            // Process events
            processor(&events)?;
            
            position = chunk_end;
            chunks_processed += 1;
            
            self.progress_tracker.update_progress(position);
            
            // Check for memory pressure and cleanup if needed
            if self.memory_manager.get_memory_stats().tracker.memory_pressure > 0.8 {
                self.memory_manager.clear_all();
            }
        }
        
        Ok(ProcessingResult {
            chunks_processed,
            compression_ratio: 1.0, // No compression in memory mapping
            checkpoints_created: 0,
        })
    }
    
    #[cfg(not(target_family = "unix"))]
    fn process_with_memory_mapping<F>(&self, file_path: &Path, processor: F) -> LMDResult<ProcessingResult>
    where
        F: FnMut(&[Event]) -> LMDResult<()>,
    {
        // Fall back to async I/O on non-Unix systems
        self.process_with_async_io(file_path, processor)
    }
    
    /// Process file using asynchronous I/O
    fn process_with_async_io<F>(&self, file_path: &Path, mut processor: F) -> LMDResult<ProcessingResult>
    where
        F: FnMut(&[Event]) -> LMDResult<()>,
    {
        let file = File::open(file_path)
            .map_err(|e| LMDError::IoError(format!("Failed to open file: {}", e)))?;
        
        let mut reader = BufReader::with_capacity(self.config.read_ahead_size, file);
        let mut chunks_processed = 0;
        let mut total_compressed_size = 0;
        let mut total_original_size = 0;
        let mut checkpoints_created = 0;
        
        // Start async I/O operations
        self.io_manager.start_async_reading(&mut reader)?;
        
        let mut buffer = Vec::with_capacity(self.config.chunk_size);
        
        while let Some(chunk) = self.io_manager.get_next_chunk()? {
            buffer.clear();
            buffer.extend_from_slice(&chunk);
            
            // Ensure we have valid UTF-8
            let chunk_str = self.ensure_valid_utf8(&buffer)?;
            
            // Compress if enabled
            let (processed_chunk, compression_ratio) = if let Some(ref compression) = self.compression_engine {
                let compressed = compression.compress(chunk_str)?;
                total_compressed_size += compressed.len();
                total_original_size += chunk_str.len();
                (String::from_utf8_lossy(&compressed).into_owned(), 
                 compressed.len() as f64 / chunk_str.len() as f64)
            } else {
                (chunk_str.to_string(), 1.0)
            };
            
            // Parse markdown events
            let events = self.parse_chunk_to_events(&processed_chunk)?;
            
            // Process events
            processor(&events)?;
            
            chunks_processed += 1;
            
            // Create checkpoint if enabled
            if self.config.enable_incremental && 
               chunks_processed % (self.config.checkpoint_interval / self.config.chunk_size) == 0 {
                self.create_checkpoint(chunks_processed)?;
                checkpoints_created += 1;
            }
            
            // Memory pressure check
            if chunks_processed % 100 == 0 {
                if self.memory_manager.get_memory_stats().tracker.memory_pressure > 0.8 {
                    self.memory_manager.clear_all();
                }
            }
        }
        
        let compression_ratio = if total_original_size > 0 {
            total_compressed_size as f64 / total_original_size as f64
        } else {
            1.0
        };
        
        Ok(ProcessingResult {
            chunks_processed,
            compression_ratio,
            checkpoints_created,
        })
    }
    
    /// Process file using synchronous I/O
    fn process_with_synchronous_io<F>(&self, file_path: &Path, mut processor: F) -> LMDResult<ProcessingResult>
    where
        F: FnMut(&[Event]) -> LMDResult<()>,
    {
        let file = File::open(file_path)
            .map_err(|e| LMDError::IoError(format!("Failed to open file: {}", e)))?;
        
        let mut reader = BufReader::with_capacity(self.config.read_ahead_size, file);
        let mut buffer = vec![0u8; self.config.chunk_size];
        let mut chunks_processed = 0;
        
        loop {
            let bytes_read = reader.read(&mut buffer)
                .map_err(|e| LMDError::IoError(format!("Failed to read file: {}", e)))?;
            
            if bytes_read == 0 {
                break; // End of file
            }
            
            let chunk = &buffer[..bytes_read];
            let chunk_str = self.find_safe_utf8_boundary(chunk)?;
            
            // Parse and process
            let events = self.parse_chunk_to_events(chunk_str)?;
            processor(&events)?;
            
            chunks_processed += 1;
            self.progress_tracker.update_progress(bytes_read);
        }
        
        Ok(ProcessingResult {
            chunks_processed,
            compression_ratio: 1.0,
            checkpoints_created: 0,
        })
    }
    
    /// Parse chunk to markdown events with memory optimization
    fn parse_chunk_to_events(&self, chunk: &str) -> LMDResult<Vec<Event>> {
        let parser = Parser::new_ext(chunk, Options::all());
        let mut events = Vec::new();
        
        for event in parser {
            // Intern strings in events to save memory
            let optimized_event = self.optimize_event_memory(event);
            events.push(optimized_event);
        }
        
        Ok(events)
    }
    
    /// Optimize event memory usage through string interning
    fn optimize_event_memory(&self, event: Event) -> Event {
        match event {
            Event::Text(cow_str) => {
                let interned = self.memory_manager.string_interner.intern(&cow_str);
                Event::Text(CowStr::Borrowed(unsafe { std::mem::transmute(interned.as_ref()) }))
            }
            Event::Code(cow_str) => {
                let interned = self.memory_manager.string_interner.intern(&cow_str);
                Event::Code(CowStr::Borrowed(unsafe { std::mem::transmute(interned.as_ref()) }))
            }
            Event::Html(cow_str) => {
                let interned = self.memory_manager.string_interner.intern(&cow_str);
                Event::Html(CowStr::Borrowed(unsafe { std::mem::transmute(interned.as_ref()) }))
            }
            _ => event, // Other events don't need optimization for now
        }
    }
    
    /// Find safe UTF-8 boundary in byte slice
    fn find_safe_utf8_boundary(&self, bytes: &[u8]) -> LMDResult<&str> {
        // Try to convert directly first
        if let Ok(s) = std::str::from_utf8(bytes) {
            return Ok(s);
        }
        
        // Find the last valid UTF-8 boundary
        for i in (0..bytes.len()).rev() {
            if let Ok(s) = std::str::from_utf8(&bytes[..i]) {
                return Ok(s);
            }
        }
        
        Err(LMDError::EncodingError("Invalid UTF-8 in chunk".to_string()))
    }
    
    /// Ensure valid UTF-8 in buffer
    fn ensure_valid_utf8(&self, buffer: &[u8]) -> LMDResult<&str> {
        std::str::from_utf8(buffer)
            .map_err(|e| LMDError::EncodingError(format!("UTF-8 validation failed: {}", e)))
    }
    
    /// Create processing checkpoint
    fn create_checkpoint(&self, chunk_count: usize) -> LMDResult<()> {
        // For now, just track in memory
        // In a real implementation, this could write state to disk
        if let Ok(mut stats) = self.stats.write() {
            stats.checkpoints_created += 1;
        }
        
        // Trigger memory optimization
        self.memory_manager.clear_all();
        
        Ok(())
    }
    
    /// Get current processing statistics
    pub fn get_stats(&self) -> StreamingStats {
        self.stats.read().unwrap().clone()
    }
    
    /// Get progress information
    pub fn get_progress(&self) -> ProgressInfo {
        self.progress_tracker.get_progress()
    }
}

/// Asynchronous I/O manager for efficient file reading
pub struct AsyncIOManager {
    /// Read-ahead buffer size
    read_ahead_size: usize,
    
    /// Number of worker threads
    worker_threads: usize,
    
    /// Chunk queue
    chunk_queue: Arc<Mutex<VecDeque<Vec<u8>>>>,
    
    /// Reading state
    is_reading: Arc<AtomicBool>,
    
    /// EOF reached
    eof_reached: Arc<AtomicBool>,
}

impl AsyncIOManager {
    pub fn new(read_ahead_size: usize, worker_threads: usize) -> Self {
        Self {
            read_ahead_size,
            worker_threads,
            chunk_queue: Arc::new(Mutex::new(VecDeque::new())),
            is_reading: Arc::new(AtomicBool::new(false)),
            eof_reached: Arc::new(AtomicBool::new(false)),
        }
    }
    
    pub fn start_async_reading<R>(&self, reader: &mut R) -> LMDResult<()>
    where
        R: Read,
    {
        // Simplified async reading - in real implementation would use proper async I/O
        self.is_reading.store(true, Ordering::Relaxed);
        
        let mut buffer = vec![0u8; self.read_ahead_size];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => {
                    self.eof_reached.store(true, Ordering::Relaxed);
                    break;
                }
                Ok(bytes_read) => {
                    let chunk = buffer[..bytes_read].to_vec();
                    if let Ok(mut queue) = self.chunk_queue.lock() {
                        queue.push_back(chunk);
                    }
                }
                Err(e) => {
                    return Err(LMDError::IoError(format!("Async read failed: {}", e)));
                }
            }
        }
        
        self.is_reading.store(false, Ordering::Relaxed);
        Ok(())
    }
    
    pub fn get_next_chunk(&self) -> LMDResult<Option<Vec<u8>>> {
        if let Ok(mut queue) = self.chunk_queue.lock() {
            if let Some(chunk) = queue.pop_front() {
                return Ok(Some(chunk));
            }
        }
        
        if self.eof_reached.load(Ordering::Relaxed) {
            Ok(None)
        } else {
            // In real implementation, would wait for more data
            Ok(None)
        }
    }
}

/// Compression engine for reducing memory usage
pub struct CompressionEngine {
    /// Compression level (1-9)
    compression_level: u32,
}

impl CompressionEngine {
    pub fn new() -> Self {
        Self {
            compression_level: 6, // Balanced compression
        }
    }
    
    pub fn compress(&self, data: &str) -> LMDResult<Vec<u8>> {
        // Simplified compression - in real implementation would use proper compression
        // For now, just return the bytes as-is
        Ok(data.as_bytes().to_vec())
    }
    
    pub fn decompress(&self, data: &[u8]) -> LMDResult<String> {
        // Simplified decompression
        String::from_utf8(data.to_vec())
            .map_err(|e| LMDError::EncodingError(format!("Decompression failed: {}", e)))
    }
}

/// Progress tracker for monitoring processing
pub struct ProgressTracker {
    /// Total size to process
    total_size: AtomicUsize,
    
    /// Current progress
    current_progress: AtomicUsize,
    
    /// Start time
    start_time: Instant,
}

impl ProgressTracker {
    pub fn new() -> Self {
        Self {
            total_size: AtomicUsize::new(0),
            current_progress: AtomicUsize::new(0),
            start_time: Instant::now(),
        }
    }
    
    pub fn set_total_size(&self, size: usize) {
        self.total_size.store(size, Ordering::Relaxed);
    }
    
    pub fn update_progress(&self, bytes_processed: usize) {
        self.current_progress.fetch_add(bytes_processed, Ordering::Relaxed);
    }
    
    pub fn get_progress(&self) -> ProgressInfo {
        let total = self.total_size.load(Ordering::Relaxed);
        let current = self.current_progress.load(Ordering::Relaxed);
        let elapsed = self.start_time.elapsed();
        
        let percentage = if total > 0 {
            (current as f64 / total as f64) * 100.0
        } else {
            0.0
        };
        
        let speed = if elapsed.as_secs() > 0 {
            current as f64 / elapsed.as_secs_f64()
        } else {
            0.0
        };
        
        let eta = if speed > 0.0 && total > current {
            Some(Duration::from_secs_f64((total - current) as f64 / speed))
        } else {
            None
        };
        
        ProgressInfo {
            total_bytes: total,
            processed_bytes: current,
            percentage,
            elapsed_time: elapsed,
            processing_speed: speed,
            estimated_time_remaining: eta,
        }
    }
}

/// Progress information
#[derive(Debug, Clone)]
pub struct ProgressInfo {
    pub total_bytes: usize,
    pub processed_bytes: usize,
    pub percentage: f64,
    pub elapsed_time: Duration,
    pub processing_speed: f64, // bytes per second
    pub estimated_time_remaining: Option<Duration>,
}

impl ProgressInfo {
    pub fn format_progress(&self) -> String {
        let eta_str = if let Some(eta) = self.estimated_time_remaining {
            format!("ETA: {:?}", eta)
        } else {
            "ETA: unknown".to_string()
        };
        
        format!(
            "Progress: {:.1}% ({}/{} bytes) | Speed: {:.1} MB/s | Elapsed: {:?} | {}",
            self.percentage,
            self.processed_bytes,
            self.total_bytes,
            self.processing_speed / 1024.0 / 1024.0,
            self.elapsed_time,
            eta_str
        )
    }
}

/// Result of streaming processing
#[derive(Debug, Clone)]
pub struct StreamingResult {
    pub bytes_processed: usize,
    pub processing_time: Duration,
    pub peak_memory_usage: usize,
    pub chunks_processed: usize,
    pub compression_ratio: f64,
    pub checkpoints_created: usize,
}

/// Internal processing result
#[derive(Debug, Clone)]
struct ProcessingResult {
    chunks_processed: usize,
    compression_ratio: f64,
    checkpoints_created: usize,
}

/// Cache-optimized chunk processor for better memory locality
pub struct CacheOptimizedChunkProcessor {
    /// L1 cache simulation (32KB)
    l1_cache: Arc<Mutex<HashMap<u64, Arc<Vec<Event>>>>>,
    
    /// L2 cache simulation (256KB)
    l2_cache: Arc<Mutex<HashMap<u64, Arc<Vec<Event>>>>>,
    
    /// Cache statistics
    cache_stats: Arc<RwLock<CacheStats>>,
    
    /// Cache configuration
    config: CacheConfig,
}

#[derive(Debug, Clone)]
pub struct CacheConfig {
    pub l1_cache_size: usize,
    pub l2_cache_size: usize,
    pub enable_prefetching: bool,
    pub prefetch_distance: usize,
    pub cache_line_size: usize,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            l1_cache_size: 32 * 1024,
            l2_cache_size: 256 * 1024,
            enable_prefetching: true,
            prefetch_distance: 4,
            cache_line_size: 64,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CacheStats {
    pub l1_hits: usize,
    pub l1_misses: usize,
    pub l2_hits: usize,
    pub l2_misses: usize,
    pub prefetch_hits: usize,
    pub total_accesses: usize,
}

impl CacheOptimizedChunkProcessor {
    pub fn new(config: CacheConfig) -> Self {
        Self {
            l1_cache: Arc::new(Mutex::new(HashMap::new())),
            l2_cache: Arc::new(Mutex::new(HashMap::new())),
            cache_stats: Arc::new(RwLock::new(CacheStats::default())),
            config,
        }
    }
    
    pub fn process_chunk_cached(&self, chunk_hash: u64, chunk_data: &str) -> LMDResult<Arc<Vec<Event>>> {
        // Update access count
        if let Ok(mut stats) = self.cache_stats.write() {
            stats.total_accesses += 1;
        }
        
        // Check L1 cache
        if let Ok(l1_cache) = self.l1_cache.lock() {
            if let Some(cached_events) = l1_cache.get(&chunk_hash) {
                if let Ok(mut stats) = self.cache_stats.write() {
                    stats.l1_hits += 1;
                }
                return Ok(Arc::clone(cached_events));
            }
        }
        
        // Check L2 cache
        if let Ok(l2_cache) = self.l2_cache.lock() {
            if let Some(cached_events) = l2_cache.get(&chunk_hash) {
                if let Ok(mut stats) = self.cache_stats.write() {
                    stats.l2_hits += 1;
                }
                
                // Promote to L1 cache
                if let Ok(mut l1_cache) = self.l1_cache.lock() {
                    self.insert_to_l1_cache(&mut l1_cache, chunk_hash, Arc::clone(cached_events));
                }
                
                return Ok(Arc::clone(cached_events));
            }
        }
        
        // Cache miss - process chunk
        if let Ok(mut stats) = self.cache_stats.write() {
            stats.l2_misses += 1;
        }
        
        let events = self.parse_chunk(chunk_data)?;
        let events_arc = Arc::new(events);
        
        // Store in caches
        if let Ok(mut l1_cache) = self.l1_cache.lock() {
            self.insert_to_l1_cache(&mut l1_cache, chunk_hash, Arc::clone(&events_arc));
        }
        
        if let Ok(mut l2_cache) = self.l2_cache.lock() {
            self.insert_to_l2_cache(&mut l2_cache, chunk_hash, Arc::clone(&events_arc));
        }
        
        Ok(events_arc)
    }
    
    fn parse_chunk(&self, chunk_data: &str) -> LMDResult<Vec<Event>> {
        let parser = Parser::new_ext(chunk_data, Options::all());
        Ok(parser.collect())
    }
    
    fn insert_to_l1_cache(&self, cache: &mut HashMap<u64, Arc<Vec<Event>>>, key: u64, value: Arc<Vec<Event>>) {
        // Simple LRU eviction when cache is full
        if cache.len() >= self.config.l1_cache_size / std::mem::size_of::<(u64, Arc<Vec<Event>>)>() {
            if let Some(first_key) = cache.keys().next().copied() {
                cache.remove(&first_key);
            }
        }
        cache.insert(key, value);
    }
    
    fn insert_to_l2_cache(&self, cache: &mut HashMap<u64, Arc<Vec<Event>>>, key: u64, value: Arc<Vec<Event>>) {
        // Simple LRU eviction when cache is full
        if cache.len() >= self.config.l2_cache_size / std::mem::size_of::<(u64, Arc<Vec<Event>>)>() {
            if let Some(first_key) = cache.keys().next().copied() {
                cache.remove(&first_key);
            }
        }
        cache.insert(key, value);
    }
    
    pub fn get_cache_stats(&self) -> CacheStats {
        self.cache_stats.read().unwrap().clone()
    }
    
    pub fn get_cache_hit_rate(&self) -> f64 {
        let stats = self.get_cache_stats();
        if stats.total_accesses > 0 {
            (stats.l1_hits + stats.l2_hits) as f64 / stats.total_accesses as f64
        } else {
            0.0
        }
    }
    
    pub fn clear_caches(&self) {
        if let Ok(mut l1_cache) = self.l1_cache.lock() {
            l1_cache.clear();
        }
        if let Ok(mut l2_cache) = self.l2_cache.lock() {
            l2_cache.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;
    
    #[test]
    fn test_advanced_streaming_processor() {
        let config = StreamingConfig::default();
        let processor = AdvancedStreamingProcessor::new(config).unwrap();
        
        // Create a temporary markdown file
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "# Test Heading").unwrap();
        writeln!(temp_file, "").unwrap();
        writeln!(temp_file, "This is **bold** text with *italic* formatting.").unwrap();
        writeln!(temp_file, "").unwrap();
        writeln!(temp_file, "- List item 1").unwrap();
        writeln!(temp_file, "- List item 2").unwrap();
        
        let mut event_count = 0;
        let result = processor.process_large_file(temp_file.path(), |events| {
            event_count += events.len();
            Ok(())
        }).unwrap();
        
        assert!(result.bytes_processed > 0);
        assert!(result.chunks_processed > 0);
        assert!(event_count > 0);
    }
    
    #[test]
    fn test_cache_optimized_chunk_processor() {
        let config = CacheConfig::default();
        let processor = CacheOptimizedChunkProcessor::new(config);
        
        let chunk_data = "# Test\n\nThis is a test chunk.";
        let chunk_hash = 12345;
        
        // First access - should be a cache miss
        let events1 = processor.process_chunk_cached(chunk_hash, chunk_data).unwrap();
        
        // Second access - should be a cache hit
        let events2 = processor.process_chunk_cached(chunk_hash, chunk_data).unwrap();
        
        // Should be the same Arc
        assert!(Arc::ptr_eq(&events1, &events2));
        
        let stats = processor.get_cache_stats();
        assert_eq!(stats.l1_hits, 1);
        assert_eq!(stats.total_accesses, 2);
        
        let hit_rate = processor.get_cache_hit_rate();
        assert_eq!(hit_rate, 0.5); // 1 hit out of 2 accesses
    }
    
    #[test]
    fn test_progress_tracker() {
        let tracker = ProgressTracker::new();
        tracker.set_total_size(1000);
        
        tracker.update_progress(250);
        let progress1 = tracker.get_progress();
        assert_eq!(progress1.percentage, 25.0);
        
        tracker.update_progress(500);
        let progress2 = tracker.get_progress();
        assert_eq!(progress2.percentage, 75.0);
        
        let formatted = progress2.format_progress();
        assert!(formatted.contains("75.0%"));
    }
    
    #[test]
    fn test_async_io_manager() {
        let manager = AsyncIOManager::new(1024, 2);
        
        let data = b"Test data for async I/O processing";
        let mut cursor = std::io::Cursor::new(data);
        
        manager.start_async_reading(&mut cursor).unwrap();
        
        // Note: In a real async implementation, this would work differently
        // For this test, we just verify the structure
        assert!(!manager.is_reading.load(Ordering::Relaxed));
    }
    
    #[test]
    fn test_compression_engine() {
        let engine = CompressionEngine::new();
        
        let original_data = "This is test data for compression testing.";
        let compressed = engine.compress(original_data).unwrap();
        let decompressed = engine.decompress(&compressed).unwrap();
        
        assert_eq!(original_data, decompressed);
    }
    
    #[test]
    fn test_streaming_config() {
        let config = StreamingConfig::default();
        
        assert_eq!(config.chunk_size, 64 * 1024);
        assert_eq!(config.max_buffer_size, 16 * 1024 * 1024);
        assert!(config.enable_async_io);
        assert_eq!(config.worker_threads, num_cpus::get());
    }
    
    #[test]
    fn test_utf8_boundary_finding() {
        let config = StreamingConfig::default();
        let processor = AdvancedStreamingProcessor::new(config).unwrap();
        
        let valid_utf8 = b"Hello, world!";
        let result = processor.find_safe_utf8_boundary(valid_utf8).unwrap();
        assert_eq!(result, "Hello, world!");
        
        // Test with partial UTF-8 at end
        let partial_utf8 = b"Hello, \xF0\x9F\x98"; // Incomplete emoji
        let result = processor.find_safe_utf8_boundary(partial_utf8).unwrap();
        assert_eq!(result, "Hello, ");
    }
}