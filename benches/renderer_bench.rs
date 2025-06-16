use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use lightning_md::{LightningMD, HtmlRenderer, JsonRenderer, Renderer};

fn create_complex_ast() -> lightning_md::AstNode {
    use lightning_md::ast::*;
    
    AstNode::Document {
        children: vec![
            AstNode::Heading {
                level: 1,
                children: vec![AstNode::Text {
                    content: "Performance Test Document".to_string(),
                }],
            },
            AstNode::Paragraph {
                children: vec![
                    AstNode::Text {
                        content: "This document tests ".to_string(),
                    },
                    AstNode::Strong {
                        children: vec![AstNode::Text {
                            content: "rendering performance".to_string(),
                        }],
                    },
                    AstNode::Text {
                        content: " with various elements.".to_string(),
                    },
                ],
            },
            AstNode::List {
                ordered: false,
                tight: true,
                start: None,
                children: (0..50).map(|i| {
                    AstNode::ListItem {
                        children: vec![
                            AstNode::Paragraph {
                                children: vec![
                                    AstNode::Text {
                                        content: format!("List item {} with ", i),
                                    },
                                    AstNode::Code {
                                        content: "inline code".to_string(),
                                    },
                                    AstNode::Text {
                                        content: " and ".to_string(),
                                    },
                                    AstNode::Link {
                                        url: "https://example.com".to_string(),
                                        title: None,
                                        children: vec![AstNode::Text {
                                            content: "a link".to_string(),
                                        }],
                                    },
                                ],
                            }
                        ],
                    }
                }).collect(),
            },
            AstNode::CodeBlock {
                language: Some("rust".to_string()),
                content: r#"fn main() {
    println!("Hello, world!");
    for i in 0..100 {
        println!("Iteration: {}", i);
    }
}"#.to_string(),
            },
            AstNode::Table {
                alignments: vec![
                    TableAlignment::Left,
                    TableAlignment::Center,
                    TableAlignment::Right,
                ],
                children: vec![
                    AstNode::TableHead {
                        children: vec![AstNode::TableRow {
                            children: vec![
                                AstNode::TableCell {
                                    children: vec![AstNode::Text {
                                        content: "Column 1".to_string(),
                                    }],
                                },
                                AstNode::TableCell {
                                    children: vec![AstNode::Text {
                                        content: "Column 2".to_string(),
                                    }],
                                },
                                AstNode::TableCell {
                                    children: vec![AstNode::Text {
                                        content: "Column 3".to_string(),
                                    }],
                                },
                            ],
                        }],
                    },
                    // Add 100 table rows
                    ...(0..100).map(|i| {
                        AstNode::TableRow {
                            children: vec![
                                AstNode::TableCell {
                                    children: vec![AstNode::Text {
                                        content: format!("Data {}", i),
                                    }],
                                },
                                AstNode::TableCell {
                                    children: vec![AstNode::Text {
                                        content: format!("Value {}", i * 2),
                                    }],
                                },
                                AstNode::TableCell {
                                    children: vec![AstNode::Text {
                                        content: format!("Result {}", i * 3),
                                    }],
                                },
                            ],
                        }
                    }).collect::<Vec<_>>()
                ],
            },
            AstNode::BlockQuote {
                children: vec![
                    AstNode::Paragraph {
                        children: vec![AstNode::Text {
                            content: "This is a blockquote with nested formatting: ".to_string(),
                        }],
                    },
                    AstNode::List {
                        ordered: true,
                        tight: false,
                        start: Some(1),
                        children: (1..=20).map(|i| {
                            AstNode::ListItem {
                                children: vec![AstNode::Paragraph {
                                    children: vec![
                                        AstNode::Emphasis {
                                            children: vec![AstNode::Text {
                                                content: format!("Quoted item {}", i),
                                            }],
                                        },
                                    ],
                                }],
                            }
                        }).collect(),
                    },
                ],
            },
        ],
    }
}

fn bench_html_rendering(c: &mut Criterion) {
    let ast = create_complex_ast();
    
    let mut group = c.benchmark_group("html_rendering");
    
    group.bench_function("html_with_escaping", |b| {
        let renderer = HtmlRenderer::new().with_html_escaping(true);
        b.iter(|| {
            let _html = renderer.render(black_box(&ast)).unwrap();
        });
    });
    
    group.bench_function("html_without_escaping", |b| {
        let renderer = HtmlRenderer::new().with_html_escaping(false);
        b.iter(|| {
            let _html = renderer.render(black_box(&ast)).unwrap();
        });
    });
    
    group.finish();
}

fn bench_json_rendering(c: &mut Criterion) {
    let ast = create_complex_ast();
    
    let mut group = c.benchmark_group("json_rendering");
    
    group.bench_function("json_compact", |b| {
        let renderer = JsonRenderer::new().with_pretty_printing(false);
        b.iter(|| {
            let _json = renderer.render(black_box(&ast)).unwrap();
        });
    });
    
    group.bench_function("json_pretty", |b| {
        let renderer = JsonRenderer::new().with_pretty_printing(true);
        b.iter(|| {
            let _json = renderer.render(black_box(&ast)).unwrap();
        });
    });
    
    group.finish();
}

fn bench_ast_sizes(c: &mut Criterion) {
    let html_renderer = HtmlRenderer::new();
    let json_renderer = JsonRenderer::new();
    
    let sizes = [10, 100, 1000];
    
    let mut group = c.benchmark_group("ast_sizes");
    
    for size in sizes.iter() {
        // Create AST with varying number of elements
        let ast = {
            use lightning_md::ast::*;
            AstNode::Document {
                children: (0..*size).map(|i| {
                    AstNode::Paragraph {
                        children: vec![
                            AstNode::Text {
                                content: format!("Paragraph {} with ", i),
                            },
                            AstNode::Strong {
                                children: vec![AstNode::Text {
                                    content: "bold text".to_string(),
                                }],
                            },
                            AstNode::Text {
                                content: " and some more content.".to_string(),
                            },
                        ],
                    }
                }).collect(),
            }
        };
        
        group.bench_with_input(
            BenchmarkId::new("html_render", size),
            &ast,
            |b, ast| {
                b.iter(|| {
                    let _html = html_renderer.render(black_box(ast)).unwrap();
                });
            },
        );
        
        group.bench_with_input(
            BenchmarkId::new("json_render", size),
            &ast,
            |b, ast| {
                b.iter(|| {
                    let _json = json_renderer.render(black_box(ast)).unwrap();
                });
            },
        );
    }
    
    group.finish();
}

fn bench_specific_elements(c: &mut Criterion) {
    use lightning_md::ast::*;
    
    let html_renderer = HtmlRenderer::new();
    
    let test_cases = vec![
        ("simple_text", AstNode::Text { content: "Hello, world!".to_string() }),
        ("complex_list", AstNode::List {
            ordered: false,
            tight: true,
            start: None,
            children: (0..100).map(|i| {
                AstNode::ListItem {
                    children: vec![AstNode::Paragraph {
                        children: vec![AstNode::Text {
                            content: format!("Item {}", i),
                        }],
                    }],
                }
            }).collect(),
        }),
        ("large_table", AstNode::Table {
            alignments: vec![TableAlignment::Left; 5],
            children: (0..50).map(|i| {
                AstNode::TableRow {
                    children: (0..5).map(|j| {
                        AstNode::TableCell {
                            children: vec![AstNode::Text {
                                content: format!("Cell {},{}",  i, j),
                            }],
                        }
                    }).collect(),
                }
            }).collect(),
        }),
        ("code_block", AstNode::CodeBlock {
            language: Some("rust".to_string()),
            content: "fn main() {\n".to_string() + &"    println!(\"Hello\");\n".repeat(100) + "}",
        }),
    ];
    
    let mut group = c.benchmark_group("specific_elements");
    
    for (name, ast) in test_cases {
        group.bench_with_input(
            BenchmarkId::new("render", name),
            &ast,
            |b, ast| {
                b.iter(|| {
                    let _html = html_renderer.render(black_box(ast)).unwrap();
                });
            },
        );
    }
    
    group.finish();
}

criterion_group!(
    benches,
    bench_html_rendering,
    bench_json_rendering,
    bench_ast_sizes,
    bench_specific_elements
);
criterion_main!(benches);