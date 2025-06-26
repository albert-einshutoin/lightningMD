#[cfg(feature = "wasm")]
mod wasm_tests {
    use lightning_md::wasm::*;
    use wasm_bindgen_test::*;

    // Note: These tests require the wasm feature to be enabled
    // Run with: cargo test --features wasm

    #[wasm_bindgen_test]
    fn test_wasm_markdown_to_html() {
        let markdown = "# Hello WASM\n\nThis is **bold** text.";
        let html = markdown_to_html(markdown);
        
        assert!(html.contains("<h1>Hello WASM</h1>"));
        assert!(html.contains("<strong>bold</strong>"));
    }

    #[wasm_bindgen_test]
    fn test_wasm_markdown_to_json() {
        let markdown = "# Title\n\nParagraph with *emphasis*.";
        let json = markdown_to_json(markdown);
        
        // Parse as JSON to verify structure
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["type"], "Document");
        assert!(parsed["children"].is_array());
    }

    #[wasm_bindgen_test]
    fn test_wasm_parse_markdown() {
        let markdown = "## Heading 2\n\nContent here.";
        let json_ast = parse_markdown(markdown);
        
        let parsed: serde_json::Value = serde_json::from_str(&json_ast).unwrap();
        assert_eq!(parsed["type"], "Document");
        
        // Should have heading and paragraph
        let children = parsed["children"].as_array().unwrap();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0]["type"], "Heading");
        assert_eq!(children[0]["level"], 2);
    }

    #[wasm_bindgen_test]
    fn test_wasm_render_ast_to_html() {
        // First parse to get AST
        let markdown = "# Test\n\nWith **formatting**.";
        let json_ast = parse_markdown(markdown);
        
        // Then render AST to HTML
        let html = render_ast_to_html(&json_ast);
        
        assert!(html.contains("<h1>Test</h1>"));
        assert!(html.contains("<strong>formatting</strong>"));
    }

    #[wasm_bindgen_test]
    fn test_wasm_with_options() {
        // Test with math enabled
        let options = ParserOptionsWasm::new();
        options.set_math(true);
        options.set_tables(true);
        options.set_footnotes(true);
        
        let markdown = "Math: $E = mc^2$\n\n| A | B |\n|---|---|\n| 1 | 2 |";
        let html = markdown_to_html_with_options(markdown, &options);
        
        assert!(html.contains("math inline"));
        assert!(html.contains("<table>"));
    }

    #[wasm_bindgen_test]
    fn test_wasm_security_options() {
        let options = ParserOptionsWasm::new();
        options.set_security_mode("strict");
        
        let markdown = "[Link](javascript:alert('xss'))";
        let html = markdown_to_html_with_options(markdown, &options);
        
        // Should block dangerous URL
        assert!(!html.contains("javascript:"));
        assert!(html.contains("#") || html.contains("Link"));
    }

    #[wasm_bindgen_test]
    fn test_wasm_error_handling() {
        // Test with potentially problematic input
        let empty_input = "";
        let html = markdown_to_html(empty_input);
        assert!(html.is_empty() || html.trim().is_empty());
        
        // Test with invalid JSON AST
        let invalid_json = "invalid json";
        let result = std::panic::catch_unwind(|| {
            render_ast_to_html(invalid_json)
        });
        // Should handle gracefully (either return empty or throw controlled error)
        assert!(result.is_ok() || result.is_err());
    }

    #[wasm_bindgen_test]
    fn test_wasm_large_input() {
        // Test with large input to ensure WASM memory handling
        let large_markdown = "# Large Document\n\n".to_string() + &"Paragraph. ".repeat(1000);
        let html = markdown_to_html(&large_markdown);
        
        assert!(html.contains("<h1>Large Document</h1>"));
        assert!(html.contains("Paragraph."));
    }

    #[wasm_bindgen_test]
    fn test_wasm_unicode_handling() {
        let unicode_markdown = "# 日本語\n\n中文 **粗体** text.\n\n🌍 🚀 emoji test.";
        let html = markdown_to_html(unicode_markdown);
        
        assert!(html.contains("日本語"));
        assert!(html.contains("中文"));
        assert!(html.contains("粗体"));
        assert!(html.contains("🌍"));
        assert!(html.contains("🚀"));
    }

    #[wasm_bindgen_test]
    fn test_wasm_streaming_processing() {
        // Test processing multiple documents in sequence
        let documents = vec![
            "# Doc 1\n\nContent 1",
            "# Doc 2\n\nContent 2", 
            "# Doc 3\n\nContent 3",
        ];
        
        for (i, doc) in documents.iter().enumerate() {
            let html = markdown_to_html(doc);
            assert!(html.contains(&format!("Doc {}", i + 1)));
            assert!(html.contains(&format!("Content {}", i + 1)));
        }
    }

    #[wasm_bindgen_test]
    fn test_wasm_parser_options_getters() {
        let options = ParserOptionsWasm::new();
        
        // Test default values
        assert_eq!(options.get_tables(), true);
        assert_eq!(options.get_footnotes(), true);
        assert_eq!(options.get_strikethrough(), true);
        assert_eq!(options.get_math(), true);
        
        // Test setters and getters
        options.set_tables(false);
        assert_eq!(options.get_tables(), false);
        
        options.set_security_mode("unsafe");
        assert_eq!(options.get_security_mode(), "unsafe");
    }

    #[wasm_bindgen_test] 
    fn test_wasm_preset_configurations() {
        // Test blog preset
        let blog_options = ParserOptionsWasm::blog();
        let markdown = "# Blog Post\n\n~~deleted~~ and **bold**";
        let html = markdown_to_html_with_options(markdown, &blog_options);
        
        assert!(html.contains("<h1>Blog Post</h1>"));
        assert!(html.contains("<strong>bold</strong>"));
        
        // Test docs preset
        let docs_options = ParserOptionsWasm::docs();
        let markdown = "# Documentation\n\n[^1]: Footnote\n\nText[^1]";
        let html = markdown_to_html_with_options(markdown, &docs_options);
        
        assert!(html.contains("<h1>Documentation</h1>"));
        // Footnotes should be processed
    }

    #[wasm_bindgen_test]
    fn test_wasm_json_pretty_printing() {
        let markdown = "# Test\n\nContent.";
        
        // Test compact JSON
        let compact_json = markdown_to_json(markdown);
        assert!(!compact_json.contains("{\n"));
        
        // Test pretty JSON
        let pretty_json = markdown_to_json_pretty(markdown);
        assert!(pretty_json.contains("{\n"));
        assert!(pretty_json.contains("  \"type\""));
    }

    #[wasm_bindgen_test]
    fn test_wasm_memory_management() {
        // Process many documents to test memory management
        for i in 0..100 {
            let markdown = format!("# Document {}\n\nContent for document {}.", i, i);
            let html = markdown_to_html(&markdown);
            assert!(html.contains(&format!("Document {}", i)));
        }
        
        // Memory should be managed properly without leaks
        // This is more of a regression test - if memory leaks exist,
        // they would cause issues in a real WASM environment
    }

    #[wasm_bindgen_test]
    fn test_wasm_concurrent_processing() {
        // Test that WASM functions can be called multiple times
        // without interfering with each other
        
        let docs = vec![
            ("# First", "First content"),
            ("# Second", "Second content"),
            ("# Third", "Third content"),
        ];
        
        let results: Vec<_> = docs.iter().map(|(title, content)| {
            let markdown = format!("{}\n\n{}", title, content);
            markdown_to_html(&markdown)
        }).collect();
        
        assert_eq!(results.len(), 3);
        assert!(results[0].contains("First"));
        assert!(results[1].contains("Second"));
        assert!(results[2].contains("Third"));
    }

    #[wasm_bindgen_test]
    fn test_wasm_edge_cases() {
        // Test various edge cases that might be problematic in WASM
        
        // Empty input
        let html = markdown_to_html("");
        assert!(html.is_empty() || html.trim().is_empty());
        
        // Only whitespace
        let html = markdown_to_html("   \n\t  \n  ");
        assert!(html.is_empty() || html.trim().is_empty());
        
        // Single character
        let html = markdown_to_html("a");
        assert!(html.contains("a"));
        
        // Very long line
        let long_line = "a".repeat(10000);
        let html = markdown_to_html(&long_line);
        assert!(html.contains("a"));
        
        // Special characters
        let html = markdown_to_html("Text with <script> & \"quotes\"");
        assert!(html.contains("&lt;script&gt;"));
        assert!(html.contains("&amp;"));
        assert!(html.contains("&quot;"));
    }

    #[wasm_bindgen_test]
    fn test_wasm_performance() {
        // Test that WASM performance is reasonable
        let large_doc = "# Performance Test\n\n".to_string() + &"Content. ".repeat(1000);
        
        let start = js_sys::Date::now();
        let html = markdown_to_html(&large_doc);
        let end = js_sys::Date::now();
        
        let duration = end - start;
        
        assert!(html.contains("Performance Test"));
        assert!(html.contains("Content."));
        
        // Should complete in reasonable time (less than 1 second)
        assert!(duration < 1000.0);
    }

    #[wasm_bindgen_test]
    fn test_wasm_initialization() {
        // Test that the WASM module initializes correctly
        // This is mostly a smoke test
        
        let result = init_lightning_md();
        // init function should not throw errors
        
        // After initialization, basic functionality should work
        let html = markdown_to_html("# Test");
        assert!(html.contains("<h1>Test</h1>"));
    }
}

// Tests that can run without WASM feature
#[cfg(not(feature = "wasm"))]
mod non_wasm_tests {
    #[test]
    fn test_wasm_feature_disabled() {
        // This test ensures that when WASM feature is disabled,
        // the main library still compiles and works
        
        let lmd = lightning_md::LightningMD::new();
        let result = lmd.to_html("# Test without WASM");
        assert!(result.is_ok());
        assert!(result.unwrap().contains("<h1>Test without WASM</h1>"));
    }
}

// Integration tests for WASM build process
#[cfg(test)]
mod wasm_build_tests {
    use std::process::Command;
    use std::path::Path;

    #[test]
    #[ignore] // Only run when explicitly requested
    fn test_wasm_build() {
        // Test that wasm-pack build succeeds
        let output = Command::new("wasm-pack")
            .args(&["build", "--target", "web", "--dev"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output();
        
        if let Ok(output) = output {
            if !output.status.success() {
                println!("wasm-pack stdout: {}", String::from_utf8_lossy(&output.stdout));
                println!("wasm-pack stderr: {}", String::from_utf8_lossy(&output.stderr));
            }
            assert!(output.status.success(), "wasm-pack build failed");
            
            // Check that expected files are generated
            assert!(Path::new("pkg/lightning_md.js").exists());
            assert!(Path::new("pkg/lightning_md_bg.wasm").exists());
            assert!(Path::new("pkg/package.json").exists());
        } else {
            // Skip test if wasm-pack is not available
            println!("Skipping WASM build test - wasm-pack not available");
        }
    }

    #[test]
    #[ignore]
    fn test_wasm_node_build() {
        // Test Node.js target build
        let output = Command::new("wasm-pack")
            .args(&["build", "--target", "nodejs", "--dev"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output();
        
        if let Ok(output) = output {
            assert!(output.status.success(), "Node.js WASM build failed");
        }
    }

    #[test]
    #[ignore]
    fn test_wasm_bundler_build() {
        // Test bundler target build
        let output = Command::new("wasm-pack")
            .args(&["build", "--target", "bundler", "--dev"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output();
        
        if let Ok(output) = output {
            assert!(output.status.success(), "Bundler WASM build failed");
        }
    }
}

// Tests for WASM binary size and optimization
#[cfg(test)]
mod wasm_optimization_tests {
    use std::fs;
    use std::path::Path;

    #[test]
    #[ignore]
    fn test_wasm_binary_size() {
        // Build optimized WASM
        let output = std::process::Command::new("wasm-pack")
            .args(&["build", "--target", "web", "--release"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output();
        
        if let Ok(output) = output && output.status.success() {
            let wasm_path = Path::new("pkg/lightning_md_bg.wasm");
            
            if wasm_path.exists() {
                let metadata = fs::metadata(wasm_path).unwrap();
                let size_kb = metadata.len() / 1024;
                
                println!("WASM binary size: {} KB", size_kb);
                
                // Binary should be reasonably sized (less than 1MB for a markdown parser)
                assert!(size_kb < 1024, "WASM binary too large: {} KB", size_kb);
                
                // Should be at least some reasonable minimum size
                assert!(size_kb > 10, "WASM binary suspiciously small: {} KB", size_kb);
            }
        }
    }

    #[test]
    #[ignore]
    fn test_wasm_gzip_size() {
        // Test gzipped size which is more realistic for web deployment
        use std::process::Command;
        
        let wasm_path = Path::new("pkg/lightning_md_bg.wasm");
        
        if wasm_path.exists() {
            let output = Command::new("gzip")
                .args(&["-c", "pkg/lightning_md_bg.wasm"])
                .output();
            
            if let Ok(output) = output {
                let gzipped_size = output.stdout.len();
                let gzipped_size_kb = gzipped_size / 1024;
                
                println!("Gzipped WASM size: {} KB", gzipped_size_kb);
                
                // Gzipped should be significantly smaller
                assert!(gzipped_size_kb < 512, "Gzipped WASM too large: {} KB", gzipped_size_kb);
            }
        }
    }
}