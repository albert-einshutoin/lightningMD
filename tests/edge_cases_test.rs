use lightning_md::{LightningMD, AstNode, ParserOptions, SecurityMode};

#[test]
fn test_empty_and_whitespace_content() {
    let lmd = LightningMD::new();
    
    // Empty string
    let result = lmd.to_html("").unwrap();
    assert!(result.is_empty() || result.trim().is_empty());
    
    // Only whitespace
    let result = lmd.to_html("   \n\t  \n  ").unwrap();
    assert!(result.is_empty() || result.trim().is_empty());
    
    // Only newlines
    let result = lmd.to_html("\n\n\n").unwrap();
    assert!(result.is_empty() || result.trim().is_empty());
    
    // Unicode whitespace
    let result = lmd.to_html("\u{00A0}\u{2000}\u{2001}\u{2002}").unwrap();
    assert!(result.len() > 0); // Non-breaking spaces should be preserved
}

#[test]
fn test_extremely_long_lines() {
    let lmd = LightningMD::new();
    
    // Very long line without breaks
    let long_text = "a".repeat(100000);
    let result = lmd.to_html(&long_text).unwrap();
    assert!(result.contains(&"a".repeat(100)));
    
    // Very long heading
    let long_heading = format!("# {}", "Long heading ".repeat(1000));
    let result = lmd.to_html(&long_heading).unwrap();
    assert!(result.contains("<h1>"));
    assert!(result.contains("Long heading"));
    
    // Very long link text
    let long_link = format!("[{}](https://example.com)", "Link text ".repeat(1000));
    let result = lmd.to_html(&long_link).unwrap();
    assert!(result.contains("<a href"));
    assert!(result.contains("Link text"));
}

#[test]
fn test_deeply_nested_structures() {
    let lmd = LightningMD::new();
    
    // Deeply nested blockquotes
    let mut nested_quotes = String::new();
    for i in 0..100 {
        nested_quotes.push_str(&"> ".repeat(i + 1));
        nested_quotes.push_str(&format!("Level {} quote\n", i + 1));
    }
    
    let result = lmd.to_html(&nested_quotes).unwrap();
    assert!(result.contains("<blockquote>"));
    assert!(result.contains("Level 1 quote"));
    assert!(result.contains("Level 100 quote"));
    
    // Deeply nested lists
    let mut nested_list = String::new();
    for i in 0..50 {
        nested_list.push_str(&"  ".repeat(i));
        nested_list.push_str(&format!("- Item at level {}\n", i + 1));
    }
    
    let result = lmd.to_html(&nested_list).unwrap();
    assert!(result.contains("<ul>"));
    assert!(result.contains("Item at level 1"));
    assert!(result.contains("Item at level 50"));
}

#[test]
fn test_malformed_markdown_constructs() {
    let lmd = LightningMD::new();
    
    // Unclosed emphasis
    let result = lmd.to_html("This is *unclosed emphasis").unwrap();
    assert!(result.contains("unclosed emphasis"));
    
    // Unclosed strong
    let result = lmd.to_html("This is **unclosed strong").unwrap();
    assert!(result.contains("unclosed strong"));
    
    // Unclosed code
    let result = lmd.to_html("This is `unclosed code").unwrap();
    assert!(result.contains("unclosed code"));
    
    // Malformed links
    let result = lmd.to_html("[Unclosed link](").unwrap();
    assert!(result.contains("Unclosed link"));
    
    let result = lmd.to_html("[Link text](no closing paren").unwrap();
    assert!(result.contains("Link text"));
    
    // Malformed images
    let result = lmd.to_html("![Unclosed image](").unwrap();
    assert!(result.contains("Unclosed image"));
    
    // Malformed code blocks
    let result = lmd.to_html("```\nUnclosed code block").unwrap();
    assert!(result.contains("Unclosed code block"));
    
    // Mixed malformed constructs
    let result = lmd.to_html("*em **strong `code [link](").unwrap();
    assert!(result.len() > 0); // Should produce some output
}

#[test]
fn test_extreme_character_repetition() {
    let lmd = LightningMD::new();
    
    // Many asterisks
    let result = lmd.to_html(&"*".repeat(10000)).unwrap();
    assert!(result.len() > 0);
    
    // Many underscores
    let result = lmd.to_html(&"_".repeat(10000)).unwrap();
    assert!(result.len() > 0);
    
    // Many backticks
    let result = lmd.to_html(&"`".repeat(10000)).unwrap();
    assert!(result.len() > 0);
    
    // Many brackets
    let result = lmd.to_html(&"[".repeat(5000)).unwrap();
    assert!(result.len() > 0);
    
    let result = lmd.to_html(&"]".repeat(5000)).unwrap();
    assert!(result.len() > 0);
    
    // Many parentheses
    let result = lmd.to_html(&"(".repeat(5000)).unwrap();
    assert!(result.len() > 0);
    
    let result = lmd.to_html(&")".repeat(5000)).unwrap();
    assert!(result.len() > 0);
}

#[test]
fn test_unicode_edge_cases() {
    let lmd = LightningMD::new();
    
    // Zero-width characters
    let result = lmd.to_html("Hello\u{200B}World\u{200C}Test\u{200D}End").unwrap();
    assert!(result.contains("Hello") && result.contains("World"));
    
    // Bidirectional text
    let result = lmd.to_html("English النص العربي English").unwrap();
    assert!(result.contains("English") && result.contains("النص العربي"));
    
    // Surrogate pairs and high Unicode
    let result = lmd.to_html("🌍🚀👨‍👩‍👧‍👦🏳️‍🌈").unwrap();
    assert!(result.len() > 0);
    
    // Unicode normalization edge cases
    let result = lmd.to_html("café vs cafe\u{0301}").unwrap(); // é vs e + combining acute
    assert!(result.contains("café"));
    
    // Private use area characters
    let result = lmd.to_html("Text with \u{E000} private use").unwrap();
    assert!(result.contains("Text with"));
    
    // Non-characters
    let result = lmd.to_html("Text with \u{FFFE} non-character").unwrap();
    assert!(result.len() > 0);
}

#[test]
fn test_mixed_line_endings() {
    let lmd = LightningMD::new();
    
    // Unix line endings
    let unix_text = "Line 1\nLine 2\nLine 3";
    let result = lmd.to_html(unix_text).unwrap();
    assert!(result.contains("Line 1") && result.contains("Line 2"));
    
    // Windows line endings
    let windows_text = "Line 1\r\nLine 2\r\nLine 3";
    let result = lmd.to_html(windows_text).unwrap();
    assert!(result.contains("Line 1") && result.contains("Line 2"));
    
    // Old Mac line endings
    let mac_text = "Line 1\rLine 2\rLine 3";
    let result = lmd.to_html(mac_text).unwrap();
    assert!(result.contains("Line 1") && result.contains("Line 2"));
    
    // Mixed line endings
    let mixed_text = "Line 1\nLine 2\r\nLine 3\rLine 4";
    let result = lmd.to_html(mixed_text).unwrap();
    assert!(result.contains("Line 1") && result.contains("Line 4"));
}

#[test]
fn test_boundary_conditions() {
    let lmd = LightningMD::new();
    
    // Single character
    let result = lmd.to_html("a").unwrap();
    assert!(result.contains("a"));
    
    // Two characters
    let result = lmd.to_html("ab").unwrap();
    assert!(result.contains("ab"));
    
    // Maximum heading level
    let result = lmd.to_html("###### H6").unwrap();
    assert!(result.contains("<h6>"));
    
    // Beyond maximum heading level
    let result = lmd.to_html("####### Not a heading").unwrap();
    assert!(!result.contains("<h7>"));
    
    // Single space
    let result = lmd.to_html(" ").unwrap();
    assert!(result.len() > 0);
    
    // Single tab
    let result = lmd.to_html("\t").unwrap();
    assert!(result.len() > 0);
}

#[test]
fn test_pathological_nesting() {
    let lmd = LightningMD::new();
    
    // Alternating emphasis and strong
    let mut complex_nesting = "Text ".to_string();
    for i in 0..100 {
        if i % 2 == 0 {
            complex_nesting.push_str("*em ");
        } else {
            complex_nesting.push_str("**strong ");
        }
    }
    for i in 0..100 {
        if i % 2 == 0 {
            complex_nesting.push_str(" em*");
        } else {
            complex_nesting.push_str(" strong**");
        }
    }
    
    let result = lmd.to_html(&complex_nesting).unwrap();
    assert!(result.len() > 0);
    
    // Complex link nesting
    let complex_links = "[Link [nested [deep link](url3)](url2)](url1)";
    let result = lmd.to_html(complex_links).unwrap();
    assert!(result.contains("Link"));
}

#[test]
fn test_table_edge_cases() {
    let lmd = LightningMD::new();
    
    // Table with no content
    let result = lmd.to_html("| | |\n|---|---|\n| | |").unwrap();
    assert!(result.contains("<table>"));
    
    // Table with only headers
    let result = lmd.to_html("| H1 | H2 |\n|----|----|").unwrap();
    assert!(result.contains("<th>"));
    
    // Table with uneven columns
    let result = lmd.to_html("| A | B | C |\n|---|---|\n| 1 | 2 |").unwrap();
    assert!(result.contains("<table>"));
    
    // Table with special characters
    let result = lmd.to_html("| <script> | &amp; | \"quote\" |\n|----------|-------|----------|\n| test | test | test |").unwrap();
    assert!(result.contains("&lt;script&gt;"));
    assert!(result.contains("&amp;amp;"));
    
    // Very wide table
    let mut wide_table = String::new();
    wide_table.push_str("|");
    for i in 0..100 {
        wide_table.push_str(&format!(" Col{} |", i));
    }
    wide_table.push('\n');
    wide_table.push_str("|");
    for _ in 0..100 {
        wide_table.push_str("------|");
    }
    wide_table.push('\n');
    wide_table.push_str("|");
    for i in 0..100 {
        wide_table.push_str(&format!(" Data{} |", i));
    }
    
    let result = lmd.to_html(&wide_table).unwrap();
    assert!(result.contains("<table>"));
    assert!(result.contains("Col0"));
    assert!(result.contains("Col99"));
}

#[test]
fn test_code_block_edge_cases() {
    let lmd = LightningMD::new();
    
    // Code block with no language
    let result = lmd.to_html("```\ncode\n```").unwrap();
    assert!(result.contains("<pre><code>"));
    
    // Code block with empty content
    let result = lmd.to_html("```\n```").unwrap();
    assert!(result.contains("<pre><code>"));
    
    // Code block with only whitespace
    let result = lmd.to_html("```\n   \n\t\n  \n```").unwrap();
    assert!(result.contains("<pre><code>"));
    
    // Code block with special characters
    let result = lmd.to_html("```\n<script>alert('xss')</script>\n```").unwrap();
    assert!(result.contains("&lt;script&gt;"));
    
    // Very long code language
    let long_lang = "a".repeat(1000);
    let result = lmd.to_html(&format!("```{}\ncode\n```", long_lang)).unwrap();
    assert!(result.contains("<pre><code"));
    
    // Code block with many backticks
    let many_backticks = "`".repeat(100);
    let result = lmd.to_html(&format!("{}\ncode\n{}", many_backticks, many_backticks)).unwrap();
    assert!(result.len() > 0);
}

#[test]
fn test_list_edge_cases() {
    let lmd = LightningMD::new();
    
    // Empty list items
    let result = lmd.to_html("- \n- \n- ").unwrap();
    assert!(result.contains("<ul>"));
    
    // List with only numbers
    let result = lmd.to_html("1. \n2. \n3. ").unwrap();
    assert!(result.contains("<ol>"));
    
    // List with very high starting number
    let result = lmd.to_html("999999. Item").unwrap();
    assert!(result.contains("<ol"));
    
    // List with invalid markers
    let result = lmd.to_html("1) Not a list\na) Not a list").unwrap();
    assert!(!result.contains("<ol>"));
    
    // Mixed list types
    let result = lmd.to_html("- Item 1\n1. Item 2\n- Item 3").unwrap();
    assert!(result.contains("<ul>"));
    assert!(result.contains("<ol>"));
    
    // List with extreme indentation
    let result = lmd.to_html(&format!("{}  - Deep item", " ".repeat(100))).unwrap();
    assert!(result.contains("Deep item"));
}

#[test]
fn test_link_edge_cases() {
    let lmd = LightningMD::new();
    
    // Link with no text
    let result = lmd.to_html("[](https://example.com)").unwrap();
    assert!(result.contains("href=\"https://example.com\""));
    
    // Link with no URL
    let result = lmd.to_html("[Link text]()").unwrap();
    assert!(result.contains("Link text"));
    
    // Link with spaces in URL
    let result = lmd.to_html("[Link](https://example.com/path with spaces)").unwrap();
    assert!(result.contains("Link"));
    
    // Link with very long URL
    let long_url = format!("https://example.com/{}", "a".repeat(10000));
    let result = lmd.to_html(&format!("[Link]({})", long_url)).unwrap();
    assert!(result.contains("Link"));
    
    // Link with unicode in URL
    let result = lmd.to_html("[Link](https://例え.テスト)").unwrap();
    assert!(result.contains("Link"));
    
    // Nested brackets in link text
    let result = lmd.to_html("[Link [with] brackets](https://example.com)").unwrap();
    assert!(result.contains("Link"));
    assert!(result.contains("brackets"));
}

#[test]
fn test_math_edge_cases() {
    let lmd = LightningMD::new();
    
    // Empty math
    let result = lmd.to_html("$$$$").unwrap();
    assert!(result.len() > 0);
    
    // Math with only whitespace
    let result = lmd.to_html("$$   \n\t  $$").unwrap();
    assert!(result.len() > 0);
    
    // Very long math expression
    let long_math = format!("${}$", "x + ".repeat(1000));
    let result = lmd.to_html(&long_math).unwrap();
    assert!(result.contains("math"));
    
    // Math with special characters
    let result = lmd.to_html("$< > & \" '$").unwrap();
    assert!(result.contains("&lt;"));
    assert!(result.contains("&gt;"));
    
    // Unmatched math delimiters
    let result = lmd.to_html("$unmatched").unwrap();
    assert!(result.contains("unmatched"));
    
    let result = lmd.to_html("unmatched$").unwrap();
    assert!(result.contains("unmatched"));
    
    // Nested math delimiters
    let result = lmd.to_html("$outer $ inner $ outer$").unwrap();
    assert!(result.len() > 0);
}

#[test]
fn test_security_edge_cases() {
    let lmd = LightningMD::new();
    
    // Various XSS attempt patterns
    let xss_attempts = vec![
        "javascript:alert(1)",
        "JAVASCRIPT:alert(1)",
        "JaVaScRiPt:alert(1)",
        "javascript&colon;alert(1)",
        "javascript&#58;alert(1)",
        "javascript&#x3A;alert(1)",
        "data:text/html,<script>alert(1)</script>",
        "vbscript:msgbox(1)",
        "file:///etc/passwd",
        "ftp://evil.com/",
        "about:blank",
    ];
    
    for xss in xss_attempts {
        let markdown = format!("[Click]({})", xss);
        let result = lmd.to_html(&markdown).unwrap();
        
        // Should not contain the dangerous URL
        assert!(!result.contains("javascript:"));
        assert!(!result.contains("vbscript:"));
        assert!(!result.contains("data:text/html"));
        assert!(!result.contains("file:///"));
        
        // Should either block or sanitize
        assert!(result.contains("#") || result.contains("Click"));
    }
}

#[test]
fn test_performance_edge_cases() {
    let lmd = LightningMD::new();
    
    // Many small paragraphs
    let many_paragraphs = (0..1000).map(|i| format!("Paragraph {}", i)).collect::<Vec<_>>().join("\n\n");
    let start = std::time::Instant::now();
    let result = lmd.to_html(&many_paragraphs).unwrap();
    let duration = start.elapsed();
    
    assert!(result.contains("Paragraph 0"));
    assert!(result.contains("Paragraph 999"));
    assert!(duration.as_secs() < 5); // Should complete in reasonable time
    
    // Many list items
    let many_items = (0..1000).map(|i| format!("- Item {}", i)).collect::<Vec<_>>().join("\n");
    let start = std::time::Instant::now();
    let result = lmd.to_html(&many_items).unwrap();
    let duration = start.elapsed();
    
    assert!(result.contains("Item 0"));
    assert!(result.contains("Item 999"));
    assert!(duration.as_secs() < 5);
}

#[test]
fn test_configuration_edge_cases() {
    // Test with all features disabled
    let options = ParserOptions {
        tables: false,
        footnotes: false,
        strikethrough: false,
        tasklists: false,
        smart_punctuation: false,
        math: false,
        html: false,
        autolink: false,
        emoji: false,
        mentions: false,
        issue_references: false,
        highlight: false,
        heading_attributes: false,
        security_mode: SecurityMode::Strict,
    };
    
    let lmd = LightningMD::with_options(options);
    let result = lmd.to_html("# Test\n\n| Table | Test |\n|-------|------|\n| A | B |").unwrap();
    
    // Table should not be rendered as table since tables are disabled
    assert!(!result.contains("<table>"));
    assert!(result.contains("<h1>Test</h1>"));
    
    // Test with all features enabled
    let options = ParserOptions {
        tables: true,
        footnotes: true,
        strikethrough: true,
        tasklists: true,
        smart_punctuation: true,
        math: true,
        html: true,
        autolink: true,
        emoji: true,
        mentions: true,
        issue_references: true,
        highlight: true,
        heading_attributes: true,
        security_mode: SecurityMode::Safe,
    };
    
    let lmd = LightningMD::with_options(options);
    let result = lmd.to_html("# Test\n\n| Table | Test |\n|-------|------|\n| A | B |").unwrap();
    
    // Table should be rendered since tables are enabled
    assert!(result.contains("<table>"));
    assert!(result.contains("<h1>Test</h1>"));
}