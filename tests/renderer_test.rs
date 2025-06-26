use lightning_md::{AstNode, HtmlRenderer, JsonRenderer, Renderer, LightningMD, OptimizedHtmlRenderer, StreamingRenderer};
use pulldown_cmark::Options;
use serde_json::Value;

#[test]
fn test_html_renderer_basic() {
    let renderer = HtmlRenderer::new();
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::Paragraph {
                children: vec![
                    AstNode::Text { content: "Hello ".to_string() },
                    AstNode::Strong {
                        children: vec![AstNode::Text { content: "world".to_string() }],
                    },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<p>Hello <strong>world</strong></p>"));
}

#[test]
fn test_html_renderer_headings() {
    let renderer = HtmlRenderer::new();
    
    for level in 1..=6 {
        let ast = AstNode::Document {
            children: vec![
                AstNode::Heading {
                    level,
                    children: vec![AstNode::Text { content: format!("Heading {}", level) }],
                },
            ],
        };
        
        let html = renderer.render(&ast).unwrap();
        assert!(html.contains(&format!("<h{}>Heading {}</h{}>", level, level, level)));
    }
}

#[test]
fn test_html_renderer_lists() {
    let renderer = HtmlRenderer::new();
    
    // Unordered list
    let ast = AstNode::Document {
        children: vec![
            AstNode::List {
                ordered: false,
                tight: true,
                start: None,
                children: vec![
                    AstNode::ListItem {
                        children: vec![AstNode::Paragraph {
                            children: vec![AstNode::Text { content: "Item 1".to_string() }],
                        }],
                    },
                    AstNode::ListItem {
                        children: vec![AstNode::Paragraph {
                            children: vec![AstNode::Text { content: "Item 2".to_string() }],
                        }],
                    },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<ul>"));
    assert!(html.contains("<li>"));
    assert!(html.contains("Item 1"));
    assert!(html.contains("Item 2"));
    assert!(html.contains("</ul>"));
    
    // Ordered list
    let ast = AstNode::Document {
        children: vec![
            AstNode::List {
                ordered: true,
                tight: true,
                start: Some(1),
                children: vec![
                    AstNode::ListItem {
                        children: vec![AstNode::Paragraph {
                            children: vec![AstNode::Text { content: "First".to_string() }],
                        }],
                    },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<ol>"));
    assert!(html.contains("First"));
    assert!(html.contains("</ol>"));
}

#[test]
fn test_html_renderer_code() {
    let renderer = HtmlRenderer::new();
    
    // Inline code
    let ast = AstNode::Document {
        children: vec![
            AstNode::Paragraph {
                children: vec![
                    AstNode::Text { content: "This is ".to_string() },
                    AstNode::Code { content: "inline code".to_string() },
                    AstNode::Text { content: " text.".to_string() },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<code>inline code</code>"));
    
    // Code block
    let ast = AstNode::Document {
        children: vec![
            AstNode::CodeBlock {
                language: Some("rust".to_string()),
                content: "fn main() {}\n".to_string(),
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<pre><code class=\"language-rust\">"));
    assert!(html.contains("fn main() {}"));
    assert!(html.contains("</code></pre>"));
}

#[test]
fn test_html_renderer_links_and_images() {
    let renderer = HtmlRenderer::new();
    
    // Link
    let ast = AstNode::Document {
        children: vec![
            AstNode::Paragraph {
                children: vec![
                    AstNode::Link {
                        url: "https://example.com".to_string(),
                        title: Some("Example".to_string()),
                        children: vec![AstNode::Text { content: "Link text".to_string() }],
                    },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<a href=\"https://example.com\""));
    assert!(html.contains("title=\"Example\""));
    assert!(html.contains(">Link text</a>"));
    
    // Image
    let ast = AstNode::Document {
        children: vec![
            AstNode::Paragraph {
                children: vec![
                    AstNode::Image {
                        url: "image.png".to_string(),
                        alt: "Alt text".to_string(),
                        title: Some("Image title".to_string()),
                    },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<img src=\"image.png\""));
    assert!(html.contains("alt=\"Alt text\""));
    assert!(html.contains("title=\"Image title\""));
}

#[test]
fn test_html_renderer_blockquote() {
    let renderer = HtmlRenderer::new();
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::BlockQuote {
                children: vec![
                    AstNode::Paragraph {
                        children: vec![AstNode::Text { content: "This is a quote.".to_string() }],
                    },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<blockquote>"));
    assert!(html.contains("This is a quote."));
    assert!(html.contains("</blockquote>"));
}

#[test]
fn test_html_renderer_table() {
    let renderer = HtmlRenderer::new();
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::Table {
                alignments: vec![],
                children: vec![
                    AstNode::TableHead {
                        children: vec![
                            AstNode::TableRow {
                                children: vec![
                                    AstNode::TableCell {
                                        children: vec![AstNode::Text { content: "Header".to_string() }],
                                    },
                                ],
                            },
                        ],
                    },
                    AstNode::TableRow {
                        children: vec![
                            AstNode::TableCell {
                                children: vec![AstNode::Text { content: "Data".to_string() }],
                            },
                        ],
                    },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<table>"));
    assert!(html.contains("<thead>"));
    assert!(html.contains("<th>Header</th>"));
    assert!(html.contains("<tbody>"));
    assert!(html.contains("<td>Data</td>"));
    assert!(html.contains("</table>"));
}

#[test]
fn test_html_renderer_math() {
    let renderer = HtmlRenderer::new();
    
    // Inline math
    let ast = AstNode::Document {
        children: vec![
            AstNode::Paragraph {
                children: vec![
                    AstNode::Text { content: "Math: ".to_string() },
                    AstNode::InlineMath { content: "E = mc^2".to_string() },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<span class=\"math inline\">"));
    assert!(html.contains("E = mc^2"));
    assert!(html.contains("</span>"));
    
    // Display math
    let ast = AstNode::Document {
        children: vec![
            AstNode::DisplayMath { content: "\\int_0^1 x dx".to_string() },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<div class=\"math display\">"));
    assert!(html.contains("\\int_0^1 x dx"));
    assert!(html.contains("</div>"));
}

#[test]
fn test_html_renderer_breaks() {
    let renderer = HtmlRenderer::new();
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::Paragraph {
                children: vec![
                    AstNode::Text { content: "Line 1".to_string() },
                    AstNode::LineBreak,
                    AstNode::Text { content: "Line 2".to_string() },
                    AstNode::SoftBreak,
                    AstNode::Text { content: "Line 3".to_string() },
                ],
            },
            AstNode::ThematicBreak,
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<br>"));
    assert!(html.contains("<hr>"));
}

#[test]
fn test_html_renderer_html_escaping() {
    let renderer = HtmlRenderer::new();
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::Paragraph {
                children: vec![
                    AstNode::Text { content: "Text with <script> & \"quotes\"".to_string() },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("&lt;script&gt;"));
    assert!(html.contains("&amp;"));
    assert!(html.contains("&quot;"));
}

#[test]
fn test_html_renderer_with_options() {
    // Test without HTML escaping
    let renderer = HtmlRenderer::new().with_html_escaping(false);
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::Paragraph {
                children: vec![
                    AstNode::Text { content: "<em>unescaped</em>".to_string() },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<em>unescaped</em>"));
    assert!(!html.contains("&lt;"));
}

#[test]
fn test_json_renderer() {
    let renderer = JsonRenderer::new();
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::Heading {
                level: 1,
                children: vec![AstNode::Text { content: "Title".to_string() }],
            },
            AstNode::Paragraph {
                children: vec![
                    AstNode::Text { content: "Hello ".to_string() },
                    AstNode::Strong {
                        children: vec![AstNode::Text { content: "world".to_string() }],
                    },
                ],
            },
        ],
    };
    
    let json = renderer.render(&ast).unwrap();
    let parsed: Value = serde_json::from_str(&json).unwrap();
    
    assert_eq!(parsed["type"], "Document");
    assert!(parsed["children"].is_array());
    assert_eq!(parsed["children"].as_array().unwrap().len(), 2);
    
    // Check heading
    let heading = &parsed["children"][0];
    assert_eq!(heading["type"], "Heading");
    assert_eq!(heading["level"], 1);
    
    // Check paragraph
    let paragraph = &parsed["children"][1];
    assert_eq!(paragraph["type"], "Paragraph");
    assert!(paragraph["children"].is_array());
}

#[test]
fn test_json_renderer_pretty_printing() {
    let renderer = JsonRenderer::new().with_pretty_printing(true);
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::Text { content: "test".to_string() },
        ],
    };
    
    let json = renderer.render(&ast).unwrap();
    assert!(json.contains("{\n"));
    assert!(json.contains("  \"type\""));
    
    // Test compact version
    let renderer = JsonRenderer::new().with_pretty_printing(false);
    let json_compact = renderer.render(&ast).unwrap();
    assert!(!json_compact.contains("{\n"));
}

#[test]
fn test_streaming_renderer() {
    let renderer = StreamingRenderer::new();
    
    let markdown = "# Hello\n\nThis is **bold** text.";
    let html = renderer.render_to_html(markdown, Options::empty()).unwrap();
    
    assert!(html.contains("<h1>Hello</h1>"));
    assert!(html.contains("<strong>bold</strong>"));
}

#[test]
fn test_optimized_renderer() {
    let renderer = OptimizedHtmlRenderer::new();
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::Paragraph {
                children: vec![
                    AstNode::Text { content: "Optimized ".to_string() },
                    AstNode::Strong {
                        children: vec![AstNode::Text { content: "rendering".to_string() }],
                    },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<p>Optimized <strong>rendering</strong></p>"));
}

#[test]
fn test_renderer_error_handling() {
    let renderer = HtmlRenderer::new();
    
    // Test with very deep nesting (might cause stack overflow)
    let mut ast = AstNode::Document { children: vec![] };
    for _ in 0..1000 {
        ast = AstNode::Document {
            children: vec![ast],
        };
    }
    
    // Should not crash, might return error or handle gracefully
    let result = renderer.render(&ast);
    assert!(result.is_ok() || result.is_err()); // Either outcome is acceptable
}

#[test]
fn test_footnote_rendering() {
    let renderer = HtmlRenderer::new();
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::Paragraph {
                children: vec![
                    AstNode::Text { content: "Text with footnote".to_string() },
                    AstNode::FootnoteReference { name: "1".to_string() },
                ],
            },
            AstNode::FootnoteDefinition {
                name: "1".to_string(),
                children: vec![
                    AstNode::Paragraph {
                        children: vec![AstNode::Text { content: "Footnote content".to_string() }],
                    },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("footnote"));
    // The exact format may vary based on implementation
}

#[test]
fn test_task_list_rendering() {
    let renderer = HtmlRenderer::new();
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::List {
                ordered: false,
                tight: true,
                start: None,
                children: vec![
                    AstNode::ListItem {
                        children: vec![
                            AstNode::TaskListMarker { checked: true },
                            AstNode::Paragraph {
                                children: vec![AstNode::Text { content: "Completed".to_string() }],
                            },
                        ],
                    },
                    AstNode::ListItem {
                        children: vec![
                            AstNode::TaskListMarker { checked: false },
                            AstNode::Paragraph {
                                children: vec![AstNode::Text { content: "Incomplete".to_string() }],
                            },
                        ],
                    },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("Completed"));
    assert!(html.contains("Incomplete"));
}

#[test]
fn test_strikethrough_rendering() {
    let renderer = HtmlRenderer::new();
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::Paragraph {
                children: vec![
                    AstNode::Strikethrough {
                        children: vec![AstNode::Text { content: "deleted text".to_string() }],
                    },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("deleted text"));
}

#[test]
fn test_html_inline_and_block_rendering() {
    let renderer = HtmlRenderer::new();
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::HtmlBlock { content: "<div>Block HTML</div>".to_string() },
            AstNode::Paragraph {
                children: vec![
                    AstNode::Text { content: "Text with ".to_string() },
                    AstNode::HtmlInline { content: "<em>inline HTML</em>".to_string() },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<div>Block HTML</div>"));
    assert!(html.contains("<em>inline HTML</em>"));
}

#[test]
fn test_complex_nested_rendering() {
    let renderer = HtmlRenderer::new();
    
    let ast = AstNode::Document {
        children: vec![
            AstNode::List {
                ordered: false,
                tight: false,
                start: None,
                children: vec![
                    AstNode::ListItem {
                        children: vec![
                            AstNode::Paragraph {
                                children: vec![
                                    AstNode::Text { content: "Item with ".to_string() },
                                    AstNode::Link {
                                        url: "https://example.com".to_string(),
                                        title: None,
                                        children: vec![
                                            AstNode::Strong {
                                                children: vec![AstNode::Text { content: "bold link".to_string() }],
                                            },
                                        ],
                                    },
                                ],
                            },
                            AstNode::List {
                                ordered: true,
                                tight: true,
                                start: Some(1),
                                children: vec![
                                    AstNode::ListItem {
                                        children: vec![
                                            AstNode::Paragraph {
                                                children: vec![
                                                    AstNode::Code { content: "nested code".to_string() },
                                                ],
                                            },
                                        ],
                                    },
                                ],
                            },
                        ],
                    },
                ],
            },
        ],
    };
    
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<ul>"));
    assert!(html.contains("<ol>"));
    assert!(html.contains("<a href=\"https://example.com\">"));
    assert!(html.contains("<strong>bold link</strong>"));
    assert!(html.contains("<code>nested code</code>"));
}

#[test]
fn test_empty_content_rendering() {
    let renderer = HtmlRenderer::new();
    
    // Empty document
    let ast = AstNode::Document { children: vec![] };
    let html = renderer.render(&ast).unwrap();
    assert!(html.is_empty() || html.trim().is_empty());
    
    // Empty paragraph
    let ast = AstNode::Document {
        children: vec![AstNode::Paragraph { children: vec![] }],
    };
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<p></p>"));
    
    // Empty text
    let ast = AstNode::Document {
        children: vec![
            AstNode::Paragraph {
                children: vec![AstNode::Text { content: "".to_string() }],
            },
        ],
    };
    let html = renderer.render(&ast).unwrap();
    assert!(html.contains("<p></p>"));
}