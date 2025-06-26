use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use lightning_md::{SIMDTextProcessor, EnhancedSIMDProcessor, HtmlRenderer, Renderer};
use lightning_md::ast::*;

/// HTMLエスケープのベンチマーク（拡張版含む）
fn bench_html_escape(c: &mut Criterion) {
    let simd_processor = SIMDTextProcessor::new();
    let fallback_processor = SIMDTextProcessor::with_fallback();
    let enhanced_processor = EnhancedSIMDProcessor::new();
    let enhanced_fallback = EnhancedSIMDProcessor::with_fallback();
    
    let inputs = vec![
        ("small", "Hello <world> & \"quotes\"".to_string()),
        ("medium", "Hello <world> & \"quotes\" ".repeat(100)),
        ("large", "Hello <world> & \"quotes\" ".repeat(1000)),
        ("xlarge", "Hello <world> & \"quotes\" ".repeat(10000)),
    ];
    
    let mut group = c.benchmark_group("html_escape");
    
    for (size, input) in inputs {
        group.throughput(Throughput::Bytes(input.len() as u64));
        
        group.bench_with_input(
            BenchmarkId::new("simd", size),
            &input,
            |b, input| {
                b.iter(|| simd_processor.escape_html(black_box(input)))
            }
        );
        
        group.bench_with_input(
            BenchmarkId::new("fallback", size),
            &input,
            |b, input| {
                b.iter(|| fallback_processor.escape_html(black_box(input)))
            }
        );
        
        group.bench_with_input(
            BenchmarkId::new("enhanced_simd", size),
            &input,
            |b, input| {
                b.iter(|| enhanced_processor.escape_html_fast(black_box(input)))
            }
        );
        
        group.bench_with_input(
            BenchmarkId::new("enhanced_fallback", size),
            &input,
            |b, input| {
                b.iter(|| enhanced_fallback.escape_html_fast(black_box(input)))
            }
        );
    }
    
    group.finish();
}

/// HTMLレンダラーのベンチマーク（SIMD vs 従来版）
fn bench_html_renderer(c: &mut Criterion) {
    let simd_renderer = HtmlRenderer::new().with_simd(true);
    let fallback_renderer = HtmlRenderer::new().with_simd(false);
    
    // テスト用AST作成
    let create_test_ast = |size: usize| -> AstNode {
        let text_nodes: Vec<AstNode> = (0..size)
            .map(|i| AstNode::Text { 
                content: format!("Hello <world> & \"test {}\"", i) 
            })
            .collect();
        
        AstNode::Document { 
            children: vec![
                AstNode::Paragraph { 
                    children: text_nodes 
                }
            ] 
        }
    };
    
    let test_cases = vec![
        ("small", create_test_ast(10)),
        ("medium", create_test_ast(100)),
        ("large", create_test_ast(1000)),
    ];
    
    let mut group = c.benchmark_group("html_renderer");
    
    for (size, ast) in test_cases {
        group.bench_with_input(
            BenchmarkId::new("simd", size),
            &ast,
            |b, ast| {
                b.iter(|| simd_renderer.render(black_box(ast)).unwrap())
            }
        );
        
        group.bench_with_input(
            BenchmarkId::new("fallback", size),
            &ast,
            |b, ast| {
                b.iter(|| fallback_renderer.render(black_box(ast)).unwrap())
            }
        );
    }
    
    group.finish();
}

/// Markdownパターン検索のベンチマーク
fn bench_pattern_search(c: &mut Criterion) {
    use lightning_md::MarkdownPattern;
    
    let simd_processor = SIMDTextProcessor::new();
    let fallback_processor = SIMDTextProcessor::with_fallback();
    
    let test_text = "This is **bold** text with _italic_ and `code` blocks. ".repeat(1000);
    
    let mut group = c.benchmark_group("pattern_search");
    group.throughput(Throughput::Bytes(test_text.len() as u64));
    
    group.bench_function("simd_bold", |b| {
        b.iter(|| {
            simd_processor.find_markdown_patterns(
                black_box(&test_text), 
                MarkdownPattern::Bold
            )
        })
    });
    
    group.bench_function("fallback_bold", |b| {
        b.iter(|| {
            fallback_processor.find_markdown_patterns(
                black_box(&test_text), 
                MarkdownPattern::Bold
            )
        })
    });
    
    group.finish();
}

/// 実世界のMarkdownファイルでのベンチマーク
fn bench_real_world_markdown(c: &mut Criterion) {
    let markdown_content = r#"
# Large Document Benchmark

This document contains **many** different _formatting_ elements to test performance.

## Section 1: Text with Special Characters

Here's some text with <HTML> tags that need to be escaped: `<script>alert('xss')</script>`

The following characters need escaping: & < > " '

## Section 2: Links and Images

[Link to example](https://example.com/path?param=value&other=123)
![Image alt text](https://example.com/image.png "Title with quotes")

## Section 3: Code Blocks

```javascript
function escapeHtml(text) {
    return text
        .replace(/&/g, "&amp;")
        .replace(/</g, "&lt;")
        .replace(/>/g, "&gt;")
        .replace(/"/g, "&quot;");
}
```

## Section 4: Tables

| Name | Age | City |
|------|-----|------|
| John | 25 | "New York" |
| Jane | 30 | "Los Angeles" |

## Section 5: Lists

1. First item with **bold** text
2. Second item with _italic_ text
3. Third item with `inline code`

- Unordered list
- With multiple items
- And special chars: <>&"
"#.repeat(50); // 大きなドキュメントをシミュレート
    
    let simd_processor = SIMDTextProcessor::new();
    let fallback_processor = SIMDTextProcessor::with_fallback();
    
    let mut group = c.benchmark_group("real_world_markdown");
    group.throughput(Throughput::Bytes(markdown_content.len() as u64));
    
    group.bench_function("simd_escape", |b| {
        b.iter(|| {
            simd_processor.escape_html(black_box(&markdown_content))
        })
    });
    
    group.bench_function("fallback_escape", |b| {
        b.iter(|| {
            fallback_processor.escape_html(black_box(&markdown_content))
        })
    });
    
    group.finish();
}

/// メモリ使用量のベンチマーク
fn bench_memory_efficiency(c: &mut Criterion) {
    let simd_processor = SIMDTextProcessor::new();
    
    // 大きなテキストでのメモリ効率をテスト
    let large_text = "Text with special chars: <>&\" ".repeat(10000);
    
    let mut group = c.benchmark_group("memory_efficiency");
    group.throughput(Throughput::Bytes(large_text.len() as u64));
    
    group.bench_function("large_text_escape", |b| {
        b.iter(|| {
            // メモリ使用量も考慮したベンチマーク
            let result = simd_processor.escape_html(black_box(&large_text));
            black_box(result);
        })
    });
    
    group.finish();
}

/// 拡張SIMD機能のベンチマーク
fn bench_enhanced_simd_features(c: &mut Criterion) {
    let enhanced_processor = EnhancedSIMDProcessor::new();
    let fallback_processor = EnhancedSIMDProcessor::with_fallback();
    
    // パターン検索ベンチマーク
    let text = "This **bold** text has _italic_ and `code` elements. ".repeat(1000);
    let patterns = &["**", "_", "`", "bold", "italic", "code"];
    
    let mut group = c.benchmark_group("enhanced_pattern_search");
    group.throughput(Throughput::Bytes(text.len() as u64));
    
    group.bench_function("enhanced_simd_multi_pattern", |b| {
        b.iter(|| {
            enhanced_processor.multi_pattern_search(black_box(&text), black_box(patterns))
        })
    });
    
    group.bench_function("fallback_multi_pattern", |b| {
        b.iter(|| {
            fallback_processor.multi_pattern_search(black_box(&text), black_box(patterns))
        })
    });
    
    group.finish();
    
    // 文字分類ベンチマーク
    let mixed_text = "Hello 世界! 123 <>&\"' \t\n".repeat(1000);
    
    let mut group = c.benchmark_group("char_classification");
    group.throughput(Throughput::Bytes(mixed_text.len() as u64));
    
    group.bench_function("enhanced_simd_classify", |b| {
        b.iter(|| {
            enhanced_processor.classify_chars_fast(black_box(&mixed_text))
        })
    });
    
    group.bench_function("fallback_classify", |b| {
        b.iter(|| {
            fallback_processor.classify_chars_fast(black_box(&mixed_text))
        })
    });
    
    group.finish();
    
    // 行末正規化ベンチマーク
    let line_ending_text = "Line 1\r\nLine 2\rLine 3\nLine 4\r\n".repeat(1000);
    
    let mut group = c.benchmark_group("line_ending_normalization");
    group.throughput(Throughput::Bytes(line_ending_text.len() as u64));
    
    group.bench_function("enhanced_simd_normalize", |b| {
        b.iter(|| {
            enhanced_processor.normalize_line_endings(black_box(&line_ending_text))
        })
    });
    
    group.bench_function("fallback_normalize", |b| {
        b.iter(|| {
            fallback_processor.normalize_line_endings(black_box(&line_ending_text))
        })
    });
    
    group.finish();
}

/// HTML レンダラーの拡張SIMD対応ベンチマーク
fn bench_enhanced_html_renderer(c: &mut Criterion) {
    let enhanced_renderer = HtmlRenderer::new().with_enhanced_simd(true);
    let simd_renderer = HtmlRenderer::new().with_enhanced_simd(false).with_simd(true);
    let fallback_renderer = HtmlRenderer::new().with_enhanced_simd(false).with_simd(false);
    
    // テスト用AST作成
    let create_complex_ast = |size: usize| -> AstNode {
        let text_nodes: Vec<AstNode> = (0..size)
            .map(|i| AstNode::Text { 
                content: format!("Complex text with <tags> & \"quotes\" and 'apostrophes' #{}", i) 
            })
            .collect();
        
        AstNode::Document { 
            children: vec![
                AstNode::Paragraph { 
                    children: text_nodes 
                }
            ] 
        }
    };
    
    let test_cases = vec![
        ("small", create_complex_ast(10)),
        ("medium", create_complex_ast(100)),
        ("large", create_complex_ast(1000)),
        ("xlarge", create_complex_ast(5000)),
    ];
    
    let mut group = c.benchmark_group("enhanced_html_renderer");
    
    for (size, ast) in test_cases {
        group.bench_with_input(
            BenchmarkId::new("enhanced_simd", size),
            &ast,
            |b, ast| {
                b.iter(|| enhanced_renderer.render(black_box(ast)).unwrap())
            }
        );
        
        group.bench_with_input(
            BenchmarkId::new("legacy_simd", size),
            &ast,
            |b, ast| {
                b.iter(|| simd_renderer.render(black_box(ast)).unwrap())
            }
        );
        
        group.bench_with_input(
            BenchmarkId::new("fallback", size),
            &ast,
            |b, ast| {
                b.iter(|| fallback_renderer.render(black_box(ast)).unwrap())
            }
        );
    }
    
    group.finish();
}

/// パフォーマンス回帰テスト
fn bench_performance_regression(c: &mut Criterion) {
    let enhanced_processor = EnhancedSIMDProcessor::new();
    
    // 実世界のMarkdownコンテンツのシミュレーション
    let realistic_content = r#"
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
"#.repeat(100);
    
    let mut group = c.benchmark_group("performance_regression");
    group.throughput(Throughput::Bytes(realistic_content.len() as u64));
    
    // HTMLエスケープ性能テスト
    group.bench_function("realistic_escape_performance", |b| {
        b.iter(|| {
            enhanced_processor.escape_html_fast(black_box(&realistic_content))
        })
    });
    
    // 全体的な処理性能テスト
    group.bench_function("comprehensive_processing", |b| {
        b.iter(|| {
            let escaped = enhanced_processor.escape_html_fast(black_box(&realistic_content));
            let normalized = enhanced_processor.normalize_line_endings(black_box(&escaped));
            let classified = enhanced_processor.classify_chars_fast(black_box(&normalized));
            let patterns = enhanced_processor.multi_pattern_search(black_box(&normalized), &["**", "_", "`"]);
            
            // すべての結果を使用して最適化による除去を防ぐ
            black_box((escaped.len(), normalized.len(), classified.ascii_count, patterns.len()))
        })
    });
    
    group.finish();
}

criterion_group!(
    benches,
    bench_html_escape,
    bench_html_renderer,
    bench_pattern_search,
    bench_real_world_markdown,
    bench_memory_efficiency,
    bench_enhanced_simd_features,
    bench_enhanced_html_renderer,
    bench_performance_regression
);

criterion_main!(benches);