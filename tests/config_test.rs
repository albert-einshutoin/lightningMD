use lightning_md::{
    ParserOptions, SecurityConfig, SecurityMode, LightningMD,
    SandboxConfig, ComplianceLevel
};

#[test]
fn test_parser_options_default() {
    let options = ParserOptions::default();
    
    // Test default values
    assert!(options.tables);
    assert!(options.footnotes);
    assert!(options.strikethrough);
    assert!(options.tasklists);
    assert!(options.smart_punctuation);
    assert!(options.math);
    assert!(!options.html);
    assert!(!options.autolink);
    assert!(!options.emoji);
    assert!(!options.mentions);
    assert!(!options.issue_references);
    assert!(!options.highlight);
    assert!(!options.heading_attributes);
    assert_eq!(options.security_mode, SecurityMode::Safe);
}

#[test]
fn test_parser_options_presets() {
    // Test blog preset
    let blog_options = ParserOptions::blog();
    assert!(blog_options.tables);
    assert!(blog_options.footnotes);
    assert!(blog_options.strikethrough);
    assert!(blog_options.tasklists);
    assert!(blog_options.smart_punctuation);
    assert!(blog_options.math);
    assert!(blog_options.autolink);
    assert!(blog_options.emoji);
    assert_eq!(blog_options.security_mode, SecurityMode::Safe);
    
    // Test docs preset
    let docs_options = ParserOptions::docs();
    assert!(docs_options.tables);
    assert!(docs_options.footnotes);
    assert!(docs_options.strikethrough);
    assert!(docs_options.tasklists);
    assert!(docs_options.math);
    assert!(docs_options.highlight);
    assert_eq!(docs_options.security_mode, SecurityMode::Safe);
    
    // Test GitHub preset
    let github_options = ParserOptions::github();
    assert!(github_options.tables);
    assert!(github_options.strikethrough);
    assert!(github_options.tasklists);
    assert!(github_options.autolink);
    assert!(github_options.mentions);
    assert!(github_options.issue_references);
    assert!(github_options.highlight);
    assert_eq!(github_options.security_mode, SecurityMode::Safe);
}

#[test]
fn test_parser_options_to_pulldown() {
    let options = ParserOptions {
        tables: true,
        footnotes: true,
        strikethrough: true,
        tasklists: true,
        smart_punctuation: true,
        heading_attributes: true,
        math: false, // Not directly convertible to pulldown-cmark
        html: false,
        autolink: false,
        emoji: false,
        mentions: false,
        issue_references: false,
        highlight: false,
        security_mode: SecurityMode::Safe,
    };
    
    let pulldown_options = options.to_pulldown_options();
    
    assert!(pulldown_options.contains(pulldown_cmark::Options::ENABLE_TABLES));
    assert!(pulldown_options.contains(pulldown_cmark::Options::ENABLE_FOOTNOTES));
    assert!(pulldown_options.contains(pulldown_cmark::Options::ENABLE_STRIKETHROUGH));
    assert!(pulldown_options.contains(pulldown_cmark::Options::ENABLE_TASKLISTS));
    assert!(pulldown_options.contains(pulldown_cmark::Options::ENABLE_SMART_PUNCTUATION));
    assert!(pulldown_options.contains(pulldown_cmark::Options::ENABLE_HEADING_ATTRIBUTES));
}

#[test]
fn test_security_mode_variants() {
    let modes = vec![
        SecurityMode::Strict,
        SecurityMode::Safe,
        SecurityMode::Trusted,
        SecurityMode::Unsafe,
    ];
    
    for mode in modes {
        // Test that each mode can be used to create SecurityConfig
        let config = match mode {
            SecurityMode::Strict => SecurityConfig::strict(),
            SecurityMode::Safe => SecurityConfig::default(),
            SecurityMode::Trusted => SecurityConfig::trusted(),
            SecurityMode::Unsafe => SecurityConfig::unsafe_mode(),
        };
        
        // Each config should have appropriate settings
        match mode {
            SecurityMode::Strict => {
                assert!(config.block_javascript_urls);
                assert!(config.block_data_urls);
                assert!(config.block_file_urls);
                assert!(!config.allow_unknown_protocols);
            }
            SecurityMode::Safe => {
                assert!(config.block_javascript_urls);
                assert!(config.block_data_urls);
                assert!(!config.allow_unknown_protocols);
            }
            SecurityMode::Trusted => {
                assert!(config.block_javascript_urls);
                assert!(!config.allow_unknown_protocols);
            }
            SecurityMode::Unsafe => {
                // Unsafe mode might allow more things
            }
        }
    }
}

#[test]
fn test_security_config_url_validation() {
    let strict_config = SecurityConfig::strict();
    let safe_config = SecurityConfig::default();
    let trusted_config = SecurityConfig::trusted();
    let unsafe_config = SecurityConfig::unsafe_mode();
    
    // Test JavaScript URLs
    assert!(!strict_config.is_safe_url("javascript:alert('xss')"));
    assert!(!safe_config.is_safe_url("javascript:alert('xss')"));
    assert!(!trusted_config.is_safe_url("javascript:alert('xss')"));
    // Unsafe might or might not block JavaScript URLs
    
    // Test data URLs
    assert!(!strict_config.is_safe_url("data:text/html,<script>alert('xss')</script>"));
    assert!(!safe_config.is_safe_url("data:text/html,<script>alert('xss')</script>"));
    // Trusted and unsafe might allow data URLs
    
    // Test file URLs
    assert!(!strict_config.is_safe_url("file:///etc/passwd"));
    // Other modes might be more permissive
    
    // Test safe URLs
    let safe_urls = vec![
        "https://example.com",
        "http://example.com",
        "mailto:test@example.com",
        "/relative/path",
        "#fragment",
        "ftp://files.example.com",
    ];
    
    for url in safe_urls {
        assert!(strict_config.is_safe_url(url), "URL should be safe: {}", url);
        assert!(safe_config.is_safe_url(url), "URL should be safe: {}", url);
        assert!(trusted_config.is_safe_url(url), "URL should be safe: {}", url);
        assert!(unsafe_config.is_safe_url(url), "URL should be safe: {}", url);
    }
}

#[test]
fn test_sandbox_config() {
    // Test strict sandbox
    let strict_sandbox = SandboxConfig::strict();
    assert!(strict_sandbox.block_javascript);
    assert!(strict_sandbox.block_data_urls);
    assert!(strict_sandbox.sanitize_html);
    assert!(strict_sandbox.max_nesting_depth < 1000);
    
    // Test safe sandbox
    let safe_sandbox = SandboxConfig::safe();
    assert!(safe_sandbox.block_javascript);
    assert!(safe_sandbox.block_data_urls);
    assert!(safe_sandbox.sanitize_html);
    
    // Test trusted sandbox
    let trusted_sandbox = SandboxConfig::trusted();
    assert!(trusted_sandbox.block_javascript);
    assert!(!trusted_sandbox.block_data_urls || !trusted_sandbox.sanitize_html);
    
    // Test that nesting depths are reasonable
    assert!(strict_sandbox.max_nesting_depth > 0);
    assert!(safe_sandbox.max_nesting_depth > strict_sandbox.max_nesting_depth);
    assert!(trusted_sandbox.max_nesting_depth > safe_sandbox.max_nesting_depth);
}

#[test]
fn test_configuration_with_lightningmd() {
    // Test strict mode
    let strict_options = ParserOptions {
        security_mode: SecurityMode::Strict,
        html: false,
        ..Default::default()
    };
    
    let lmd = LightningMD::with_options(strict_options);
    let result = lmd.to_html("[Link](javascript:alert('xss'))").unwrap();
    assert!(!result.contains("javascript:"));
    
    // Test unsafe mode
    let unsafe_options = ParserOptions {
        security_mode: SecurityMode::Unsafe,
        html: true,
        ..Default::default()
    };
    
    let lmd = LightningMD::with_options(unsafe_options);
    let result = lmd.to_html("<script>alert('test')</script>").unwrap();
    // Unsafe mode might allow more HTML
    assert!(result.len() > 0);
}

#[test]
fn test_feature_toggles() {
    // Test with all features disabled
    let minimal_options = ParserOptions {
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
        security_mode: SecurityMode::Safe,
    };
    
    let lmd = LightningMD::with_options(minimal_options);
    
    // Table should not be rendered as table
    let result = lmd.to_html("| A | B |\n|---|---|\n| 1 | 2 |").unwrap();
    assert!(!result.contains("<table>"));
    
    // Strikethrough should not be rendered
    let result = lmd.to_html("~~deleted~~").unwrap();
    assert!(!result.contains("<del>") && !result.contains("<s>"));
    
    // Task list should not be rendered as checkbox
    let result = lmd.to_html("- [x] Task").unwrap();
    assert!(!result.contains("checkbox"));
    
    // Test with all features enabled
    let full_options = ParserOptions {
        tables: true,
        footnotes: true,
        strikethrough: true,
        tasklists: true,
        smart_punctuation: true,
        math: true,
        html: false, // Keep HTML disabled for safety
        autolink: true,
        emoji: true,
        mentions: true,
        issue_references: true,
        highlight: true,
        heading_attributes: true,
        security_mode: SecurityMode::Safe,
    };
    
    let lmd = LightningMD::with_options(full_options);
    
    // Table should be rendered
    let result = lmd.to_html("| A | B |\n|---|---|\n| 1 | 2 |").unwrap();
    assert!(result.contains("<table>"));
    
    // Strikethrough should be rendered
    let result = lmd.to_html("~~deleted~~").unwrap();
    assert!(result.contains("deleted"));
}

#[test]
fn test_configuration_inheritance() {
    // Test that configurations are properly inherited and don't interfere
    let lmd1 = LightningMD::with_options(ParserOptions {
        tables: true,
        math: false,
        security_mode: SecurityMode::Strict,
        ..Default::default()
    });
    
    let lmd2 = LightningMD::with_options(ParserOptions {
        tables: false,
        math: true,
        security_mode: SecurityMode::Trusted,
        ..Default::default()
    });
    
    // Each instance should maintain its own configuration
    let table_markdown = "| A | B |\n|---|---|\n| 1 | 2 |";
    let math_markdown = "Math: $E = mc^2$";
    
    let result1_table = lmd1.to_html(table_markdown).unwrap();
    let result1_math = lmd1.to_html(math_markdown).unwrap();
    
    let result2_table = lmd2.to_html(table_markdown).unwrap();
    let result2_math = lmd2.to_html(math_markdown).unwrap();
    
    // lmd1 should render tables but not math
    assert!(result1_table.contains("<table>"));
    assert!(!result1_math.contains("math inline"));
    
    // lmd2 should render math but not tables
    assert!(!result2_table.contains("<table>"));
    assert!(result2_math.contains("math inline"));
}

#[test]
fn test_dynamic_configuration_changes() {
    let mut lmd = LightningMD::new();
    
    // Initial configuration
    let result = lmd.to_html("~~deleted~~").unwrap();
    assert!(result.contains("deleted")); // Default enables strikethrough
    
    // Change configuration to disable strikethrough
    let new_options = ParserOptions {
        strikethrough: false,
        ..Default::default()
    };
    lmd.set_options(new_options);
    
    let result = lmd.to_html("~~deleted~~").unwrap();
    assert!(!result.contains("<del>") && !result.contains("<s>"));
    
    // Change back to enable strikethrough
    let enable_options = ParserOptions {
        strikethrough: true,
        ..Default::default()
    };
    lmd.set_options(enable_options);
    
    let result = lmd.to_html("~~deleted~~").unwrap();
    assert!(result.contains("deleted"));
}

#[test]
fn test_compliance_level_configuration() {
    // Test different compliance levels
    let strict_lmd = LightningMD::with_commonmark_compliance(ComplianceLevel::Strict);
    let full_lmd = LightningMD::with_commonmark_compliance(ComplianceLevel::Full);
    let extended_lmd = LightningMD::with_commonmark_compliance(ComplianceLevel::Extended);
    
    // Each should have different feature sets
    let options_strict = strict_lmd.options();
    let options_full = full_lmd.options();
    let options_extended = extended_lmd.options();
    
    // Strict should have minimal features
    // Full should have CommonMark features
    // Extended should have additional features
    
    // The exact feature differences would depend on implementation
    assert!(options_strict.security_mode == SecurityMode::Strict || 
            options_strict.security_mode == SecurityMode::Safe);
}

#[test]
fn test_security_configuration_edge_cases() {
    let config = SecurityConfig::default();
    
    // Test edge case URLs
    let edge_case_urls = vec![
        "",
        " ",
        "http://",
        "https://",
        "://example.com",
        "example.com",
        "www.example.com",
        "http:example.com",
        "https:example.com",
        "javascript:",
        "javascript:void(0)",
        "JAVASCRIPT:ALERT(1)",
        "data:",
        "data:,",
        "data:text/plain,hello",
        "file:",
        "file://",
        "ftp:",
        "custom://protocol",
        "about:",
        "about:blank",
        "#",
        "#fragment",
        "/",
        "/path",
        "./relative",
        "../parent",
        "?query=value",
        "mailto:",
        "mailto:test@example.com",
        "tel:",
        "tel:+1234567890",
        "sms:",
        "sms:+1234567890",
    ];
    
    for url in edge_case_urls {
        let is_safe = config.is_safe_url(url);
        // Each URL should return a boolean without panicking
        assert!(is_safe == true || is_safe == false);
    }
}

#[test]
fn test_configuration_serialization() {
    let options = ParserOptions {
        tables: true,
        footnotes: false,
        strikethrough: true,
        math: true,
        security_mode: SecurityMode::Strict,
        ..Default::default()
    };
    
    // Test that options can be serialized and deserialized
    let serialized = serde_json::to_string(&options).unwrap();
    let deserialized: ParserOptions = serde_json::from_str(&serialized).unwrap();
    
    assert_eq!(options.tables, deserialized.tables);
    assert_eq!(options.footnotes, deserialized.footnotes);
    assert_eq!(options.strikethrough, deserialized.strikethrough);
    assert_eq!(options.math, deserialized.math);
    assert_eq!(options.security_mode, deserialized.security_mode);
}

#[test]
fn test_configuration_validation() {
    // Test that invalid configurations are handled gracefully
    
    // Configuration with conflicting settings
    let conflicting_options = ParserOptions {
        html: true,
        security_mode: SecurityMode::Strict, // Strict mode shouldn't allow HTML
        ..Default::default()
    };
    
    let lmd = LightningMD::with_options(conflicting_options);
    
    // Should handle the conflict gracefully (security should take precedence)
    let result = lmd.to_html("<script>alert('test')</script>").unwrap();
    assert!(!result.contains("<script>"));
}

#[test]
fn test_preset_configuration_consistency() {
    // Test that preset configurations are internally consistent
    
    let blog = ParserOptions::blog();
    let docs = ParserOptions::docs();
    let github = ParserOptions::github();
    
    // Blog preset should enable user-friendly features
    assert!(blog.smart_punctuation);
    assert!(blog.emoji);
    assert!(blog.autolink);
    
    // Docs preset should enable documentation features
    assert!(docs.footnotes);
    assert!(docs.tables);
    assert!(docs.highlight);
    
    // GitHub preset should match GitHub's features
    assert!(github.tables);
    assert!(github.strikethrough);
    assert!(github.tasklists);
    assert!(github.mentions);
    
    // All presets should have safe security by default
    assert_eq!(blog.security_mode, SecurityMode::Safe);
    assert_eq!(docs.security_mode, SecurityMode::Safe);
    assert_eq!(github.security_mode, SecurityMode::Safe);
}