use lightning_md::{Parser, ParserOptions, AstNode, LMDError};
use pulldown_cmark::Options;

#[test]
fn test_parser_creation() {
    // Test default parser
    let parser = Parser::new();
    assert_eq!(parser.options(), Options::empty());
    
    // Test parser with options
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    
    let parser = Parser::with_options(options);
    assert!(parser.options().contains(Options::ENABLE_TABLES));
    assert!(parser.options().contains(Options::ENABLE_FOOTNOTES));
}

#[test]
fn test_parser_options_conversion() {
    let parser_options = ParserOptions {
        tables: true,
        footnotes: true,
        strikethrough: true,
        tasklists: true,
        smart_punctuation: true,
        heading_attributes: false,
        math: true,
        html: false,
        ..Default::default()
    };
    
    let pulldown_options = parser_options.to_pulldown_options();
    assert!(pulldown_options.contains(Options::ENABLE_TABLES));
    assert!(pulldown_options.contains(Options::ENABLE_FOOTNOTES));
    assert!(pulldown_options.contains(Options::ENABLE_STRIKETHROUGH));
    assert!(pulldown_options.contains(Options::ENABLE_TASKLISTS));
    assert!(pulldown_options.contains(Options::ENABLE_SMART_PUNCTUATION));
    assert!(!pulldown_options.contains(Options::ENABLE_HEADING_ATTRIBUTES));
}

#[test]
fn test_parse_empty_input() {
    let parser = Parser::new();
    let ast = parser.parse("").unwrap();
    
    if let AstNode::Document { children } = ast {
        assert!(children.is_empty());
    } else {
        panic!("Expected Document node");
    }
}

#[test]
fn test_parse_simple_text() {
    let parser = Parser::new();
    let ast = parser.parse("Hello, world!").unwrap();
    
    if let AstNode::Document { children } = ast {
        assert_eq!(children.len(), 1);
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            assert_eq!(para_children.len(), 1);
            if let Some(AstNode::Text { content }) = para_children.first() {
                assert_eq!(content, "Hello, world!");
            }
        }
    }
}

#[test]
fn test_parse_headings() {
    let parser = Parser::new();
    let markdown = r#"
# H1
## H2
### H3
#### H4
##### H5
###### H6
"#;
    
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        let mut heading_levels = Vec::new();
        
        for child in &children {
            if let AstNode::Heading { level, .. } = child {
                heading_levels.push(*level);
            }
        }
        
        assert_eq!(heading_levels, vec![1, 2, 3, 4, 5, 6]);
    }
}

#[test]
fn test_parse_code_blocks() {
    let parser = Parser::new();
    
    // Test fenced code block with language
    let markdown = "```rust\nfn main() {}\n```";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::CodeBlock { language, content }) = children.first() {
            assert_eq!(language.as_deref(), Some("rust"));
            assert_eq!(content, "fn main() {}\n");
        } else {
            panic!("Expected CodeBlock");
        }
    }
    
    // Test fenced code block without language
    let markdown = "```\nplain text\n```";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::CodeBlock { language, content }) = children.first() {
            assert_eq!(language, &None);
            assert_eq!(content, "plain text\n");
        }
    }
}

#[test]
fn test_parse_inline_code() {
    let parser = Parser::new();
    let markdown = "This is `inline code` text.";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            let has_code = para_children.iter().any(|node| {
                matches!(node, AstNode::Code { content } if content == "inline code")
            });
            assert!(has_code);
        }
    }
}

#[test]
fn test_parse_emphasis_and_strong() {
    let parser = Parser::new();
    let markdown = "This is *italic* and **bold** and ***bold italic*** text.";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            let has_emphasis = para_children.iter().any(|node| {
                matches!(node, AstNode::Emphasis { .. })
            });
            let has_strong = para_children.iter().any(|node| {
                matches!(node, AstNode::Strong { .. })
            });
            
            assert!(has_emphasis);
            assert!(has_strong);
        }
    }
}

#[test]
fn test_parse_links() {
    let parser = Parser::new();
    
    // Test simple link
    let markdown = "[Link text](https://example.com)";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            if let Some(AstNode::Link { url, title, children: link_children }) = para_children.first() {
                assert_eq!(url, "https://example.com");
                assert_eq!(title, &None);
                assert_eq!(link_children.len(), 1);
            }
        }
    }
    
    // Test link with title
    let markdown = r#"[Link text](https://example.com "Title")"#;
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            if let Some(AstNode::Link { url, title, .. }) = para_children.first() {
                assert_eq!(url, "https://example.com");
                assert_eq!(title.as_deref(), Some("Title"));
            }
        }
    }
}

#[test]
fn test_parse_images() {
    let parser = Parser::new();
    
    let markdown = r#"![Alt text](image.png "Image title")"#;
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            if let Some(AstNode::Image { url, alt, title }) = para_children.first() {
                assert_eq!(url, "image.png");
                assert_eq!(alt, "Alt text");
                assert_eq!(title.as_deref(), Some("Image title"));
            }
        }
    }
}

#[test]
fn test_parse_lists() {
    let parser = Parser::new();
    
    // Test unordered list
    let markdown = "- Item 1\n- Item 2\n- Item 3";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::List { ordered, tight, start, children: list_children }) = children.first() {
            assert!(!ordered);
            assert!(tight);
            assert_eq!(start, &None);
            assert_eq!(list_children.len(), 3);
        }
    }
    
    // Test ordered list
    let markdown = "1. First\n2. Second\n3. Third";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::List { ordered, start, .. }) = children.first() {
            assert!(ordered);
            assert_eq!(start, &Some(1));
        }
    }
    
    // Test ordered list with custom start
    let markdown = "5. Fifth\n6. Sixth";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::List { ordered, start, .. }) = children.first() {
            assert!(ordered);
            assert_eq!(start, &Some(5));
        }
    }
}

#[test]
fn test_parse_blockquotes() {
    let parser = Parser::new();
    let markdown = "> This is a quote\n> with multiple lines\n>\n> And multiple paragraphs";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::BlockQuote { children: quote_children }) = children.first() {
            assert!(quote_children.len() >= 2); // At least 2 paragraphs
        }
    }
}

#[test]
fn test_parse_thematic_breaks() {
    let parser = Parser::new();
    let test_cases = vec![
        "---",
        "***",
        "___",
        "- - -",
        "* * *",
        "_ _ _",
    ];
    
    for markdown in test_cases {
        let ast = parser.parse(markdown).unwrap();
        
        if let AstNode::Document { children } = ast {
            assert!(children.iter().any(|node| matches!(node, AstNode::ThematicBreak)));
        }
    }
}

#[test]
fn test_parse_line_breaks() {
    let parser = Parser::new();
    
    // Hard line break (two spaces at end of line)
    let markdown = "Line 1  \nLine 2";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            let has_line_break = para_children.iter().any(|node| {
                matches!(node, AstNode::LineBreak)
            });
            assert!(has_line_break);
        }
    }
    
    // Soft line break (single newline)
    let markdown = "Line 1\nLine 2";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            let has_soft_break = para_children.iter().any(|node| {
                matches!(node, AstNode::SoftBreak)
            });
            assert!(has_soft_break);
        }
    }
}

#[test]
fn test_parse_tables() {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    let parser = Parser::with_options(options);
    
    let markdown = r#"
| Header 1 | Header 2 | Header 3 |
|----------|:--------:|---------:|
| Left     | Center   | Right    |
| A        | B        | C        |
"#;
    
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Table { alignments, children: table_children }) = children.first() {
            assert_eq!(alignments.len(), 3);
            // Table should have head and rows
            assert!(table_children.len() >= 2);
        }
    }
}

#[test]
fn test_parse_footnotes() {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_FOOTNOTES);
    let parser = Parser::with_options(options);
    
    let markdown = "Text[^1] with footnote[^2].\n\n[^1]: First note\n[^2]: Second note";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        // Count footnote references and definitions
        let mut ref_count = 0;
        let mut def_count = 0;
        
        for child in &children {
            match child {
                AstNode::FootnoteDefinition { .. } => def_count += 1,
                AstNode::Paragraph { children: para_children } => {
                    ref_count += para_children.iter().filter(|node| {
                        matches!(node, AstNode::FootnoteReference { .. })
                    }).count();
                }
                _ => {}
            }
        }
        
        assert_eq!(ref_count, 2);
        assert_eq!(def_count, 2);
    }
}

#[test]
fn test_parse_task_lists() {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TASKLISTS);
    let parser = Parser::with_options(options);
    
    let markdown = "- [x] Completed task\n- [ ] Incomplete task\n- Regular item";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::List { children: list_children, .. }) = children.first() {
            assert_eq!(list_children.len(), 3);
            
            // Check first item (completed)
            if let Some(AstNode::ListItem { children: item_children }) = list_children.get(0) {
                let has_checked_marker = item_children.iter().any(|node| {
                    matches!(node, AstNode::TaskListMarker { checked } if *checked)
                });
                assert!(has_checked_marker);
            }
            
            // Check second item (incomplete)
            if let Some(AstNode::ListItem { children: item_children }) = list_children.get(1) {
                let has_unchecked_marker = item_children.iter().any(|node| {
                    matches!(node, AstNode::TaskListMarker { checked } if !*checked)
                });
                assert!(has_unchecked_marker);
            }
        }
    }
}

#[test]
fn test_parse_strikethrough() {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);
    let parser = Parser::with_options(options);
    
    let markdown = "This is ~~strikethrough~~ text.";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            let has_strikethrough = para_children.iter().any(|node| {
                matches!(node, AstNode::Strikethrough { .. })
            });
            assert!(has_strikethrough);
        }
    }
}

#[test]
fn test_parse_smart_punctuation() {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_SMART_PUNCTUATION);
    let parser = Parser::with_options(options);
    
    let markdown = r#"This is "quoted" text... It's great---really!"#;
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            // Smart punctuation should convert quotes, apostrophes, ellipsis, and dashes
            let text_content: String = para_children.iter().filter_map(|node| {
                if let AstNode::Text { content } = node {
                    Some(content.clone())
                } else {
                    None
                }
            }).collect::<Vec<_>>().join("");
            
            // Check for smart quotes and punctuation
            assert!(text_content.contains('"') || text_content.contains('"'));
            assert!(text_content.contains('''));
            assert!(text_content.contains('…'));
            assert!(text_content.contains('—'));
        }
    }
}

#[test]
fn test_parse_html_blocks() {
    let parser = Parser::new();
    let markdown = r#"
<div class="container">
  <p>HTML content</p>
</div>

Regular paragraph
"#;
    
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        let has_html_block = children.iter().any(|node| {
            matches!(node, AstNode::HtmlBlock { .. })
        });
        let has_paragraph = children.iter().any(|node| {
            matches!(node, AstNode::Paragraph { .. })
        });
        
        assert!(has_html_block);
        assert!(has_paragraph);
    }
}

#[test]
fn test_parse_inline_html() {
    let parser = Parser::new();
    let markdown = "This has <em>inline HTML</em> and <code>tags</code>.";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            let html_count = para_children.iter().filter(|node| {
                matches!(node, AstNode::HtmlInline { .. })
            }).count();
            
            assert!(html_count >= 4); // <em>, </em>, <code>, </code>
        }
    }
}

#[test]
fn test_parse_edge_cases() {
    let parser = Parser::new();
    
    // Test empty headings
    let ast = parser.parse("# ").unwrap();
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Heading { children: heading_children, .. }) = children.first() {
            assert!(heading_children.is_empty());
        }
    }
    
    // Test deeply nested lists
    let markdown = "- Item\n  - Nested\n    - Deep\n      - Deeper";
    let ast = parser.parse(markdown).unwrap();
    assert!(matches!(ast, AstNode::Document { .. }));
    
    // Test mixed content
    let markdown = "**Bold *italic* text** and `code`";
    let ast = parser.parse(markdown).unwrap();
    assert!(matches!(ast, AstNode::Document { .. }));
}

#[test]
fn test_parse_unicode() {
    let parser = Parser::new();
    
    let markdown = "Unicode: 你好世界 🌍 café naïve Привет мир";
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            if let Some(AstNode::Text { content }) = para_children.first() {
                assert!(content.contains("你好世界"));
                assert!(content.contains("🌍"));
                assert!(content.contains("café"));
                assert!(content.contains("naïve"));
                assert!(content.contains("Привет мир"));
            }
        }
    }
}

#[test]
fn test_parse_escapes() {
    let parser = Parser::new();
    
    let markdown = r#"\*not italic\* \[not link\] \`not code\`"#;
    let ast = parser.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            // Should be plain text, not formatted
            let text_nodes = para_children.iter().filter(|node| {
                matches!(node, AstNode::Text { .. })
            }).count();
            
            assert!(text_nodes > 0);
            
            // Should not contain emphasis, links, or code
            let has_formatting = para_children.iter().any(|node| {
                matches!(node, AstNode::Emphasis { .. } | AstNode::Link { .. } | AstNode::Code { .. })
            });
            
            assert!(!has_formatting);
        }
    }
}