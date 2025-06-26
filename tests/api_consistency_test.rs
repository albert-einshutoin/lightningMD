use lightning_md::{LightningMD, LMDResult, LMDError};

/// Test API consistency and error handling
#[test]
fn test_api_error_handling_consistency() {
    let mut lmd = LightningMD::new();
    
    // All processing functions should return LMDResult
    let _: LMDResult<String> = lmd.to_html("# Test");
    let _: LMDResult<String> = lmd.to_json("# Test");
    let _: LMDResult<_> = lmd.parse("# Test");
    let _: LMDResult<_> = lmd.analyze_document("# Test");
    let _: LMDResult<String> = lmd.html_to_markdown("<h1>Test</h1>");
}

#[test]
fn test_plugin_api_consistency() {
    use lightning_md::{LightningPlugin, PluginMetadata, PluginHook, PluginConfig, PluginContext, PluginData, PluginError, PluginPriority};
    
    // Mock plugin for testing
    struct TestPlugin {
        metadata: PluginMetadata,
    }
    
    impl LightningPlugin for TestPlugin {
        fn metadata(&self) -> &PluginMetadata {
            &self.metadata
        }
        
        fn supported_hooks(&self) -> Vec<PluginHook> {
            vec![PluginHook::PostParse]
        }
        
        fn initialize(&mut self, _config: PluginConfig) -> Result<(), PluginError> {
            Ok(())
        }
        
        fn execute(&mut self, _context: &mut PluginContext, _data: &mut PluginData) -> Result<(), PluginError> {
            Ok(())
        }
    }
    
    let mut lmd = LightningMD::new();
    let plugin = TestPlugin {
        metadata: PluginMetadata {
            name: "test".to_string(),
            version: "1.0.0".to_string(),
            description: "Test plugin".to_string(),
            authors: vec!["Test".to_string()],
            compatible_versions: vec!["*".to_string()],
            api_version: "1.0.0".to_string(),
            dependencies: vec![],
            capabilities: vec![],
            license: None,
            website: None,
        },
    };
    
    // Plugin functions should now return LMDResult
    let result: LMDResult<()> = lmd.register_plugin(plugin);
    assert!(result.is_ok());
    
    let result: LMDResult<()> = lmd.unregister_plugin("test");
    assert!(result.is_ok());
}

#[test]
fn test_constructor_naming_consistency() {
    // Test consistent constructor patterns
    let _default = LightningMD::new();
    let _blog = LightningMD::blog();
    let _docs = LightningMD::docs();
    let _github = LightningMD::github();
    
    // with_* pattern
    use lightning_md::{ParserOptions, SecurityMode};
    let options = ParserOptions {
        security_mode: SecurityMode::Strict,
        ..Default::default()
    };
    let _custom = LightningMD::with_options(options);
}

#[test]
fn test_method_naming_consistency() {
    let lmd = LightningMD::new();
    
    // to_* pattern for conversions
    let _html: LMDResult<String> = lmd.to_html("# Test");
    let _json: LMDResult<String> = lmd.to_json("# Test");
    
    // parse_* pattern for parsing
    let _ast = lmd.parse("# Test");
    
    // analyze_* pattern for analysis
    let _analysis = lmd.analyze_document("# Test");
    
    // Options access (getter pattern)
    let _options = lmd.options();
    let _security = lmd.security_config();
}

#[test]
fn test_error_type_consistency() {
    let lmd = LightningMD::new();
    
    // Test that all processing functions return consistent error types
    match lmd.to_html("") {
        Ok(_) => (),
        Err(e) => {
            // Should be LMDError
            match e {
                LMDError::ParseError(_) => (),
                LMDError::RenderError(_) => (),
                LMDError::ProcessingError(_) => (),
                LMDError::SecurityError(_) => (),
                LMDError::ConfigError(_) => (),
                LMDError::PluginError(_) => (),
                LMDError::IoError(_) => (),
            }
        }
    }
}

#[test]
fn test_consistent_return_types() {
    let lmd = LightningMD::new();
    
    // Functions that should return LMDResult<String>
    let markdown = "# Test\n\nContent";
    
    let _: LMDResult<String> = lmd.to_html(markdown);
    let _: LMDResult<String> = lmd.to_json(markdown);
    let _: LMDResult<String> = lmd.html_to_markdown("<h1>Test</h1>");
    
    // Functions that return complex types
    let _: LMDResult<_> = lmd.parse(markdown);
    let _: LMDResult<_> = lmd.analyze_document(markdown);
}

#[test]
fn test_math_api_consistency() {
    let lmd = LightningMD::new();
    
    // Math support should be seamlessly integrated
    let markdown_with_math = r#"
# Math Examples

Inline math: $E = mc^2$

Display math:
$$\int_0^1 x^2 dx = \frac{1}{3}$$
"#;
    
    // Should work with all output formats
    let html = lmd.to_html(markdown_with_math).unwrap();
    assert!(html.contains("math inline"));
    assert!(html.contains("math display"));
    
    let json = lmd.to_json(markdown_with_math).unwrap();
    assert!(json.contains("InlineMath"));
    assert!(json.contains("DisplayMath"));
    
    let ast = lmd.parse(markdown_with_math).unwrap();
    // AST should contain math nodes - this would require more detailed checking
    // but the fact it doesn't panic is a good sign
}

#[test]
fn test_security_api_consistency() {
    let lmd = LightningMD::new();
    
    // Security functions should return consistent types
    let markdown = "# Test\n\n<script>alert('xss')</script>";
    
    let result = lmd.to_html_secure(markdown);
    assert!(result.is_ok());
    let (_html, _report) = result.unwrap();
    
    // Sandbox function
    use lightning_md::SandboxConfig;
    let sandbox_config = SandboxConfig::strict();
    let result = lmd.to_html_with_sandbox(markdown, sandbox_config);
    assert!(result.is_ok());
}

#[test]
fn test_performance_api_consistency() {
    let lmd = LightningMD::new();
    
    // Performance-related functions should be consistently named
    let _stats = lmd.get_memory_stats();
    let _metrics = lmd.get_memory_metrics();
    let _report = lmd.generate_memory_efficiency_report();
    let _parallel_stats = lmd.get_parallel_stats();
}

#[test]
fn test_commonmark_api_consistency() {
    use lightning_md::ComplianceLevel;
    
    // CommonMark functions should follow naming patterns
    let _compliant_lmd = LightningMD::with_commonmark_compliance(ComplianceLevel::Full);
    
    let lmd = LightningMD::new();
    let _test_result = lmd.run_commonmark_compliance_test();
    let _validation = lmd.validate_commonmark("# Test");
}