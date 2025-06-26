//! Plugin SDK - Type-Safe Plugin Development Kit
//!
//! This module provides a comprehensive, type-safe API for developing
//! LightningMD plugins with compile-time safety, runtime validation,
//! and extensive documentation support.

use crate::{AstNode, LMDResult, LMDError};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use serde::{Serialize, Deserialize};

/// Plugin API version for compatibility checking
pub const PLUGIN_API_VERSION: &str = "1.0.0";

/// Plugin lifecycle hooks
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginHook {
    /// Called before parsing starts
    PreParse,
    /// Called after parsing, before any processing
    PostParse,
    /// Called before rendering
    PreRender,
    /// Called after rendering
    PostRender,
    /// Called when processing specific node types
    NodeProcess,
}

/// Plugin priority for execution order
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PluginPriority {
    /// Execute first (system plugins)
    Highest = 100,
    /// High priority (core extensions)
    High = 75,
    /// Normal priority (most plugins)
    Normal = 50,
    /// Low priority (cleanup/finalization)
    Low = 25,
    /// Execute last (debugging/logging)
    Lowest = 0,
}

/// Plugin metadata and information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginMetadata {
    /// Plugin name (must be unique)
    pub name: String,
    /// Plugin version
    pub version: String,
    /// Plugin description
    pub description: String,
    /// Plugin author(s)
    pub authors: Vec<String>,
    /// Compatible LightningMD versions
    pub compatible_versions: Vec<String>,
    /// Required API version
    pub api_version: String,
    /// Plugin dependencies
    pub dependencies: Vec<String>,
    /// Plugin capabilities/features
    pub capabilities: Vec<String>,
    /// Plugin license
    pub license: Option<String>,
    /// Plugin website/repository
    pub website: Option<String>,
}

/// Plugin configuration schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginConfig {
    /// Is plugin enabled?
    pub enabled: bool,
    /// Plugin-specific settings
    pub settings: HashMap<String, serde_json::Value>,
    /// Plugin priority override
    pub priority: Option<PluginPriority>,
}

/// Plugin execution context
#[derive(Debug, Clone)]
pub struct PluginContext {
    /// Current processing stage
    pub hook: PluginHook,
    /// Plugin configuration
    pub config: PluginConfig,
    /// Shared data between plugins
    pub shared_data: Arc<RwLock<HashMap<String, serde_json::Value>>>,
    /// Processing statistics
    pub stats: PluginStats,
}

/// Plugin execution statistics
#[derive(Debug, Clone, Default)]
pub struct PluginStats {
    /// Number of times plugin was executed
    pub execution_count: usize,
    /// Total execution time (nanoseconds)
    pub total_execution_time: u64,
    /// Number of nodes processed
    pub nodes_processed: usize,
    /// Number of errors encountered
    pub error_count: usize,
}

/// Plugin error types
#[derive(Debug, Clone)]
pub enum PluginError {
    /// Configuration error
    ConfigError(String),
    /// Processing error
    ProcessingError(String),
    /// Dependency missing
    DependencyError(String),
    /// API version incompatible
    VersionError(String),
    /// Plugin disabled or not found
    NotAvailableError(String),
}

impl std::fmt::Display for PluginError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PluginError::ConfigError(msg) => write!(f, "Plugin configuration error: {}", msg),
            PluginError::ProcessingError(msg) => write!(f, "Plugin processing error: {}", msg),
            PluginError::DependencyError(msg) => write!(f, "Plugin dependency error: {}", msg),
            PluginError::VersionError(msg) => write!(f, "Plugin version error: {}", msg),
            PluginError::NotAvailableError(msg) => write!(f, "Plugin not available: {}", msg),
        }
    }
}

impl std::error::Error for PluginError {}

/// Core plugin trait with type safety
pub trait LightningPlugin: Send + Sync {
    /// Get plugin metadata
    fn metadata(&self) -> &PluginMetadata;
    
    /// Get plugin priority
    fn priority(&self) -> PluginPriority {
        PluginPriority::Normal
    }
    
    /// Get supported hooks
    fn supported_hooks(&self) -> Vec<PluginHook>;
    
    /// Initialize plugin with configuration
    fn initialize(&mut self, config: PluginConfig) -> Result<(), PluginError>;
    
    /// Validate plugin configuration
    fn validate_config(&self, config: &PluginConfig) -> Result<(), PluginError> {
        if !config.enabled {
            return Ok(());
        }
        // Default implementation accepts any config
        Ok(())
    }
    
    /// Execute plugin at specified hook
    fn execute(&mut self, context: &mut PluginContext, data: &mut PluginData) -> Result<(), PluginError>;
    
    /// Cleanup resources when plugin is disabled
    fn cleanup(&mut self) -> Result<(), PluginError> {
        Ok(())
    }
}

/// Data passed to plugins during execution
#[derive(Debug)]
pub enum PluginData {
    /// Markdown text (pre-parse)
    Markdown(String),
    /// AST nodes (post-parse, pre-render)
    Ast(Vec<AstNode>),
    /// HTML output (post-render)
    Html(String),
    /// Custom data for specialized plugins
    Custom(HashMap<String, serde_json::Value>),
}

/// Type-safe plugin trait for AST processing plugins
pub trait AstProcessorPlugin: LightningPlugin {
    /// Process AST nodes with type safety
    fn process_ast(&mut self, ast: &mut Vec<AstNode>, context: &PluginContext) -> Result<(), PluginError>;
}

/// Type-safe plugin trait for text processing plugins
pub trait TextProcessorPlugin: LightningPlugin {
    /// Process raw markdown text
    fn process_text(&mut self, text: &mut String, context: &PluginContext) -> Result<(), PluginError>;
}

/// Type-safe plugin trait for HTML post-processing plugins
pub trait HtmlProcessorPlugin: LightningPlugin {
    /// Process rendered HTML
    fn process_html(&mut self, html: &mut String, context: &PluginContext) -> Result<(), PluginError>;
}

/// Plugin registry with type safety and lifecycle management
pub struct PluginRegistry {
    /// Registered plugins
    plugins: HashMap<String, Box<dyn LightningPlugin>>,
    /// Plugin configurations
    configs: HashMap<String, PluginConfig>,
    /// Plugin execution order cache
    execution_order: Vec<String>,
    /// Plugin statistics
    stats: HashMap<String, PluginStats>,
}

impl PluginRegistry {
    /// Create a new plugin registry
    pub fn new() -> Self {
        Self {
            plugins: HashMap::new(),
            configs: HashMap::new(),
            execution_order: Vec::new(),
            stats: HashMap::new(),
        }
    }
    
    /// Register a plugin with the registry
    pub fn register<P: LightningPlugin + 'static>(&mut self, mut plugin: P) -> Result<(), PluginError> {
        let metadata = plugin.metadata().clone();
        
        // Validate API version compatibility
        if metadata.api_version != PLUGIN_API_VERSION {
            return Err(PluginError::VersionError(format!(
                "Plugin {} requires API version {}, but current version is {}",
                metadata.name, metadata.api_version, PLUGIN_API_VERSION
            )));
        }
        
        // Check for duplicate names
        if self.plugins.contains_key(&metadata.name) {
            return Err(PluginError::ConfigError(format!(
                "Plugin with name '{}' is already registered",
                metadata.name
            )));
        }
        
        // Initialize with default config
        let default_config = PluginConfig {
            enabled: true,
            settings: HashMap::new(),
            priority: Some(plugin.priority()),
        };
        
        plugin.initialize(default_config.clone())?;
        
        self.configs.insert(metadata.name.clone(), default_config);
        self.stats.insert(metadata.name.clone(), PluginStats::default());
        self.plugins.insert(metadata.name.clone(), Box::new(plugin));
        
        // Recalculate execution order
        self.recalculate_execution_order();
        
        Ok(())
    }
    
    /// Unregister a plugin
    pub fn unregister(&mut self, plugin_name: &str) -> Result<(), PluginError> {
        if let Some(mut plugin) = self.plugins.remove(plugin_name) {
            plugin.cleanup()?;
            self.configs.remove(plugin_name);
            self.stats.remove(plugin_name);
            self.recalculate_execution_order();
            Ok(())
        } else {
            Err(PluginError::NotAvailableError(format!(
                "Plugin '{}' is not registered",
                plugin_name
            )))
        }
    }
    
    /// Configure a plugin
    pub fn configure(&mut self, plugin_name: &str, config: PluginConfig) -> Result<(), PluginError> {
        if let Some(plugin) = self.plugins.get_mut(plugin_name) {
            plugin.validate_config(&config)?;
            plugin.initialize(config.clone())?;
            self.configs.insert(plugin_name.to_string(), config);
            self.recalculate_execution_order();
            Ok(())
        } else {
            Err(PluginError::NotAvailableError(format!(
                "Plugin '{}' is not registered",
                plugin_name
            )))
        }
    }
    
    /// Execute plugins for a specific hook
    pub fn execute_hook(&mut self, hook: PluginHook, data: &mut PluginData) -> Result<(), PluginError> {
        let shared_data = Arc::new(RwLock::new(HashMap::new()));
        
        for plugin_name in &self.execution_order.clone() {
            if let Some(config) = self.configs.get(plugin_name).cloned() {
                if !config.enabled {
                    continue;
                }
                
                if let Some(plugin) = self.plugins.get_mut(plugin_name) {
                    if !plugin.supported_hooks().contains(&hook) {
                        continue;
                    }
                    
                    let start_time = std::time::Instant::now();
                    
                    let mut context = PluginContext {
                        hook,
                        config,
                        shared_data: shared_data.clone(),
                        stats: self.stats.get(plugin_name).cloned().unwrap_or_default(),
                    };
                    
                    let result = plugin.execute(&mut context, data);
                    
                    // Update statistics
                    let execution_time = start_time.elapsed().as_nanos() as u64;
                    if let Some(stats) = self.stats.get_mut(plugin_name) {
                        stats.execution_count += 1;
                        stats.total_execution_time += execution_time;
                        if let PluginData::Ast(nodes) = data {
                            stats.nodes_processed += nodes.len();
                        }
                        if result.is_err() {
                            stats.error_count += 1;
                        }
                    }
                    
                    result?;
                }
            }
        }
        
        Ok(())
    }
    
    /// Get plugin metadata
    pub fn get_plugin_metadata(&self, plugin_name: &str) -> Option<&PluginMetadata> {
        self.plugins.get(plugin_name).map(|p| p.metadata())
    }
    
    /// Get all registered plugin names
    pub fn get_plugin_names(&self) -> Vec<String> {
        self.plugins.keys().cloned().collect()
    }
    
    /// Get plugin statistics
    pub fn get_plugin_stats(&self, plugin_name: &str) -> Option<&PluginStats> {
        self.stats.get(plugin_name)
    }
    
    /// Get all plugin statistics
    pub fn get_all_stats(&self) -> &HashMap<String, PluginStats> {
        &self.stats
    }
    
    /// Generate plugin registry report
    pub fn generate_report(&self) -> PluginRegistryReport {
        let mut enabled_plugins = 0;
        let mut disabled_plugins = 0;
        let mut total_executions = 0;
        let mut total_errors = 0;
        
        for (name, config) in &self.configs {
            if config.enabled {
                enabled_plugins += 1;
            } else {
                disabled_plugins += 1;
            }
            
            if let Some(stats) = self.stats.get(name) {
                total_executions += stats.execution_count;
                total_errors += stats.error_count;
            }
        }
        
        PluginRegistryReport {
            total_plugins: self.plugins.len(),
            enabled_plugins,
            disabled_plugins,
            total_executions,
            total_errors,
            execution_order: self.execution_order.clone(),
            plugin_details: self.plugins.iter().map(|(name, plugin)| {
                PluginDetail {
                    name: name.clone(),
                    metadata: plugin.metadata().clone(),
                    config: self.configs.get(name).cloned().unwrap_or_default(),
                    stats: self.stats.get(name).cloned().unwrap_or_default(),
                }
            }).collect(),
        }
    }
    
    /// Recalculate plugin execution order based on priorities
    fn recalculate_execution_order(&mut self) {
        let mut plugins_with_priority: Vec<(String, PluginPriority)> = self.plugins
            .iter()
            .map(|(name, plugin)| {
                let priority = self.configs
                    .get(name)
                    .and_then(|c| c.priority)
                    .unwrap_or_else(|| plugin.priority());
                (name.clone(), priority)
            })
            .collect();
        
        // Sort by priority (highest first)
        plugins_with_priority.sort_by(|a, b| b.1.cmp(&a.1));
        
        self.execution_order = plugins_with_priority
            .into_iter()
            .map(|(name, _)| name)
            .collect();
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for PluginConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            settings: HashMap::new(),
            priority: None,
        }
    }
}

/// Plugin registry report for monitoring and debugging
#[derive(Debug, Clone, Serialize)]
pub struct PluginRegistryReport {
    pub total_plugins: usize,
    pub enabled_plugins: usize,
    pub disabled_plugins: usize,
    pub total_executions: usize,
    pub total_errors: usize,
    pub execution_order: Vec<String>,
    pub plugin_details: Vec<PluginDetail>,
}

/// Detailed plugin information
#[derive(Debug, Clone, Serialize)]
pub struct PluginDetail {
    pub name: String,
    pub metadata: PluginMetadata,
    pub config: PluginConfig,
    pub stats: PluginStats,
}

impl PluginRegistryReport {
    /// Format the report for display
    pub fn format_report(&self) -> String {
        let mut report = String::new();
        
        report.push_str("🔌 Plugin Registry Report\n");
        report.push_str("═══════════════════════════\n");
        report.push_str(&format!("Total Plugins: {}\n", self.total_plugins));
        report.push_str(&format!("Enabled: {} ✅\n", self.enabled_plugins));
        report.push_str(&format!("Disabled: {} ❌\n", self.disabled_plugins));
        report.push_str(&format!("Total Executions: {}\n", self.total_executions));
        report.push_str(&format!("Total Errors: {}\n", self.total_errors));
        
        if !self.execution_order.is_empty() {
            report.push_str("\n📋 Execution Order:\n");
            for (i, plugin) in self.execution_order.iter().enumerate() {
                report.push_str(&format!("  {}. {}\n", i + 1, plugin));
            }
        }
        
        if !self.plugin_details.is_empty() {
            report.push_str("\n📊 Plugin Details:\n");
            for detail in &self.plugin_details {
                let status = if detail.config.enabled { "✅" } else { "❌" };
                report.push_str(&format!(
                    "  {} {} v{} {}\n    Executions: {}, Errors: {}\n",
                    status,
                    detail.name,
                    detail.metadata.version,
                    detail.metadata.description,
                    detail.stats.execution_count,
                    detail.stats.error_count
                ));
            }
        }
        
        report
    }
}

/// Helper macro for creating plugin metadata
#[macro_export]
macro_rules! plugin_metadata {
    (
        name: $name:expr,
        version: $version:expr,
        description: $description:expr,
        authors: [$($author:expr),*],
        $(capabilities: [$($capability:expr),*],)?
        $(dependencies: [$($dependency:expr),*],)?
        $(license: $license:expr,)?
        $(website: $website:expr,)?
    ) => {
        $crate::plugin_sdk::PluginMetadata {
            name: $name.to_string(),
            version: $version.to_string(),
            description: $description.to_string(),
            authors: vec![$($author.to_string()),*],
            compatible_versions: vec!["*".to_string()],
            api_version: $crate::plugin_sdk::PLUGIN_API_VERSION.to_string(),
            capabilities: vec![$($($capability.to_string()),*)?],
            dependencies: vec![$($($dependency.to_string()),*)?],
            license: plugin_metadata!(@option $($license)?),
            website: plugin_metadata!(@option $($website)?),
        }
    };
    (@option) => { None };
    (@option $value:expr) => { Some($value.to_string()) };
}

#[cfg(test)]
mod tests {
    use super::*;
    
    /// Example plugin for testing
    struct TestPlugin {
        metadata: PluginMetadata,
        execution_count: usize,
    }
    
    impl TestPlugin {
        fn new() -> Self {
            Self {
                metadata: plugin_metadata!(
                    name: "test_plugin",
                    version: "1.0.0",
                    description: "A test plugin for demonstration",
                    authors: ["Test Author"],
                    capabilities: ["text_processing", "ast_modification"],
                    license: "MIT",
                ),
                execution_count: 0,
            }
        }
    }
    
    impl LightningPlugin for TestPlugin {
        fn metadata(&self) -> &PluginMetadata {
            &self.metadata
        }
        
        fn supported_hooks(&self) -> Vec<PluginHook> {
            vec![PluginHook::PostParse, PluginHook::PreRender]
        }
        
        fn initialize(&mut self, _config: PluginConfig) -> Result<(), PluginError> {
            Ok(())
        }
        
        fn execute(&mut self, _context: &mut PluginContext, _data: &mut PluginData) -> Result<(), PluginError> {
            self.execution_count += 1;
            Ok(())
        }
    }
    
    #[test]
    fn test_plugin_registry_basic() {
        let mut registry = PluginRegistry::new();
        let plugin = TestPlugin::new();
        
        assert!(registry.register(plugin).is_ok());
        assert_eq!(registry.get_plugin_names().len(), 1);
        assert!(registry.get_plugin_names().contains(&"test_plugin".to_string()));
    }
    
    #[test]
    fn test_plugin_execution() {
        let mut registry = PluginRegistry::new();
        let plugin = TestPlugin::new();
        
        registry.register(plugin).unwrap();
        
        let mut data = PluginData::Markdown("# Test".to_string());
        assert!(registry.execute_hook(PluginHook::PostParse, &mut data).is_ok());
        
        let stats = registry.get_plugin_stats("test_plugin").unwrap();
        assert_eq!(stats.execution_count, 1);
    }
    
    #[test]
    fn test_plugin_metadata_macro() {
        let metadata = plugin_metadata!(
            name: "example_plugin",
            version: "2.1.0",
            description: "An example plugin",
            authors: ["Alice", "Bob"],
            capabilities: ["parsing", "rendering"],
            license: "Apache-2.0",
        );
        
        assert_eq!(metadata.name, "example_plugin");
        assert_eq!(metadata.version, "2.1.0");
        assert_eq!(metadata.authors.len(), 2);
        assert_eq!(metadata.capabilities.len(), 2);
        assert_eq!(metadata.license, Some("Apache-2.0".to_string()));
    }
    
    #[test]
    fn test_plugin_registry_report() {
        let mut registry = PluginRegistry::new();
        registry.register(TestPlugin::new()).unwrap();
        
        let report = registry.generate_report();
        assert_eq!(report.total_plugins, 1);
        assert_eq!(report.enabled_plugins, 1);
        assert_eq!(report.disabled_plugins, 0);
        
        let formatted = report.format_report();
        assert!(formatted.contains("Plugin Registry Report"));
        assert!(formatted.contains("test_plugin"));
    }
}