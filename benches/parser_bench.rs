use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use lightning_md::LightningMD;
use std::fs;

fn create_test_content(size: usize) -> String {
    let base_content = r#"# Test Document

This is a **comprehensive** test document for *performance* benchmarking.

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

    // Repeat the content to reach the desired size
    let mut content = String::new();
    while content.len() < size {
        content.push_str(base_content);
        content.push('\n');
    }
    
    content.truncate(size);
    content
}

fn bench_parsing(c: &mut Criterion) {
    let lmd = LightningMD::new();
    
    let sizes = [1_000, 10_000, 100_000];
    
    let mut group = c.benchmark_group("parsing");
    
    for size in sizes.iter() {
        let content = create_test_content(*size);
        
        group.bench_with_input(
            BenchmarkId::new("parse_to_ast", size),
            &content,
            |b, content| {
                b.iter(|| {
                    let _ast = lmd.parse(black_box(content)).unwrap();
                });
            },
        );
        
        group.bench_with_input(
            BenchmarkId::new("parse_to_html", size),
            &content,
            |b, content| {
                b.iter(|| {
                    let _html = lmd.to_html(black_box(content)).unwrap();
                });
            },
        );
        
        group.bench_with_input(
            BenchmarkId::new("parse_to_json", size),
            &content,
            |b, content| {
                b.iter(|| {
                    let _json = lmd.to_json(black_box(content)).unwrap();
                });
            },
        );
    }
    
    group.finish();
}

fn bench_real_file(c: &mut Criterion) {
    // Try to read the sample file if it exists
    if let Ok(content) = fs::read_to_string("tests/fixtures/sample.md") {
        let lmd = LightningMD::new();
        
        let mut group = c.benchmark_group("real_file");
        
        group.bench_function("sample_md_to_html", |b| {
            b.iter(|| {
                let _html = lmd.to_html(black_box(&content)).unwrap();
            });
        });
        
        group.bench_function("sample_md_to_json", |b| {
            b.iter(|| {
                let _json = lmd.to_json(black_box(&content)).unwrap();
            });
        });
        
        group.finish();
    }
}

fn bench_rendering_only(c: &mut Criterion) {
    let lmd = LightningMD::new();
    let content = create_test_content(50_000);
    let ast = lmd.parse(&content).unwrap();
    
    let mut group = c.benchmark_group("rendering");
    
    group.bench_function("ast_to_html", |b| {
        b.iter(|| {
            use lightning_md::{HtmlRenderer, Renderer};
            let renderer = HtmlRenderer::new();
            let _html = renderer.render(black_box(&ast)).unwrap();
        });
    });
    
    group.bench_function("ast_to_json", |b| {
        b.iter(|| {
            use lightning_md::{JsonRenderer, Renderer};
            let renderer = JsonRenderer::new();
            let _json = renderer.render(black_box(&ast)).unwrap();
        });
    });
    
    group.finish();
}

fn bench_different_content_types(c: &mut Criterion) {
    let lmd = LightningMD::new();
    
    let content_types = vec![
        ("text_heavy", "# Title\n\n".to_string() + &"Lorem ipsum dolor sit amet, consectetur adipiscing elit. ".repeat(1000)),
        ("list_heavy", (0..500).map(|i| format!("- Item {}\n", i)).collect::<String>()),
        ("code_heavy", (0..100).map(|i| format!("```rust\nfn func_{}() {{\n    println!(\"test\");\n}}\n```\n\n", i)).collect::<String>()),
        ("table_heavy", "| Col1 | Col2 | Col3 |\n|------|------|------|\n".to_string() + &(0..200).map(|i| format!("| Data{} | Data{} | Data{} |\n", i, i+1, i+2)).collect::<String>()),
    ];
    
    let mut group = c.benchmark_group("content_types");
    
    for (name, content) in content_types {
        group.bench_with_input(
            BenchmarkId::new("to_html", name),
            &content,
            |b, content| {
                b.iter(|| {
                    let _html = lmd.to_html(black_box(content)).unwrap();
                });
            },
        );
    }
    
    group.finish();
}

criterion_group!(
    benches,
    bench_parsing,
    bench_real_file,
    bench_rendering_only,
    bench_different_content_types
);
criterion_main!(benches);