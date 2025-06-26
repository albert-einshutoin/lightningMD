//! Asynchronous parallel processing optimization module
//!
//! Provides async/await patterns, streaming capabilities, and asynchronous I/O
//! integration for LightningMD with linear scaling optimizations.

use crate::{LMDResult, LMDError};
use std::sync::{Arc, atomic::{AtomicUsize, AtomicBool, Ordering}};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use std::pin::Pin;
use std::future::Future;
use std::task::{Context, Poll, Waker};
use tokio::sync::{Semaphore, Notify, mpsc, RwLock};
use tokio::time::{sleep, timeout};
use futures::stream::{Stream, StreamExt};
use futures::sink::SinkExt;
use parking_lot::Mutex;
use crossbeam_queue::SegQueue;

/// Asynchronous parallel processor with streaming capabilities
pub struct AsyncParallelProcessor {
    /// Maximum concurrent tasks
    max_concurrency: usize,
    
    /// Semaphore for concurrency control
    semaphore: Arc<Semaphore>,
    
    /// Task queue for pending work
    task_queue: Arc<SegQueue<AsyncTask>>,
    
    /// Streaming channels for pipeline processing
    stream_channels: Vec<mpsc::Sender<AsyncTask>>,
    
    /// Performance metrics
    metrics: Arc<RwLock<AsyncMetrics>>,
    
    /// Backpressure controller
    backpressure: Arc<BackpressureController>,
    
    /// Error handler
    error_handler: Arc<AsyncErrorHandler>,
    
    /// Runtime handle
    runtime: tokio::runtime::Handle,
}

/// Asynchronous processing task
#[derive(Debug)]
pub struct AsyncTask {
    /// Task identifier
    pub id: usize,
    
    /// Input data
    pub input: String,
    
    /// Optional file path
    pub file_path: Option<PathBuf>,
    
    /// Priority level
    pub priority: TaskPriority,
    
    /// Estimated processing time
    pub estimated_duration: Duration,
    
    /// Timeout for the task
    pub timeout: Duration,
    
    /// Retry count
    pub retry_count: usize,
    
    /// Task metadata
    pub metadata: TaskMetadata,
}

/// Task priority levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TaskPriority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
    Realtime = 4,
}

/// Task metadata for processing context
#[derive(Debug, Clone, Default)]
pub struct TaskMetadata {
    /// Content type hint
    pub content_type: Option<String>,
    
    /// Expected output size
    pub expected_output_size: Option<usize>,
    
    /// Processing hints
    pub processing_hints: Vec<String>,
    
    /// Custom attributes
    pub attributes: std::collections::HashMap<String, String>,
}

/// Async processing metrics
#[derive(Debug, Clone, Default)]
pub struct AsyncMetrics {
    /// Total tasks processed
    pub tasks_processed: usize,
    
    /// Tasks currently in progress
    pub tasks_in_progress: usize,
    
    /// Failed tasks
    pub failed_tasks: usize,
    
    /// Average processing time
    pub avg_processing_time: Duration,
    
    /// Throughput (tasks/second)
    pub throughput: f64,
    
    /// Queue length
    pub queue_length: usize,
    
    /// Concurrency utilization
    pub concurrency_utilization: f64,
    
    /// Backpressure events
    pub backpressure_events: usize,
    
    /// Stream processing stats
    pub stream_stats: StreamStats,
}

/// Stream processing statistics
#[derive(Debug, Clone, Default)]
pub struct StreamStats {
    /// Bytes processed
    pub bytes_processed: u64,
    
    /// Chunks processed
    pub chunks_processed: usize,
    
    /// Average chunk size
    pub avg_chunk_size: usize,
    
    /// Stream processing rate (bytes/sec)
    pub processing_rate: f64,
    
    /// Buffer utilization
    pub buffer_utilization: f64,
}

/// Backpressure controller
pub struct BackpressureController {
    /// Current pressure level (0.0 - 1.0)
    pressure_level: Arc<parking_lot::Mutex<f64>>,
    
    /// Pressure threshold for applying backpressure
    pressure_threshold: f64,
    
    /// Maximum queue size before blocking
    max_queue_size: usize,
    
    /// Adaptive rate limiting
    rate_limiter: Arc<AdaptiveRateLimiter>,
    
    /// Pressure relief mechanisms
    relief_mechanisms: Vec<PressureReliefMechanism>,
}

/// Adaptive rate limiter
pub struct AdaptiveRateLimiter {
    /// Current rate limit (tasks/sec)
    current_limit: Arc<parking_lot::Mutex<f64>>,
    
    /// Base rate limit
    base_limit: f64,
    
    /// Maximum rate limit
    max_limit: f64,
    
    /// Rate adjustment factor
    adjustment_factor: f64,
    
    /// Last adjustment time
    last_adjustment: Arc<parking_lot::Mutex<Instant>>,
}

/// Pressure relief mechanism
#[derive(Debug, Clone, Copy)]
pub enum PressureReliefMechanism {
    /// Drop low priority tasks
    DropLowPriority,
    
    /// Increase processing concurrency
    IncreaseConcurrency,
    
    /// Apply exponential backoff
    ExponentialBackoff,
    
    /// Defer non-critical tasks
    DeferNonCritical,
    
    /// Compress task data
    CompressData,
}

/// Async error handler
pub struct AsyncErrorHandler {
    /// Retry policy
    retry_policy: RetryPolicy,
    
    /// Error classification
    error_classifier: Arc<ErrorClassifier>,
    
    /// Recovery strategies
    recovery_strategies: Vec<RecoveryStrategy>,
    
    /// Circuit breaker
    circuit_breaker: Arc<CircuitBreaker>,
}

/// Retry policy for failed async tasks
#[derive(Debug, Clone)]
pub struct RetryPolicy {
    /// Maximum retry attempts
    pub max_retries: usize,
    
    /// Initial retry delay
    pub initial_delay: Duration,
    
    /// Maximum retry delay
    pub max_delay: Duration,
    
    /// Backoff multiplier
    pub backoff_multiplier: f64,
    
    /// Jitter factor (0.0 - 1.0)
    pub jitter_factor: f64,
}

/// Error classifier for intelligent error handling
pub struct ErrorClassifier {
    /// Temporary error patterns
    temporary_patterns: Vec<regex::Regex>,
    
    /// Permanent error patterns
    permanent_patterns: Vec<regex::Regex>,
    
    /// Critical error patterns
    critical_patterns: Vec<regex::Regex>,
}

/// Recovery strategy for different error types
#[derive(Debug, Clone, Copy)]
pub enum RecoveryStrategy {
    /// Retry with exponential backoff
    RetryWithBackoff,
    
    /// Fallback to simpler processing
    FallbackProcessing,
    
    /// Skip and continue
    SkipAndContinue,
    
    /// Escalate to manual handling
    EscalateToManual,
    
    /// Circuit breaker activation
    CircuitBreaker,
}

/// Circuit breaker for fault tolerance
pub struct CircuitBreaker {
    /// Current state
    state: Arc<parking_lot::Mutex<CircuitBreakerState>>,
    
    /// Failure threshold
    failure_threshold: usize,
    
    /// Timeout duration
    timeout_duration: Duration,
    
    /// Half-open retry count
    half_open_max_calls: usize,
    
    /// Failure count in current window
    failure_count: Arc<AtomicUsize>,
    
    /// Last failure time
    last_failure_time: Arc<parking_lot::Mutex<Option<Instant>>>,
}

/// Circuit breaker states
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitBreakerState {
    Closed,
    Open,
    HalfOpen,
}

/// Async processing result
#[derive(Debug, Clone)]
pub struct AsyncProcessingResult {
    /// Task ID
    pub task_id: usize,
    
    /// Processing success
    pub success: bool,
    
    /// Output data
    pub output: String,
    
    /// Error information
    pub error: Option<AsyncProcessingError>,
    
    /// Processing duration
    pub processing_duration: Duration,
    
    /// Retry count used
    pub retry_count: usize,
    
    /// Worker/stream that processed the task
    pub processor_id: String,
}

/// Async processing error details
#[derive(Debug, Clone)]
pub struct AsyncProcessingError {
    /// Error type
    pub error_type: AsyncErrorType,
    
    /// Error message
    pub message: String,
    
    /// Recovery suggestions
    pub recovery_suggestions: Vec<String>,
    
    /// Is retryable
    pub is_retryable: bool,
    
    /// Underlying cause
    pub cause: Option<String>,
}

/// Async error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncErrorType {
    /// Timeout during processing
    Timeout,
    
    /// Network/IO error
    IOError,
    
    /// Processing logic error
    ProcessingError,
    
    /// Resource exhaustion
    ResourceExhaustion,
    
    /// Cancellation
    Cancelled,
    
    /// Invalid input
    InvalidInput,
    
    /// Internal error
    InternalError,
}

/// Streaming processor for large file handling
pub struct StreamingProcessor {
    /// Chunk size for streaming
    chunk_size: usize,
    
    /// Buffer pool for chunks
    buffer_pool: Arc<ChunkBufferPool>,
    
    /// Stream channels
    channels: Vec<mpsc::Sender<StreamChunk>>,
    
    /// Processing pipeline stages
    pipeline_stages: Vec<Box<dyn PipelineStage>>,
    
    /// Metrics collector
    metrics: Arc<RwLock<StreamingMetrics>>,
}

/// Stream chunk for processing
#[derive(Debug, Clone)]
pub struct StreamChunk {
    /// Chunk identifier
    pub id: usize,
    
    /// Chunk data
    pub data: Vec<u8>,
    
    /// Position in stream
    pub position: u64,
    
    /// Is final chunk
    pub is_final: bool,
    
    /// Processing metadata
    pub metadata: ChunkMetadata,
}

/// Chunk metadata
#[derive(Debug, Clone, Default)]
pub struct ChunkMetadata {
    /// Source file path
    pub source_path: Option<PathBuf>,
    
    /// Content encoding
    pub encoding: Option<String>,
    
    /// Compression type
    pub compression: Option<String>,
    
    /// Checksum
    pub checksum: Option<String>,
}

/// Pipeline stage for stream processing
pub trait PipelineStage: Send + Sync {
    /// Process a chunk
    fn process_chunk(&self, chunk: StreamChunk) -> impl Future<Output = LMDResult<StreamChunk>> + Send;
    
    /// Stage name
    fn name(&self) -> &str;
    
    /// Can this stage be parallelized
    fn is_parallelizable(&self) -> bool;
    
    /// Required buffer size
    fn required_buffer_size(&self) -> usize;
}

/// Chunk buffer pool for memory efficiency
pub struct ChunkBufferPool {
    /// Available buffers
    available_buffers: Arc<SegQueue<Vec<u8>>>,
    
    /// Buffer size
    buffer_size: usize,
    
    /// Maximum pool size
    max_pool_size: usize,
    
    /// Current pool size
    current_pool_size: Arc<AtomicUsize>,
    
    /// Pool statistics
    stats: Arc<parking_lot::Mutex<BufferPoolStats>>,
}

/// Buffer pool statistics
#[derive(Debug, Clone, Default)]
pub struct BufferPoolStats {
    /// Total allocations
    pub total_allocations: usize,
    
    /// Pool hits
    pub pool_hits: usize,
    
    /// Pool misses
    pub pool_misses: usize,
    
    /// Hit rate
    pub hit_rate: f64,
    
    /// Average allocation time
    pub avg_allocation_time: Duration,
}

/// Streaming metrics
#[derive(Debug, Clone, Default)]
pub struct StreamingMetrics {
    /// Total bytes processed
    pub total_bytes_processed: u64,
    
    /// Chunks processed
    pub chunks_processed: usize,
    
    /// Processing rate (bytes/sec)
    pub processing_rate: f64,
    
    /// Average chunk processing time
    pub avg_chunk_time: Duration,
    
    /// Pipeline efficiency
    pub pipeline_efficiency: f64,
    
    /// Buffer utilization
    pub buffer_utilization: f64,
    
    /// Error rate
    pub error_rate: f64,
}

impl AsyncParallelProcessor {
    /// Create a new async parallel processor
    pub fn new(max_concurrency: usize) -> LMDResult<Self> {
        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|_| LMDError::processing_error("No tokio runtime available"))?;
        
        let semaphore = Arc::new(Semaphore::new(max_concurrency));
        let task_queue = Arc::new(SegQueue::new());
        let metrics = Arc::new(RwLock::new(AsyncMetrics::default()));
        
        let backpressure = Arc::new(BackpressureController::new(
            0.8, // pressure threshold
            max_concurrency * 10, // max queue size
        ));
        
        let error_handler = Arc::new(AsyncErrorHandler::new());
        
        // Create streaming channels
        let (tx, mut rx) = mpsc::channel(max_concurrency);
        let mut stream_channels = vec![tx];
        
        Ok(Self {
            max_concurrency,
            semaphore,
            task_queue,
            stream_channels,
            metrics,
            backpressure,
            error_handler,
            runtime,
        })
    }
    
    /// Process tasks asynchronously with streaming support
    pub async fn process_async<F, Fut>(&self, tasks: Vec<AsyncTask>, processor: F) -> LMDResult<Vec<AsyncProcessingResult>>
    where
        F: Fn(String) -> Fut + Send + Sync + Clone + 'static,
        Fut: Future<Output = LMDResult<String>> + Send + 'static,
    {
        let start_time = Instant::now();
        let total_tasks = tasks.len();
        
        // Check backpressure
        self.check_backpressure().await?;
        
        // Sort tasks by priority
        let mut sorted_tasks = tasks;
        sorted_tasks.sort_by_key(|t| std::cmp::Reverse(t.priority));
        
        // Create result channels
        let (result_tx, mut result_rx) = mpsc::channel(total_tasks);
        
        // Spawn processing tasks
        let mut handles = Vec::new();
        for task in sorted_tasks {
            let permit = self.semaphore.clone().acquire_owned().await
                .map_err(|_| LMDError::processing_error("Failed to acquire processing permit"))?;
            
            let processor = processor.clone();
            let result_tx = result_tx.clone();
            let error_handler = self.error_handler.clone();
            let metrics = self.metrics.clone();
            
            let handle = tokio::spawn(async move {
                let _permit = permit; // Hold permit for task duration
                
                let result = Self::process_single_task(task, processor, error_handler).await;
                
                // Update metrics
                {
                    let mut m = metrics.write().await;
                    m.tasks_processed += 1;
                    if result.success {
                        m.avg_processing_time = 
                            (m.avg_processing_time + result.processing_duration) / 2;
                    } else {
                        m.failed_tasks += 1;
                    }
                }
                
                let _ = result_tx.send(result).await;
            });
            
            handles.push(handle);
        }
        
        // Close sender to signal completion
        drop(result_tx);
        
        // Collect results
        let mut results = Vec::with_capacity(total_tasks);
        while let Some(result) = result_rx.recv().await {
            results.push(result);
        }
        
        // Wait for all tasks to complete
        for handle in handles {
            let _ = handle.await;
        }
        
        // Update final metrics
        let total_duration = start_time.elapsed();
        {
            let mut metrics = self.metrics.write().await;
            metrics.throughput = total_tasks as f64 / total_duration.as_secs_f64();
        }
        
        Ok(results)
    }
    
    /// Process a single task with error handling and retries
    async fn process_single_task<F, Fut>(
        mut task: AsyncTask,
        processor: F,
        error_handler: Arc<AsyncErrorHandler>,
    ) -> AsyncProcessingResult
    where
        F: Fn(String) -> Fut + Send + Sync,
        Fut: Future<Output = LMDResult<String>> + Send,
    {
        let start_time = Instant::now();
        let mut retry_count = 0;
        
        loop {
            match timeout(task.timeout, processor(task.input.clone())).await {
                Ok(Ok(output)) => {
                    return AsyncProcessingResult {
                        task_id: task.id,
                        success: true,
                        output,
                        error: None,
                        processing_duration: start_time.elapsed(),
                        retry_count,
                        processor_id: format!("async-{}", std::thread::current().id().as_u64()),
                    };
                }
                Ok(Err(e)) => {
                    let should_retry = error_handler.should_retry(&e, retry_count).await;
                    
                    if should_retry && retry_count < task.retry_count {
                        retry_count += 1;
                        let delay = error_handler.calculate_retry_delay(retry_count).await;
                        sleep(delay).await;
                        continue;
                    } else {
                        return AsyncProcessingResult {
                            task_id: task.id,
                            success: false,
                            output: String::new(),
                            error: Some(AsyncProcessingError {
                                error_type: AsyncErrorType::ProcessingError,
                                message: e.to_string(),
                                recovery_suggestions: vec!["Retry with different parameters".to_string()],
                                is_retryable: should_retry,
                                cause: Some(e.to_string()),
                            }),
                            processing_duration: start_time.elapsed(),
                            retry_count,
                            processor_id: format!("async-{}", std::thread::current().id().as_u64()),
                        };
                    }
                }
                Err(_) => {
                    // Timeout
                    if retry_count < task.retry_count {
                        retry_count += 1;
                        continue;
                    } else {
                        return AsyncProcessingResult {
                            task_id: task.id,
                            success: false,
                            output: String::new(),
                            error: Some(AsyncProcessingError {
                                error_type: AsyncErrorType::Timeout,
                                message: format!("Task timed out after {:?}", task.timeout),
                                recovery_suggestions: vec!["Increase timeout duration".to_string()],
                                is_retryable: true,
                                cause: None,
                            }),
                            processing_duration: start_time.elapsed(),
                            retry_count,
                            processor_id: format!("async-{}", std::thread::current().id().as_u64()),
                        };
                    }
                }
            }
        }
    }
    
    /// Check and handle backpressure
    async fn check_backpressure(&self) -> LMDResult<()> {
        let pressure = self.backpressure.get_pressure_level().await;
        
        if pressure > self.backpressure.pressure_threshold {
            // Apply backpressure relief mechanisms
            self.backpressure.apply_relief().await?;
            
            // Wait for pressure to decrease
            while self.backpressure.get_pressure_level().await > self.backpressure.pressure_threshold {
                sleep(Duration::from_millis(10)).await;
            }
        }
        
        Ok(())
    }
    
    /// Process stream of data chunks
    pub async fn process_stream<S, F, Fut>(&self, mut stream: S, processor: F) -> LMDResult<Vec<String>>
    where
        S: Stream<Item = StreamChunk> + Unpin,
        F: Fn(StreamChunk) -> Fut + Send + Sync + Clone + 'static,
        Fut: Future<Output = LMDResult<String>> + Send + 'static,
    {
        let mut results = Vec::new();
        
        while let Some(chunk) = stream.next().await {
            let permit = self.semaphore.acquire().await
                .map_err(|_| LMDError::processing_error("Failed to acquire stream processing permit"))?;
            
            let processor = processor.clone();
            let result = tokio::spawn(async move {
                let _permit = permit;
                processor(chunk).await
            }).await
            .map_err(|e| LMDError::processing_error(format!("Task join error: {}", e)))?;
            
            match result {
                Ok(output) => results.push(output),
                Err(e) => return Err(e),
            }
        }
        
        Ok(results)
    }
    
    /// Get current processing metrics
    pub async fn get_metrics(&self) -> AsyncMetrics {
        self.metrics.read().await.clone()
    }
    
    /// Shutdown the processor gracefully
    pub async fn shutdown(&self) -> LMDResult<()> {
        // Wait for all current tasks to complete
        let _permits = self.semaphore.acquire_many(self.max_concurrency as u32).await
            .map_err(|_| LMDError::processing_error("Failed to acquire shutdown permits"))?;
        
        Ok(())
    }
}

impl BackpressureController {
    /// Create a new backpressure controller
    pub fn new(pressure_threshold: f64, max_queue_size: usize) -> Self {
        Self {
            pressure_level: Arc::new(parking_lot::Mutex::new(0.0)),
            pressure_threshold,
            max_queue_size,
            rate_limiter: Arc::new(AdaptiveRateLimiter::new(100.0, 1000.0)),
            relief_mechanisms: vec![
                PressureReliefMechanism::DropLowPriority,
                PressureReliefMechanism::ExponentialBackoff,
                PressureReliefMechanism::DeferNonCritical,
            ],
        }
    }
    
    /// Get current pressure level
    pub async fn get_pressure_level(&self) -> f64 {
        *self.pressure_level.lock()
    }
    
    /// Apply pressure relief mechanisms
    pub async fn apply_relief(&self) -> LMDResult<()> {
        for mechanism in &self.relief_mechanisms {
            match mechanism {
                PressureReliefMechanism::DropLowPriority => {
                    // Implementation for dropping low priority tasks
                }
                PressureReliefMechanism::ExponentialBackoff => {
                    self.rate_limiter.apply_backoff().await;
                }
                PressureReliefMechanism::DeferNonCritical => {
                    // Implementation for deferring non-critical tasks
                }
                _ => {}
            }
        }
        
        Ok(())
    }
}

impl AdaptiveRateLimiter {
    /// Create a new adaptive rate limiter
    pub fn new(base_limit: f64, max_limit: f64) -> Self {
        Self {
            current_limit: Arc::new(parking_lot::Mutex::new(base_limit)),
            base_limit,
            max_limit,
            adjustment_factor: 1.1,
            last_adjustment: Arc::new(parking_lot::Mutex::new(Instant::now())),
        }
    }
    
    /// Apply backoff to rate limit
    pub async fn apply_backoff(&self) {
        let mut current = self.current_limit.lock();
        *current = (*current / self.adjustment_factor).max(self.base_limit / 10.0);
        
        *self.last_adjustment.lock() = Instant::now();
    }
    
    /// Check if rate limit allows processing
    pub async fn check_rate_limit(&self) -> bool {
        // Simple implementation - can be enhanced with token bucket algorithm
        true
    }
}

impl AsyncErrorHandler {
    /// Create a new async error handler
    pub fn new() -> Self {
        Self {
            retry_policy: RetryPolicy {
                max_retries: 3,
                initial_delay: Duration::from_millis(100),
                max_delay: Duration::from_secs(30),
                backoff_multiplier: 2.0,
                jitter_factor: 0.1,
            },
            error_classifier: Arc::new(ErrorClassifier::new()),
            recovery_strategies: vec![
                RecoveryStrategy::RetryWithBackoff,
                RecoveryStrategy::FallbackProcessing,
                RecoveryStrategy::SkipAndContinue,
            ],
            circuit_breaker: Arc::new(CircuitBreaker::new(5, Duration::from_secs(60))),
        }
    }
    
    /// Determine if an error should trigger a retry
    pub async fn should_retry(&self, error: &LMDError, retry_count: usize) -> bool {
        if retry_count >= self.retry_policy.max_retries {
            return false;
        }
        
        // Check circuit breaker state
        if !self.circuit_breaker.can_execute().await {
            return false;
        }
        
        // Classify error
        self.error_classifier.is_retryable(error).await
    }
    
    /// Calculate retry delay with exponential backoff and jitter
    pub async fn calculate_retry_delay(&self, retry_count: usize) -> Duration {
        let base_delay = self.retry_policy.initial_delay;
        let multiplier = self.retry_policy.backoff_multiplier.powi(retry_count as i32);
        let delay = Duration::from_millis((base_delay.as_millis() as f64 * multiplier) as u64);
        
        // Apply jitter
        let jitter = fastrand::f64() * self.retry_policy.jitter_factor;
        let jittered_delay = Duration::from_millis(
            (delay.as_millis() as f64 * (1.0 + jitter)) as u64
        );
        
        jittered_delay.min(self.retry_policy.max_delay)
    }
}

impl ErrorClassifier {
    /// Create a new error classifier
    pub fn new() -> Self {
        Self {
            temporary_patterns: vec![
                regex::Regex::new(r"timeout").unwrap(),
                regex::Regex::new(r"connection.*reset").unwrap(),
                regex::Regex::new(r"temporarily.*unavailable").unwrap(),
            ],
            permanent_patterns: vec![
                regex::Regex::new(r"invalid.*input").unwrap(),
                regex::Regex::new(r"malformed").unwrap(),
                regex::Regex::new(r"permission.*denied").unwrap(),
            ],
            critical_patterns: vec![
                regex::Regex::new(r"out.*of.*memory").unwrap(),
                regex::Regex::new(r"system.*error").unwrap(),
            ],
        }
    }
    
    /// Check if an error is retryable
    pub async fn is_retryable(&self, error: &LMDError) -> bool {
        let error_msg = error.to_string().to_lowercase();
        
        // Check if it's a permanent error (not retryable)
        for pattern in &self.permanent_patterns {
            if pattern.is_match(&error_msg) {
                return false;
            }
        }
        
        // Check if it's a critical error (not retryable)
        for pattern in &self.critical_patterns {
            if pattern.is_match(&error_msg) {
                return false;
            }
        }
        
        // Check if it's a temporary error (retryable)
        for pattern in &self.temporary_patterns {
            if pattern.is_match(&error_msg) {
                return true;
            }
        }
        
        // Default to not retryable if unsure
        false
    }
}

impl CircuitBreaker {
    /// Create a new circuit breaker
    pub fn new(failure_threshold: usize, timeout_duration: Duration) -> Self {
        Self {
            state: Arc::new(parking_lot::Mutex::new(CircuitBreakerState::Closed)),
            failure_threshold,
            timeout_duration,
            half_open_max_calls: 3,
            failure_count: Arc::new(AtomicUsize::new(0)),
            last_failure_time: Arc::new(parking_lot::Mutex::new(None)),
        }
    }
    
    /// Check if execution can proceed
    pub async fn can_execute(&self) -> bool {
        let state = *self.state.lock();
        
        match state {
            CircuitBreakerState::Closed => true,
            CircuitBreakerState::Open => {
                // Check if timeout has passed
                if let Some(last_failure) = *self.last_failure_time.lock() {
                    if last_failure.elapsed() > self.timeout_duration {
                        // Transition to half-open
                        *self.state.lock() = CircuitBreakerState::HalfOpen;
                        return true;
                    }
                }
                false
            }
            CircuitBreakerState::HalfOpen => true,
        }
    }
    
    /// Record execution result
    pub async fn record_result(&self, success: bool) {
        if success {
            self.failure_count.store(0, Ordering::Relaxed);
            *self.state.lock() = CircuitBreakerState::Closed;
        } else {
            let failures = self.failure_count.fetch_add(1, Ordering::Relaxed) + 1;
            *self.last_failure_time.lock() = Some(Instant::now());
            
            if failures >= self.failure_threshold {
                *self.state.lock() = CircuitBreakerState::Open;
            }
        }
    }
}

impl AsyncTask {
    /// Create a new async task
    pub fn new(id: usize, input: String) -> Self {
        Self {
            id,
            input,
            file_path: None,
            priority: TaskPriority::Normal,
            estimated_duration: Duration::from_millis(100),
            timeout: Duration::from_secs(30),
            retry_count: 3,
            metadata: TaskMetadata::default(),
        }
    }
    
    /// Set task priority
    pub fn with_priority(mut self, priority: TaskPriority) -> Self {
        self.priority = priority;
        self
    }
    
    /// Set task timeout
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
    
    /// Set retry count
    pub fn with_retry_count(mut self, retry_count: usize) -> Self {
        self.retry_count = retry_count;
        self
    }
    
    /// Set file path
    pub fn with_file_path(mut self, file_path: PathBuf) -> Self {
        self.file_path = Some(file_path);
        self
    }
}

/// Helper function for async batch processing
pub async fn async_batch_process<F, Fut>(
    inputs: Vec<String>,
    processor: F,
    max_concurrency: usize,
) -> LMDResult<Vec<AsyncProcessingResult>>
where
    F: Fn(String) -> Fut + Send + Sync + Clone + 'static,
    Fut: Future<Output = LMDResult<String>> + Send + 'static,
{
    let async_processor = AsyncParallelProcessor::new(max_concurrency)?;
    
    let tasks: Vec<_> = inputs
        .into_iter()
        .enumerate()
        .map(|(i, input)| AsyncTask::new(i, input))
        .collect();
    
    async_processor.process_async(tasks, processor).await
}

/// Helper function for async file processing
pub async fn async_process_files<F, Fut>(
    file_paths: &[PathBuf],
    processor: F,
    max_concurrency: usize,
) -> LMDResult<Vec<AsyncProcessingResult>>
where
    F: Fn(String) -> Fut + Send + Sync + Clone + 'static,
    Fut: Future<Output = LMDResult<String>> + Send + 'static,
{
    let async_processor = AsyncParallelProcessor::new(max_concurrency)?;
    
    // Read files and create tasks
    let mut tasks = Vec::new();
    for (i, path) in file_paths.iter().enumerate() {
        let content = tokio::fs::read_to_string(path).await
            .map_err(|e| LMDError::processing_error(format!("Failed to read file {}: {}", path.display(), e)))?;
        
        let task = AsyncTask::new(i, content).with_file_path(path.clone());
        tasks.push(task);
    }
    
    async_processor.process_async(tasks, processor).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio;
    
    #[tokio::test]
    async fn test_async_parallel_processor() {
        let processor = AsyncParallelProcessor::new(4).unwrap();
        
        let tasks = vec![
            AsyncTask::new(0, "test1".to_string()),
            AsyncTask::new(1, "test2".to_string()),
            AsyncTask::new(2, "test3".to_string()),
        ];
        
        let results = processor.process_async(tasks, |input| async move {
            Ok(format!("processed: {}", input))
        }).await;
        
        assert!(results.is_ok());
        let results = results.unwrap();
        assert_eq!(results.len(), 3);
        
        for result in &results {
            assert!(result.success);
            assert!(result.output.starts_with("processed:"));
        }
    }
    
    #[tokio::test]
    async fn test_async_batch_process() {
        let inputs = vec![
            "input1".to_string(),
            "input2".to_string(),
            "input3".to_string(),
        ];
        
        let results = async_batch_process(inputs, |input| async move {
            tokio::time::sleep(Duration::from_millis(10)).await;
            Ok(format!("async-processed: {}", input))
        }, 2).await;
        
        assert!(results.is_ok());
        let results = results.unwrap();
        assert_eq!(results.len(), 3);
        
        for result in &results {
            assert!(result.success);
            assert!(result.output.starts_with("async-processed:"));
        }
    }
    
    #[tokio::test]
    async fn test_error_handling() {
        let processor = AsyncParallelProcessor::new(2).unwrap();
        
        let tasks = vec![
            AsyncTask::new(0, "success".to_string()),
            AsyncTask::new(1, "error".to_string()).with_retry_count(1),
        ];
        
        let results = processor.process_async(tasks, |input| async move {
            if input == "error" {
                Err(LMDError::processing_error("Simulated error"))
            } else {
                Ok(format!("processed: {}", input))
            }
        }).await;
        
        assert!(results.is_ok());
        let results = results.unwrap();
        assert_eq!(results.len(), 2);
        
        assert!(results[0].success);
        assert!(!results[1].success);
        assert!(results[1].error.is_some());
    }
    
    #[tokio::test]
    async fn test_timeout_handling() {
        let processor = AsyncParallelProcessor::new(1).unwrap();
        
        let task = AsyncTask::new(0, "slow".to_string())
            .with_timeout(Duration::from_millis(50))
            .with_retry_count(0);
        
        let results = processor.process_async(vec![task], |_input| async move {
            tokio::time::sleep(Duration::from_millis(100)).await;
            Ok("too_slow".to_string())
        }).await;
        
        assert!(results.is_ok());
        let results = results.unwrap();
        assert_eq!(results.len(), 1);
        assert!(!results[0].success);
        
        if let Some(error) = &results[0].error {
            assert_eq!(error.error_type, AsyncErrorType::Timeout);
        }
    }
}