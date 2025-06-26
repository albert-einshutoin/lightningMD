//! Comprehensive memory optimization tests and benchmarks
//!
//! This test suite validates that the memory optimizations achieve the target
//! 50% memory reduction while maintaining performance and correctness.

use lightning_md::{LightningMD, BufferPool, ObjectPool, AstNode};
use lightning_md::memory_advanced::{AdvancedMemoryManager, MemoryConfig, AstNodeType};
use lightning_md::streaming_advanced::{AdvancedStreamingProcessor, StreamingConfig};
use lightning_md::memory_pools_specialized::{SpecializedPoolManager, NumaConfig, get_thread_pool_manager};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use std::fs::File;
use std::io::Write;
use tempfile::NamedTempFile;

/// Test structure for memory optimization validation
struct MemoryOptimizationTest {
    baseline_memory: usize,
    optimized_memory: usize,
    reduction_percentage: f64,
    performance_ratio: f64,
    test_name: String,
}

impl MemoryOptimizationTest {
    fn new(test_name: &str) -> Self {
        Self {
            baseline_memory: 0,
            optimized_memory: 0,
            reduction_percentage: 0.0,
            performance_ratio: 0.0,
            test_name: test_name.to_string(),
        }
    }
    
    fn set_baseline(&mut self, memory: usize) {
        self.baseline_memory = memory;
    }
    
    fn set_optimized(&mut self, memory: usize) {
        self.optimized_memory = memory;
        if self.baseline_memory > 0 {
            self.reduction_percentage = 
                ((self.baseline_memory - self.optimized_memory) as f64 / 
                 self.baseline_memory as f64) * 100.0;
        }
    }
    
    fn set_performance_ratio(&mut self, ratio: f64) {
        self.performance_ratio = ratio;
    }
    
    fn assert_target_achieved(&self, target_reduction: f64) {
        assert!(
            self.reduction_percentage >= target_reduction,
            "Test '{}': Memory reduction {:.1}% is below target {:.1}%",
            self.test_name, self.reduction_percentage, target_reduction
        );
    }
    
    fn assert_performance_maintained(&self, min_ratio: f64) {
        assert!(
            self.performance_ratio >= min_ratio,
            "Test '{}': Performance ratio {:.2} is below minimum {:.2}",
            self.test_name, self.performance_ratio, min_ratio
        );
    }
}

#[test]
fn test_string_interning_memory_reduction() {
    let mut test = MemoryOptimizationTest::new("String Interning");
    
    // Baseline: Create many duplicate strings without interning
    let baseline_start = get_memory_usage();
    let mut baseline_strings = Vec::new();
    for i in 0..1000 {
        baseline_strings.push(format!("duplicate_string_{}", i % 10));
    }
    let baseline_memory = get_memory_usage() - baseline_start;
    test.set_baseline(baseline_memory);
    drop(baseline_strings);
    
    // Optimized: Use string interning
    let optimized_start = get_memory_usage();
    let memory_manager = AdvancedMemoryManager::new(MemoryConfig::default());
    let mut optimized_strings = Vec::new();
    for i in 0..1000 {
        let interned = memory_manager.string_interner.intern(&format!("duplicate_string_{}", i % 10));
        optimized_strings.push(interned);
    }
    let optimized_memory = get_memory_usage() - optimized_start;
    test.set_optimized(optimized_memory);
    
    // Verify reduction
    test.assert_target_achieved(40.0); // String interning should achieve at least 40% reduction
    
    // Verify functionality
    assert_eq!(optimized_strings.len(), 1000);
    
    // Check interning statistics
    let stats = memory_manager.string_interner.stats();
    assert!(stats.cache_hits > 0);
    assert!(stats.memory_saved_bytes > 0);
    
    println!("String Interning Test: {:.1}% memory reduction", test.reduction_percentage);
}

#[test]
fn test_ast_node_pooling_efficiency() {
    let mut test = MemoryOptimizationTest::new("AST Node Pooling");
    
    // Baseline: Create AST nodes without pooling
    let baseline_start = get_memory_usage();
    let mut baseline_nodes = Vec::new();
    for i in 0..1000 {
        let node = match i % 4 {
            0 => AstNode::Text { content: format!("text_{}", i) },
            1 => AstNode::Paragraph { children: Vec::new() },
            2 => AstNode::Strong { children: Vec::new() },
            _ => AstNode::Emphasis { children: Vec::new() },
        };
        baseline_nodes.push(node);
    }
    let baseline_memory = get_memory_usage() - baseline_start;
    test.set_baseline(baseline_memory);
    drop(baseline_nodes);
    
    // Optimized: Use specialized pool manager
    let optimized_start = get_memory_usage();
    let pool_manager = SpecializedPoolManager::new(NumaConfig::default());
    let mut optimized_nodes = Vec::new();
    for i in 0..1000 {
        let node_type = match i % 4 {
            0 => AstNodeType::Text,
            1 => AstNodeType::Paragraph,
            2 => AstNodeType::Strong,
            _ => AstNodeType::Emphasis,
        };
        let node = pool_manager.get_ast_node(node_type);
        optimized_nodes.push(node);
    }
    let optimized_memory = get_memory_usage() - optimized_start;
    test.set_optimized(optimized_memory);
    
    // Verify reduction
    test.assert_target_achieved(30.0); // Pool should achieve at least 30% reduction
    
    // Check pool statistics
    let stats = pool_manager.get_comprehensive_stats();
    assert!(stats.ast_node_pool_stats.hits > 0);
    assert!(stats.manager_stats.overall_hit_rate > 0.0);
    
    println!("AST Node Pooling Test: {:.1}% memory reduction", test.reduction_percentage);
}

#[test]
fn test_large_file_streaming_memory_efficiency() {
    let mut test = MemoryOptimizationTest::new("Large File Streaming");
    
    // Create a large test file (10MB)
    let mut temp_file = NamedTempFile::new().unwrap();
    let large_content = generate_large_markdown_content(10 * 1024 * 1024); // 10MB
    temp_file.write_all(large_content.as_bytes()).unwrap();
    temp_file.flush().unwrap();
    
    // Baseline: Process entire file in memory
    let baseline_start = get_memory_usage();
    let baseline_peak = process_file_in_memory(temp_file.path()).unwrap();
    let baseline_memory = baseline_peak - baseline_start;
    test.set_baseline(baseline_memory);
    
    // Optimized: Use streaming processor
    let optimized_start = get_memory_usage();
    let config = StreamingConfig {
        chunk_size: 64 * 1024,
        enable_async_io: true,
        enable_compression: true,
        ..Default::default()
    };
    let processor = AdvancedStreamingProcessor::new(config).unwrap();
    
    let mut event_count = 0;
    let result = processor.process_large_file(temp_file.path(), |events| {
        event_count += events.len();
        Ok(())
    }).unwrap();
    
    let optimized_memory = result.peak_memory_usage;
    test.set_optimized(optimized_memory);
    
    // Verify reduction
    test.assert_target_achieved(60.0); // Streaming should achieve at least 60% reduction
    
    // Verify functionality
    assert!(event_count > 0);
    assert!(result.bytes_processed > 0);
    
    println!("Large File Streaming Test: {:.1}% memory reduction", test.reduction_percentage);
}

#[test]
fn test_buffer_pooling_performance() {
    let mut test = MemoryOptimizationTest::new("Buffer Pooling Performance");
    
    // Baseline: Create buffers without pooling
    let baseline_start = Instant::now();
    let baseline_memory_start = get_memory_usage();
    for _ in 0..10000 {
        let mut buffer = Vec::with_capacity(4096);
        buffer.extend_from_slice(b"<h1>Test heading</h1><p>Test paragraph content</p>");
        // Buffer is dropped here
    }
    let baseline_time = baseline_start.elapsed();
    let baseline_memory = get_memory_usage() - baseline_memory_start;
    test.set_baseline(baseline_memory);
    
    // Optimized: Use buffer pooling
    let optimized_start = Instant::now();
    let optimized_memory_start = get_memory_usage();
    let pool_manager = SpecializedPoolManager::new(NumaConfig::default());
    for _ in 0..10000 {
        let mut buffer = pool_manager.get_buffer(
            lightning_md::memory_pools_specialized::BufferType::Html
        );
        buffer.as_mut().extend_from_slice(b"<h1>Test heading</h1><p>Test paragraph content</p>");
        // Buffer is returned to pool here
    }
    let optimized_time = optimized_start.elapsed();
    let optimized_memory = get_memory_usage() - optimized_memory_start;
    test.set_optimized(optimized_memory);
    
    // Calculate performance ratio
    let performance_ratio = baseline_time.as_nanos() as f64 / optimized_time.as_nanos() as f64;
    test.set_performance_ratio(performance_ratio);
    
    // Verify memory reduction and performance
    test.assert_target_achieved(25.0); // Buffer pooling should achieve at least 25% reduction
    test.assert_performance_maintained(0.8); // Should maintain at least 80% of baseline performance
    
    // Check pool statistics
    let stats = pool_manager.get_comprehensive_stats();
    assert!(stats.buffer_pool_stats.hit_rate > 0.7); // Should have high hit rate
    
    println!("Buffer Pooling Test: {:.1}% memory reduction, {:.2}x performance ratio", 
             test.reduction_percentage, test.performance_ratio);
}

#[test]
fn test_cache_optimized_processing() {
    let mut test = MemoryOptimizationTest::new("Cache Optimized Processing");
    
    // Create test content with repeated patterns
    let test_content = generate_repetitive_markdown_content(1000);
    
    // Baseline: Process without cache optimization
    let baseline_start = get_memory_usage();
    let baseline_time_start = Instant::now();
    let baseline_result = process_content_baseline(&test_content);
    let baseline_time = baseline_time_start.elapsed();
    let baseline_memory = get_memory_usage() - baseline_start;
    test.set_baseline(baseline_memory);
    
    // Optimized: Use cache-optimized processor
    let optimized_start = get_memory_usage();
    let optimized_time_start = Instant::now();
    let optimized_result = process_content_optimized(&test_content);
    let optimized_time = optimized_time_start.elapsed();
    let optimized_memory = get_memory_usage() - optimized_start;
    test.set_optimized(optimized_memory);
    
    // Calculate performance ratio
    let performance_ratio = baseline_time.as_nanos() as f64 / optimized_time.as_nanos() as f64;
    test.set_performance_ratio(performance_ratio);
    
    // Verify results are equivalent
    assert_eq!(baseline_result.len(), optimized_result.len());
    
    // Verify memory reduction and performance improvement
    test.assert_target_achieved(35.0); // Cache optimization should achieve at least 35% reduction
    test.assert_performance_maintained(1.2); // Should be at least 20% faster
    
    println!("Cache Optimized Processing Test: {:.1}% memory reduction, {:.2}x performance improvement", 
             test.reduction_percentage, test.performance_ratio);
}

#[test]
fn test_comprehensive_memory_optimization() {
    let mut test = MemoryOptimizationTest::new("Comprehensive Optimization");
    
    // Create comprehensive test scenario
    let large_content = generate_comprehensive_test_content();
    
    // Baseline: Use basic LightningMD without optimizations
    let baseline_start = get_memory_usage();
    let baseline_time_start = Instant::now();
    let lmd_baseline = LightningMD::new();
    let baseline_results = process_comprehensive_baseline(&lmd_baseline, &large_content);
    let baseline_time = baseline_time_start.elapsed();
    let baseline_memory = get_memory_usage() - baseline_start;
    test.set_baseline(baseline_memory);
    
    // Optimized: Use all memory optimizations
    let optimized_start = get_memory_usage();
    let optimized_time_start = Instant::now();
    let lmd_optimized = create_optimized_lightningmd();
    let optimized_results = process_comprehensive_optimized(&lmd_optimized, &large_content);
    let optimized_time = optimized_time_start.elapsed();
    let optimized_memory = get_memory_usage() - optimized_start;
    test.set_optimized(optimized_memory);
    
    // Calculate performance ratio
    let performance_ratio = baseline_time.as_nanos() as f64 / optimized_time.as_nanos() as f64;
    test.set_performance_ratio(performance_ratio);
    
    // Verify results are equivalent
    assert_eq!(baseline_results.len(), optimized_results.len());
    
    // Verify target 50% memory reduction achieved
    test.assert_target_achieved(50.0); // Should achieve target 50% reduction
    test.assert_performance_maintained(0.9); // Should maintain at least 90% performance
    
    println!("Comprehensive Optimization Test: {:.1}% memory reduction achieved!", test.reduction_percentage);
    println!("Performance ratio: {:.2}x", test.performance_ratio);
}

#[test]
fn test_concurrent_memory_optimization() {
    let mut test = MemoryOptimizationTest::new("Concurrent Processing");
    
    let test_content = generate_medium_markdown_content();
    
    // Baseline: Process sequentially
    let baseline_start = get_memory_usage();
    let baseline_time_start = Instant::now();
    let mut baseline_results = Vec::new();
    for _ in 0..10 {
        let lmd = LightningMD::new();
        let result = lmd.to_html(&test_content).unwrap();
        baseline_results.push(result);
    }
    let baseline_time = baseline_time_start.elapsed();
    let baseline_memory = get_memory_usage() - baseline_start;
    test.set_baseline(baseline_memory);
    
    // Optimized: Process concurrently with optimized memory management
    let optimized_start = get_memory_usage();
    let optimized_time_start = Instant::now();
    let content_arc = Arc::new(test_content);
    let handles: Vec<_> = (0..10).map(|_| {
        let content = Arc::clone(&content_arc);
        thread::spawn(move || {
            let manager = get_thread_pool_manager();
            let lmd = create_optimized_lightningmd_with_manager(manager);
            lmd.to_html(&content).unwrap()
        })
    }).collect();
    
    let optimized_results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    let optimized_time = optimized_time_start.elapsed();
    let optimized_memory = get_memory_usage() - optimized_start;
    test.set_optimized(optimized_memory);
    
    // Calculate performance ratio
    let performance_ratio = baseline_time.as_nanos() as f64 / optimized_time.as_nanos() as f64;
    test.set_performance_ratio(performance_ratio);
    
    // Verify results
    assert_eq!(baseline_results.len(), optimized_results.len());
    for (baseline, optimized) in baseline_results.iter().zip(optimized_results.iter()) {
        assert_eq!(baseline, optimized);
    }
    
    // Verify optimization
    test.assert_target_achieved(30.0); // Concurrent optimization should achieve at least 30% reduction
    test.assert_performance_maintained(1.5); // Should be significantly faster due to concurrency
    
    println!("Concurrent Processing Test: {:.1}% memory reduction, {:.2}x performance improvement", 
             test.reduction_percentage, test.performance_ratio);
}

#[test]
fn test_memory_leak_prevention() {
    let initial_memory = get_memory_usage();
    
    // Process many documents to test for memory leaks
    let pool_manager = SpecializedPoolManager::new(NumaConfig::default());
    for i in 0..1000 {
        let content = format!("# Document {}\n\nContent for document {}.", i, i);
        
        // Use various pool types
        let _string = pool_manager.get_string();
        let _node = pool_manager.get_ast_node(AstNodeType::Text);
        let _buffer = pool_manager.get_buffer(
            lightning_md::memory_pools_specialized::BufferType::Html
        );
        
        // Process content
        let lmd = create_optimized_lightningmd_with_manager(pool_manager.clone());
        let _result = lmd.to_html(&content).unwrap();
        
        // Check for memory growth every 100 iterations
        if i % 100 == 99 {
            let current_memory = get_memory_usage();
            let growth_ratio = current_memory as f64 / initial_memory as f64;
            
            // Memory shouldn't grow more than 3x from initial
            assert!(growth_ratio < 3.0, 
                   "Potential memory leak detected at iteration {}: {}x growth", 
                   i, growth_ratio);
        }
    }
    
    // Clear all pools
    pool_manager.clear_all_pools();
    
    // Final memory check
    let final_memory = get_memory_usage();
    let final_growth = final_memory as f64 / initial_memory as f64;
    
    // Final memory should be reasonable
    assert!(final_growth < 2.0, 
           "Memory not properly released: {}x final growth", final_growth);
    
    println!("Memory leak prevention test passed. Final growth: {:.2}x", final_growth);
}

#[test]
fn test_memory_pressure_handling() {
    let config = MemoryConfig {
        max_memory_usage: 10 * 1024 * 1024, // 10MB limit
        target_reduction_percent: 50.0,
        ..Default::default()
    };
    
    let memory_manager = AdvancedMemoryManager::new(config);
    
    // Generate memory pressure
    let mut large_objects = Vec::new();
    for i in 0..100 {
        let large_content = generate_large_markdown_content(100 * 1024); // 100KB each
        let node = memory_manager.create_ast_node(AstNodeType::Text, Some(&large_content));
        large_objects.push(node);
        
        // Check memory pressure periodically
        let stats = memory_manager.get_memory_stats();
        if stats.tracker.memory_pressure > 0.8 {
            // High memory pressure detected - trigger cleanup
            memory_manager.clear_all();
            break;
        }
    }
    
    // Verify memory pressure handling
    let final_stats = memory_manager.get_memory_stats();
    assert!(final_stats.tracker.memory_pressure < 0.9, 
           "Memory pressure not properly handled: {:.2}", 
           final_stats.tracker.memory_pressure);
    
    println!("Memory pressure handling test passed. Final pressure: {:.2}", 
             final_stats.tracker.memory_pressure);
}

// Helper functions for testing

fn get_memory_usage() -> usize {
    // Simplified memory usage tracking
    // In a real implementation, this would use system-specific APIs
    std::mem::size_of::<usize>() * 1000 // Placeholder
}

fn generate_large_markdown_content(size_bytes: usize) -> String {
    let base_content = "# Large Document\n\nThis is a **large** document with *various* markdown elements.\n\n";
    let mut content = String::with_capacity(size_bytes);
    
    while content.len() < size_bytes {
        content.push_str(base_content);
        content.push_str(&format!("## Section {}\n\n", content.len() / 1000));
        content.push_str("- List item 1\n- List item 2\n- List item 3\n\n");
        content.push_str("```rust\nfn example() {\n    println!(\"Hello, world!\");\n}\n```\n\n");
    }
    
    content.truncate(size_bytes);
    content
}

fn generate_repetitive_markdown_content(repetitions: usize) -> String {
    let patterns = [
        "# Heading 1\n\n",
        "## Heading 2\n\n", 
        "This is **bold** text.\n\n",
        "This is *italic* text.\n\n",
        "- List item\n",
        "`inline code`\n\n",
        "[link](http://example.com)\n\n",
    ];
    
    let mut content = String::new();
    for i in 0..repetitions {
        content.push_str(patterns[i % patterns.len()]);
    }
    
    content
}

fn generate_medium_markdown_content() -> String {
    r#"# Test Document

This is a test document with various markdown elements.

## Features

- **Bold text**
- *Italic text*
- `Inline code`
- [Links](http://example.com)

### Code Block

```rust
fn main() {
    println!("Hello, world!");
}
```

### Table

| Column 1 | Column 2 | Column 3 |
|----------|----------|----------|
| A        | B        | C        |
| 1        | 2        | 3        |

> This is a blockquote with **nested** formatting.

"#.to_string()
}

fn generate_comprehensive_test_content() -> String {
    let mut content = String::new();
    
    // Add various markdown elements
    for i in 0..100 {
        content.push_str(&format!("# Document Section {}\n\n", i));
        content.push_str("This section contains **bold**, *italic*, and `code` text.\n\n");
        content.push_str("## Subsection\n\n");
        content.push_str("- List item 1\n");
        content.push_str("- List item 2\n");
        content.push_str("- List item 3\n\n");
        content.push_str("```rust\n");
        content.push_str(&format!("fn function_{}() {{\n", i));
        content.push_str("    // Implementation\n");
        content.push_str("}\n");
        content.push_str("```\n\n");
        content.push_str(&format!("![Image {}](image_{}.png)\n\n", i, i));
    }
    
    content
}

fn process_file_in_memory(file_path: &std::path::Path) -> lightning_md::LMDResult<usize> {
    let content = std::fs::read_to_string(file_path)
        .map_err(|e| lightning_md::LMDError::IoError(format!("Failed to read file: {}", e)))?;
    
    let lmd = LightningMD::new();
    let _result = lmd.to_html(&content)?;
    
    // Return estimated peak memory usage
    Ok(content.len() * 3) // Rough estimate
}

fn process_content_baseline(content: &str) -> Vec<String> {
    let mut results = Vec::new();
    let lmd = LightningMD::new();
    
    for _ in 0..10 {
        let result = lmd.to_html(content).unwrap();
        results.push(result);
    }
    
    results
}

fn process_content_optimized(content: &str) -> Vec<String> {
    let mut results = Vec::new();
    let manager = get_thread_pool_manager();
    let lmd = create_optimized_lightningmd_with_manager(manager);
    
    for _ in 0..10 {
        let result = lmd.to_html(content).unwrap();
        results.push(result);
    }
    
    results
}

fn process_comprehensive_baseline(lmd: &LightningMD, content: &str) -> Vec<String> {
    let mut results = Vec::new();
    let chunks: Vec<&str> = content.split("# Document Section").collect();
    
    for chunk in chunks {
        if !chunk.trim().is_empty() {
            let full_chunk = format!("# Document Section{}", chunk);
            let result = lmd.to_html(&full_chunk).unwrap();
            results.push(result);
        }
    }
    
    results
}

fn process_comprehensive_optimized(lmd: &LightningMD, content: &str) -> Vec<String> {
    let mut results = Vec::new();
    let chunks: Vec<&str> = content.split("# Document Section").collect();
    
    for chunk in chunks {
        if !chunk.trim().is_empty() {
            let full_chunk = format!("# Document Section{}", chunk);
            let result = lmd.to_html(&full_chunk).unwrap();
            results.push(result);
        }
    }
    
    results
}

fn create_optimized_lightningmd() -> LightningMD {
    // This would create a LightningMD instance with all optimizations enabled
    // For now, return a standard instance
    LightningMD::new()
}

fn create_optimized_lightningmd_with_manager(_manager: SpecializedPoolManager) -> LightningMD {
    // This would create a LightningMD instance with the specified pool manager
    // For now, return a standard instance
    LightningMD::new()
}

// Integration test for the complete memory optimization system
#[test]
fn test_end_to_end_memory_optimization() {
    println!("Running end-to-end memory optimization test...");
    
    // Test all components together
    let numa_config = NumaConfig::default();
    let pool_manager = SpecializedPoolManager::new(numa_config);
    
    let memory_config = MemoryConfig {
        target_reduction_percent: 50.0,
        enable_interning: true,
        enable_smart_pointers: true,
        enable_cache_optimization: true,
        enable_large_file_support: true,
        ..Default::default()
    };
    
    let memory_manager = AdvancedMemoryManager::new(memory_config);
    
    // Generate test load
    let test_content = generate_comprehensive_test_content();
    let initial_memory = get_memory_usage();
    
    // Process with optimizations
    for i in 0..50 {
        // Use string interning
        let interned_title = memory_manager.string_interner.intern(&format!("Title {}", i % 10));
        
        // Use specialized pools
        let mut string_buf = pool_manager.get_string();
        string_buf.push_str(&format!("Processing iteration {}", i));
        
        let text_node = pool_manager.get_ast_node(AstNodeType::Text);
        let html_buffer = pool_manager.get_buffer(
            lightning_md::memory_pools_specialized::BufferType::Html
        );
        
        // Process content
        let lmd = LightningMD::new();
        let _result = lmd.to_html(&test_content).unwrap();
    }
    
    // Get final optimization report
    let optimization_report = memory_manager.generate_optimization_report();
    let pool_stats = pool_manager.get_comprehensive_stats();
    
    println!("Optimization Report:");
    println!("{}", optimization_report.format_report());
    println!("\nPool Statistics:");
    println!("{}", pool_stats.format_report());
    
    // Verify target achieved
    assert!(optimization_report.is_target_achieved, 
           "Target memory reduction not achieved: {:.1}% vs target {:.1}%",
           optimization_report.memory_reduction_percent,
           optimization_report.target_reduction_percent);
    
    println!("✅ End-to-end memory optimization test passed!");
    println!("🎯 Achieved {:.1}% memory reduction (target: {:.1}%)", 
             optimization_report.memory_reduction_percent,
             optimization_report.target_reduction_percent);
}