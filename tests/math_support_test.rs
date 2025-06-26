use lightning_md::{LightningMD, AstNode};

#[test]
fn test_inline_math_basic() {
    let lmd = LightningMD::new();
    
    // Test basic inline math
    let markdown = "This is $E = mc^2$ inline math.";
    let result = lmd.to_html(markdown).unwrap();
    
    assert!(result.contains("<span class=\"math inline\">"));
    assert!(result.contains("E = mc^2"));
    assert!(result.contains("</span>"));
}

#[test]
fn test_display_math_basic() {
    let lmd = LightningMD::new();
    
    // Test basic display math
    let markdown = "This is display math:\n\n$$\\int_0^1 x^2 dx = \\frac{1}{3}$$\n\nEnd.";
    let result = lmd.to_html(markdown).unwrap();
    
    assert!(result.contains("<div class=\"math display\">"));
    assert!(result.contains("\\int_0^1 x^2 dx = \\frac{1}{3}"));
    assert!(result.contains("</div>"));
}

#[test]
fn test_inline_math_ast() {
    let lmd = LightningMD::new();
    
    // Test AST generation for inline math
    let markdown = "Math: $x = 1$";
    let ast = lmd.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        if let Some(AstNode::Paragraph { children: para_children }) = children.first() {
            // Should contain text and math nodes
            assert!(para_children.iter().any(|node| {
                matches!(node, AstNode::InlineMath { content } if content == "x = 1")
            }));
        }
    }
}

#[test]
fn test_display_math_ast() {
    let lmd = LightningMD::new();
    
    // Test AST generation for display math
    let markdown = "$$y = mx + b$$";
    let ast = lmd.parse(markdown).unwrap();
    
    if let AstNode::Document { children } = ast {
        // Should contain display math node
        assert!(children.iter().any(|node| {
            matches!(node, AstNode::DisplayMath { content } if content == "y = mx + b")
        }));
    }
}

#[test]
fn test_math_html_escaping() {
    let lmd = LightningMD::new();
    
    // Test HTML escaping in math content
    let markdown = "Math with HTML: $x < y & z > w$";
    let result = lmd.to_html(markdown).unwrap();
    
    // Should escape HTML entities
    assert!(result.contains("&lt;"));
    assert!(result.contains("&amp;"));
    assert!(result.contains("&gt;"));
}

#[test]
fn test_multiple_inline_math() {
    let lmd = LightningMD::new();
    
    // Test multiple inline math expressions
    let markdown = "First $a = 1$ and second $b = 2$ math.";
    let result = lmd.to_html(markdown).unwrap();
    
    // Should contain two math spans
    let math_count = result.matches("<span class=\"math inline\">").count();
    assert_eq!(math_count, 2);
    assert!(result.contains("a = 1"));
    assert!(result.contains("b = 2"));
}

#[test]
fn test_complex_math_expressions() {
    let lmd = LightningMD::new();
    
    // Test complex math expressions
    let test_cases = vec![
        ("$\\alpha + \\beta = \\gamma$", "\\alpha + \\beta = \\gamma"),
        ("$\\sum_{i=1}^{n} i = \\frac{n(n+1)}{2}$", "\\sum_{i=1}^{n} i = \\frac{n(n+1)}{2}"),
        ("$\\sqrt{x^2 + y^2}$", "\\sqrt{x^2 + y^2}"),
        ("$\\lim_{x \\to \\infty} \\frac{1}{x} = 0$", "\\lim_{x \\to \\infty} \\frac{1}{x} = 0"),
    ];
    
    for (markdown, expected_content) in test_cases {
        let result = lmd.to_html(markdown).unwrap();
        assert!(result.contains("<span class=\"math inline\">"));
        assert!(result.contains(expected_content));
    }
}

#[test]
fn test_mixed_content_with_math() {
    let lmd = LightningMD::new();
    
    // Test math mixed with other markdown elements
    let markdown = r#"
# Math Examples

This is **bold** text with $E = mc^2$ inline math.

Here's a list:
1. First item with $x + y = z$
2. Second item

$$
\begin{aligned}
x &= 1 \\
y &= 2
\end{aligned}
$$

And a [link](http://example.com) after math.
"#;
    
    let result = lmd.to_html(markdown).unwrap();
    
    // Should contain heading
    assert!(result.contains("<h1>"));
    // Should contain strong
    assert!(result.contains("<strong>bold</strong>"));
    // Should contain inline math
    assert!(result.contains("<span class=\"math inline\">E = mc^2</span>"));
    // Should contain list
    assert!(result.contains("<ol>"));
    // Should contain display math
    assert!(result.contains("<div class=\"math display\">"));
    // Should contain link
    assert!(result.contains("<a href=\"http://example.com\">"));
}

#[test]
fn test_json_output_with_math() {
    let lmd = LightningMD::new();
    
    // Test JSON AST output includes math nodes
    let markdown = "Text $x = 1$ more text.";
    let json = lmd.to_json(markdown).unwrap();
    
    // Should contain math node in JSON
    assert!(json.contains("InlineMath"));
    assert!(json.contains("x = 1"));
}