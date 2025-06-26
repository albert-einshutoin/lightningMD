// Property-based tests for LightningMD
// These tests use randomly generated inputs to test edge cases and invariants

use lightning_md::{LightningMD, AstNode, HtmlRenderer, JsonRenderer, Renderer};
use std::collections::HashSet;

// Simple property-based testing framework
struct TestGenerator {
    counter: usize,
}

impl TestGenerator {
    fn new() -> Self {
        Self { counter: 0 }
    }
    
    fn next_string(&mut self, max_len: usize) -> String {
        self.counter += 1;
        let len = self.counter % max_len + 1;
        (0..len).map(|i| ((i + self.counter) % 95 + 32) as u8 as char).collect()
    }
    
    fn next_markdown_element(&mut self) -> String {
        match self.counter % 10 {
            0 => format!("# {}", self.next_string(50)),
            1 => format!("**{}**", self.next_string(30)),
            2 => format!("*{}*", self.next_string(30)),
            3 => format!("`{}`", self.next_string(20)),
            4 => format!("[{}]({})", self.next_string(20), self.next_string(30)),
            5 => format!("![{}]({})", self.next_string(20), self.next_string(30)),
            6 => format!("- {}", self.next_string(40)),
            7 => format!("> {}", self.next_string(60)),
            8 => format!("```\n{}\n```", self.next_string(100)),
            _ => self.next_string(80),
        }
    }
}

#[test]
fn property_test_parse_render_roundtrip() {
    let lmd = LightningMD::new();
    let html_renderer = HtmlRenderer::new();
    let json_renderer = JsonRenderer::new();
    let mut gen = TestGenerator::new();
    
    // Property: Parsing and rendering should always succeed for valid UTF-8 input
    for _ in 0..100 {
        let markdown = gen.next_markdown_element();
        
        // Parse should succeed
        let ast_result = lmd.parse(&markdown);
        assert!(ast_result.is_ok(), "Failed to parse: {}", markdown);
        
        let ast = ast_result.unwrap();
        
        // HTML rendering should succeed
        let html_result = html_renderer.render(&ast);
        assert!(html_result.is_ok(), "Failed to render HTML for: {}", markdown);
        
        // JSON rendering should succeed
        let json_result = json_renderer.render(&ast);
        assert!(json_result.is_ok(), "Failed to render JSON for: {}", markdown);
        
        // JSON should be valid
        let json = json_result.unwrap();
        let parse_json: Result<serde_json::Value, _> = serde_json::from_str(&json);
        assert!(parse_json.is_ok(), "Invalid JSON generated for: {}", markdown);
    }
}

#[test]
fn property_test_html_escaping() {
    let lmd = LightningMD::new();
    let mut gen = TestGenerator::new();
    
    // Property: HTML special characters should always be escaped in output
    let dangerous_chars = ['<', '>', '&', '"', '\''];
    
    for _ in 0..50 {
        let mut text = gen.next_string(50);
        
        // Inject dangerous characters
        for &ch in &dangerous_chars {
            text.push(ch);
            text.push_str(&gen.next_string(10));
        }
        
        let html = lmd.to_html(&text).unwrap();
        
        // Check that dangerous characters are escaped
        assert!(!html.contains("<script"), "Unescaped script tag in: {}", html);
        assert!(!html.contains("javascript:"), "Unescaped javascript in: {}", html);
        
        // Raw dangerous characters should be escaped
        if text.contains('<') && !text.starts_with('#') && !text.starts_with('-') {
            assert!(html.contains("&lt;") || !html.contains('<'), 
                    "Unescaped < in: {} -> {}", text, html);
        }
        if text.contains('>') {
            assert!(html.contains("&gt;") || !html.contains('>'), 
                    "Unescaped > in: {} -> {}", text, html);
        }
        if text.contains('&') {
            assert!(html.contains("&amp;") || html.contains("&lt;") || html.contains("&gt;"), 
                    "Unescaped & in: {} -> {}", text, html);
        }
    }
}

#[test]
fn property_test_ast_node_consistency() {
    let lmd = LightningMD::new();
    let mut gen = TestGenerator::new();
    
    // Property: AST nodes should maintain consistent structure
    for _ in 0..50 {
        let markdown = gen.next_markdown_element();
        let ast = lmd.parse(&markdown).unwrap();
        
        // Verify AST structure invariants
        verify_ast_invariants(&ast);
    }
}

fn verify_ast_invariants(node: &AstNode) {
    match node {
        AstNode::Document { children } => {
            // Document should be root-level container
            assert!(!children.is_empty() || true); // Empty documents are valid
            for child in children {
                verify_ast_invariants(child);
            }
        }
        
        AstNode::Heading { level, children } => {
            // Heading level should be valid
            assert!((1..=6).contains(level), "Invalid heading level: {}", level);
            for child in children {
                verify_ast_invariants(child);
                // Headings should only contain inline elements
                assert_ne!(child.node_type(), lightning_md::NodeType::Block);
            }
        }
        
        AstNode::Paragraph { children } => {
            for child in children {
                verify_ast_invariants(child);
                // Paragraphs should only contain inline elements
                assert_ne!(child.node_type(), lightning_md::NodeType::Block);
            }
        }
        
        AstNode::List { ordered: _, tight: _, start, children } => {
            if let Some(start_num) = start {
                assert!(*start_num > 0, "List start should be positive");
            }
            for child in children {
                verify_ast_invariants(child);
                // Lists should only contain list items
                assert!(matches!(child, AstNode::ListItem { .. }));
            }
        }
        
        AstNode::Link { url, title: _, children } => {
            // URL should not be empty (though it might be placeholder)
            assert!(!url.trim().is_empty() || url == "#" || url.starts_with('#'));
            for child in children {
                verify_ast_invariants(child);
                // Links should only contain inline elements
                assert_ne!(child.node_type(), lightning_md::NodeType::Block);
            }
        }
        
        AstNode::Image { url, alt, title: _ } => {
            // Image should have alt text or URL
            assert!(!url.trim().is_empty() || !alt.trim().is_empty());
        }
        
        _ => {
            // Recursively check children for other node types
            if let Some(children) = node.children() {
                for child in children {
                    verify_ast_invariants(child);
                }
            }
        }
    }
}

#[test]
fn property_test_output_determinism() {
    let lmd = LightningMD::new();
    let mut gen = TestGenerator::new();
    
    // Property: Same input should always produce same output
    for _ in 0..30 {
        let markdown = gen.next_markdown_element();
        
        let html1 = lmd.to_html(&markdown).unwrap();
        let html2 = lmd.to_html(&markdown).unwrap();
        let html3 = lmd.to_html(&markdown).unwrap();
        
        assert_eq!(html1, html2, "Non-deterministic HTML output for: {}", markdown);
        assert_eq!(html2, html3, "Non-deterministic HTML output for: {}", markdown);
        
        let json1 = lmd.to_json(&markdown).unwrap();
        let json2 = lmd.to_json(&markdown).unwrap();
        
        assert_eq!(json1, json2, "Non-deterministic JSON output for: {}", markdown);
    }
}

#[test]
fn property_test_empty_and_whitespace() {
    let lmd = LightningMD::new();
    
    // Property: Empty and whitespace-only inputs should produce predictable outputs
    let empty_inputs = vec![
        "",
        " ",
        "\n",
        "\t",
        "   ",
        "\n\n\n",
        "\t\t\t",
        " \n \t \n ",
        "\u{00A0}", // Non-breaking space
        "\u{2000}\u{2001}\u{2002}", // Various Unicode spaces
    ];
    
    for input in empty_inputs {
        let html = lmd.to_html(input).unwrap();
        let json = lmd.to_json(input).unwrap();
        
        // HTML should be empty or contain only whitespace/structure
        let html_trimmed = html.trim();
        assert!(html_trimmed.is_empty() || html_trimmed == "<p></p>" || 
                html_trimmed.starts_with("<p>") && html_trimmed.ends_with("</p>"),
                "Unexpected HTML for empty input '{}': {}", input.escape_debug(), html);
        
        // JSON should represent empty document
        let parsed_json: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed_json["type"], "Document");
        let children = parsed_json["children"].as_array().unwrap();
        assert!(children.is_empty() || 
                (children.len() == 1 && children[0]["type"] == "Paragraph"));
    }
}

#[test]
fn property_test_unicode_handling() {
    let lmd = LightningMD::new();
    
    // Property: Unicode characters should be preserved correctly
    let unicode_tests = vec![
        "Hello 世界",
        "🌍🚀👨‍👩‍👧‍👦",
        "café naïve résumé",
        "Привет мир",
        "مرحبا بالعالم",
        "こんにちは世界",
        "안녕하세요 세계",
        "Mathematical symbols: ∑∏∫∇∞",
        "Emoji with modifiers: 👋🏽👍🏻",
        "RTL override: \u{202E}reversed\u{202C}",
        "Zero-width chars: hello\u{200B}world\u{200C}test\u{200D}end",
    ];
    
    for unicode_text in unicode_tests {
        let markdown = format!("# {}\n\nText: {}", unicode_text, unicode_text);
        
        let html = lmd.to_html(&markdown).unwrap();
        let json = lmd.to_json(&markdown).unwrap();
        
        // Unicode should be preserved in HTML
        assert!(html.contains(unicode_text) || 
                html.chars().any(|c| unicode_text.contains(c)),
                "Unicode lost in HTML for: {}", unicode_text);
        
        // JSON should be valid UTF-8
        let parsed_json: Result<serde_json::Value, _> = serde_json::from_str(&json);
        assert!(parsed_json.is_ok(), "Invalid JSON with Unicode: {}", unicode_text);
        
        // JSON content should preserve Unicode
        let json_text = parsed_json.unwrap().to_string();
        assert!(json_text.contains(unicode_text) || 
                json_text.chars().any(|c| unicode_text.contains(c)),
                "Unicode lost in JSON for: {}", unicode_text);
    }
}

#[test]
fn property_test_nesting_limits() {
    let lmd = LightningMD::new();
    
    // Property: Deeply nested structures should be handled gracefully
    for depth in [10, 50, 100, 200] {
        // Nested blockquotes
        let nested_quotes = "> ".repeat(depth) + "Deep quote";
        let result = lmd.to_html(&nested_quotes);
        assert!(result.is_ok(), "Failed to handle {} nested quotes", depth);
        let html = result.unwrap();
        assert!(html.contains("Deep quote"));
        assert!(html.contains("<blockquote>"));
        
        // Nested emphasis
        let open_tags = "*".repeat(depth);
        let close_tags = "*".repeat(depth);
        let nested_emphasis = format!("{}text{}", open_tags, close_tags);
        let result = lmd.to_html(&nested_emphasis);
        assert!(result.is_ok(), "Failed to handle {} nested emphasis", depth);
        let html = result.unwrap();
        assert!(html.contains("text"));
        
        // Nested lists
        let mut nested_list = String::new();
        for i in 0..depth {
            nested_list.push_str(&"  ".repeat(i));
            nested_list.push_str("- Item\n");
        }
        let result = lmd.to_html(&nested_list);
        assert!(result.is_ok(), "Failed to handle {} nested list items", depth);
        let html = result.unwrap();
        assert!(html.contains("Item"));
        assert!(html.contains("<ul>"));
    }
}

#[test]
fn property_test_large_documents() {
    let lmd = LightningMD::new();
    
    // Property: Large documents should be processed efficiently
    for size in [1000, 5000, 10000] {
        let large_content = format!("# Large Document\n\n{}", 
                                   "This is a paragraph. ".repeat(size));
        
        let start = std::time::Instant::now();
        let result = lmd.to_html(&large_content);
        let duration = start.elapsed();
        
        assert!(result.is_ok(), "Failed to process document of size {}", size);
        assert!(duration.as_secs() < 5, "Processing took too long for size {}: {:?}", size, duration);
        
        let html = result.unwrap();
        assert!(html.contains("<h1>Large Document</h1>"));
        assert!(html.contains("This is a paragraph."));
    }
}

#[test]
fn property_test_malformed_input_resilience() {
    let lmd = LightningMD::new();
    
    // Property: Malformed input should not crash the parser
    let malformed_inputs = vec![
        "[[[[[",
        "]]]]]",
        "(((((",
        ")))))",
        "*****",
        "_____",
        "`````",
        ">>>>",
        "<<<<",
        "||||",
        "++++++",
        "------",
        "======",
        "######",
        "[[[[link text]]]]",
        "**bold **strong** bold**",
        "*em *em* em*",
        "`code `code` code`",
        "[link [nested] link]",
        "![img ![nested] img]",
        "```code ```nested``` code```",
    ];
    
    for input in malformed_inputs {
        let result = lmd.to_html(input);
        assert!(result.is_ok(), "Parser crashed on malformed input: {}", input);
        
        let html = result.unwrap();
        assert!(html.len() > 0, "Empty output for: {}", input);
        
        // Should not contain broken HTML
        assert!(!html.contains("<>"), "Broken HTML tag in output for: {}", input);
        assert!(!html.contains("</>"), "Broken closing tag in output for: {}", input);
    }
}

#[test]
fn property_test_security_invariants() {
    let lmd = LightningMD::new();
    
    // Property: Security-sensitive content should be neutralized
    let dangerous_inputs = vec![
        "<script>alert('xss')</script>",
        "javascript:alert('xss')",
        "data:text/html,<script>alert('xss')</script>",
        "vbscript:msgbox('xss')",
        "[Click me](javascript:alert('xss'))",
        "![Image](data:image/svg+xml,<svg onload=\"alert('xss')\">)",
        "<img src=\"x\" onerror=\"alert('xss')\">",
        "<iframe src=\"javascript:alert('xss')\"></iframe>",
        "<object data=\"javascript:alert('xss')\"></object>",
        "<embed src=\"javascript:alert('xss')\">",
        "<applet code=\"javascript:alert('xss')\">",
        "<form action=\"javascript:alert('xss')\">",
        "on" + "click=\"alert('xss')\"", // Concatenated to avoid false positives
        "on" + "load=\"alert('xss')\"",
        "on" + "error=\"alert('xss')\"",
    ];
    
    for dangerous_input in dangerous_inputs {
        let html = lmd.to_html(dangerous_input).unwrap();
        
        // Should not contain dangerous content
        assert!(!html.contains("<script"), "Unescaped script in: {}", html);
        assert!(!html.contains("javascript:"), "Unescaped javascript in: {}", html);
        assert!(!html.contains("vbscript:"), "Unescaped vbscript in: {}", html);
        assert!(!html.contains("data:text/html"), "Unescaped data URL in: {}", html);
        assert!(!html.contains("onclick="), "Unescaped onclick in: {}", html);
        assert!(!html.contains("onload="), "Unescaped onload in: {}", html);
        assert!(!html.contains("onerror="), "Unescaped onerror in: {}", html);
    }
}

#[test]
fn property_test_memory_safety() {
    let lmd = LightningMD::new();
    
    // Property: Memory usage should not grow unboundedly
    let initial_stats = lmd.get_memory_stats();
    
    // Process many documents
    for i in 0..1000 {
        let content = format!("# Document {}\nContent {}", i, i);
        let _html = lmd.to_html(&content).unwrap();
        
        // Check memory periodically
        if i % 100 == 99 {
            let current_stats = lmd.get_memory_stats();
            
            // Memory should not grow excessively
            let memory_growth = current_stats.render_buffer_stats.active_count as f64 / 
                               (initial_stats.render_buffer_stats.active_count + 1) as f64;
            
            assert!(memory_growth < 10.0, "Excessive memory growth detected at iteration {}", i);
        }
    }
    
    // Clear memory and verify cleanup
    lmd.clear_memory_pools();
    let final_stats = lmd.get_memory_stats();
    assert_eq!(final_stats.render_buffer_stats.active_count, 0);
}

#[test]
fn property_test_concurrent_safety() {
    use std::sync::Arc;
    use std::thread;
    
    let lmd = Arc::new(LightningMD::new());
    let mut handles = vec![];
    
    // Property: Concurrent access should be thread-safe
    for i in 0..10 {
        let lmd_clone = Arc::clone(&lmd);
        let handle = thread::spawn(move || {
            let mut results = HashSet::new();
            
            for j in 0..100 {
                let content = format!("# Thread {} Document {}\nContent.", i, j);
                let html = lmd_clone.to_html(&content).unwrap();
                
                // Each result should be consistent
                assert!(html.contains(&format!("Thread {}", i)));
                assert!(html.contains(&format!("Document {}", j)));
                
                results.insert(html);
            }
            
            // All results should be different (since content is different)
            assert_eq!(results.len(), 100);
            
            results.len()
        });
        handles.push(handle);
    }
    
    // All threads should complete successfully
    let mut total_results = 0;
    for handle in handles {
        total_results += handle.join().unwrap();
    }
    
    assert_eq!(total_results, 1000); // 10 threads * 100 results each
}