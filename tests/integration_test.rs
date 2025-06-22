use lightning_md::{LightningMD, HtmlRenderer, JsonRenderer, Renderer};

mod common;
use common::*;

#[test]
fn test_basic_markdown_to_html() {
    let lmd = LightningMD::new();
    let markdown = "# Hello World\n\nThis is **bold** and *italic* text.";
    let html = lmd.to_html(markdown).unwrap();
    
    assert!(html.contains(HTML_H1_PATTERN));
    assert!(html.contains("Hello World"));
    assert!(html.contains(EXPECTED_BOLD_TAG));
    assert!(html.contains(EXPECTED_ITALIC_TAG));
}

#[test]
fn test_code_blocks() {
    let lmd = LightningMD::new();
    let markdown = "```rust\nfn main() {\n    println!(\"Hello\");\n}\n```";
    let html = lmd.to_html(markdown).unwrap();
    
    assert!(html.contains("<pre><code class=\"language-rust\">"));
    assert!(html.contains("fn main()"));
}

#[test]
fn test_lists() {
    let lmd = LightningMD::new();
    let markdown = "- Item 1\n- Item 2\n  - Nested item\n\n1. Ordered item\n2. Another ordered item";
    let html = lmd.to_html(markdown).unwrap();
    
    assert!(html.contains("<ul>"));
    assert!(html.contains("<ol>"));
    assert!(html.contains("<li>Item 1</li>"));
    assert!(html.contains("<li>Ordered item</li>"));
}

#[test]
fn test_links_and_images() {
    let lmd = LightningMD::new();
    let markdown = "[Link](https://example.com) and ![Image](image.png \"Alt text\")";
    let html = lmd.to_html(markdown).unwrap();
    
    println!("Actual HTML output: {}", html);
    assert!(html.contains("<a href=\"https://example.com\">Link</a>"));
    // Check that image has both alt and title attributes (order may vary)
    assert!(html.contains("<img src=\"image.png\""));
    assert!(html.contains("alt=\"Image\""));
    assert!(html.contains("title=\"Alt text\""));
}

#[test]
fn test_tables() {
    let lmd = LightningMD::new();
    let markdown = "| Header 1 | Header 2 |\n|----------|----------|\n| Cell 1   | Cell 2   |";
    let html = lmd.to_html(markdown).unwrap();
    
    assert!(html.contains("<table>"));
    assert!(html.contains("<thead>"));
    assert!(html.contains("<th>"));
    assert!(html.contains("<td>"));
}

#[test]
fn test_blockquotes() {
    let lmd = LightningMD::new();
    let markdown = "> This is a blockquote\n> with multiple lines";
    let html = lmd.to_html(markdown).unwrap();
    
    assert!(html.contains("<blockquote>"));
}

#[test]
fn test_html_escaping() {
    let lmd = LightningMD::new();
    let markdown = "This has <script>alert('xss')</script> in it.";
    let html = lmd.to_html(markdown).unwrap();
    
    assert!(html.contains("&lt;script&gt;"));
    assert!(html.contains("&lt;/script&gt;"));
    assert!(!html.contains("<script>"));
}

#[test]
fn test_json_output() {
    let lmd = LightningMD::new();
    let markdown = "# Test\n\nParagraph with **bold** text.";
    let json = lmd.to_json(markdown).unwrap();
    
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed["type"], "Document");
    assert!(parsed["children"].is_array());
}

#[test]
fn test_empty_input() {
    let lmd = LightningMD::new();
    let html = lmd.to_html("").unwrap();
    assert!(html.is_empty()); // Empty input should produce empty output
    
    let json = lmd.to_json("").unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed["type"], "Document");
}

#[test]
fn test_complex_nested_structure() {
    let lmd = LightningMD::new();
    let markdown = r#"
# Main Title

## Subtitle

Here's a paragraph with [a link](https://example.com) and some **bold** text.

### Code Example

```javascript
function hello() {
    console.log("Hello, world!");
}
```

### List Example

- First item
  - Nested item with *emphasis*
  - Another nested item
- Second item

> This is a blockquote
> that spans multiple lines
>
> And has multiple paragraphs.

| Column 1 | Column 2 | Column 3 |
|----------|----------|----------|
| Data 1   | Data 2   | Data 3   |
| More     | Data     | Here     |
"#;

    let html = lmd.to_html(markdown).unwrap();
    
    // Check that all elements are present
    assert!(html.contains("<h1>Main Title</h1>"));
    assert!(html.contains("<h2>Subtitle</h2>"));
    assert!(html.contains("<h3>Code Example</h3>"));
    assert!(html.contains("<pre><code class=\"language-javascript\">"));
    assert!(html.contains("<ul>"));
    assert!(html.contains("<blockquote>"));
    assert!(html.contains("<table>"));
    
    // Test JSON output for the same content
    let json = lmd.to_json(markdown).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed["type"], "Document");
    assert!(parsed["children"].as_array().unwrap().len() > 5);
}

#[test]
fn test_renderer_with_options() {
    let lmd = LightningMD::new();
    let ast = lmd.parse("Test with <script>alert('xss')</script>").unwrap();
    
    // Test with HTML escaping (default)
    let html_renderer = HtmlRenderer::new();
    let html_escaped = html_renderer.render(&ast).unwrap();
    println!("HTML escaped output: {}", html_escaped);
    assert!(html_escaped.contains("&lt;script&gt;"));
    
    // Test without HTML escaping
    let html_renderer_no_escape = HtmlRenderer::new().with_html_escaping(false);
    let html_unescaped = html_renderer_no_escape.render(&ast).unwrap();
    assert!(html_unescaped.contains("<script>"));
    
    // Test JSON renderer
    let json_renderer = JsonRenderer::new().with_pretty_printing(true);
    let json_pretty = json_renderer.render(&ast).unwrap();
    assert!(json_pretty.contains("{\n"));
    
    let json_renderer_compact = JsonRenderer::new();
    let json_compact = json_renderer_compact.render(&ast).unwrap();
    assert!(!json_compact.contains("{\n"));
}

#[test]
fn test_special_characters() {
    let lmd = LightningMD::new();
    
    // Test unicode characters
    let markdown = "# 日本語タイトル\n\n**太字** と *斜体* のテスト。\n\n- リスト項目 １\n- リスト項目 ２";
    let html = lmd.to_html(markdown).unwrap();
    assert!(html.contains("日本語タイトル"));
    assert!(html.contains("太字"));
    
    // Test special markdown characters
    let markdown = "\\*Not bold\\* and \\`not code\\`";
    let html = lmd.to_html(markdown).unwrap();
    assert!(html.contains("*Not bold*"));
    assert!(html.contains("`not code`"));
    assert!(!html.contains("<strong>"));
    assert!(!html.contains("<code>"));
}