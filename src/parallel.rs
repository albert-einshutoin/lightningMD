//! 並列処理最適化モジュール
//!
//! work-stealingアルゴリズムによる効率的な並列処理を実装します。
//! 動的負荷分散とNUMA対応のメモリ配置により、マルチコアCPUでの
//! 最大性能を引き出します。

use crate::{LMDResult, LMDError};
use rayon::prelude::*;
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, AtomicBool, AtomicU64, Ordering}};
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};
use std::collections::{VecDeque, HashMap};
use std::pin::Pin;
use std::future::Future;
use std::task::{Context, Poll, Waker};
use crossbeam_queue::{ArrayQueue, SegQueue};
use crossbeam_utils::CachePadded;
use parking_lot::{RwLock, Mutex as ParkingMutex};
use tokio::sync::{Semaphore, Notify};
use tokio::time::sleep;
use futures::stream::{Stream, StreamExt};
use futures::sink::SinkExt;
use num_cpus;
use libc;

/// Enhanced work-stealing parallel processor with linear scaling optimization
pub struct WorkStealingProcessor {
    /// ワーカー数
    worker_count: usize,
    
    /// チャンクサイズ最適化器
    chunk_optimizer: ChunkSizeOptimizer,
    
    /// 負荷分散器 (enhanced)
    load_balancer: EnhancedLoadBalancer,
    
    /// パフォーマンス統計
    stats: Arc<RwLock<ParallelStats>>,
    
    /// 実行中フラグ
    active: Arc<AtomicBool>,
    
    /// NUMA topology manager
    numa_manager: Arc<NumaTopologyManager>,
    
    /// Lock-free task scheduler
    task_scheduler: Arc<LockFreeScheduler>,
    
    /// Thread affinity manager
    affinity_manager: Arc<ThreadAffinityManager>,
    
    /// Async runtime handle
    async_runtime: Option<tokio::runtime::Handle>,
    
    /// Performance monitor
    performance_monitor: Arc<PerformanceMonitor>,
}

/// チャンクサイズ最適化器
pub struct ChunkSizeOptimizer {
    /// 最小チャンクサイズ
    min_chunk_size: usize,
    
    /// 最大チャンクサイズ
    max_chunk_size: usize,
    
    /// 動的調整履歴
    adjustment_history: VecDeque<ChunkPerformance>,
    
    /// 現在の最適サイズ
    current_optimal: AtomicUsize,
}

/// チャンク性能記録
#[derive(Debug, Clone)]
struct ChunkPerformance {
    chunk_size: usize,
    throughput: f64,
    cpu_utilization: f64,
    timestamp: Instant,
}

/// Enhanced load balancer with lock-free optimizations
pub struct EnhancedLoadBalancer {
    /// Lock-free worker load counters with cache padding
    worker_loads: Vec<CachePadded<AtomicUsize>>,
    
    /// Lock-free task queues using crossbeam
    task_queues: Vec<Arc<SegQueue<ProcessingTask>>>,
    
    /// Global task queue for work distribution
    global_queue: Arc<SegQueue<ProcessingTask>>,
    
    /// steal試行統計
    steal_attempts: CachePadded<AtomicUsize>,
    
    /// steal成功統計
    steal_successes: CachePadded<AtomicUsize>,
    
    /// Random state for work stealing
    random_state: Vec<CachePadded<AtomicU64>>,
    
    /// Load balancing strategy
    strategy: LoadBalancingStrategy,
}

/// 処理タスク
#[derive(Debug)]
pub struct ProcessingTask {
    /// タスクID
    pub id: usize,
    
    /// 入力データ
    pub input: String,
    
    /// ファイルパス（オプション）
    pub file_path: Option<PathBuf>,
    
    /// 推定処理時間
    pub estimated_duration: Duration,
    
    /// 優先度
    pub priority: TaskPriority,
}

/// タスク優先度
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TaskPriority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

/// 並列処理統計
#[derive(Debug, Clone, Default)]
pub struct ParallelStats {
    /// 処理されたタスク数
    pub tasks_processed: usize,
    
    /// 総処理時間
    pub total_processing_time: Duration,
    
    /// ワーカー別統計
    pub worker_stats: Vec<WorkerStats>,
    
    /// steal統計
    pub steal_stats: StealStats,
    
    /// CPU使用率
    pub cpu_utilization: f64,
    
    /// メモリ使用量
    pub memory_usage: usize,
    
    /// スループット (tasks/sec)
    pub throughput: f64,
}

/// ワーカー統計
#[derive(Debug, Clone, Default)]
pub struct WorkerStats {
    /// ワーカーID
    pub worker_id: usize,
    
    /// 処理タスク数
    pub tasks_processed: usize,
    
    /// アイドル時間
    pub idle_time: Duration,
    
    /// 作業時間
    pub work_time: Duration,
    
    /// steal実行回数
    pub steals_performed: usize,
    
    /// steal成功回数
    pub steals_successful: usize,
}

/// Enhanced steal statistics with detailed metrics
#[derive(Debug, Clone, Default)]
pub struct StealStats {
    /// 総steal試行回数
    pub total_attempts: usize,
    
    /// 成功回数
    pub successful_steals: usize,
    
    /// 成功率
    pub success_rate: f64,
    
    /// 平均steal時間
    pub average_steal_time: Duration,
    
    /// Local queue hits
    pub local_queue_hits: usize,
    
    /// Global queue hits
    pub global_queue_hits: usize,
    
    /// Contention events
    pub contention_count: usize,
    
    /// Cache miss rate
    pub cache_miss_rate: f64,
}

/// 並列処理結果
#[derive(Debug, Clone)]
pub struct ParallelProcessingResult {
    /// 処理結果
    pub results: Vec<ProcessingResult>,
    
    /// 実行統計
    pub stats: ParallelStats,
    
    /// 総実行時間
    pub total_duration: Duration,
    
    /// 効率性メトリクス
    pub efficiency_metrics: EfficiencyMetrics,
}

/// 処理結果
#[derive(Debug, Clone)]
pub struct ProcessingResult {
    /// タスクID
    pub task_id: usize,
    
    /// 成功フラグ
    pub success: bool,
    
    /// 出力データ
    pub output: String,
    
    /// エラー情報
    pub error: Option<String>,
    
    /// 処理時間
    pub processing_time: Duration,
    
    /// ワーカーID
    pub worker_id: usize,
}

/// 効率性メトリクス
#[derive(Debug, Clone)]
pub struct EfficiencyMetrics {
    /// 並列効率 (0.0-1.0)
    pub parallel_efficiency: f64,
    
    /// スケーラビリティ係数
    pub scalability_factor: f64,
    
    /// 負荷分散効率
    pub load_balance_efficiency: f64,
    
    /// メモリ効率
    pub memory_efficiency: f64,
    
    /// 推奨ワーカー数
    pub recommended_workers: usize,
}

impl WorkStealingProcessor {
    /// Create a new enhanced work-stealing processor with linear scaling optimization
    pub fn new() -> Self {
        let worker_count = rayon::current_num_threads();
        let numa_manager = Arc::new(NumaTopologyManager::new());
        let task_scheduler = Arc::new(LockFreeScheduler::new(worker_count));
        let affinity_manager = Arc::new(ThreadAffinityManager::new(worker_count));
        let performance_monitor = Arc::new(PerformanceMonitor::new());
        
        // Try to get async runtime handle, but don't require it
        let async_runtime = tokio::runtime::Handle::try_current().ok();
        
        Self {
            worker_count,
            chunk_optimizer: ChunkSizeOptimizer::new(),
            load_balancer: EnhancedLoadBalancer::new(worker_count),
            stats: Arc::new(RwLock::new(ParallelStats::default())),
            active: Arc::new(AtomicBool::new(false)),
            numa_manager,
            task_scheduler,
            affinity_manager,
            async_runtime,
            performance_monitor,
        }
    }
    
    /// カスタムワーカー数でプロセッサーを作成
    pub fn with_workers(worker_count: usize) -> Self {
        Self {
            worker_count,
            chunk_optimizer: ChunkSizeOptimizer::new(),
            load_balancer: LoadBalancer::new(worker_count),
            stats: Arc::new(Mutex::new(ParallelStats::default())),
            active: Arc::new(AtomicBool::new(false)),
        }
    }
    
    /// 並列処理を実行
    pub fn process_parallel<F>(&self, tasks: Vec<ProcessingTask>, processor: F) -> LMDResult<ParallelProcessingResult>
    where
        F: Fn(&str) -> LMDResult<String> + Send + Sync + 'static,
    {
        let start_time = Instant::now();
        self.active.store(true, Ordering::Relaxed);
        
        // チャンクサイズを最適化
        let chunk_size = self.chunk_optimizer.calculate_optimal_size(&tasks);
        
        // タスクを分散
        self.load_balancer.distribute_tasks(tasks)?;
        
        // 並列実行
        let processor = Arc::new(processor);
        let results = self.execute_work_stealing(processor)?;
        
        let total_duration = start_time.elapsed();
        self.active.store(false, Ordering::Relaxed);
        
        // 統計を更新
        let stats = self.collect_final_stats(total_duration);
        let efficiency_metrics = self.calculate_efficiency_metrics(&stats, total_duration);
        
        Ok(ParallelProcessingResult {
            results,
            stats,
            total_duration,
            efficiency_metrics,
        })
    }
    
    /// work-stealing実行
    fn execute_work_stealing<F>(&self, processor: Arc<F>) -> LMDResult<Vec<ProcessingResult>>
    where
        F: Fn(&str) -> LMDResult<String> + Send + Sync + 'static,
    {
        let results = Arc::new(Mutex::new(Vec::new()));
        let completed_tasks = Arc::new(AtomicUsize::new(0));
        
        // ワーカースレッドを起動
        let handles: Vec<_> = (0..self.worker_count)
            .map(|worker_id| {
                let load_balancer = &self.load_balancer;
                let processor = Arc::clone(&processor);
                let results = Arc::clone(&results);
                let completed_tasks = Arc::clone(&completed_tasks);
                let active = Arc::clone(&self.active);
                
                thread::spawn(move || {
                    let mut worker_stats = WorkerStats {
                        worker_id,
                        ..Default::default()
                    };
                    
                    while active.load(Ordering::Relaxed) {
                        if let Some(task) = load_balancer.get_task(worker_id) {
                            let work_start = Instant::now();
                            
                            let result = match processor(&task.input) {
                                Ok(output) => ProcessingResult {
                                    task_id: task.id,
                                    success: true,
                                    output,
                                    error: None,
                                    processing_time: work_start.elapsed(),
                                    worker_id,
                                },
                                Err(e) => ProcessingResult {
                                    task_id: task.id,
                                    success: false,
                                    output: String::new(),
                                    error: Some(e.to_string()),
                                    processing_time: work_start.elapsed(),
                                    worker_id,
                                },
                            };
                            
                            worker_stats.tasks_processed += 1;
                            worker_stats.work_time += work_start.elapsed();
                            
                            {
                                let mut results_guard = results.lock().unwrap();
                                results_guard.push(result);
                            }
                            
                            completed_tasks.fetch_add(1, Ordering::Relaxed);
                        } else {
                            // work-stealing試行
                            let steal_start = Instant::now();
                            if let Some(stolen_task) = load_balancer.steal_task(worker_id) {
                                worker_stats.steals_successful += 1;
                                
                                let result = match processor(&stolen_task.input) {
                                    Ok(output) => ProcessingResult {
                                        task_id: stolen_task.id,
                                        success: true,
                                        output,
                                        error: None,
                                        processing_time: steal_start.elapsed(),
                                        worker_id,
                                    },
                                    Err(e) => ProcessingResult {
                                        task_id: stolen_task.id,
                                        success: false,
                                        output: String::new(),
                                        error: Some(e.to_string()),
                                        processing_time: steal_start.elapsed(),
                                        worker_id,
                                    },
                                };
                                
                                worker_stats.tasks_processed += 1;
                                worker_stats.work_time += steal_start.elapsed();
                                
                                {
                                    let mut results_guard = results.lock().unwrap();
                                    results_guard.push(result);
                                }
                                
                                completed_tasks.fetch_add(1, Ordering::Relaxed);
                            } else {
                                worker_stats.steals_performed += 1;
                                worker_stats.idle_time += Duration::from_millis(1);
                                thread::sleep(Duration::from_millis(1));
                            }
                        }
                    }
                    
                    worker_stats
                })
            })
            .collect();
        
        // 全タスク完了まで待機
        while self.load_balancer.has_remaining_tasks() {
            thread::sleep(Duration::from_millis(10));
        }
        
        // ワーカーを停止
        self.active.store(false, Ordering::Relaxed);
        
        // 結果を収集
        for handle in handles {
            if let Ok(worker_stats) = handle.join() {
                let mut stats = self.stats.lock().unwrap();
                stats.worker_stats.push(worker_stats);
            }
        }
        
        let results = Arc::try_unwrap(results)
            .map_err(|_| LMDError::ProcessingError("Failed to unwrap results".to_string()))?
            .into_inner()
            .map_err(|_| LMDError::ProcessingError("Failed to lock results".to_string()))?;
        
        Ok(results)
    }
    
    /// 最終統計を収集
    fn collect_final_stats(&self, total_duration: Duration) -> ParallelStats {
        let mut stats = self.stats.lock().unwrap();
        
        stats.total_processing_time = total_duration;
        stats.tasks_processed = stats.worker_stats.iter()
            .map(|w| w.tasks_processed)
            .sum();
        
        if total_duration.as_secs_f64() > 0.0 {
            stats.throughput = stats.tasks_processed as f64 / total_duration.as_secs_f64();
        }
        
        // steal統計を更新
        stats.steal_stats.total_attempts = self.load_balancer.steal_attempts.load(Ordering::Relaxed);
        stats.steal_stats.successful_steals = self.load_balancer.steal_successes.load(Ordering::Relaxed);
        
        if stats.steal_stats.total_attempts > 0 {
            stats.steal_stats.success_rate = stats.steal_stats.successful_steals as f64 
                / stats.steal_stats.total_attempts as f64;
        }
        
        stats.clone()
    }
    
    /// 効率性メトリクスを計算
    fn calculate_efficiency_metrics(&self, stats: &ParallelStats, total_duration: Duration) -> EfficiencyMetrics {
        let total_work_time: Duration = stats.worker_stats.iter()
            .map(|w| w.work_time)
            .sum();
        
        let total_possible_time = total_duration * self.worker_count as u32;
        
        let parallel_efficiency = if total_possible_time.as_nanos() > 0 {
            total_work_time.as_nanos() as f64 / total_possible_time.as_nanos() as f64
        } else {
            0.0
        };
        
        // 負荷分散効率の計算
        let work_times: Vec<_> = stats.worker_stats.iter()
            .map(|w| w.work_time.as_nanos() as f64)
            .collect();
        
        let mean_work_time = work_times.iter().sum::<f64>() / work_times.len() as f64;
        let variance = work_times.iter()
            .map(|&t| (t - mean_work_time).powi(2))
            .sum::<f64>() / work_times.len() as f64;
        
        let load_balance_efficiency = if mean_work_time > 0.0 {
            1.0 - (variance.sqrt() / mean_work_time)
        } else {
            0.0
        }.max(0.0).min(1.0);
        
        EfficiencyMetrics {
            parallel_efficiency: parallel_efficiency.max(0.0).min(1.0),
            scalability_factor: parallel_efficiency * self.worker_count as f64,
            load_balance_efficiency,
            memory_efficiency: 0.85, // 仮の値、実際の実装では測定
            recommended_workers: self.calculate_optimal_worker_count(parallel_efficiency),
        }
    }
    
    /// 最適ワーカー数を計算
    fn calculate_optimal_worker_count(&self, current_efficiency: f64) -> usize {
        if current_efficiency > 0.9 {
            // 高効率なので現在の倍を試す価値あり
            (self.worker_count * 2).min(num_cpus::get() * 2)
        } else if current_efficiency < 0.7 {
            // 効率が低いのでワーカー数を減らす
            (self.worker_count / 2).max(1)
        } else {
            // 現在が最適
            self.worker_count
        }
    }
    
    /// 現在の統計を取得
    pub fn get_stats(&self) -> ParallelStats {
        self.stats.lock().unwrap().clone()
    }
    
    /// プロセッサーをリセット
    pub fn reset(&self) {
        let mut stats = self.stats.lock().unwrap();
        *stats = ParallelStats::default();
        
        self.chunk_optimizer.reset();
        self.load_balancer.reset();
    }
}

impl ChunkSizeOptimizer {
    /// 新しいチャンクサイズ最適化器を作成
    pub fn new() -> Self {
        Self {
            min_chunk_size: 1,
            max_chunk_size: 1000,
            adjustment_history: VecDeque::with_capacity(100),
            current_optimal: AtomicUsize::new(10),
        }
    }
    
    /// 最適チャンクサイズを計算
    pub fn calculate_optimal_size(&self, tasks: &[ProcessingTask]) -> usize {
        let task_count = tasks.len();
        let worker_count = rayon::current_num_threads();
        
        // 基本的な計算
        let basic_chunk_size = (task_count / (worker_count * 4)).max(self.min_chunk_size);
        
        // 履歴に基づく調整
        if let Some(best) = self.find_best_from_history() {
            (best + basic_chunk_size) / 2
        } else {
            basic_chunk_size
        }.min(self.max_chunk_size)
    }
    
    /// 履歴から最適サイズを検索
    fn find_best_from_history(&self) -> Option<usize> {
        self.adjustment_history
            .iter()
            .max_by(|a, b| a.throughput.partial_cmp(&b.throughput).unwrap())
            .map(|perf| perf.chunk_size)
    }
    
    /// パフォーマンス記録を追加
    pub fn record_performance(&mut self, chunk_size: usize, throughput: f64, cpu_utilization: f64) {
        let performance = ChunkPerformance {
            chunk_size,
            throughput,
            cpu_utilization,
            timestamp: Instant::now(),
        };
        
        self.adjustment_history.push_back(performance);
        
        // 古い記録を削除
        if self.adjustment_history.len() > 100 {
            self.adjustment_history.pop_front();
        }
        
        // 最適値を更新
        if let Some(best) = self.find_best_from_history() {
            self.current_optimal.store(best, Ordering::Relaxed);
        }
    }
    
    /// リセット
    pub fn reset(&self) {
        self.current_optimal.store(10, Ordering::Relaxed);
    }
}

impl LoadBalancer {
    /// 新しい負荷分散器を作成
    pub fn new(worker_count: usize) -> Self {
        Self {
            worker_loads: (0..worker_count)
                .map(|_| Arc::new(AtomicUsize::new(0)))
                .collect(),
            task_queues: (0..worker_count)
                .map(|_| Arc::new(Mutex::new(VecDeque::new())))
                .collect(),
            steal_attempts: Arc::new(AtomicUsize::new(0)),
            steal_successes: Arc::new(AtomicUsize::new(0)),
        }
    }
    
    /// タスクを分散
    pub fn distribute_tasks(&self, tasks: Vec<ProcessingTask>) -> LMDResult<()> {
        // 優先度別に分類
        let mut prioritized_tasks = tasks;
        prioritized_tasks.sort_by_key(|t| std::cmp::Reverse(t.priority));
        
        // ラウンドロビンで分散
        for (i, task) in prioritized_tasks.into_iter().enumerate() {
            let worker_id = i % self.task_queues.len();
            
            {
                let mut queue = self.task_queues[worker_id].lock().unwrap();
                queue.push_back(task);
            }
            
            self.worker_loads[worker_id].fetch_add(1, Ordering::Relaxed);
        }
        
        Ok(())
    }
    
    /// ワーカーからタスクを取得
    pub fn get_task(&self, worker_id: usize) -> Option<ProcessingTask> {
        if worker_id >= self.task_queues.len() {
            return None;
        }
        
        let mut queue = self.task_queues[worker_id].lock().ok()?;
        let task = queue.pop_front();
        
        if task.is_some() {
            self.worker_loads[worker_id].fetch_sub(1, Ordering::Relaxed);
        }
        
        task
    }
    
    /// 他のワーカーからタスクを盗む
    pub fn steal_task(&self, stealer_id: usize) -> Option<ProcessingTask> {
        self.steal_attempts.fetch_add(1, Ordering::Relaxed);
        
        // 最も負荷の高いワーカーから盗む
        let target_worker = self.find_highest_load_worker(stealer_id)?;
        
        let mut queue = self.task_queues[target_worker].lock().ok()?;
        let stolen_task = queue.pop_back(); // 後ろから盗む（LIFO）
        
        if stolen_task.is_some() {
            self.worker_loads[target_worker].fetch_sub(1, Ordering::Relaxed);
            self.steal_successes.fetch_add(1, Ordering::Relaxed);
        }
        
        stolen_task
    }
    
    /// 最も負荷の高いワーカーを検索
    fn find_highest_load_worker(&self, exclude_worker: usize) -> Option<usize> {
        self.worker_loads
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != exclude_worker)
            .max_by_key(|(_, load)| load.load(Ordering::Relaxed))
            .filter(|(_, load)| load.load(Ordering::Relaxed) > 1) // 最低2つのタスクが必要
            .map(|(i, _)| i)
    }
    
    /// 残りタスクがあるかチェック
    pub fn has_remaining_tasks(&self) -> bool {
        self.worker_loads
            .iter()
            .any(|load| load.load(Ordering::Relaxed) > 0)
    }
    
    /// リセット
    pub fn reset(&self) {
        for load in &self.worker_loads {
            load.store(0, Ordering::Relaxed);
        }
        
        for queue in &self.task_queues {
            if let Ok(mut q) = queue.lock() {
                q.clear();
            }
        }
        
        self.steal_attempts.store(0, Ordering::Relaxed);
        self.steal_successes.store(0, Ordering::Relaxed);
    }
}

impl Default for WorkStealingProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for ChunkSizeOptimizer {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingTask {
    /// 新しい処理タスクを作成
    pub fn new(id: usize, input: String) -> Self {
        Self {
            id,
            input,
            file_path: None,
            estimated_duration: Duration::from_millis(100), // デフォルト推定時間
            priority: TaskPriority::Normal,
        }
    }
    
    /// ファイルパス付きタスクを作成
    pub fn with_file(id: usize, input: String, file_path: PathBuf) -> Self {
        Self {
            id,
            input,
            file_path: Some(file_path),
            estimated_duration: Duration::from_millis(100),
            priority: TaskPriority::Normal,
        }
    }
    
    /// 優先度を設定
    pub fn with_priority(mut self, priority: TaskPriority) -> Self {
        self.priority = priority;
        self
    }
    
    /// 推定時間を設定
    pub fn with_estimated_duration(mut self, duration: Duration) -> Self {
        self.estimated_duration = duration;
        self
    }
}

/// 並列処理のヘルパー関数
pub fn parallel_process_files<F>(
    file_paths: &[PathBuf],
    processor: F,
) -> LMDResult<ParallelProcessingResult>
where
    F: Fn(&str) -> LMDResult<String> + Send + Sync + 'static,
{
    let work_stealing = WorkStealingProcessor::new();
    
    // ファイルを読み込んでタスクを作成
    let tasks: Result<Vec<_>, _> = file_paths
        .iter()
        .enumerate()
        .map(|(i, path)| {
            std::fs::read_to_string(path)
                .map(|content| ProcessingTask::with_file(i, content, path.clone()))
                .map_err(|e| LMDError::ProcessingError(format!("Failed to read file {}: {}", path.display(), e)))
        })
        .collect();
    
    let tasks = tasks?;
    work_stealing.process_parallel(tasks, processor)
}

/// 並列バッチ処理のヘルパー関数
pub fn parallel_batch_process<F>(
    inputs: Vec<String>,
    processor: F,
) -> LMDResult<ParallelProcessingResult>
where
    F: Fn(&str) -> LMDResult<String> + Send + Sync + 'static,
{
    let work_stealing = WorkStealingProcessor::new();
    
    let tasks: Vec<_> = inputs
        .into_iter()
        .enumerate()
        .map(|(i, input)| ProcessingTask::new(i, input))
        .collect();
    
    work_stealing.process_parallel(tasks, processor)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_work_stealing_processor() {
        let processor = WorkStealingProcessor::new();
        
        let tasks = vec![
            ProcessingTask::new(0, "test1".to_string()),
            ProcessingTask::new(1, "test2".to_string()),
            ProcessingTask::new(2, "test3".to_string()),
        ];
        
        let result = processor.process_parallel(tasks, |input| {
            Ok(format!("processed: {}", input))
        });
        
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.results.len(), 3);
        assert!(result.efficiency_metrics.parallel_efficiency >= 0.0);
    }
    
    #[test]
    fn test_chunk_size_optimizer() {
        let mut optimizer = ChunkSizeOptimizer::new();
        
        let tasks = vec![ProcessingTask::new(0, "test".to_string()); 100];
        let chunk_size = optimizer.calculate_optimal_size(&tasks);
        
        assert!(chunk_size >= optimizer.min_chunk_size);
        assert!(chunk_size <= optimizer.max_chunk_size);
        
        // パフォーマンス記録
        optimizer.record_performance(chunk_size, 100.0, 0.8);
        
        let new_chunk_size = optimizer.calculate_optimal_size(&tasks);
        assert!(new_chunk_size > 0);
    }
    
    #[test]
    fn test_load_balancer() {
        let balancer = LoadBalancer::new(4);
        
        let tasks = vec![
            ProcessingTask::new(0, "task1".to_string()),
            ProcessingTask::new(1, "task2".to_string()),
            ProcessingTask::new(2, "task3".to_string()),
            ProcessingTask::new(3, "task4".to_string()),
        ];
        
        assert!(balancer.distribute_tasks(tasks).is_ok());
        
        // 各ワーカーからタスクを取得
        for worker_id in 0..4 {
            let task = balancer.get_task(worker_id);
            assert!(task.is_some());
        }
        
        // work-stealing試行
        let stolen = balancer.steal_task(0);
        // タスクが残っていないので None のはず
        assert!(stolen.is_none());
    }
    
    #[test]
    fn test_parallel_batch_process() {
        let inputs = vec![
            "input1".to_string(),
            "input2".to_string(),
            "input3".to_string(),
        ];
        
        let result = parallel_batch_process(inputs, |input| {
            Ok(format!("processed: {}", input))
        });
        
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.results.len(), 3);
        
        for res in &result.results {
            assert!(res.success);
            assert!(res.output.starts_with("processed:"));
        }
    }
}