//! CommonMark 0.31.2 Compliance Test Suite
//!
//! This module tests LightningMD's compliance with the CommonMark specification.
//! It includes tests for tabs, emphasis, links, code blocks, lists, blockquotes,
//! and other core CommonMark features.

use lightning_md::{LightningMD, ParserOptions};

/// Test helper to normalize HTML output for comparison
fn normalize_html(html: &str) -> String {
    html.replace('\n', "")
        .replace("  ", " ")
        .replace("> <", "><")
        .trim()
        .to_string()
}

/// Test helper for CommonMark compliance
fn test_commonmark_example(markdown: &str, expected_html: &str, example_num: usize) {
    let lmd = LightningMD::new();
    let actual_html = lmd.to_html(markdown).unwrap();
    let normalized_actual = normalize_html(&actual_html);
    let normalized_expected = normalize_html(expected_html);
    
    assert_eq!(
        normalized_actual, 
        normalized_expected,
        "CommonMark Example {} failed.\nInput: {:?}\nExpected: {:?}\nActual: {:?}",
        example_num, markdown, expected_html, actual_html
    );
}

#[test]
fn test_commonmark_tabs_example_1() {
    test_commonmark_example(
        "\tfoo\tbaz\t\tbim",
        "<pre><code>foo\tbaz\t\tbim\n</code></pre>",
        1
    );
}

#[test] 
fn test_commonmark_tabs_example_2() {
    test_commonmark_example(
        "  \tfoo\tbaz\t\tbim",
        "<pre><code>foo\tbaz\t\tbim\n</code></pre>",
        2
    );
}

#[test]
fn test_commonmark_tabs_example_3() {
    test_commonmark_example(
        "    a\ta\n    ὐ\ta",
        "<pre><code>a\ta\nὐ\ta\n</code></pre>",
        3
    );
}

#[test]
fn test_commonmark_tabs_example_4() {
    test_commonmark_example(
        "  - foo\n\n\tbar",
        "<ul>\n<li>\n<p>foo</p>\n<p>bar</p>\n</li>\n</ul>",
        4
    );
}

#[test]
fn test_commonmark_tabs_example_5() {
    test_commonmark_example(
        "- foo\n\n\t\tbar",
        "<ul>\n<li>\n<p>foo</p>\n<pre><code>  bar\n</code></pre>\n</li>\n</ul>",
        5
    );
}

#[test]
fn test_commonmark_emphasis_example_350() {
    test_commonmark_example(
        "*foo bar*",
        "<p><em>foo bar</em></p>",
        350
    );
}

#[test]
fn test_commonmark_emphasis_example_351() {
    test_commonmark_example(
        "a * foo bar*",
        "<p>a * foo bar*</p>",
        351
    );
}

#[test]
fn test_commonmark_emphasis_example_352() {
    test_commonmark_example(
        "a*\"foo\"*",
        "<p>a*&quot;foo&quot;*</p>",
        352
    );
}

#[test]
fn test_commonmark_emphasis_example_353() {
    test_commonmark_example(
        "* a *",
        "<p>* a *</p>",
        353
    );
}

#[test]
fn test_commonmark_emphasis_example_354() {
    test_commonmark_example(
        "foo*bar*",
        "<p>foo<em>bar</em></p>",
        354
    );
}

#[test]
fn test_commonmark_strong_emphasis_example_355() {
    test_commonmark_example(
        "**foo bar**",
        "<p><strong>foo bar</strong></p>",
        355
    );
}

#[test]
fn test_commonmark_strong_emphasis_example_356() {
    test_commonmark_example(
        "** foo bar**",
        "<p>** foo bar**</p>",
        356
    );
}

#[test]
fn test_commonmark_strong_emphasis_example_357() {
    test_commonmark_example(
        "a**\"foo\"**",
        "<p>a**&quot;foo&quot;**</p>",
        357
    );
}

#[test]
fn test_commonmark_strong_emphasis_example_358() {
    test_commonmark_example(
        "foo**bar**",
        "<p>foo<strong>bar</strong></p>",
        358
    );
}

#[test]
fn test_commonmark_links_example_481() {
    test_commonmark_example(
        "[link](/uri \"title\")",
        "<p><a href=\"/uri\" title=\"title\">link</a></p>",
        481
    );
}

#[test]
fn test_commonmark_links_example_482() {
    test_commonmark_example(
        "[link](/uri)",
        "<p><a href=\"/uri\">link</a></p>",
        482
    );
}

#[test]
fn test_commonmark_links_example_483() {
    test_commonmark_example(
        "[link]()",
        "<p><a href=\"\">link</a></p>",
        483
    );
}

#[test]
fn test_commonmark_links_example_484() {
    test_commonmark_example(
        "[link](<>)",
        "<p><a href=\"\">link</a></p>",
        484
    );
}

#[test]
fn test_commonmark_autolinks_example_590() {
    test_commonmark_example(
        "<http://foo.bar.baz>",
        "<p><a href=\"http://foo.bar.baz\">http://foo.bar.baz</a></p>",
        590
    );
}

#[test]
fn test_commonmark_autolinks_example_591() {
    test_commonmark_example(
        "<http://foo.bar.baz/test?q=hello&id=22&boolean>",
        "<p><a href=\"http://foo.bar.baz/test?q=hello&amp;id=22&amp;boolean\">http://foo.bar.baz/test?q=hello&amp;id=22&amp;boolean</a></p>",
        591
    );
}

#[test]
fn test_commonmark_autolinks_example_592() {
    test_commonmark_example(
        "<irc://foo.bar:2233/baz>",
        "<p><a href=\"irc://foo.bar:2233/baz\">irc://foo.bar:2233/baz</a></p>",
        592
    );
}

#[test]
fn test_commonmark_html_blocks_example_118() {
    test_commonmark_example(
        "<table><tr><td>\n<pre>\n**Hello**,\n\n_world_.\n</pre>\n</td></tr></table>",
        "<table><tr><td>\n<pre>\n**Hello**,\n\n_world_.\n</pre>\n</td></tr></table>",
        118
    );
}

#[test]
fn test_commonmark_html_blocks_example_119() {
    test_commonmark_example(
        "<table>\n  <tr>\n    <td>\n           hi\n    </td>\n  </tr>\n</table>\n\nokay.",
        "<table>\n  <tr>\n    <td>\n           hi\n    </td>\n  </tr>\n</table>\n<p>okay.</p>",
        119
    );
}

#[test]
fn test_commonmark_code_blocks_example_89() {
    test_commonmark_example(
        "```\n<\n >\n```",
        "<pre><code>&lt;\n &gt;\n</code></pre>",
        89
    );
}

#[test]
fn test_commonmark_code_blocks_example_90() {
    test_commonmark_example(
        "~~~\n<\n >\n~~~",
        "<pre><code>&lt;\n &gt;\n</code></pre>",
        90
    );
}

#[test]
fn test_commonmark_code_blocks_example_91() {
    test_commonmark_example(
        "``\nfoo\n``",
        "<p><code>foo</code></p>",
        91
    );
}

#[test]
fn test_commonmark_list_items_example_227() {
    test_commonmark_example(
        "1.  A paragraph\n    with two lines.\n\n        indented code\n\n    > A block quote.",
        "<ol>\n<li>\n<p>A paragraph\nwith two lines.</p>\n<pre><code>indented code\n</code></pre>\n<blockquote>\n<p>A block quote.</p>\n</blockquote>\n</li>\n</ol>",
        227
    );
}

#[test]
fn test_commonmark_list_items_example_228() {
    test_commonmark_example(
        "- one\n\n two",
        "<ul>\n<li>one</li>\n</ul>\n<p>two</p>",
        228
    );
}

#[test]
fn test_commonmark_list_items_example_229() {
    test_commonmark_example(
        "- one\n\n  two",
        "<ul>\n<li>\n<p>one</p>\n<p>two</p>\n</li>\n</ul>",
        229
    );
}

/// Test comprehensive CommonMark compliance
#[test]
fn test_commonmark_comprehensive_compliance() {
    let test_cases = vec![
        // Basic formatting
        ("**bold**", "<p><strong>bold</strong></p>"),
        ("*italic*", "<p><em>italic</em></p>"),
        ("`code`", "<p><code>code</code></p>"),
        
        // Headings
        ("# H1", "<h1>H1</h1>"),
        ("## H2", "<h2>H2</h2>"),
        ("### H3", "<h3>H3</h3>"),
        
        // Lists
        ("- item1\n- item2", "<ul>\n<li>item1</li>\n<li>item2</li>\n</ul>"),
        ("1. item1\n2. item2", "<ol>\n<li>item1</li>\n<li>item2</li>\n</ol>"),
        
        // Links and images
        ("[text](url)", "<p><a href=\"url\">text</a></p>"),
        ("![alt](img.png)", "<p><img src=\"img.png\" alt=\"alt\" /></p>"),
        
        // Blockquotes
        ("> quote", "<blockquote>\n<p>quote</p>\n</blockquote>"),
        
        // Horizontal rules
        ("---", "<hr />"),
        ("***", "<hr />"),
        
        // Line breaks
        ("line1  \nline2", "<p>line1<br />\nline2</p>"),
        
        // Escape sequences
        ("\\*not italic\\*", "<p>*not italic*</p>"),
    ];

    let lmd = LightningMD::new();
    
    for (i, (markdown, expected)) in test_cases.iter().enumerate() {
        let actual = lmd.to_html(markdown).unwrap();
        let normalized_actual = normalize_html(&actual);
        let normalized_expected = normalize_html(expected);
        
        assert_eq!(
            normalized_actual,
            normalized_expected,
            "Comprehensive test case {} failed.\nMarkdown: {:?}\nExpected: {:?}\nActual: {:?}",
            i + 1, markdown, expected, actual
        );
    }
}

/// Test edge cases for CommonMark compliance
#[test]
fn test_commonmark_edge_cases() {
    let lmd = LightningMD::new();
    
    // Empty input
    assert_eq!(lmd.to_html("").unwrap(), "");
    
    // Only whitespace
    assert_eq!(lmd.to_html("   \n  \t  \n").unwrap(), "");
    
    // Mixed line endings
    let mixed_endings = "# Title\r\n\r\nParagraph\r\n";
    let result = lmd.to_html(mixed_endings).unwrap();
    assert!(result.contains("<h1>Title</h1>"));
    assert!(result.contains("<p>Paragraph</p>"));
    
    // Unicode handling
    let unicode = "# 测试 🚀\n\n**粗体** 和 *斜体*";
    let result = lmd.to_html(unicode).unwrap();
    assert!(result.contains("测试 🚀"));
    assert!(result.contains("<strong>粗体</strong>"));
    assert!(result.contains("<em>斜体</em>"));
}

/// Benchmark CommonMark compliance performance
#[test]
fn test_commonmark_performance() {
    use std::time::Instant;
    
    let lmd = LightningMD::new();
    let markdown = include_str!("fixtures/sample.md");
    
    let start = Instant::now();
    for _ in 0..100 {
        let _ = lmd.to_html(markdown).unwrap();
    }
    let duration = start.elapsed();
    
    // Should process 100 iterations in under 1 second
    assert!(duration.as_secs() < 1, "CommonMark processing too slow: {:?}", duration);
}

/// Test CommonMark compliance with GFM extensions disabled
#[test]
fn test_commonmark_strict_mode() {
    let mut options = ParserOptions::default();
    options.strikethrough = false;
    options.tables = false;
    options.autolink = false;
    
    let lmd = LightningMD::with_options(options);
    
    // GFM strikethrough should not work in strict mode
    let result = lmd.to_html("~~strikethrough~~").unwrap();
    assert!(!result.contains("<del>"));
    assert!(result.contains("~~strikethrough~~"));
    
    // GFM tables should not work in strict mode
    let table = "| Header |\n|--------|\n| Cell   |";
    let result = lmd.to_html(table).unwrap();
    assert!(!result.contains("<table>"));
}

/// Test that CommonMark compliance doesn't break with security features
#[test]
fn test_commonmark_with_security() {
    let lmd = LightningMD::new();
    
    // HTML should be escaped by default
    let html_input = "This has <script>alert('xss')</script> in it.";
    let result = lmd.to_html(html_input).unwrap();
    assert!(result.contains("&lt;script&gt;"));
    assert!(!result.contains("<script>"));
    
    // But inline HTML should still work for safe tags
    let safe_html = "This is <em>emphasized</em> text.";
    let result = lmd.to_html(safe_html).unwrap();
    assert!(result.contains("<em>emphasized</em>"));
}