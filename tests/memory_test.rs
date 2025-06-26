use lightning_md::{LightningMD, BufferPool, ObjectPool, ThreadLocalPool, MemoryPerformanceMetrics, EfficientAstBuilder, RenderBuffer};
use std::sync::Arc;
use std::thread;

#[test]
fn test_buffer_pool_basic_operations() {
    let pool = BufferPool::new();
    
    // Test acquiring and releasing buffers
    let buffer1 = pool.acquire_render_buffer();
    let buffer2 = pool.acquire_render_buffer();
    
    // Buffers should be different instances
    assert_ne!(buffer1.html.as_ptr(), buffer2.html.as_ptr());
    
    // Test stats
    let stats = pool.get_stats_summary();
    assert!(stats.render_buffer_stats.total_requests >= 2);
    assert!(stats.render_buffer_stats.active_count >= 2);
}

#[test]
fn test_buffer_pool_reuse() {
    let pool = BufferPool::new();
    
    // Acquire and drop a buffer
    {
        let _buffer = pool.acquire_render_buffer();
        // Buffer goes out of scope here
    }
    
    // Acquire another buffer - should reuse the previous one
    let buffer = pool.acquire_render_buffer();
    
    let stats = pool.get_stats_summary();
    assert!(stats.render_buffer_stats.hit_rate > 0.0);
}

#[test]
fn test_buffer_pool_stats() {
    let pool = BufferPool::new();
    
    // Initial stats
    let initial_stats = pool.get_stats_summary();
    assert_eq!(initial_stats.render_buffer_stats.active_count, 0);
    assert_eq!(initial_stats.render_buffer_stats.total_requests, 0);
    
    // Acquire buffers
    let _buffer1 = pool.acquire_render_buffer();
    let _buffer2 = pool.acquire_render_buffer();
    let _buffer3 = pool.acquire_render_buffer();
    
    let stats = pool.get_stats_summary();
    assert_eq!(stats.render_buffer_stats.active_count, 3);
    assert_eq!(stats.render_buffer_stats.total_requests, 3);
}

#[test]
fn test_buffer_pool_clear() {
    let pool = BufferPool::new();
    
    // Acquire some buffers
    {
        let _buffer1 = pool.acquire_render_buffer();
        let _buffer2 = pool.acquire_render_buffer();
    }
    
    // Clear the pool
    pool.clear_all();
    
    let stats = pool.get_stats_summary();
    assert_eq!(stats.render_buffer_stats.active_count, 0);
}

#[test]
fn test_thread_local_pool() {
    // Test from multiple threads
    let handles: Vec<_> = (0..5).map(|_| {
        thread::spawn(|| {
            // Each thread should have its own pool
            let pool = ThreadLocalPool::get();
            let _buffer = pool.acquire_render_buffer();
            
            // Verify the pool works
            let stats = pool.get_stats_summary();
            assert!(stats.render_buffer_stats.total_requests > 0);
        })
    }).collect();
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    // Clear all thread-local pools
    ThreadLocalPool::clear();
}

#[test]
fn test_memory_performance_metrics() {
    let mut metrics = MemoryPerformanceMetrics::new();
    
    // Initial state
    assert_eq!(metrics.total_allocations, 0);
    assert_eq!(metrics.peak_memory_usage, 0);
    
    // Simulate allocations
    metrics.record_allocation(1024);
    metrics.record_allocation(2048);
    metrics.record_allocation(512);
    
    assert_eq!(metrics.total_allocations, 3);
    assert_eq!(metrics.current_memory_usage, 1024 + 2048 + 512);
    assert_eq!(metrics.peak_memory_usage, 1024 + 2048 + 512);
    
    // Simulate deallocation
    metrics.record_deallocation(1024);
    assert_eq!(metrics.current_memory_usage, 2048 + 512);
    assert_eq!(metrics.peak_memory_usage, 1024 + 2048 + 512); // Peak remains
    
    // Test efficiency calculation
    let efficiency = metrics.memory_efficiency();
    assert!(efficiency >= 0.0 && efficiency <= 100.0);
}

#[test]
fn test_efficient_ast_builder() {
    let builder = EfficientAstBuilder::new();
    
    // Build a simple AST
    let ast = builder.build_document(vec![
        builder.build_heading(1, vec![builder.build_text("Title".to_string())]),
        builder.build_paragraph(vec![
            builder.build_text("Hello ".to_string()),
            builder.build_strong(vec![builder.build_text("world".to_string())]),
        ]),
    ]);
    
    // Verify structure
    if let lightning_md::AstNode::Document { children } = ast {
        assert_eq!(children.len(), 2);
        
        // Check heading
        if let lightning_md::AstNode::Heading { level, children: heading_children } = &children[0] {
            assert_eq!(*level, 1);
            assert_eq!(heading_children.len(), 1);
        } else {
            panic!("Expected heading");
        }
        
        // Check paragraph
        if let lightning_md::AstNode::Paragraph { children: para_children } = &children[1] {
            assert_eq!(para_children.len(), 2);
        } else {
            panic!("Expected paragraph");
        }
    } else {
        panic!("Expected document");
    }
}

#[test]
fn test_render_buffer_usage() {
    let pool = BufferPool::new();
    let mut buffer = pool.acquire_render_buffer();
    
    // Test buffer operations
    buffer.html.push_str("<h1>");
    buffer.html.push_str("Title");
    buffer.html.push_str("</h1>");
    
    assert_eq!(buffer.html, "<h1>Title</h1>");
    
    // Test clearing
    buffer.html.clear();
    assert!(buffer.html.is_empty());
    
    // Test capacity reservation
    buffer.html.reserve(1024);
    assert!(buffer.html.capacity() >= 1024);
}

#[test]
fn test_memory_optimization_with_lightningmd() {
    let lmd = LightningMD::new();
    
    // Get initial memory stats
    let initial_stats = lmd.get_memory_stats();
    assert_eq!(initial_stats.render_buffer_stats.active_count, 0);
    
    // Process some content using optimized rendering
    let content = "# Hello\n\nThis is **test** content.";
    let _result = lmd.to_html_optimized(content).unwrap();
    
    // Check memory metrics
    let metrics = lmd.get_memory_metrics();
    assert!(metrics.total_allocations > 0);
    
    // Process more content to test buffer reuse
    let content2 = "## Another heading\n\nMore *content* here.";
    let _result2 = lmd.to_html_optimized(content2).unwrap();
    
    let final_stats = lmd.get_memory_stats();
    assert!(final_stats.render_buffer_stats.hit_rate > 0.0);
}

#[test]
fn test_batch_processing_memory_efficiency() {
    let lmd = LightningMD::new();
    
    // Prepare batch data
    let files = vec![
        ("# Document 1\n\nContent 1", "doc1.md"),
        ("# Document 2\n\nContent 2", "doc2.md"),
        ("# Document 3\n\nContent 3", "doc3.md"),
        ("# Document 4\n\nContent 4", "doc4.md"),
        ("# Document 5\n\nContent 5", "doc5.md"),
    ];
    
    // Process batch
    let results = lmd.batch_convert_optimized(&files).unwrap();
    
    assert_eq!(results.len(), 5);
    for (i, result) in results.iter().enumerate() {
        assert!(result.contains(&format!("Document {}", i + 1)));
    }
    
    // Check memory efficiency
    let stats = lmd.get_memory_stats();
    assert!(stats.render_buffer_stats.hit_rate > 0.0);
    
    let metrics = lmd.get_memory_metrics();
    assert!(metrics.memory_efficiency() > 0.0);
}

#[test]
fn test_memory_efficiency_report() {
    let lmd = LightningMD::new();
    
    // Process some content to generate data
    for i in 0..10 {
        let content = format!("# Document {}\n\nContent for document {}.", i, i);
        let _result = lmd.to_html_optimized(&content).unwrap();
    }
    
    // Generate efficiency report
    let report = lmd.generate_memory_efficiency_report();
    
    assert!(report.overall_hit_rate >= 0.0);
    assert!(report.pool_efficiency >= 0.0);
    assert!(report.total_allocations > 0);
    assert!(!report.recommendations.is_empty());
    
    // Test report formatting
    let formatted = report.format_report();
    assert!(formatted.contains("Memory Efficiency Report"));
    assert!(formatted.contains("Overall hit rate"));
    assert!(formatted.contains("Recommendations"));
}

#[test]
fn test_memory_pool_stress() {
    let pool = BufferPool::new();
    
    // Stress test with many allocations
    let mut buffers = Vec::new();
    
    // Allocate many buffers
    for _ in 0..100 {
        buffers.push(pool.acquire_render_buffer());
    }
    
    let stats = pool.get_stats_summary();
    assert_eq!(stats.render_buffer_stats.active_count, 100);
    
    // Drop half the buffers
    buffers.truncate(50);
    
    // Allocate more - should reuse some
    for _ in 0..25 {
        buffers.push(pool.acquire_render_buffer());
    }
    
    let final_stats = pool.get_stats_summary();
    assert!(final_stats.render_buffer_stats.hit_rate > 0.0);
}

#[test]
fn test_concurrent_memory_access() {
    let lmd = Arc::new(LightningMD::new());
    let handles: Vec<_> = (0..10).map(|i| {
        let lmd_clone = Arc::clone(&lmd);
        thread::spawn(move || {
            let content = format!("# Thread {}\n\nContent from thread {}.", i, i);
            lmd_clone.to_html_optimized(&content).unwrap()
        })
    }).collect();
    
    let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    
    assert_eq!(results.len(), 10);
    for (i, result) in results.iter().enumerate() {
        assert!(result.contains(&format!("Thread {}", i)));
    }
    
    // Check that memory was managed correctly across threads
    let stats = lmd.get_memory_stats();
    assert!(stats.render_buffer_stats.total_requests >= 10);
}

#[test]
fn test_memory_leak_prevention() {
    let lmd = LightningMD::new();
    
    // Get initial memory usage
    let initial_metrics = lmd.get_memory_metrics();
    let initial_usage = initial_metrics.current_memory_usage;
    
    // Process many documents
    for i in 0..1000 {
        let content = format!("# Document {}\n\nThis is document {} content.", i, i);
        let _result = lmd.to_html_optimized(&content).unwrap();
        
        // Periodically check for memory leaks
        if i % 100 == 99 {
            let current_metrics = lmd.get_memory_metrics();
            let current_usage = current_metrics.current_memory_usage;
            
            // Memory shouldn't grow indefinitely
            let growth_ratio = current_usage as f64 / (initial_usage + 1) as f64;
            assert!(growth_ratio < 10.0, "Potential memory leak detected");
        }
    }
    
    // Clear pools and check final memory
    lmd.clear_memory_pools();
    
    let final_stats = lmd.get_memory_stats();
    assert_eq!(final_stats.render_buffer_stats.active_count, 0);
}

#[test]
fn test_memory_pool_efficiency_under_load() {
    let lmd = LightningMD::new();
    
    // Simulate high load
    let documents: Vec<_> = (0..1000).map(|i| {
        format!("# Document {}\n\n{}\n\n{}", 
                i, 
                "This is content. ".repeat(10),
                "More content here. ".repeat(5))
    }).collect();
    
    let start = std::time::Instant::now();
    
    // Process all documents
    for doc in &documents {
        let _result = lmd.to_html_optimized(doc).unwrap();
    }
    
    let duration = start.elapsed();
    
    // Check efficiency
    let stats = lmd.get_memory_stats();
    let metrics = lmd.get_memory_metrics();
    
    // Should have good hit rate under load
    assert!(stats.render_buffer_stats.hit_rate > 0.5);
    
    // Should have good memory efficiency
    assert!(metrics.memory_efficiency() > 30.0);
    
    // Should complete in reasonable time
    assert!(duration.as_secs() < 10);
    
    println!("Processed {} documents in {:?}", documents.len(), duration);
    println!("Hit rate: {:.2}%", stats.render_buffer_stats.hit_rate * 100.0);
    println!("Memory efficiency: {:.2}%", metrics.memory_efficiency());
}

#[test]
fn test_ast_builder_memory_efficiency() {
    let builder = EfficientAstBuilder::new();
    
    // Build many AST nodes
    let mut nodes = Vec::new();
    
    for i in 0..1000 {
        let node = builder.build_paragraph(vec![
            builder.build_text(format!("Text node {}", i)),
            builder.build_strong(vec![
                builder.build_text(format!("Strong text {}", i))
            ]),
        ]);
        nodes.push(node);
    }
    
    // Verify all nodes were created correctly
    assert_eq!(nodes.len(), 1000);
    
    for (i, node) in nodes.iter().enumerate() {
        if let lightning_md::AstNode::Paragraph { children } = node {
            assert_eq!(children.len(), 2);
            
            if let lightning_md::AstNode::Text { content } = &children[0] {
                assert_eq!(content, &format!("Text node {}", i));
            }
        }
    }
}

#[test]
fn test_memory_recommendations() {
    let lmd = LightningMD::new();
    
    // Process very little content (should suggest pool size increase)
    let _result = lmd.to_html_optimized("# Small").unwrap();
    
    let report = lmd.generate_memory_efficiency_report();
    
    // Should have recommendations
    assert!(!report.recommendations.is_empty());
    
    // Process more content to improve hit rate
    for i in 0..100 {
        let content = format!("# Document {}\n\nContent {}", i, i);
        let _result = lmd.to_html_optimized(&content).unwrap();
    }
    
    let improved_report = lmd.generate_memory_efficiency_report();
    
    // Hit rate should have improved
    assert!(improved_report.overall_hit_rate > report.overall_hit_rate);
}