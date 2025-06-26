// Stress tests for LightningMD
// These tests push the library to its limits to identify potential issues

use lightning_md::{LightningMD, ParserOptions, SecurityMode};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};

mod common;
use common::*;

#[test]
fn stress_test_large_document_processing() {
    let lmd = LightningMD::new();
    
    // Generate increasingly large documents
    let sizes = vec![1_000, 10_000, 50_000, 100_000, 500_000];
    
    for size in sizes {
        println!("Testing document size: {} characters", size);
        
        let large_doc = generate_large_test_document(size);
        
        let start = Instant::now();
        let result = lmd.to_html(&large_doc);
        let duration = start.elapsed();
        
        assert!(result.is_ok(), "Failed to process document of size {}", size);
        
        let html = result.unwrap();
        assert!(html.len() > size / 2, "Output too small for input size {}", size);
        assert!(html.contains("<h1>"), "Missing expected HTML structure");
        
        // Performance should scale reasonably
        println!("Size: {}, Duration: {:?}, Rate: {:.0} chars/sec", 
                size, duration, size as f64 / duration.as_secs_f64());
        
        // Should complete within reasonable time (10 seconds for largest)
        assert!(duration < Duration::from_secs(10), 
                "Processing took too long for size {}: {:?}", size, duration);
    }
}

#[test]
fn stress_test_concurrent_processing() {
    let lmd = Arc::new(LightningMD::new());
    let num_threads = 16;
    let documents_per_thread = 100;
    let barrier = Arc::new(Barrier::new(num_threads));
    
    let mut handles = vec![];
    
    for thread_id in 0..num_threads {
        let lmd_clone = Arc::clone(&lmd);
        let barrier_clone = Arc::clone(&barrier);
        
        let handle = thread::spawn(move || {
            // Wait for all threads to be ready
            barrier_clone.wait();
            
            let start = Instant::now();
            let mut successful_conversions = 0;
            let mut total_chars_processed = 0;
            
            for doc_id in 0..documents_per_thread {
                let content = format!(
                    "# Thread {} Document {}\n\n{}\n\n{}\n\n{}",
                    thread_id, 
                    doc_id,
                    "This is a test paragraph. ".repeat(10),
                    "- List item\n".repeat(5),
                    "| Col1 | Col2 |\n|------|------|\n| A | B |\n| C | D |"
                );
                
                total_chars_processed += content.len();
                
                match lmd_clone.to_html(&content) {
                    Ok(html) => {
                        successful_conversions += 1;
                        
                        // Verify basic structure
                        assert!(html.contains(&format!("Thread {}", thread_id)));
                        assert!(html.contains(&format!("Document {}", doc_id)));
                        assert!(html.contains("<h1>"));
                        assert!(html.contains("<p>"));
                        assert!(html.contains("<ul>"));
                        assert!(html.contains("<table>"));
                    }
                    Err(e) => {
                        panic!("Thread {} failed on document {}: {}", thread_id, doc_id, e);
                    }
                }
            }
            
            let duration = start.elapsed();
            
            (successful_conversions, total_chars_processed, duration)
        });
        
        handles.push(handle);
    }
    
    // Collect results
    let mut total_successful = 0;
    let mut total_chars = 0;
    let mut max_duration = Duration::from_secs(0);
    
    for handle in handles {
        let (successful, chars, duration) = handle.join().unwrap();
        total_successful += successful;
        total_chars += chars;
        max_duration = max_duration.max(duration);
    }
    
    assert_eq!(total_successful, num_threads * documents_per_thread);
    
    println!("Concurrent stress test results:");
    println!("  Threads: {}", num_threads);
    println!("  Documents per thread: {}", documents_per_thread);
    println!("  Total successful conversions: {}", total_successful);
    println!("  Total characters processed: {}", total_chars);
    println!("  Max thread duration: {:?}", max_duration);
    println!("  Overall throughput: {:.0} chars/sec", 
             total_chars as f64 / max_duration.as_secs_f64());
}

#[test]
fn stress_test_memory_intensive_processing() {
    let lmd = LightningMD::new();
    
    // Test with many large documents to stress memory management
    let num_documents = 100;
    let document_size = 10_000;
    
    let initial_stats = lmd.get_memory_stats();
    
    for i in 0..num_documents {
        let large_doc = generate_large_test_document(document_size);
        
        let result = lmd.to_html_optimized(&large_doc);
        assert!(result.is_ok(), "Failed on document {}", i);
        
        let html = result.unwrap();
        assert!(html.len() > document_size / 2);
        
        // Check memory usage periodically
        if i % 10 == 9 {
            let current_stats = lmd.get_memory_stats();
            
            // Memory should be managed efficiently
            assert!(current_stats.render_buffer_stats.hit_rate > 0.1, 
                    "Poor memory reuse at document {}", i);
            
            // Memory shouldn't grow unboundedly
            let active_ratio = current_stats.render_buffer_stats.active_count as f64 / 
                              (initial_stats.render_buffer_stats.active_count + 1) as f64;
            
            assert!(active_ratio < 50.0, "Excessive memory growth at document {}", i);
        }
    }
    
    let final_stats = lmd.get_memory_stats();
    println!("Memory stress test results:");
    println!("  Documents processed: {}", num_documents);
    println!("  Final hit rate: {:.2}%", final_stats.render_buffer_stats.hit_rate * 100.0);
    println!("  Active buffers: {}", final_stats.render_buffer_stats.active_count);
    println!("  Total requests: {}", final_stats.render_buffer_stats.total_requests);
}

#[test]
fn stress_test_pathological_input() {
    let lmd = LightningMD::new();
    
    // Test various pathological inputs that could cause issues
    let pathological_inputs = vec![
        // Extremely long lines
        "a".repeat(1_000_000),
        
        // Many short lines
        "a\n".repeat(100_000),
        
        // Deeply nested structures
        "> ".repeat(10_000) + "deep quote",
        
        // Many formatting markers
        "*".repeat(50_000),
        "_".repeat(50_000),
        "`".repeat(50_000),
        
        // Many brackets and parentheses
        "[".repeat(25_000) + "]".repeat(25_000),
        "(".repeat(25_000) + ")".repeat(25_000),
        
        // Alternating markers
        "*_*_".repeat(25_000),
        
        // Many HTML-like tags
        "<tag>".repeat(10_000),
        
        // Unicode stress
        "🌍".repeat(10_000),
        "\u{0000}".repeat(1000), // Null bytes
        
        // Very long URLs
        format!("[link]({})", "https://example.com/".to_string() + &"path/".repeat(10_000)),
        
        // Very long code blocks
        format!("```\n{}\n```", "code line\n".repeat(10_000)),
        
        // Many tables
        "| A | B |\n|---|---|\n| 1 | 2 |\n\n".repeat(5_000),
    ];
    
    for (index, input) in pathological_inputs.iter().enumerate() {
        println!("Testing pathological input {} (length: {})", index, input.len());
        
        let start = Instant::now();
        let result = lmd.to_html(input);
        let duration = start.elapsed();
        
        // Should not crash or hang
        assert!(duration < Duration::from_secs(30), 
                "Input {} took too long: {:?}", index, duration);
        
        // Should produce some result
        assert!(result.is_ok(), "Input {} failed: {:?}", index, result.err());
        
        let html = result.unwrap();
        assert!(html.len() > 0, "Empty output for input {}", index);
        
        // Should not produce malformed HTML
        assert!(!html.contains("<>"), "Malformed HTML in output for input {}", index);
        assert!(!html.contains("</>"), "Malformed HTML in output for input {}", index);
        
        println!("Input {} completed in {:?}", index, duration);
    }
}

#[test]
fn stress_test_rapid_fire_requests() {
    let lmd = Arc::new(LightningMD::new());
    let num_threads = 8;
    let requests_per_thread = 1000;
    
    let barrier = Arc::new(Barrier::new(num_threads));
    let mut handles = vec![];
    
    for thread_id in 0..num_threads {
        let lmd_clone = Arc::clone(&lmd);
        let barrier_clone = Arc::clone(&barrier);
        
        let handle = thread::spawn(move || {
            barrier_clone.wait();
            
            let start = Instant::now();
            let mut successful = 0;
            
            for i in 0..requests_per_thread {
                let content = format!("# Quick {}-{}\nContent.", thread_id, i);
                
                match lmd_clone.to_html(&content) {
                    Ok(html) => {
                        if html.contains(&format!("Quick {}-{}", thread_id, i)) {
                            successful += 1;
                        }
                    }
                    Err(_) => {} // Count failures
                }
            }
            
            let duration = start.elapsed();
            (successful, duration)
        });
        
        handles.push(handle);
    }
    
    let mut total_successful = 0;
    let mut min_duration = Duration::from_secs(u64::MAX);
    let mut max_duration = Duration::from_secs(0);
    
    for handle in handles {
        let (successful, duration) = handle.join().unwrap();
        total_successful += successful;
        min_duration = min_duration.min(duration);
        max_duration = max_duration.max(duration);
    }
    
    let success_rate = total_successful as f64 / (num_threads * requests_per_thread) as f64;
    
    println!("Rapid fire test results:");
    println!("  Total requests: {}", num_threads * requests_per_thread);
    println!("  Successful: {}", total_successful);
    println!("  Success rate: {:.2}%", success_rate * 100.0);
    println!("  Min thread duration: {:?}", min_duration);
    println!("  Max thread duration: {:?}", max_duration);
    println!("  Avg throughput: {:.0} req/sec", 
             (num_threads * requests_per_thread) as f64 / max_duration.as_secs_f64());
    
    // Should maintain high success rate under load
    assert!(success_rate > 0.95, "Success rate too low: {:.2}%", success_rate * 100.0);
}

#[test]
fn stress_test_configuration_changes() {
    let mut lmd = LightningMD::new();
    
    let configurations = vec![
        ParserOptions::default(),
        ParserOptions::blog(),
        ParserOptions::docs(),
        ParserOptions::github(),
        ParserOptions {
            security_mode: SecurityMode::Strict,
            ..Default::default()
        },
        ParserOptions {
            security_mode: SecurityMode::Unsafe,
            ..Default::default()
        },
    ];
    
    let test_content = r#"
# Test Document

This is **bold** and *italic* text.

## Code Example

```rust
fn main() {
    println!("Hello");
}
```

## List

- Item 1
- Item 2
  - Nested item

## Table

| Column 1 | Column 2 |
|----------|----------|
| Data 1   | Data 2   |

[Link](https://example.com)

Math: $E = mc^2$

~~strikethrough~~

- [x] Task completed
- [ ] Task pending
"#;
    
    // Test rapid configuration changes
    for i in 0..1000 {
        let config = &configurations[i % configurations.len()];
        lmd.set_options(config.clone());
        
        let result = lmd.to_html(test_content);
        assert!(result.is_ok(), "Failed with config {} at iteration {}", 
                i % configurations.len(), i);
        
        let html = result.unwrap();
        
        // Basic structure should always be present
        assert!(html.contains("<h1>"));
        assert!(html.contains("Test Document"));
        
        // Feature-specific content varies by configuration
        match config.security_mode {
            SecurityMode::Strict | SecurityMode::Safe => {
                // Should not contain dangerous content
                assert!(!html.contains("javascript:"));
            }
            _ => {}
        }
    }
}

#[test]
fn stress_test_error_recovery() {
    let lmd = LightningMD::new();
    
    // Mix valid and invalid inputs to test error recovery
    let mixed_inputs = vec![
        ("valid", "# Valid Document\n\nThis is **good**."),
        ("malformed_1", "[[[[[invalid"),
        ("valid", "## Another Valid\n\nMore content."),
        ("malformed_2", "*".repeat(100_000)),
        ("valid", "### Still Valid\n\n- List item"),
        ("malformed_3", "> ".repeat(50_000)),
        ("valid", "#### Final Valid\n\nThe end."),
    ];
    
    let mut valid_results = 0;
    let mut error_results = 0;
    
    for (label, input) in mixed_inputs {
        let result = lmd.to_html(input);
        
        match result {
            Ok(html) => {
                valid_results += 1;
                
                if label == "valid" {
                    // Valid inputs should produce expected output
                    assert!(html.contains("<h") || html.contains("<p>") || html.contains("<ul>"));
                }
                
                // All outputs should be non-empty and well-formed
                assert!(html.len() > 0);
                assert!(!html.contains("<>"));
                assert!(!html.contains("</>"));
            }
            Err(_) => {
                error_results += 1;
                // Errors are acceptable for malformed input
            }
        }
    }
    
    println!("Error recovery test results:");
    println!("  Valid results: {}", valid_results);
    println!("  Error results: {}", error_results);
    println!("  Total inputs: {}", mixed_inputs.len());
    
    // Should handle at least some inputs successfully
    assert!(valid_results > 0, "No valid results produced");
}

// Helper function to generate large test documents
fn generate_large_test_document(target_size: usize) -> String {
    let mut content = String::with_capacity(target_size);
    
    content.push_str("# Large Test Document\n\n");
    
    let mut current_size = content.len();
    let mut section = 0;
    
    while current_size < target_size {
        let section_content = format!(
            "## Section {}\n\nThis is section {} with some content. {}\n\n### Subsection {}.1\n\n{}\n\n",
            section,
            section,
            "Lorem ipsum dolor sit amet, consectetur adipiscing elit. ".repeat(5),
            section,
            format!(
                "Here's a list:\n{}\n\nAnd a code block:\n```rust\nfn section_{}() {{\n    println!(\"Section {}\");\n}}\n```\n\nAnd a table:\n| Column A | Column B |\n|----------|----------|\n| Value {} | Data {} |\n\n",
                "- List item\n".repeat(3),
                section,
                section,
                section,
                section
            )
        );
        
        content.push_str(&section_content);
        current_size = content.len();
        section += 1;
        
        // Prevent infinite loop
        if section > 10000 {
            break;
        }
    }
    
    content
}

#[test]
#[ignore] // Only run when explicitly requested due to resource usage
fn stress_test_extreme_load() {
    let lmd = Arc::new(LightningMD::new());
    let num_threads = 32;
    let duration_secs = 60; // Run for 1 minute
    let end_time = Instant::now() + Duration::from_secs(duration_secs);
    
    let barrier = Arc::new(Barrier::new(num_threads));
    let mut handles = vec![];
    
    for thread_id in 0..num_threads {
        let lmd_clone = Arc::clone(&lmd);
        let barrier_clone = Arc::clone(&barrier);
        
        let handle = thread::spawn(move || {
            barrier_clone.wait();
            
            let mut conversions = 0;
            let mut errors = 0;
            let mut total_chars = 0;
            
            while Instant::now() < end_time {
                let content = format!(
                    "# Thread {} Document {}\n\n{}\n\n{}\n\n{}",
                    thread_id,
                    conversions,
                    "Performance test content. ".repeat(20),
                    "- Performance item\n".repeat(10),
                    "| Perf | Test |\n|------|------|\n| A | B |\n".repeat(5)
                );
                
                total_chars += content.len();
                
                match lmd_clone.to_html(&content) {
                    Ok(_) => conversions += 1,
                    Err(_) => errors += 1,
                }
                
                // Brief pause to prevent overwhelming the system
                thread::sleep(Duration::from_millis(1));
            }
            
            (conversions, errors, total_chars)
        });
        
        handles.push(handle);
    }
    
    let mut total_conversions = 0;
    let mut total_errors = 0;
    let mut total_chars = 0;
    
    for handle in handles {
        let (conversions, errors, chars) = handle.join().unwrap();
        total_conversions += conversions;
        total_errors += errors;
        total_chars += chars;
    }
    
    let error_rate = total_errors as f64 / (total_conversions + total_errors) as f64;
    let throughput = total_conversions as f64 / duration_secs as f64;
    let char_throughput = total_chars as f64 / duration_secs as f64;
    
    println!("Extreme load test results ({} seconds):", duration_secs);
    println!("  Threads: {}", num_threads);
    println!("  Total conversions: {}", total_conversions);
    println!("  Total errors: {}", total_errors);
    println!("  Error rate: {:.2}%", error_rate * 100.0);
    println!("  Conversion throughput: {:.0} conversions/sec", throughput);
    println!("  Character throughput: {:.0} chars/sec", char_throughput);
    
    // Should maintain reasonable performance under extreme load
    assert!(error_rate < 0.05, "Error rate too high: {:.2}%", error_rate * 100.0);
    assert!(throughput > 10.0, "Throughput too low: {:.0} conversions/sec", throughput);
}