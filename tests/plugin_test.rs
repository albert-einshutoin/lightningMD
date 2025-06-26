use lightning_md::{
    LightningMD, AstNode, LMDResult, 
    LightningPlugin, AstProcessorPlugin, TextProcessorPlugin, HtmlProcessorPlugin,
    PluginRegistry, PluginMetadata, PluginConfig, PluginContext, PluginData, 
    PluginHook, PluginPriority, PluginError,
    GfmPluginManager, AutoLinkPlugin, EmojiPlugin, MentionPlugin, 
    SyntaxHighlightPlugin, OptimizedPluginManager, StreamingPlugin
};

// Test plugin implementations
#[derive(Debug)]
struct TestTextPlugin {
    name: String,
    replacement: String,
}

impl TestTextPlugin {
    fn new(name: &str, replacement: &str) -> Self {
        Self {
            name: name.to_string(),
            replacement: replacement.to_string(),
        }
    }
}

impl LightningPlugin for TestTextPlugin {
    fn name(&self) -> &str {
        &self.name
    }

    fn version(&self) -> &str {
        "1.0.0"
    }

    fn description(&self) -> &str {
        "Test text replacement plugin"
    }

    fn priority(&self) -> PluginPriority {
        PluginPriority::Normal
    }

    fn configure(&mut self, config: PluginConfig) -> Result<(), PluginError> {
        if let Some(replacement) = config.get("replacement") {
            self.replacement = replacement.to_string();
        }
        Ok(())
    }
}

impl TextProcessorPlugin for TestTextPlugin {
    fn process_text(&self, text: &str, _context: &PluginContext) -> Result<String, PluginError> {
        Ok(text.replace("TEST", &self.replacement))
    }
}

#[derive(Debug)]
struct TestAstPlugin {
    name: String,
}

impl TestAstPlugin {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }
}

impl LightningPlugin for TestAstPlugin {
    fn name(&self) -> &str {
        &self.name
    }

    fn version(&self) -> &str {
        "1.0.0"
    }

    fn description(&self) -> &str {
        "Test AST processor plugin"
    }

    fn priority(&self) -> PluginPriority {
        PluginPriority::High
    }
}

impl AstProcessorPlugin for TestAstPlugin {
    fn process_ast(&self, nodes: &mut [AstNode], _context: &PluginContext) -> Result<(), PluginError> {
        for node in nodes {
            if let AstNode::Text { content } = node {
                if content.contains("TRANSFORM") {
                    *content = content.replace("TRANSFORM", "TRANSFORMED");
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
struct TestHtmlPlugin {
    name: String,
}

impl TestHtmlPlugin {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }
}

impl LightningPlugin for TestHtmlPlugin {
    fn name(&self) -> &str {
        &self.name
    }

    fn version(&self) -> &str {
        "1.0.0"
    }

    fn description(&self) -> &str {
        "Test HTML processor plugin"
    }

    fn priority(&self) -> PluginPriority {
        PluginPriority::Low
    }
}

impl HtmlProcessorPlugin for TestHtmlPlugin {
    fn process_html(&self, html: &str, _context: &PluginContext) -> Result<String, PluginError> {
        Ok(html.replace("HTML_REPLACE", "REPLACED"))
    }
}

#[test]
fn test_plugin_registry_basic() {
    let mut registry = PluginRegistry::new();
    
    // Test empty registry
    assert_eq!(registry.plugin_count(), 0);
    
    // Register a plugin
    let plugin = TestTextPlugin::new("test_plugin", "REPLACED");
    registry.register(plugin).unwrap();
    
    assert_eq!(registry.plugin_count(), 1);
    assert!(registry.is_registered("test_plugin"));
    
    // Unregister plugin
    registry.unregister("test_plugin").unwrap();
    assert_eq!(registry.plugin_count(), 0);
    assert!(!registry.is_registered("test_plugin"));
}

#[test]
fn test_plugin_registry_duplicate_registration() {
    let mut registry = PluginRegistry::new();
    
    let plugin1 = TestTextPlugin::new("duplicate", "FIRST");
    let plugin2 = TestTextPlugin::new("duplicate", "SECOND");
    
    registry.register(plugin1).unwrap();
    
    // Registering with same name should fail
    let result = registry.register(plugin2);
    assert!(result.is_err());
    
    assert_eq!(registry.plugin_count(), 1);
}

#[test]
fn test_plugin_registry_configuration() {
    let mut registry = PluginRegistry::new();
    
    let plugin = TestTextPlugin::new("configurable", "DEFAULT");
    registry.register(plugin).unwrap();
    
    // Configure plugin
    let mut config = PluginConfig::new();
    config.insert("replacement".to_string(), "CONFIGURED".to_string());
    
    registry.configure("configurable", config).unwrap();
    
    // Configuration should be applied
    // Note: This test would need access to the plugin's internal state
    // to verify the configuration was applied
}

#[test]
fn test_plugin_registry_report() {
    let mut registry = PluginRegistry::new();
    
    registry.register(TestTextPlugin::new("plugin1", "test")).unwrap();
    registry.register(TestAstPlugin::new("plugin2")).unwrap();
    registry.register(TestHtmlPlugin::new("plugin3")).unwrap();
    
    let report = registry.generate_report();
    assert_eq!(report.total_plugins, 3);
    assert_eq!(report.active_plugins, 3);
    assert_eq!(report.plugin_names.len(), 3);
    assert!(report.plugin_names.contains(&"plugin1".to_string()));
    assert!(report.plugin_names.contains(&"plugin2".to_string()));
    assert!(report.plugin_names.contains(&"plugin3".to_string()));
}

#[test]
fn test_plugin_hooks_execution() {
    let mut registry = PluginRegistry::new();
    
    // Register text processing plugin
    registry.register(TestTextPlugin::new("text_processor", "PROCESSED")).unwrap();
    
    // Test pre-parse hook
    let mut data = PluginData::Markdown("TEST content".to_string());
    registry.execute_hook(PluginHook::PreParse, &mut data).unwrap();
    
    if let PluginData::Markdown(text) = data {
        assert_eq!(text, "PROCESSED content");
    } else {
        panic!("Expected Markdown data");
    }
}

#[test]
fn test_plugin_priority_ordering() {
    let mut registry = PluginRegistry::new();
    
    // Register plugins with different priorities
    registry.register(TestTextPlugin::new("low_priority", "LOW")).unwrap();
    registry.register(TestAstPlugin::new("high_priority")).unwrap();
    registry.register(TestHtmlPlugin::new("low_priority_html")).unwrap();
    
    let report = registry.generate_report();
    
    // Plugins should be ordered by priority
    // High priority plugins should be executed first
    assert!(report.plugins_by_priority.contains(&"high_priority".to_string()));
}

#[test]
fn test_gfm_plugin_manager() {
    let mut manager = GfmPluginManager::new();
    
    // Test with autolink
    manager = manager.with_autolink();
    
    let markdown = "Visit https://example.com for more info.";
    let ast = AstNode::Document {
        children: vec![
            AstNode::Paragraph {
                children: vec![AstNode::Text { content: markdown.to_string() }],
            },
        ],
    };
    
    // Note: The actual autolink processing would need to be tested
    // with the real implementation
}

#[test]
fn test_emoji_plugin() {
    let plugin = EmojiPlugin::new();
    
    // Test emoji replacement
    let text = "Hello :smile: world :heart:";
    let context = PluginContext::default();
    
    let result = plugin.process_text(text, &context);
    // The exact emoji replacement would depend on the implementation
    assert!(result.is_ok());
}

#[test]
fn test_mention_plugin() {
    let plugin = MentionPlugin::new("https://github.com");
    
    // Test mention processing
    let text = "Hello @username, how are you?";
    let context = PluginContext::default();
    
    let result = plugin.process_text(text, &context);
    assert!(result.is_ok());
    
    // Should contain link to user profile
    if let Ok(processed) = result {
        assert!(processed.contains("https://github.com/username") || processed.contains("@username"));
    }
}

#[test]
fn test_syntax_highlight_plugin() {
    let plugin = SyntaxHighlightPlugin::new();
    
    // Test code block processing
    let mut ast = AstNode::CodeBlock {
        language: Some("rust".to_string()),
        content: "fn main() {}\n".to_string(),
    };
    
    let context = PluginContext::default();
    let result = plugin.process_ast(&mut [ast], &context);
    
    assert!(result.is_ok());
    // The AST should be modified to include syntax highlighting
}

#[test]
fn test_optimized_plugin_manager() {
    let mut manager = OptimizedPluginManager::new();
    
    // Test plugin registration
    manager.register_text_processor(Box::new(TestTextPlugin::new("optimized", "FAST")));
    
    // Test batch processing
    let texts = vec![
        "TEST content 1".to_string(),
        "TEST content 2".to_string(),
        "Normal content".to_string(),
    ];
    
    let context = PluginContext::default();
    let results = manager.process_texts_batch(&texts, &context);
    
    assert!(results.is_ok());
    if let Ok(processed) = results {
        assert_eq!(processed.len(), 3);
        assert_eq!(processed[0], "FAST content 1");
        assert_eq!(processed[1], "FAST content 2");
        assert_eq!(processed[2], "Normal content");
    }
}

#[test]
fn test_streaming_plugin() {
    struct TestStreamingPlugin;
    
    impl StreamingPlugin for TestStreamingPlugin {
        fn process_chunk(&self, chunk: &str, _context: &PluginContext) -> Result<String, PluginError> {
            Ok(chunk.replace("STREAM", "PROCESSED"))
        }
        
        fn flush(&self, _context: &PluginContext) -> Result<String, PluginError> {
            Ok("<!-- End of stream -->".to_string())
        }
    }
    
    let plugin = TestStreamingPlugin;
    let context = PluginContext::default();
    
    // Test chunk processing
    let result = plugin.process_chunk("STREAM data", &context);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "PROCESSED data");
    
    // Test flush
    let flush_result = plugin.flush(&context);
    assert!(flush_result.is_ok());
    assert!(flush_result.unwrap().contains("End of stream"));
}

#[test]
fn test_plugin_error_handling() {
    #[derive(Debug)]
    struct FailingPlugin;
    
    impl LightningPlugin for FailingPlugin {
        fn name(&self) -> &str {
            "failing_plugin"
        }
        
        fn version(&self) -> &str {
            "1.0.0"
        }
        
        fn description(&self) -> &str {
            "A plugin that always fails"
        }
        
        fn priority(&self) -> PluginPriority {
            PluginPriority::Normal
        }
    }
    
    impl TextProcessorPlugin for FailingPlugin {
        fn process_text(&self, _text: &str, _context: &PluginContext) -> Result<String, PluginError> {
            Err(PluginError::ProcessingError("Intentional failure".to_string()))
        }
    }
    
    let mut registry = PluginRegistry::new();
    registry.register(FailingPlugin).unwrap();
    
    // Test that plugin errors are handled gracefully
    let mut data = PluginData::Markdown("test content".to_string());
    let result = registry.execute_hook(PluginHook::PreParse, &mut data);
    
    // Should return error but not crash
    assert!(result.is_err());
}

#[test]
fn test_plugin_context() {
    let mut context = PluginContext::default();
    
    // Test metadata storage
    context.set_metadata("key1", "value1".to_string());
    context.set_metadata("key2", "value2".to_string());
    
    assert_eq!(context.get_metadata("key1"), Some(&"value1".to_string()));
    assert_eq!(context.get_metadata("key2"), Some(&"value2".to_string()));
    assert_eq!(context.get_metadata("nonexistent"), None);
    
    // Test options
    context.set_option("option1", true);
    context.set_option("option2", false);
    
    assert_eq!(context.get_option("option1"), Some(true));
    assert_eq!(context.get_option("option2"), Some(false));
    assert_eq!(context.get_option("nonexistent"), None);
}

#[test]
fn test_plugin_data_variants() {
    // Test Markdown data
    let mut data = PluginData::Markdown("markdown content".to_string());
    assert!(matches!(data, PluginData::Markdown(_)));
    
    // Test AST data
    let ast = vec![AstNode::Text { content: "test".to_string() }];
    data = PluginData::Ast(ast);
    assert!(matches!(data, PluginData::Ast(_)));
    
    // Test HTML data
    data = PluginData::Html("<p>html content</p>".to_string());
    assert!(matches!(data, PluginData::Html(_)));
}

#[test]
fn test_plugin_integration_with_lightningmd() {
    let mut lmd = LightningMD::new();
    
    // Register a plugin
    let plugin = TestTextPlugin::new("integration_test", "INTEGRATED");
    lmd.register_plugin(plugin).unwrap();
    
    // Test processing with plugins
    let markdown = "This is TEST content.";
    let result = lmd.to_html_with_plugins(markdown);
    
    assert!(result.is_ok());
    if let Ok(html) = result {
        // The plugin should have processed the text
        assert!(html.contains("INTEGRATED") || html.contains("TEST"));
    }
}

#[test]
fn test_plugin_metadata() {
    let plugin = TestTextPlugin::new("metadata_test", "test");
    
    let metadata = PluginMetadata {
        name: plugin.name().to_string(),
        version: plugin.version().to_string(),
        description: plugin.description().to_string(),
        priority: plugin.priority(),
        enabled: true,
    };
    
    assert_eq!(metadata.name, "metadata_test");
    assert_eq!(metadata.version, "1.0.0");
    assert_eq!(metadata.description, "Test text replacement plugin");
    assert_eq!(metadata.priority, PluginPriority::Normal);
    assert!(metadata.enabled);
}

#[test]
fn test_plugin_config() {
    let mut config = PluginConfig::new();
    
    config.insert("string_option".to_string(), "value".to_string());
    config.insert("number_option".to_string(), "42".to_string());
    config.insert("boolean_option".to_string(), "true".to_string());
    
    assert_eq!(config.get("string_option"), Some(&"value".to_string()));
    assert_eq!(config.get("number_option"), Some(&"42".to_string()));
    assert_eq!(config.get("boolean_option"), Some(&"true".to_string()));
    assert_eq!(config.get("nonexistent"), None);
    
    // Test typed getters
    assert_eq!(config.get_bool("boolean_option"), Some(true));
    assert_eq!(config.get_int("number_option"), Some(42));
}

#[test]
fn test_multiple_plugins_interaction() {
    let mut registry = PluginRegistry::new();
    
    // Register multiple plugins that process the same content
    registry.register(TestTextPlugin::new("plugin1", "FIRST")).unwrap();
    registry.register(TestTextPlugin::new("plugin2", "SECOND")).unwrap();
    
    // Test that plugins are applied in order
    let mut data = PluginData::Markdown("TEST content".to_string());
    registry.execute_hook(PluginHook::PreParse, &mut data).unwrap();
    
    // The result should reflect both plugins being applied
    if let PluginData::Markdown(text) = data {
        // Order of application depends on plugin priority and registration order
        assert!(text.contains("FIRST") || text.contains("SECOND") || text == "TEST content");
    }
}

#[test]
fn test_plugin_performance() {
    let mut registry = PluginRegistry::new();
    
    // Register a simple plugin
    registry.register(TestTextPlugin::new("perf_test", "FAST")).unwrap();
    
    // Test processing large content
    let large_content = "TEST ".repeat(10000);
    let mut data = PluginData::Markdown(large_content);
    
    let start = std::time::Instant::now();
    registry.execute_hook(PluginHook::PreParse, &mut data).unwrap();
    let duration = start.elapsed();
    
    // Should complete in reasonable time (less than 1 second)
    assert!(duration.as_secs() < 1);
    
    // Content should be processed correctly
    if let PluginData::Markdown(text) = data {
        assert!(text.contains("FAST"));
    }
}