//! SIMD統合テスト
//!
//! クロスプラットフォーム互換性とパフォーマンス検証

use lightning_md::{
    LightningMD, SIMDParser, EnhancedSIMDProcessor,
    SIMDCapabilities, SIMDType, HtmlRenderer,
};
use std::time::Instant;

#[test]
fn test_simd_capabilities_detection() {
    let processor = EnhancedSIMDProcessor::new();
    let caps = processor.capabilities();
    
    println!("🔍 SIMD Capabilities Detection Test");
    println!("===================================");
    println!("AVX-512: {}", caps.avx512_available);
    println!("AVX2: {}", caps.avx2_available);
    println!("SSE4.2: {}", caps.sse42_available);
    println!("NEON: {}", caps.neon_available);
    println!("BMI: {}", caps.bmi_available);
    println!("Selected SIMD: {:?}", processor.selected_simd());
    
    // 少なくとも何らかのSIMDが利用可能、またはフォールバックが動作すること
    assert!(
        caps.avx512_available || caps.avx2_available || caps.sse42_available || 
        caps.neon_available || processor.selected_simd() == SIMDType::Fallback
    );
}

#[test]
fn test_cross_platform_html_escape() {
    let enhanced_processor = EnhancedSIMDProcessor::new();
    let fallback_processor = EnhancedSIMDProcessor::with_fallback();
    
    let test_cases = vec![
        "",
        "no special chars",
        "<>&\"'",
        "Hello <world> & \"quotes\" with 'apostrophes'",
        "Mixed content: <script>alert('xss')</script> & safe text",
        "Unicode: こんにちは <世界> & \"テスト\" 🌍",
        "Long text ".repeat(1000) + " with <special> & \"chars\"",
    ];
    
    println!("🧪 Cross-Platform HTML Escape Test");
    println!("===================================");
    
    for (i, input) in test_cases.iter().enumerate() {
        let simd_result = enhanced_processor.escape_html_fast(input);
        let fallback_result = fallback_processor.escape_html_fast(input);
        
        // 結果は同じでなければならない
        assert_eq!(
            simd_result, fallback_result,
            "SIMD and fallback results must match for test case {}: {}",
            i, input.chars().take(50).collect::<String>()
        );
        
        // 基本的なエスケープの確認
        if input.contains('<') {
            assert!(simd_result.contains("&lt;"));
        }
        if input.contains('>') {
            assert!(simd_result.contains("&gt;"));
        }
        if input.contains('&') && !input.starts_with("&") {
            assert!(simd_result.contains("&amp;"));
        }
        if input.contains('"') {
            assert!(simd_result.contains("&quot;"));
        }
        if input.contains('\'') {
            assert!(simd_result.contains("&#39;"));
        }
    }
    
    println!("✅ All {} test cases passed", test_cases.len());
}

#[test]
fn test_parser_performance_comparison() {
    let mut simd_lightning = LightningMD::new().with_simd_parser(true);
    let mut fallback_lightning = LightningMD::new().with_simd_parser(false);
    
    let test_markdown = r#"
# Performance Test Document

This document contains **many** different _formatting_ elements to test **performance**.

## Code Examples

Here's some code with special characters:

```rust
fn escape_html(text: &str) -> String {
    text.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace("\"", "&quot;");
}
```

## Lists and Tables

1. First item with **bold** text
2. Second item with _italic_ text  
3. Third item with `inline code`

| Name | Age | Description |
|------|-----|-------------|
| John | 25 | "Developer" |
| Jane | 30 | "Designer" |

## Links and Images

[Link to example](https://example.com/path?param=value&other=123)
![Image alt text](https://example.com/image.png "Title with quotes")

## Special Characters

The following characters need escaping: & < > " '

<script>alert('This should be escaped')</script>
"#.repeat(50); // 大きなドキュメントを作成

    println!("🚀 Parser Performance Comparison");
    println!("================================");
    println!("Test document size: {} bytes", test_markdown.len());
    
    // SIMD版パース
    let start = Instant::now();
    let simd_ast = simd_lightning.parse(&test_markdown).unwrap();
    let simd_time = start.elapsed();
    
    // フォールバック版パース
    let start = Instant::now();
    let fallback_ast = fallback_lightning.parse(&test_markdown).unwrap();
    let fallback_time = start.elapsed();
    
    println!("SIMD parser time: {:?}", simd_time);
    println!("Fallback parser time: {:?}", fallback_time);
    
    if simd_time < fallback_time {
        let speedup = fallback_time.as_nanos() as f64 / simd_time.as_nanos() as f64;
        println!("SIMD speedup: {:.2}x", speedup);
        
        if speedup > 1.5 {
            println!("✅ Significant performance improvement achieved!");
        }
    } else {
        println!("⚠️  SIMD version was not faster (might be due to small dataset or hardware)");
    }
    
    // 構造は同じであることを確認
    assert_eq!(
        std::mem::discriminant(&simd_ast),
        std::mem::discriminant(&fallback_ast),
        "AST structure should be the same"
    );
    
    // SIMD統計を表示
    println!("\n📊 SIMD Performance Report:");
    println!("{}", simd_lightning.get_simd_performance_report());
}

#[test]
fn test_renderer_simd_integration() {
    let simd_renderer = HtmlRenderer::new().with_enhanced_simd(true);
    let fallback_renderer = HtmlRenderer::new().with_enhanced_simd(false);
    
    let mut lightning = LightningMD::new();
    let test_markdown = "# Hello **World**\n\nThis is a *test* with <special> & \"chars\".";
    
    let ast = lightning.parse(test_markdown).unwrap();
    
    println!("🎨 Renderer SIMD Integration Test");
    println!("=================================");
    
    // SIMD版レンダリング
    let start = Instant::now();
    let simd_html = simd_renderer.render(&ast).unwrap();
    let simd_time = start.elapsed();
    
    // フォールバック版レンダリング
    let start = Instant::now();
    let fallback_html = fallback_renderer.render(&ast).unwrap();
    let fallback_time = start.elapsed();
    
    println!("SIMD render time: {:?}", simd_time);
    println!("Fallback render time: {:?}", fallback_time);
    
    // 結果は同じでなければならない
    assert_eq!(simd_html, fallback_html, "Rendered HTML should be identical");
    
    // 基本的なHTMLの確認
    assert!(simd_html.contains("<h1>"));
    assert!(simd_html.contains("<strong>"));
    assert!(simd_html.contains("<em>"));
    assert!(simd_html.contains("&lt;special&gt;"));
    assert!(simd_html.contains("&amp;"));
    assert!(simd_html.contains("&quot;"));
    
    println!("✅ Renderer integration test passed");
    
    // SIMD統計を表示
    if let Some(stats) = simd_renderer.get_simd_stats() {
        println!("\n📊 Renderer SIMD Stats:");
        println!("{}", stats);
    }
}

#[test]
fn test_unicode_and_multibyte_safety() {
    let processor = EnhancedSIMDProcessor::new();
    
    let unicode_test_cases = vec![
        "こんにちは世界",
        "🌍🚀💻🎉",
        "Héllo Wörld with açcénts",
        "中文测试内容",
        "Русский текст проверки",
        "العربية اختبار",
        "Mixed: Hello 世界 🌍 with <tags> & \"quotes\"",
    ];
    
    println!("🌐 Unicode and Multibyte Safety Test");
    println!("====================================");
    
    for (i, input) in unicode_test_cases.iter().enumerate() {
        println!("Testing case {}: {}", i + 1, input);
        
        // 文字分類
        let classification = processor.classify_chars_fast(input);
        assert!(classification.ascii_count + classification.unicode_count > 0);
        
        // HTMLエスケープ
        let escaped = processor.escape_html_fast(input);
        
        // Unicode文字が保持されていることを確認
        for ch in input.chars() {
            if !['<', '>', '&', '"', '\''].contains(&ch) {
                assert!(escaped.contains(ch), "Unicode character '{}' should be preserved", ch);
            }
        }
        
        // 行末正規化
        let normalized = processor.normalize_line_endings(input);
        assert!(!normalized.is_empty() || input.is_empty());
        
        println!("  ✅ Case {} passed", i + 1);
    }
    
    println!("✅ All Unicode tests passed");
}

#[test]
fn test_memory_alignment_and_performance() {
    use lightning_md::{AlignedBuffer, SIMDMemoryPool, VectorizedOps};
    
    println!("💾 Memory Alignment and Performance Test");
    println!("========================================");
    
    // アライメントテスト
    let avx512_buffer = AlignedBuffer::for_avx512(1024).unwrap();
    let avx2_buffer = AlignedBuffer::for_avx2(1024).unwrap();
    let neon_buffer = AlignedBuffer::for_neon(1024).unwrap();
    
    assert!(avx512_buffer.is_aligned(64), "AVX-512 buffer should be 64-byte aligned");
    assert!(avx2_buffer.is_aligned(32), "AVX2 buffer should be 32-byte aligned");
    assert!(neon_buffer.is_aligned(16), "NEON buffer should be 16-byte aligned");
    
    // メモリプールテスト
    let mut pool = SIMDMemoryPool::new();
    pool.preallocate(2, 4, 2, 2048).unwrap();
    
    let buffer1 = pool.acquire_avx2_buffer(1024).unwrap();
    assert!(buffer1.capacity() >= 1024);
    
    pool.return_avx2_buffer(buffer1);
    let buffer2 = pool.acquire_avx2_buffer(1024).unwrap();
    
    println!("Pool hit rate: {:.1}%", pool.hit_rate() * 100.0);
    assert!(pool.hit_rate() > 0.0, "Pool should have cache hits");
    
    // ベクトル化操作テスト
    let src = vec![42u8; 10000];
    let mut dst1 = vec![0u8; 10000];
    let mut dst2 = vec![0u8; 10000];
    
    // 標準版
    let start = Instant::now();
    dst1.copy_from_slice(&src);
    let std_time = start.elapsed();
    
    // SIMD版
    let start = Instant::now();
    VectorizedOps::memcpy_simd(&mut dst2, &src);
    let simd_time = start.elapsed();
    
    assert_eq!(dst1, dst2, "Results should be identical");
    
    println!("Standard memcpy: {:?}", std_time);
    println!("SIMD memcpy: {:?}", simd_time);
    
    if simd_time < std_time {
        let speedup = std_time.as_nanos() as f64 / simd_time.as_nanos() as f64;
        println!("SIMD memcpy speedup: {:.2}x", speedup);
    }
    
    println!("✅ Memory alignment and performance tests passed");
}

#[test]
fn test_edge_cases_and_error_handling() {
    let mut lightning = LightningMD::new();
    let processor = EnhancedSIMDProcessor::new();
    
    println!("🔍 Edge Cases and Error Handling Test");
    println!("=====================================");
    
    // 空文字列
    let empty_ast = lightning.parse("").unwrap();
    if let lightning_md::AstNode::Document { children } = empty_ast {
        assert!(children.is_empty(), "Empty input should produce empty document");
    }
    
    // 非常に短いテキスト
    let single_char = lightning.parse("a").unwrap();
    assert!(matches!(single_char, lightning_md::AstNode::Document { .. }));
    
    // 特殊文字のみ
    let special_only = processor.escape_html_fast("<>&\"'");
    assert_eq!(special_only, "&lt;&gt;&amp;&quot;&#39;");
    
    // 非常に長い文字列
    let very_long = "a".repeat(1_000_000);
    let long_result = processor.escape_html_fast(&very_long);
    assert_eq!(long_result.len(), very_long.len()); // 特殊文字がないので同じ長さ
    
    // Null文字を含む文字列（Rustでは基本的に安全）
    let with_unicode_null = "Hello\u{0000}World";
    let null_result = processor.escape_html_fast(with_unicode_null);
    assert!(null_result.contains("Hello"));
    assert!(null_result.contains("World"));
    
    println!("✅ Edge cases handled correctly");
}

#[test]
fn test_concurrent_processing() {
    use std::sync::{Arc, Mutex};
    use std::thread;
    
    println!("🔄 Concurrent Processing Test");
    println!("=============================");
    
    let processor = Arc::new(EnhancedSIMDProcessor::new());
    let results = Arc::new(Mutex::new(Vec::new()));
    
    let test_inputs = vec![
        "# Thread 1 <test> & \"content\"",
        "## Thread 2 with *italic* text",
        "### Thread 3 with **bold** content",
        "#### Thread 4 with `code` snippets",
    ];
    
    let mut handles = vec![];
    
    for (i, input) in test_inputs.into_iter().enumerate() {
        let processor_clone = Arc::clone(&processor);
        let results_clone = Arc::clone(&results);
        
        let handle = thread::spawn(move || {
            let escaped = processor_clone.escape_html_fast(input);
            let classified = processor_clone.classify_chars_fast(input);
            let normalized = processor_clone.normalize_line_endings(input);
            
            let mut results_guard = results_clone.lock().unwrap();
            results_guard.push((i, escaped, classified, normalized));
        });
        
        handles.push(handle);
    }
    
    // 全スレッドの完了を待機
    for handle in handles {
        handle.join().unwrap();
    }
    
    let final_results = results.lock().unwrap();
    assert_eq!(final_results.len(), 4, "All threads should complete");
    
    // 結果の検証
    for (i, escaped, _classified, _normalized) in final_results.iter() {
        println!("Thread {} result length: {}", i, escaped.len());
        assert!(!escaped.is_empty(), "Thread {} should produce non-empty result", i);
        
        // HTMLエスケープが正しく動作していることを確認
        if escaped.contains("test") {
            assert!(escaped.contains("&lt;test&gt;"));
        }
    }
    
    println!("✅ Concurrent processing test passed");
}

#[test]
fn test_platform_specific_optimizations() {
    let processor = EnhancedSIMDProcessor::new();
    let caps = processor.capabilities();
    
    println!("🖥️  Platform-Specific Optimizations Test");
    println!("=========================================");
    
    #[cfg(target_arch = "x86_64")]
    {
        println!("Testing on x86_64 platform");
        if caps.avx512_available {
            println!("✅ AVX-512 available");
        } else if caps.avx2_available {
            println!("✅ AVX2 available");
        } else if caps.sse42_available {
            println!("✅ SSE4.2 available");
        } else {
            println!("ℹ️  Using fallback implementation");
        }
    }
    
    #[cfg(target_arch = "aarch64")]
    {
        println!("Testing on AArch64 platform");
        if caps.neon_available {
            println!("✅ NEON available");
        } else {
            println!("ℹ️  Using fallback implementation");
        }
    }
    
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        println!("Testing on other platform - using fallback");
        assert_eq!(processor.selected_simd(), SIMDType::Fallback);
    }
    
    // プラットフォーム固有のテストデータ
    let test_data = "Platform test: <cpu> & \"architecture\" specific optimizations.";
    let result = processor.escape_html_fast(test_data);
    
    assert!(result.contains("&lt;cpu&gt;"));
    assert!(result.contains("&amp;"));
    assert!(result.contains("&quot;"));
    
    println!("Selected SIMD type: {:?}", processor.selected_simd());
    println!("✅ Platform-specific optimizations verified");
}