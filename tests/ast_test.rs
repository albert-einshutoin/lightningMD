use lightning_md::{AstNode, NodeType, TableAlignment, Parser, LightningMD};

#[test]
fn test_ast_node_types() {
    // Test block node types
    assert_eq!(AstNode::Document { children: vec![] }.node_type(), NodeType::Block);
    assert_eq!(AstNode::Heading { level: 1, children: vec![] }.node_type(), NodeType::Block);
    assert_eq!(AstNode::Paragraph { children: vec![] }.node_type(), NodeType::Block);
    assert_eq!(AstNode::CodeBlock { language: None, content: String::new() }.node_type(), NodeType::Block);
    assert_eq!(AstNode::List { ordered: false, tight: true, start: None, children: vec![] }.node_type(), NodeType::Block);
    assert_eq!(AstNode::ListItem { children: vec![] }.node_type(), NodeType::Block);
    assert_eq!(AstNode::BlockQuote { children: vec![] }.node_type(), NodeType::Block);
    assert_eq!(AstNode::ThematicBreak.node_type(), NodeType::Block);
    assert_eq!(AstNode::Table { alignments: vec![], children: vec![] }.node_type(), NodeType::Block);
    assert_eq!(AstNode::HtmlBlock { content: String::new() }.node_type(), NodeType::Block);
    assert_eq!(AstNode::FootnoteDefinition { name: String::new(), children: vec![] }.node_type(), NodeType::Block);
    assert_eq!(AstNode::DisplayMath { content: String::new() }.node_type(), NodeType::Block);
    
    // Test inline node types
    assert_eq!(AstNode::Text { content: String::new() }.node_type(), NodeType::Inline);
    assert_eq!(AstNode::Strong { children: vec![] }.node_type(), NodeType::Inline);
    assert_eq!(AstNode::Emphasis { children: vec![] }.node_type(), NodeType::Inline);
    assert_eq!(AstNode::Code { content: String::new() }.node_type(), NodeType::Inline);
    assert_eq!(AstNode::Link { url: String::new(), title: None, children: vec![] }.node_type(), NodeType::Inline);
    assert_eq!(AstNode::Image { url: String::new(), alt: String::new(), title: None }.node_type(), NodeType::Inline);
    assert_eq!(AstNode::LineBreak.node_type(), NodeType::Inline);
    assert_eq!(AstNode::SoftBreak.node_type(), NodeType::Inline);
    assert_eq!(AstNode::HtmlInline { content: String::new() }.node_type(), NodeType::Inline);
    assert_eq!(AstNode::FootnoteReference { name: String::new() }.node_type(), NodeType::Inline);
    assert_eq!(AstNode::TaskListMarker { checked: false }.node_type(), NodeType::Inline);
    assert_eq!(AstNode::Strikethrough { children: vec![] }.node_type(), NodeType::Inline);
    assert_eq!(AstNode::InlineMath { content: String::new() }.node_type(), NodeType::Inline);
}

#[test]
fn test_ast_children_access() {
    // Test nodes with children
    let mut doc = AstNode::Document { children: vec![
        AstNode::Text { content: "hello".to_string() }
    ]};
    assert!(doc.children().is_some());
    assert_eq!(doc.children().unwrap().len(), 1);
    
    if let Some(children) = doc.children_mut() {
        children.push(AstNode::Text { content: "world".to_string() });
    }
    assert_eq!(doc.children().unwrap().len(), 2);
    
    // Test nodes without children
    let text = AstNode::Text { content: "test".to_string() };
    assert!(text.children().is_none());
    
    let code_block = AstNode::CodeBlock { language: Some("rust".to_string()), content: "fn main() {}".to_string() };
    assert!(code_block.children().is_none());
}

#[test]
fn test_table_alignment() {
    let alignments = vec![
        TableAlignment::None,
        TableAlignment::Left,
        TableAlignment::Center,
        TableAlignment::Right,
    ];
    
    // Test serialization/deserialization
    for align in &alignments {
        let serialized = serde_json::to_string(align).unwrap();
        let deserialized: TableAlignment = serde_json::from_str(&serialized).unwrap();
        assert_eq!(align, &deserialized);
    }
}

#[test]
fn test_ast_serialization() {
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
    
    // Test JSON serialization
    let json = serde_json::to_string_pretty(&ast).unwrap();
    assert!(json.contains("\"type\": \"Document\""));
    assert!(json.contains("\"type\": \"Heading\""));
    assert!(json.contains("\"level\": 1"));
    
    // Test deserialization
    let deserialized: AstNode = serde_json::from_str(&json).unwrap();
    assert_eq!(ast, deserialized);
}

#[test]
fn test_complex_ast_structure() {
    let lmd = LightningMD::new();
    let markdown = r#"
# Heading 1

## Heading 2

This is a paragraph with **bold** and *italic* text.

- List item 1
  - Nested item
- List item 2

1. Ordered item
2. Another item

> Blockquote with
> multiple lines

```rust
fn main() {
    println!("Hello");
}
```

| Col1 | Col2 |
|------|------|
| A    | B    |

[Link](https://example.com)
![Image](image.png "Title")

---

Footnote[^1]

[^1]: Footnote definition

Task list:
- [ ] Unchecked
- [x] Checked

~~Strikethrough~~

Math: $x = 1$ and $$y = 2$$
"#;
    
    let ast = lmd.parse(markdown).unwrap();
    
    // Verify document structure
    if let AstNode::Document { children } = ast {
        // Count different node types
        let mut heading_count = 0;
        let mut paragraph_count = 0;
        let mut list_count = 0;
        let mut blockquote_count = 0;
        let mut code_block_count = 0;
        let mut table_count = 0;
        let mut thematic_break_count = 0;
        let mut footnote_def_count = 0;
        
        for child in &children {
            match child {
                AstNode::Heading { .. } => heading_count += 1,
                AstNode::Paragraph { .. } => paragraph_count += 1,
                AstNode::List { .. } => list_count += 1,
                AstNode::BlockQuote { .. } => blockquote_count += 1,
                AstNode::CodeBlock { .. } => code_block_count += 1,
                AstNode::Table { .. } => table_count += 1,
                AstNode::ThematicBreak => thematic_break_count += 1,
                AstNode::FootnoteDefinition { .. } => footnote_def_count += 1,
                _ => {}
            }
        }
        
        assert_eq!(heading_count, 2);
        assert!(paragraph_count >= 2);
        assert_eq!(list_count, 2); // Unordered and ordered
        assert_eq!(blockquote_count, 1);
        assert_eq!(code_block_count, 1);
        assert_eq!(table_count, 1);
        assert_eq!(thematic_break_count, 1);
        assert_eq!(footnote_def_count, 1);
    } else {
        panic!("Expected Document node");
    }
}

#[test]
fn test_ast_node_equality() {
    let node1 = AstNode::Text { content: "hello".to_string() };
    let node2 = AstNode::Text { content: "hello".to_string() };
    let node3 = AstNode::Text { content: "world".to_string() };
    
    assert_eq!(node1, node2);
    assert_ne!(node1, node3);
    
    let link1 = AstNode::Link {
        url: "https://example.com".to_string(),
        title: Some("Title".to_string()),
        children: vec![AstNode::Text { content: "Link".to_string() }],
    };
    
    let link2 = AstNode::Link {
        url: "https://example.com".to_string(),
        title: Some("Title".to_string()),
        children: vec![AstNode::Text { content: "Link".to_string() }],
    };
    
    assert_eq!(link1, link2);
}

#[test]
fn test_all_ast_node_variants() {
    // Test that all AST node variants can be created and used
    let nodes = vec![
        AstNode::Document { children: vec![] },
        AstNode::Heading { level: 1, children: vec![] },
        AstNode::Paragraph { children: vec![] },
        AstNode::Text { content: "text".to_string() },
        AstNode::Strong { children: vec![] },
        AstNode::Emphasis { children: vec![] },
        AstNode::Code { content: "code".to_string() },
        AstNode::CodeBlock { language: Some("rust".to_string()), content: "fn main() {}".to_string() },
        AstNode::Link { url: "url".to_string(), title: None, children: vec![] },
        AstNode::Image { url: "url".to_string(), alt: "alt".to_string(), title: Some("title".to_string()) },
        AstNode::List { ordered: true, tight: false, start: Some(5), children: vec![] },
        AstNode::ListItem { children: vec![] },
        AstNode::BlockQuote { children: vec![] },
        AstNode::ThematicBreak,
        AstNode::LineBreak,
        AstNode::SoftBreak,
        AstNode::Table { alignments: vec![TableAlignment::Left], children: vec![] },
        AstNode::TableHead { children: vec![] },
        AstNode::TableRow { children: vec![] },
        AstNode::TableCell { children: vec![] },
        AstNode::HtmlBlock { content: "<div>".to_string() },
        AstNode::HtmlInline { content: "<span>".to_string() },
        AstNode::FootnoteReference { name: "1".to_string() },
        AstNode::FootnoteDefinition { name: "1".to_string(), children: vec![] },
        AstNode::TaskListMarker { checked: true },
        AstNode::Strikethrough { children: vec![] },
        AstNode::InlineMath { content: "x = 1".to_string() },
        AstNode::DisplayMath { content: "y = 2".to_string() },
    ];
    
    // Test each node can be serialized and deserialized
    for node in nodes {
        let json = serde_json::to_string(&node).unwrap();
        let deserialized: AstNode = serde_json::from_str(&json).unwrap();
        assert_eq!(node, deserialized);
    }
}

#[test]
fn test_nested_list_ast() {
    let lmd = LightningMD::new();
    let markdown = r#"
- Item 1
  - Nested 1.1
  - Nested 1.2
    - Deep nested
- Item 2
"#;
    
    let ast = lmd.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::List { ordered, children: list_children, .. }) = children.first() {
            assert!(!ordered);
            assert!(list_children.len() >= 2);
            
            // Check nested structure
            if let Some(AstNode::ListItem { children: item_children }) = list_children.first() {
                // Should contain text and nested list
                let has_nested_list = item_children.iter().any(|child| {
                    matches!(child, AstNode::List { .. })
                });
                assert!(has_nested_list);
            }
        }
    }
}

#[test]
fn test_footnote_ast() {
    let lmd = LightningMD::new();
    let markdown = "Text with footnote[^1]\n\n[^1]: Footnote content";
    
    let ast = lmd.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        // Should have paragraph with footnote reference and footnote definition
        let has_footnote_ref = children.iter().any(|node| {
            if let AstNode::Paragraph { children: para_children } = node {
                para_children.iter().any(|child| {
                    matches!(child, AstNode::FootnoteReference { .. })
                })
            } else {
                false
            }
        });
        
        let has_footnote_def = children.iter().any(|node| {
            matches!(node, AstNode::FootnoteDefinition { .. })
        });
        
        assert!(has_footnote_ref);
        assert!(has_footnote_def);
    }
}

#[test]
fn test_task_list_ast() {
    let lmd = LightningMD::new();
    let markdown = "- [ ] Unchecked task\n- [x] Checked task\n- Regular item";
    
    let ast = lmd.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::List { children: list_children, .. }) = children.first() {
            // Count task markers
            let mut checked_count = 0;
            let mut unchecked_count = 0;
            
            for item in list_children {
                if let AstNode::ListItem { children: item_children } = item {
                    for child in item_children {
                        if let AstNode::TaskListMarker { checked } = child {
                            if *checked {
                                checked_count += 1;
                            } else {
                                unchecked_count += 1;
                            }
                        }
                    }
                }
            }
            
            assert_eq!(checked_count, 1);
            assert_eq!(unchecked_count, 1);
        }
    }
}

#[test]
fn test_html_ast_nodes() {
    let lmd = LightningMD::new();
    let markdown = r#"
<div class="container">
Block HTML
</div>

Inline <span style="color: red">HTML</span> text.
"#;
    
    let ast = lmd.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        let has_html_block = children.iter().any(|node| {
            matches!(node, AstNode::HtmlBlock { .. })
        });
        
        let has_html_inline = children.iter().any(|node| {
            if let AstNode::Paragraph { children: para_children } = node {
                para_children.iter().any(|child| {
                    matches!(child, AstNode::HtmlInline { .. })
                })
            } else {
                false
            }
        });
        
        assert!(has_html_block);
        assert!(has_html_inline);
    }
}