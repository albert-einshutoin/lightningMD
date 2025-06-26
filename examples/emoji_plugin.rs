//! Example Plugin: Emoji Replacer
//!
//! This plugin demonstrates how to create a type-safe plugin using the LightningMD Plugin SDK.
//! It replaces text emoticons with Unicode emoji characters.

use lightning_md::plugin_sdk::*;
use lightning_md::{plugin_metadata, AstNode, PluginData, PluginContext, PluginHook, PluginConfig, PluginError, PluginPriority};
use std::collections::HashMap;

/// Emoji replacement plugin
pub struct EmojiPlugin {
    metadata: PluginMetadata,
    emoji_map: HashMap<String, String>,
    enabled: bool,
}

impl EmojiPlugin {
    /// Create a new emoji plugin
    pub fn new() -> Self {
        let mut emoji_map = HashMap::new();
        
        // Basic emoticon to emoji mappings
        emoji_map.insert(":)".to_string(), "😊".to_string());
        emoji_map.insert(":-)".to_string(), "😊".to_string());
        emoji_map.insert(":(".to_string(), "😢".to_string());
        emoji_map.insert(":-(".to_string(), "😢".to_string());
        emoji_map.insert(":D".to_string(), "😃".to_string());
        emoji_map.insert(":-D".to_string(), "😃".to_string());
        emoji_map.insert(";)".to_string(), "😉".to_string());
        emoji_map.insert(";-)".to_string(), "😉".to_string());
        emoji_map.insert(":P".to_string(), "😛".to_string());
        emoji_map.insert(":-P".to_string(), "😛".to_string());
        emoji_map.insert(":o".to_string(), "😮".to_string());
        emoji_map.insert(":-o".to_string(), "😮".to_string());
        emoji_map.insert("<3".to_string(), "❤️".to_string());
        emoji_map.insert("</3".to_string(), "💔".to_string());
        emoji_map.insert(":thumbsup:".to_string(), "👍".to_string());
        emoji_map.insert(":thumbsdown:".to_string(), "👎".to_string());
        emoji_map.insert(":fire:".to_string(), "🔥".to_string());
        emoji_map.insert(":rocket:".to_string(), "🚀".to_string());
        emoji_map.insert(":heart:".to_string(), "❤️".to_string());
        emoji_map.insert(":star:".to_string(), "⭐".to_string());
        
        Self {
            metadata: plugin_metadata!(
                name: "emoji_replacer",
                version: "1.0.0",
                description: "Replaces text emoticons with Unicode emoji characters",
                authors: ["LightningMD Team"],
                capabilities: ["text_processing", "emoji_replacement"],
                license: "MIT",
                website: "https://github.com/lightning-md/plugins/emoji",
            ),
            emoji_map,
            enabled: true,
        }
    }
    
    /// Process text and replace emoticons with emojis
    fn replace_emoticons(&self, text: &str) -> String {
        if !self.enabled {
            return text.to_string();
        }
        
        let mut result = text.to_string();
        
        // Replace emoticons with emojis
        for (emoticon, emoji) in &self.emoji_map {
            result = result.replace(emoticon, emoji);
        }
        
        result
    }
    
    /// Process AST nodes recursively
    fn process_ast_node(&self, node: &mut AstNode) {
        match node {
            AstNode::Text { content } => {
                *content = self.replace_emoticons(content);
            }
            AstNode::Paragraph { children } => {
                for child in children {
                    self.process_ast_node(child);
                }
            }
            AstNode::Heading { children, .. } => {
                for child in children {
                    self.process_ast_node(child);
                }
            }
            AstNode::Strong { children } => {
                for child in children {
                    self.process_ast_node(child);
                }
            }
            AstNode::Emphasis { children } => {
                for child in children {
                    self.process_ast_node(child);
                }
            }
            AstNode::Link { children, .. } => {
                for child in children {
                    self.process_ast_node(child);
                }
            }
            AstNode::List { children, .. } => {
                for child in children {
                    self.process_ast_node(child);
                }
            }
            AstNode::ListItem { children } => {
                for child in children {
                    self.process_ast_node(child);
                }
            }
            AstNode::BlockQuote { children } => {
                for child in children {
                    self.process_ast_node(child);
                }
            }
            // Other node types don't need text processing
            _ => {}
        }
    }
}

impl LightningPlugin for EmojiPlugin {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }
    
    fn priority(&self) -> PluginPriority {
        PluginPriority::Normal
    }
    
    fn supported_hooks(&self) -> Vec<PluginHook> {
        vec![PluginHook::PostParse, PluginHook::NodeProcess]
    }
    
    fn initialize(&mut self, config: PluginConfig) -> Result<(), PluginError> {
        self.enabled = config.enabled;
        
        // Check for custom emoji mappings in settings
        if let Some(custom_emojis) = config.settings.get("custom_mappings") {
            if let Some(mappings) = custom_emojis.as_object() {
                for (key, value) in mappings {
                    if let Some(emoji_str) = value.as_str() {
                        self.emoji_map.insert(key.clone(), emoji_str.to_string());
                    }
                }
            }
        }
        
        Ok(())
    }
    
    fn validate_config(&self, config: &PluginConfig) -> Result<(), PluginError> {
        // Validate custom emoji mappings if provided
        if let Some(custom_emojis) = config.settings.get("custom_mappings") {
            if !custom_emojis.is_object() {
                return Err(PluginError::ConfigError(
                    "custom_mappings must be an object".to_string()
                ));
            }
        }
        
        Ok(())
    }
    
    fn execute(&mut self, context: &mut PluginContext, data: &mut PluginData) -> Result<(), PluginError> {
        match context.hook {
            PluginHook::PostParse => {
                if let PluginData::Ast(ref mut nodes) = data {
                    for node in nodes {
                        self.process_ast_node(node);
                    }
                }
            }
            PluginHook::NodeProcess => {
                // Individual node processing
                if let PluginData::Custom(ref mut custom_data) = data {
                    if let Some(text_value) = custom_data.get_mut("text") {
                        if let Some(text) = text_value.as_str() {
                            let processed = self.replace_emoticons(text);
                            *text_value = serde_json::Value::String(processed);
                        }
                    }
                }
            }
            _ => {
                // This plugin doesn't handle other hooks
                return Err(PluginError::ProcessingError(
                    format!("Unsupported hook: {:?}", context.hook)
                ));
            }
        }
        
        Ok(())
    }
}

impl AstProcessorPlugin for EmojiPlugin {
    fn process_ast(&mut self, ast: &mut Vec<AstNode>, _context: &PluginContext) -> Result<(), PluginError> {
        for node in ast {
            self.process_ast_node(node);
        }
        Ok(())
    }
}

impl TextProcessorPlugin for EmojiPlugin {
    fn process_text(&mut self, text: &mut String, _context: &PluginContext) -> Result<(), PluginError> {
        *text = self.replace_emoticons(text);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lightning_md::LightningMD;
    
    #[test]
    fn test_emoji_plugin_basic() {
        let mut lmd = LightningMD::new();
        let plugin = EmojiPlugin::new();
        
        // Register the plugin
        lmd.register_plugin(plugin).unwrap();
        
        // Test emoji replacement
        let markdown = "Hello :) This is great :D I love it <3";
        let result = lmd.to_html_with_plugins(markdown).unwrap();
        
        assert!(result.contains("😊"));
        assert!(result.contains("😃"));
        assert!(result.contains("❤️"));
    }
    
    #[test]
    fn test_emoji_plugin_config() {
        let mut plugin = EmojiPlugin::new();
        
        // Test with custom emoji mappings
        let mut settings = HashMap::new();
        let mut custom_mappings = serde_json::Map::new();
        custom_mappings.insert(":custom:".to_string(), serde_json::Value::String("🌟".to_string()));
        settings.insert("custom_mappings".to_string(), serde_json::Value::Object(custom_mappings));
        
        let config = PluginConfig {
            enabled: true,
            settings,
            priority: Some(PluginPriority::High),
        };
        
        plugin.initialize(config).unwrap();
        
        let result = plugin.replace_emoticons("Hello :custom: world");
        assert_eq!(result, "Hello 🌟 world");
    }
    
    #[test]
    fn test_emoji_plugin_metadata() {
        let plugin = EmojiPlugin::new();
        let metadata = plugin.metadata();
        
        assert_eq!(metadata.name, "emoji_replacer");
        assert_eq!(metadata.version, "1.0.0");
        assert!(metadata.capabilities.contains(&"emoji_replacement".to_string()));
    }
    
    #[test]
    fn test_emoji_plugin_validation() {
        let plugin = EmojiPlugin::new();
        
        // Valid config
        let valid_config = PluginConfig::default();
        assert!(plugin.validate_config(&valid_config).is_ok());
        
        // Invalid config
        let mut invalid_settings = HashMap::new();
        invalid_settings.insert("custom_mappings".to_string(), serde_json::Value::String("invalid".to_string()));
        let invalid_config = PluginConfig {
            enabled: true,
            settings: invalid_settings,
            priority: None,
        };
        
        assert!(plugin.validate_config(&invalid_config).is_err());
    }
}

/// Example usage function
pub fn example_usage() {
    println!("🔌 LightningMD Plugin SDK Example: Emoji Replacer");
    println!("═══════════════════════════════════════════════");
    
    let mut lmd = LightningMD::new();
    let plugin = EmojiPlugin::new();
    
    // Register the plugin
    if let Err(e) = lmd.register_plugin(plugin) {
        eprintln!("Failed to register plugin: {}", e);
        return;
    }
    
    // Test markdown with emoticons
    let test_cases = vec![
        "Hello :) How are you?",
        "This is amazing :D I'm so happy!",
        "I love this <3 and that :fire:",
        "Good job :thumbsup: Keep it up!",
        "Rocket to the moon :rocket: :star:",
    ];
    
    for (i, markdown) in test_cases.iter().enumerate() {
        println!("\n📝 Test Case {}: {}", i + 1, markdown);
        
        match lmd.to_html_with_plugins(markdown) {
            Ok(html) => {
                println!("📄 Result: {}", html);
            }
            Err(e) => {
                eprintln!("❌ Error: {}", e);
            }
        }
    }
    
    // Show plugin report
    let report = lmd.get_plugin_report();
    println!("\n{}", report.format_report());
}

fn main() {
    example_usage();
}