use lightning_md::{LightningMD, StreamingRenderer, OptimizedHtmlRenderer, HtmlRenderer, Renderer};
use pulldown_cmark::Options;
use std::time::Instant;
use std::fs;

mod common;
use common::*;

const SAMPLE_MARKDOWN: &str = r#"
# Performance Test Document

This document tests **rendering performance** with various elements.

## Lists and Code

Here's a list:
- Item 1 with `inline code`
- Item 2 with [link](https://example.com)
- Item 3 with **bold** text

```rust
fn example() {
    println!("Hello, world!");
}
```

## Table

| Column 1 | Column 2 | Column 3 |
|----------|----------|----------|
| Data 1   | Data 2   | Data 3   |

> This is a blockquote with some text.
"#;

#[test]
fn test_streaming_vs_ast_performance() {
    let lmd = LightningMD::new();
    let _streaming_renderer = StreamingRenderer::new();
    let optimized_renderer = OptimizedHtmlRenderer::new();
    let basic_renderer = HtmlRenderer::new();
    
    // Warm up
    for _ in 0..WARMUP_ITERATIONS {
        let _ = lmd.to_html(SAMPLE_MARKDOWN).unwrap();
        let _ = lmd.to_html_with_ast(SAMPLE_MARKDOWN).unwrap();
    }
    
    // Test streaming renderer
    let start = Instant::now();
    for _ in 0..1000 {
        let _ = lmd.to_html(SAMPLE_MARKDOWN).unwrap();
    }
    let streaming_time = start.elapsed();
    
    // Test AST-based renderer (optimized)
    let start = Instant::now();
    for _ in 0..1000 {
        let ast = lmd.parse(SAMPLE_MARKDOWN).unwrap();
        let _ = optimized_renderer.render(&ast).unwrap();
    }
    let optimized_ast_time = start.elapsed();
    
    // Test AST-based renderer (basic)
    let start = Instant::now();
    for _ in 0..1000 {
        let ast = lmd.parse(SAMPLE_MARKDOWN).unwrap();
        let _ = basic_renderer.render(&ast).unwrap();
    }
    let basic_ast_time = start.elapsed();
    
    // Test full AST path
    let start = Instant::now();
    for _ in 0..1000 {
        let _ = lmd.to_html_with_ast(SAMPLE_MARKDOWN).unwrap();
    }
    let full_ast_time = start.elapsed();
    
    println!("Performance comparison (1000 iterations):");
    println!("Streaming:       {:?} ({:.2}x baseline)", streaming_time, 1.0);
    println!("Optimized AST:   {:?} ({:.2}x baseline)", optimized_ast_time, optimized_ast_time.as_nanos() as f64 / streaming_time.as_nanos() as f64);
    println!("Basic AST:       {:?} ({:.2}x baseline)", basic_ast_time, basic_ast_time.as_nanos() as f64 / streaming_time.as_nanos() as f64);
    println!("Full AST:        {:?} ({:.2}x baseline)", full_ast_time, full_ast_time.as_nanos() as f64 / streaming_time.as_nanos() as f64);
    
    // Streaming should be fastest
    assert!(streaming_time < full_ast_time, "Streaming should be faster than full AST");
    assert!(optimized_ast_time < basic_ast_time, "Optimized renderer should be faster than basic");
}

#[test]
fn test_large_document_performance() {
    // Create a large document
    let mut large_markdown = String::with_capacity(100_000);
    for i in 0..1000 {
        large_markdown.push_str(&format!("## Section {}\n\n", i));
        large_markdown.push_str("This is a paragraph with **bold** text and `inline code`. ");
        large_markdown.push_str("It also contains [a link](https://example.com) and some *italic* text.\n\n");
        
        if i % 10 == 0 {
            large_markdown.push_str("```rust\n");
            large_markdown.push_str("fn example() {\n");
            large_markdown.push_str("    println!(\"Hello, world!\");\n");
            large_markdown.push_str("}\n```\n\n");
        }
    }
    
    let lmd = LightningMD::new();
    let _streaming_renderer = StreamingRenderer::new();
    
    // Test streaming performance on large document
    let start = Instant::now();
    let html_streaming = lmd.to_html(&large_markdown).unwrap();
    let streaming_time = start.elapsed();
    
    // Test AST performance on large document
    let start = Instant::now();
    let html_ast = lmd.to_html_with_ast(&large_markdown).unwrap();
    let ast_time = start.elapsed();
    
    println!("Large document performance:");
    println!("Input size: {} bytes", large_markdown.len());
    println!("Streaming: {:?} ({:.2} MB/s)", streaming_time, 
             large_markdown.len() as f64 / streaming_time.as_secs_f64() / 1_000_000.0);
    println!("AST:       {:?} ({:.2} MB/s)", ast_time,
             large_markdown.len() as f64 / ast_time.as_secs_f64() / 1_000_000.0);
    
    // Results should be equivalent
    assert_eq!(html_streaming.len(), html_ast.len(), "Output lengths should match");
    
    // Streaming should be significantly faster
    let speedup = ast_time.as_nanos() as f64 / streaming_time.as_nanos() as f64;
    println!("Speedup: {:.2}x", speedup);
    assert!(speedup > MIN_STREAMING_SPEEDUP, "Streaming should be at least {:.1}x faster, got {:.2}x", MIN_STREAMING_SPEEDUP, speedup);
}

#[test]
fn test_escaping_performance() {
    // Document with lots of characters that need escaping
    let escape_heavy = r#"
# Test & Performance <script>alert("xss")</script>

This document has lots of "quotes" and 'apostrophes' and <tags> that need escaping.

```html
<div class="test" data-value="hello & goodbye">
    <p>Content with "quotes" and 'apostrophes'</p>
    <script>alert('xss attempt');</script>
</div>
```

## More Content

Every paragraph has <tags> and "quotes" and 'apostrophes' and & ampersands.
"#.repeat(ESCAPE_TEST_REPEAT);
    
    let streaming_renderer = StreamingRenderer::new();
    let optimized_renderer = OptimizedHtmlRenderer::new();
    let basic_renderer = HtmlRenderer::new();
    let lmd = LightningMD::new();
    
    // Test streaming escaping
    let start = Instant::now();
    for _ in 0..PERF_TEST_ITERATIONS {
        let _ = streaming_renderer.render_to_html(&escape_heavy, Options::all()).unwrap();
    }
    let streaming_time = start.elapsed();
    
    // Test optimized AST escaping
    let start = Instant::now();
    for _ in 0..PERF_TEST_ITERATIONS {
        let ast = lmd.parse(&escape_heavy).unwrap();
        let _ = optimized_renderer.render(&ast).unwrap();
    }
    let optimized_time = start.elapsed();
    
    // Test basic AST escaping
    let start = Instant::now();
    for _ in 0..PERF_TEST_ITERATIONS {
        let ast = lmd.parse(&escape_heavy).unwrap();
        let _ = basic_renderer.render(&ast).unwrap();
    }
    let basic_time = start.elapsed();
    
    println!("Escaping performance (100 iterations):");
    println!("Streaming:  {:?}", streaming_time);
    println!("Optimized:  {:?} ({:.2}x vs streaming)", optimized_time, optimized_time.as_nanos() as f64 / streaming_time.as_nanos() as f64);
    println!("Basic:      {:?} ({:.2}x vs streaming)", basic_time, basic_time.as_nanos() as f64 / streaming_time.as_nanos() as f64);
    
    // Optimized should be faster than basic
    assert!(optimized_time < basic_time, "Optimized renderer should be faster than basic for escaping");
}

#[test]
fn test_memory_usage_estimation() {
    // This test helps estimate memory usage patterns
    let small_doc = "# Hello\n\nWorld!";
    let medium_doc = fs::read_to_string(fixture_path_str(MEDIUM_MD)).unwrap();
    let large_doc = fs::read_to_string(fixture_path_str(LARGE_MD)).unwrap();
    
    let lmd = LightningMD::new();
    
    for (name, doc) in [("small", small_doc), ("medium", &medium_doc), ("large", &large_doc)] {
        // Test memory efficiency by comparing input vs output sizes
        let html_streaming = lmd.to_html(doc).unwrap();
        let html_ast = lmd.to_html_with_ast(doc).unwrap();
        let json_ast = lmd.to_json(doc).unwrap();
        
        let input_size = doc.len();
        let html_size = html_streaming.len();
        let json_size = json_ast.len();
        
        println!("{} document memory usage:", name);
        println!("  Input:     {} bytes", input_size);
        println!("  HTML:      {} bytes ({:.1}x)", html_size, html_size as f64 / input_size as f64);
        println!("  JSON AST:  {} bytes ({:.1}x)", json_size, json_size as f64 / input_size as f64);
        
        // Verify outputs are identical
        assert_eq!(html_streaming, html_ast, "Streaming and AST HTML should be identical");
    }
}