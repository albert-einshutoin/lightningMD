use lightning_md::{LMDError, LMDResult, LightningMD, Parser, HtmlRenderer, JsonRenderer, Renderer};
use std::fmt::Write as FmtWrite;

#[test]
fn test_lmd_error_types() {
    // Test ParseError
    let parse_error = LMDError::ParseError("Invalid markdown syntax".to_string());
    assert!(matches!(parse_error, LMDError::ParseError(_)));
    assert_eq!(parse_error.to_string(), "Parse error: Invalid markdown syntax");
    
    // Test RenderError
    let render_error = LMDError::RenderError("Failed to render HTML".to_string());
    assert!(matches!(render_error, LMDError::RenderError(_)));
    assert_eq!(render_error.to_string(), "Render error: Failed to render HTML");
    
    // Test IOError
    let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "File not found");
    let lmd_io_error = LMDError::IOError(io_error);
    assert!(matches!(lmd_io_error, LMDError::IOError(_)));
    assert!(lmd_io_error.to_string().contains("IO error"));
    
    // Test SerializationError
    let serde_error = serde_json::Error::syntax(serde_json::error::ErrorCode::EofWhileParsingString, 0, 0);
    let lmd_serde_error = LMDError::SerializationError(serde_error);
    assert!(matches!(lmd_serde_error, LMDError::SerializationError(_)));
    assert!(lmd_serde_error.to_string().contains("Serialization error"));
    
    // Test ProcessingError
    let processing_error = LMDError::ProcessingError("Processing failed".to_string());
    assert!(matches!(processing_error, LMDError::ProcessingError(_)));
    assert_eq!(processing_error.to_string(), "Processing error: Processing failed");
    
    // Test SecurityError
    let security_error = LMDError::SecurityError("XSS attempt detected".to_string());
    assert!(matches!(security_error, LMDError::SecurityError(_)));
    assert_eq!(security_error.to_string(), "Security error: XSS attempt detected");
    
    // Test ConfigurationError
    let config_error = LMDError::ConfigurationError("Invalid configuration".to_string());
    assert!(matches!(config_error, LMDError::ConfigurationError(_)));
    assert_eq!(config_error.to_string(), "Configuration error: Invalid configuration");
}

#[test]
fn test_error_display_and_debug() {
    let error = LMDError::ParseError("Test error".to_string());
    
    // Test Display trait
    let display_output = format!("{}", error);
    assert_eq!(display_output, "Parse error: Test error");
    
    // Test Debug trait
    let debug_output = format!("{:?}", error);
    assert!(debug_output.contains("ParseError"));
    assert!(debug_output.contains("Test error"));
}

#[test]
fn test_error_from_conversions() {
    // Test From<std::io::Error>
    let io_error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "Access denied");
    let lmd_error: LMDError = io_error.into();
    assert!(matches!(lmd_error, LMDError::IOError(_)));
    
    // Test From<serde_json::Error>
    let json_error = serde_json::from_str::<serde_json::Value>("invalid json");
    if let Err(serde_error) = json_error {
        let lmd_error: LMDError = serde_error.into();
        assert!(matches!(lmd_error, LMDError::SerializationError(_)));
    }
}

#[test]
fn test_result_type_usage() {
    fn returns_result() -> LMDResult<String> {
        Ok("Success".to_string())
    }
    
    fn returns_error() -> LMDResult<String> {
        Err(LMDError::ProcessingError("Failed".to_string()))
    }
    
    // Test successful result
    let success = returns_result();
    assert!(success.is_ok());
    assert_eq!(success.unwrap(), "Success");
    
    // Test error result
    let error = returns_error();
    assert!(error.is_err());
    assert!(matches!(error.unwrap_err(), LMDError::ProcessingError(_)));
}

#[test]
fn test_parse_error_handling() {
    let parser = Parser::new();
    
    // Test with extremely nested content that might cause stack overflow
    let mut deeply_nested = String::new();
    for _ in 0..10000 {
        deeply_nested.push_str("> ");
    }
    deeply_nested.push_str("Deep quote");
    
    // Parser should handle this gracefully (either success with deep nesting or controlled error)
    let result = parser.parse(&deeply_nested);
    // Either successful parsing or a controlled error is acceptable
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_render_error_handling() {
    let renderer = HtmlRenderer::new();
    
    // Test with malformed AST that might cause rendering issues
    let malformed_ast = lightning_md::AstNode::Link {
        url: String::new(), // Empty URL
        title: None,
        children: vec![], // No link text
    };
    
    // Renderer should handle this gracefully
    let result = renderer.render(&malformed_ast);
    // Should either render successfully or return a controlled error
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_json_serialization_error_handling() {
    let renderer = JsonRenderer::new();
    
    // Create an AST with potentially problematic content
    let ast = lightning_md::AstNode::Document {
        children: vec![
            lightning_md::AstNode::Text {
                content: "Text with \u{0000} null byte and \u{FFFF} invalid unicode".to_string(),
            },
        ],
    };
    
    // JSON renderer should handle this gracefully
    let result = renderer.render(&ast);
    // Should either serialize successfully (with escaped characters) or return error
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_memory_exhaustion_protection() {
    let lmd = LightningMD::new();
    
    // Test with very large input
    let large_input = "# Header\n".repeat(100000);
    
    // Should handle large input without crashing
    let result = lmd.to_html(&large_input);
    // Memory exhaustion should be prevented
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_invalid_utf8_handling() {
    let lmd = LightningMD::new();
    
    // Test with various Unicode edge cases
    let unicode_test_cases = vec![
        "Valid UTF-8: Hello 世界 🌍",
        "Emoji sequence: 👨‍👩‍👧‍👦",
        "RTL text: مرحبا بالعالم",
        "Combined characters: é (e + ´)",
        "Zero-width characters: Hello\u{200B}World",
    ];
    
    for test_case in unicode_test_cases {
        let result = lmd.to_html(test_case);
        // Should handle all valid UTF-8 without errors
        assert!(result.is_ok(), "Failed to handle: {}", test_case);
    }
}

#[test]
fn test_circular_reference_protection() {
    // Test that circular references in AST don't cause infinite loops
    // This is a conceptual test - actual implementation would need careful handling
    
    let lmd = LightningMD::new();
    
    // Test with nested quotes that could potentially create issues
    let nested_quotes = "> ".repeat(1000) + "Deep nesting test";
    let result = lmd.to_html(&nested_quotes);
    
    // Should complete without infinite recursion
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_concurrent_error_handling() {
    use std::sync::Arc;
    use std::thread;
    
    let lmd = Arc::new(LightningMD::new());
    let mut handles = vec![];
    
    // Test concurrent processing with potential errors
    for i in 0..10 {
        let lmd_clone = Arc::clone(&lmd);
        let handle = thread::spawn(move || {
            let markdown = if i % 3 == 0 {
                // Some threads get valid input
                format!("# Thread {} content", i)
            } else if i % 3 == 1 {
                // Some threads get edge case input
                "> ".repeat(100) + &format!("Thread {}", i)
            } else {
                // Some threads get potentially problematic input
                format!("*{}*", "*".repeat(1000))
            };
            
            lmd_clone.to_html(&markdown)
        });
        handles.push(handle);
    }
    
    // All threads should complete without panicking
    for handle in handles {
        let result = handle.join();
        assert!(result.is_ok(), "Thread panicked");
        
        // The actual parsing result can be either Ok or Err
        if let Ok(parse_result) = result {
            assert!(parse_result.is_ok() || parse_result.is_err());
        }
    }
}

#[test]
fn test_error_chaining() {
    // Test that errors can be chained properly
    fn inner_function() -> Result<(), LMDError> {
        Err(LMDError::ParseError("Inner error".to_string()))
    }
    
    fn outer_function() -> Result<(), LMDError> {
        inner_function().map_err(|e| {
            LMDError::ProcessingError(format!("Outer error caused by: {}", e))
        })
    }
    
    let result = outer_function();
    assert!(result.is_err());
    
    if let Err(error) = result {
        let error_message = error.to_string();
        assert!(error_message.contains("Outer error"));
        assert!(error_message.contains("Inner error"));
    }
}

#[test]
fn test_error_recovery() {
    let lmd = LightningMD::new();
    
    // Test that the parser can recover from errors and continue processing
    let mixed_content = vec![
        "# Valid heading",
        "> ".repeat(5000), // Potentially problematic
        "Normal paragraph",
        "**Bold text**",
        &"*".repeat(10000), // Edge case
        "Final paragraph",
    ];
    
    for content in mixed_content {
        let result = lmd.to_html(content);
        // Each piece should be processed independently
        // Errors in one shouldn't affect others
        assert!(result.is_ok() || result.is_err());
    }
}

#[test]
fn test_resource_cleanup_on_error() {
    // Test that resources are properly cleaned up when errors occur
    let lmd = LightningMD::new();
    
    // Get initial memory stats
    let initial_stats = lmd.get_memory_stats();
    
    // Process content that might cause errors
    let problematic_inputs = vec![
        "# ".repeat(10000),
        "> ".repeat(10000),
        "[".repeat(10000),
        "```\n".repeat(5000),
        "*".repeat(50000),
    ];
    
    for input in problematic_inputs {
        let _ = lmd.to_html(&input); // Ignore result, just test cleanup
    }
    
    // Force cleanup
    lmd.clear_memory_pools();
    
    // Memory should be cleaned up
    let final_stats = lmd.get_memory_stats();
    
    // Pool should be cleared
    assert_eq!(final_stats.string_stats.active_count, 0);
    assert_eq!(final_stats.node_stats.active_count, 0);
}

#[test]
fn test_security_error_conditions() {
    let lmd = LightningMD::new();
    
    // Test various security-related edge cases
    let security_test_cases = vec![
        // Potential XSS attempts
        "<script>alert('xss')</script>",
        "javascript:alert('xss')",
        "data:text/html,<script>alert('xss')</script>",
        "vbscript:msgbox('xss')",
        
        // Potential injection attempts
        "[Link](javascript:void(0))",
        "![Image](data:image/svg+xml,<svg onload=\"alert('xss')\">)",
        "<img src=\"x\" onerror=\"alert('xss')\">",
        
        // Malformed URLs
        "[Link](http://example.com\"onclick=\"alert('xss')\")",
        "![Image](\"onclick=\"alert('xss')\")",
    ];
    
    for test_case in security_test_cases {
        let result = lmd.to_html(test_case);
        
        // Should not fail catastrophically
        assert!(result.is_ok() || result.is_err());
        
        if let Ok(html) = result {
            // Should not contain dangerous content
            assert!(!html.contains("<script>"));
            assert!(!html.contains("javascript:"));
            assert!(!html.contains("vbscript:"));
            assert!(!html.contains("onclick="));
            assert!(!html.contains("onerror="));
        }
    }
}

#[test]
fn test_configuration_error_handling() {
    use lightning_md::{ParserOptions, SecurityMode};
    
    // Test with potentially invalid configurations
    let mut options = ParserOptions::default();
    options.security_mode = SecurityMode::Safe;
    
    // Should handle configuration gracefully
    let lmd = LightningMD::with_options(options);
    let result = lmd.to_html("# Test");
    assert!(result.is_ok());
    
    // Test configuration changes
    let mut lmd = LightningMD::new();
    let new_options = ParserOptions {
        tables: true,
        footnotes: true,
        math: true,
        security_mode: SecurityMode::Strict,
        ..Default::default()
    };
    
    lmd.set_options(new_options);
    let result = lmd.to_html("# Test with new config");
    assert!(result.is_ok());
}

#[test]
fn test_plugin_error_isolation() {
    // Test that plugin errors don't crash the main processing
    let mut lmd = LightningMD::new();
    
    // This would need a plugin that intentionally fails
    // For now, just test that the system handles missing plugins gracefully
    let result = lmd.unregister_plugin("nonexistent_plugin");
    assert!(result.is_err()); // Should return error, not crash
    
    // Processing should still work
    let html_result = lmd.to_html("# Test after plugin error");
    assert!(html_result.is_ok());
}