use lightning_md::{LightningMD, HtmlRenderer, StreamingRenderer, Renderer};
use pulldown_cmark::Options;

#[test]
fn test_xss_prevention_in_links() {
    let lmd = LightningMD::new();
    
    // Test dangerous javascript URL
    let markdown = r#"[Click me](javascript:alert('XSS'))"#;
    let html = lmd.to_html(markdown).unwrap();
    
    // Should block the dangerous URL
    assert!(!html.contains("javascript:"));
    assert!(html.contains("#unsafe-url-blocked"));
    
    // Test case insensitive
    let markdown_upper = r#"[Click me](JAVASCRIPT:alert('XSS'))"#;
    let html_upper = lmd.to_html(markdown_upper).unwrap();
    assert!(!html_upper.contains("javascript:"));
    assert!(!html_upper.contains("JAVASCRIPT:"));
    assert!(html_upper.contains("#unsafe-url-blocked"));
}

#[test]
fn test_xss_prevention_in_images() {
    let lmd = LightningMD::new();
    
    // Test dangerous javascript URL in image
    let markdown = r#"![Alt text](javascript:alert('XSS'))"#;
    let html = lmd.to_html(markdown).unwrap();
    
    // Should block the dangerous URL
    assert!(!html.contains("javascript:"));
    assert!(html.contains("#unsafe-url-blocked"));
}

#[test]
fn test_data_url_blocking() {
    let lmd = LightningMD::new();
    
    // Test dangerous data URL
    let markdown = r#"[Click](data:text/html,<script>alert('XSS')</script>)"#;
    let html = lmd.to_html(markdown).unwrap();
    
    // Should block data URLs
    assert!(!html.contains("data:"));
    assert!(html.contains("#unsafe-url-blocked"));
}

#[test]
fn test_safe_urls_allowed() {
    let lmd = LightningMD::new();
    
    // Test safe URLs
    let test_cases = vec![
        r#"[HTTPS](https://example.com)"#,
        r#"[HTTP](http://example.com)"#,
        r#"[Email](mailto:test@example.com)"#,
        r#"[Relative](/path/to/file)"#,
        r#"[Fragment](#section)"#,
        r#"[FTP](ftp://files.example.com)"#,
    ];
    
    for markdown in test_cases {
        let html = lmd.to_html(markdown).unwrap();
        // Should not contain blocked URL marker
        assert!(!html.contains("#unsafe-url-blocked"), "Failed for: {}", markdown);
    }
}

#[test]
fn test_attribute_injection_prevention() {
    let lmd = LightningMD::new();
    
    // Test URL with quotes that could break attributes
    let markdown = r#"[Test](http://example.com"onclick="alert('XSS')")"#;
    let html = lmd.to_html(markdown).unwrap();
    
    // Should block URLs with dangerous characters
    assert!(html.contains("#unsafe-url-blocked"));
    assert!(!html.contains("onclick"));
}

#[test]
fn test_streaming_renderer_xss_prevention() {
    let renderer = StreamingRenderer::new();
    
    // Test with streaming renderer
    let markdown = r#"[Dangerous](javascript:alert('XSS')) and ![Image](vbscript:msgbox('XSS'))"#;
    let html = renderer.render_to_html(markdown, Options::empty()).unwrap();
    
    // Should block both dangerous URLs
    assert!(!html.contains("javascript:"));
    assert!(!html.contains("vbscript:"));
    assert_eq!(html.matches("#unsafe-url-blocked").count(), 2);
}

#[test]
fn test_ast_renderer_xss_prevention() {
    let lmd = LightningMD::new();
    let renderer = HtmlRenderer::new();
    
    // Test with AST-based renderer
    let markdown = r#"[Link](javascript:void(0)) ![Img](data:image/svg+xml,<svg onload="alert('XSS')">)"#;
    let ast = lmd.parse(markdown).unwrap();
    let html = renderer.render(&ast).unwrap();
    
    // Should block dangerous URLs
    assert!(!html.contains("javascript:"));
    assert!(!html.contains("data:"));
    assert_eq!(html.matches("#unsafe-url-blocked").count(), 2);
}

#[test]
fn test_unknown_scheme_blocking() {
    let lmd = LightningMD::new();
    
    // Test unknown schemes (should be blocked)
    let markdown = r#"[Unknown](customprotocol:something)"#;
    let html = lmd.to_html(markdown).unwrap();
    
    // Should block unknown schemes
    assert!(html.contains("#unsafe-url-blocked"));
    assert!(!html.contains("customprotocol:"));
}

#[test]
fn test_file_url_blocking() {
    let lmd = LightningMD::new();
    
    // Test file URLs (should be blocked)
    let markdown = r#"[File](file:///etc/passwd)"#;
    let html = lmd.to_html(markdown).unwrap();
    
    // Should block file URLs
    assert!(html.contains("#unsafe-url-blocked"));
    assert!(!html.contains("file:///"));
}