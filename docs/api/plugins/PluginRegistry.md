# PluginRegistry Class

**Type-safe plugin registry with lifecycle management for LightningMD**

```rust
pub struct PluginRegistry { /* private fields */ }
```

The `PluginRegistry` is the central component for managing plugins in LightningMD. It provides a type-safe, performant system for plugin registration, configuration, lifecycle management, and execution orchestration.

---

## 🏗️ Constructors

### `new() -> Self`

Creates a new empty plugin registry.

```rust
use lightning_md::plugin_sdk::PluginRegistry;

let mut registry = PluginRegistry::new();
```

**Initial state:**
- No registered plugins
- Empty execution order
- Default statistics tracking enabled

---

## 📋 Core Methods

### `register<P: LightningPlugin + 'static>(&mut self, plugin: P) -> Result<(), PluginError>`

Registers a new plugin with the registry.

```rust
use lightning_md::plugin_sdk::{PluginRegistry, LightningPlugin};

let mut registry = PluginRegistry::new();
let my_plugin = MyCustomPlugin::new();

registry.register(my_plugin)?;
```

**Registration process:**
1. Validates API version compatibility
2. Checks for duplicate plugin names
3. Initializes plugin with default configuration
4. Updates execution order based on priority
5. Initializes statistics tracking

**Errors:**
- `PluginError::VersionError` - API version mismatch
- `PluginError::ConfigError` - Duplicate plugin name
- `PluginError::*` - Plugin initialization errors

### `unregister(&mut self, plugin_name: &str) -> Result<(), PluginError>`

Removes a plugin from the registry.

```rust
registry.unregister("my_plugin")?;
```

**Cleanup process:**
1. Calls plugin's `cleanup()` method
2. Removes configuration
3. Removes statistics
4. Updates execution order

**Errors:**
- `PluginError::NotAvailableError` - Plugin not found

### `configure(&mut self, plugin_name: &str, config: PluginConfig) -> Result<(), PluginError>`

Updates a plugin's configuration.

```rust
use lightning_md::plugin_sdk::PluginConfig;
use std::collections::HashMap;

let mut settings = HashMap::new();
settings.insert("enabled".to_string(), serde_json::json!(true));
settings.insert("threshold".to_string(), serde_json::json!(100));

let config = PluginConfig {
    enabled: true,
    settings,
    priority: Some(PluginPriority::High),
};

registry.configure("my_plugin", config)?;
```

**Configuration process:**
1. Validates configuration with plugin
2. Re-initializes plugin with new config
3. Updates execution order if priority changed

**Errors:**
- `PluginError::NotAvailableError` - Plugin not found
- `PluginError::ConfigError` - Invalid configuration
- `PluginError::*` - Plugin validation errors

---

## 🔄 Execution Methods

### `execute_hook(&mut self, hook: PluginHook, data: &mut PluginData) -> Result<(), PluginError>`

Executes all registered plugins for a specific lifecycle hook.

```rust
use lightning_md::plugin_sdk::{PluginHook, PluginData};

let mut data = PluginData::Markdown("# Hello World".to_string());
registry.execute_hook(PluginHook::PreParse, &mut data)?;
```

**Execution flow:**
1. Filters plugins by enabled status
2. Filters plugins supporting the hook
3. Executes in priority order
4. Shares context between plugins
5. Updates execution statistics

**Hook types:**
- `PluginHook::PreParse` - Before parsing
- `PluginHook::PostParse` - After parsing
- `PluginHook::PreRender` - Before rendering
- `PluginHook::PostRender` - After rendering
- `PluginHook::NodeProcess` - Per-node processing

**Data types:**
```rust
pub enum PluginData {
    /// Raw markdown text
    Markdown(String),
    
    /// Parsed AST nodes
    Ast(Vec<AstNode>),
    
    /// Rendered HTML
    Html(String),
    
    /// Custom data for specialized plugins
    Custom(HashMap<String, serde_json::Value>),
}
```

---

## 🔍 Query Methods

### `get_plugin_metadata(&self, plugin_name: &str) -> Option<&PluginMetadata>`

Retrieves metadata for a specific plugin.

```rust
if let Some(metadata) = registry.get_plugin_metadata("emoji_replacer") {
    println!("Plugin version: {}", metadata.version);
    println!("Description: {}", metadata.description);
    println!("Authors: {:?}", metadata.authors);
}
```

**Metadata structure:**
```rust
pub struct PluginMetadata {
    pub name: String,
    pub version: String,
    pub description: String,
    pub authors: Vec<String>,
    pub compatible_versions: Vec<String>,
    pub api_version: String,
    pub dependencies: Vec<String>,
    pub capabilities: Vec<String>,
    pub license: Option<String>,
    pub website: Option<String>,
}
```

### `get_plugin_names(&self) -> Vec<String>`

Returns a list of all registered plugin names.

```rust
let plugins = registry.get_plugin_names();
println!("Registered plugins: {:?}", plugins);
```

### `get_plugin_stats(&self, plugin_name: &str) -> Option<&PluginStats>`

Retrieves execution statistics for a specific plugin.

```rust
if let Some(stats) = registry.get_plugin_stats("syntax_highlighter") {
    println!("Executions: {}", stats.execution_count);
    println!("Total time: {}ms", stats.total_execution_time / 1_000_000);
    println!("Nodes processed: {}", stats.nodes_processed);
    println!("Errors: {}", stats.error_count);
}
```

**Statistics structure:**
```rust
pub struct PluginStats {
    /// Number of times plugin was executed
    pub execution_count: usize,
    
    /// Total execution time in nanoseconds
    pub total_execution_time: u64,
    
    /// Number of nodes processed
    pub nodes_processed: usize,
    
    /// Number of errors encountered
    pub error_count: usize,
}
```

### `get_all_stats(&self) -> &HashMap<String, PluginStats>`

Returns statistics for all plugins.

```rust
let all_stats = registry.get_all_stats();
for (plugin_name, stats) in all_stats {
    println!("{}: {} executions", plugin_name, stats.execution_count);
}
```

---

## 📊 Reporting Methods

### `generate_report(&self) -> PluginRegistryReport`

Generates a comprehensive report of the plugin registry state.

```rust
let report = registry.generate_report();
println!("Total plugins: {}", report.total_plugins);
println!("Enabled: {}", report.enabled_plugins);
println!("Disabled: {}", report.disabled_plugins);
println!("Total executions: {}", report.total_executions);
println!("Total errors: {}", report.total_errors);
```

**Report structure:**
```rust
pub struct PluginRegistryReport {
    pub total_plugins: usize,
    pub enabled_plugins: usize,
    pub disabled_plugins: usize,
    pub total_executions: usize,
    pub total_errors: usize,
    pub execution_order: Vec<String>,
    pub plugin_details: Vec<PluginDetail>,
}

pub struct PluginDetail {
    pub name: String,
    pub metadata: PluginMetadata,
    pub config: PluginConfig,
    pub stats: PluginStats,
}
```

### Report Formatting

The report can be formatted for display:

```rust
let report = registry.generate_report();
let formatted = report.format_report();
println!("{}", formatted);
```

**Example output:**
```
🔌 Plugin Registry Report
═══════════════════════════
Total Plugins: 5
Enabled: 4 ✅
Disabled: 1 ❌
Total Executions: 1234
Total Errors: 2

📋 Execution Order:
  1. syntax_highlighter
  2. emoji_replacer
  3. link_validator
  4. reading_time
  5. toc_generator

📊 Plugin Details:
  ✅ syntax_highlighter v2.0.1 Adds syntax highlighting to code blocks
    Executions: 456, Errors: 0
  ✅ emoji_replacer v1.0.0 Replaces text emoticons with emojis
    Executions: 234, Errors: 1
  ...
```

---

## ⚙️ Configuration Management

### PluginConfig Structure

```rust
pub struct PluginConfig {
    /// Is plugin enabled?
    pub enabled: bool,
    
    /// Plugin-specific settings
    pub settings: HashMap<String, serde_json::Value>,
    
    /// Plugin priority override
    pub priority: Option<PluginPriority>,
}
```

### Priority Levels

```rust
pub enum PluginPriority {
    Highest = 100,  // System plugins
    High = 75,      // Core extensions
    Normal = 50,    // Most plugins
    Low = 25,       // Cleanup/finalization
    Lowest = 0,     // Debugging/logging
}
```

### Configuration Example

```rust
use lightning_md::plugin_sdk::{PluginConfig, PluginPriority};
use std::collections::HashMap;

// Create configuration
let mut settings = HashMap::new();
settings.insert("theme".to_string(), serde_json::json!("monokai"));
settings.insert("line_numbers".to_string(), serde_json::json!(true));
settings.insert("languages".to_string(), serde_json::json!([
    "rust", "javascript", "python"
]));

let config = PluginConfig {
    enabled: true,
    settings,
    priority: Some(PluginPriority::High),
};

// Apply configuration
registry.configure("syntax_highlighter", config)?;
```

---

## 🔄 Lifecycle Management

### Plugin Context

The registry provides a context for plugin execution:

```rust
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
```

### Shared Data Access

Plugins can communicate through shared data:

```rust
// In one plugin
let mut shared = context.shared_data.write().unwrap();
shared.insert("word_count".to_string(), serde_json::json!(1234));

// In another plugin
let shared = context.shared_data.read().unwrap();
if let Some(count) = shared.get("word_count") {
    // Use the word count
}
```

### Execution Order

The registry maintains an execution order based on:

1. Plugin priority (highest first)
2. Registration order (for same priority)

```rust
// View execution order
let report = registry.generate_report();
for (index, plugin_name) in report.execution_order.iter().enumerate() {
    println!("{}. {}", index + 1, plugin_name);
}
```

---

## 🚀 Performance Features

### Optimized Execution

The registry optimizes plugin execution by:

1. **Caching execution order** - Recalculated only on changes
2. **Selective execution** - Only enabled plugins with matching hooks
3. **Statistics tracking** - Minimal overhead performance monitoring
4. **Shared context** - Reduces allocation overhead

### Statistics Collection

Performance statistics are automatically collected:

```rust
// After processing
let stats = registry.get_plugin_stats("my_plugin").unwrap();
let avg_time = stats.total_execution_time / stats.execution_count as u64;
println!("Average execution time: {}μs", avg_time / 1000);
```

### Memory Management

The registry efficiently manages memory:

```rust
// Plugins are stored as trait objects
plugins: HashMap<String, Box<dyn LightningPlugin>>

// Configurations are cloned only when needed
configs: HashMap<String, PluginConfig>

// Statistics use primitive types
stats: HashMap<String, PluginStats>
```

---

## 🔒 Error Handling

### Error Types

```rust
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
```

### Error Recovery

The registry provides graceful error handling:

```rust
// Execute with error collection
let mut errors = Vec::new();
for plugin_name in &registry.get_plugin_names() {
    if let Err(e) = registry.execute_hook(hook, &mut data) {
        errors.push((plugin_name.clone(), e));
    }
}

// Handle errors
for (plugin, error) in errors {
    eprintln!("Plugin {} failed: {}", plugin, error);
}
```

---

## 📝 Usage Examples

### Basic Usage

```rust
use lightning_md::plugin_sdk::*;

// Create registry
let mut registry = PluginRegistry::new();

// Register plugins
registry.register(EmojiPlugin::new())?;
registry.register(SyntaxHighlighter::new())?;
registry.register(ReadingTimePlugin::new())?;

// Process markdown
let mut data = PluginData::Markdown(markdown_content);

// Execute pre-parse plugins
registry.execute_hook(PluginHook::PreParse, &mut data)?;

// Parse to AST
let ast = parse_markdown(&data);
data = PluginData::Ast(ast);

// Execute post-parse plugins
registry.execute_hook(PluginHook::PostParse, &mut data)?;

// Render to HTML
let html = render_html(&data);
data = PluginData::Html(html);

// Execute post-render plugins
registry.execute_hook(PluginHook::PostRender, &mut data)?;
```

### Advanced Configuration

```rust
// Configure multiple plugins
let plugins = vec![
    ("emoji_replacer", PluginConfig {
        enabled: true,
        settings: hashmap!{
            "style" => json!("unicode"),
        },
        priority: Some(PluginPriority::High),
    }),
    ("link_validator", PluginConfig {
        enabled: true,
        settings: hashmap!{
            "check_external" => json!(false),
            "timeout" => json!(5000),
        },
        priority: Some(PluginPriority::Low),
    }),
];

for (name, config) in plugins {
    registry.configure(name, config)?;
}
```

### Monitoring and Debugging

```rust
// Enable detailed logging
env_logger::init();

// Process with monitoring
let start = Instant::now();
registry.execute_hook(PluginHook::PostParse, &mut data)?;
let duration = start.elapsed();

// Generate report
let report = registry.generate_report();
println!("{}", report.format_report());

// Check for errors
if report.total_errors > 0 {
    for detail in &report.plugin_details {
        if detail.stats.error_count > 0 {
            log::warn!(
                "Plugin {} had {} errors",
                detail.name,
                detail.stats.error_count
            );
        }
    }
}
```

### Dynamic Plugin Management

```rust
// Load plugins based on configuration
let config_file = std::fs::read_to_string("plugins.json")?;
let plugin_configs: HashMap<String, PluginConfig> = 
    serde_json::from_str(&config_file)?;

for (plugin_name, config) in plugin_configs {
    match plugin_name.as_str() {
        "emoji" => registry.register(EmojiPlugin::new())?,
        "syntax" => registry.register(SyntaxHighlighter::new())?,
        "math" => registry.register(MathPlugin::new())?,
        _ => log::warn!("Unknown plugin: {}", plugin_name),
    }
    
    registry.configure(&plugin_name, config)?;
}

// Runtime plugin management
if some_condition {
    registry.unregister("heavy_plugin")?;
}

// Temporary disable
let mut config = registry.get_plugin_config("optional_plugin")?;
config.enabled = false;
registry.configure("optional_plugin", config)?;
```

---

## 🎯 Best Practices

### 1. **Error Isolation**

Don't let one plugin failure affect others:

```rust
impl PluginRegistry {
    pub fn execute_hook_safe(&mut self, hook: PluginHook, data: &mut PluginData) {
        for plugin_name in self.execution_order.clone() {
            if let Err(e) = self.execute_single_plugin(&plugin_name, hook, data) {
                log::error!("Plugin {} failed: {}", plugin_name, e);
                // Continue with other plugins
            }
        }
    }
}
```

### 2. **Configuration Validation**

Always validate configurations before applying:

```rust
// Validate before configure
if let Some(plugin) = registry.get_plugin(&plugin_name) {
    plugin.validate_config(&new_config)?;
}
registry.configure(plugin_name, new_config)?;
```

### 3. **Performance Monitoring**

Track slow plugins:

```rust
let threshold_ns = 10_000_000; // 10ms
for (name, stats) in registry.get_all_stats() {
    if stats.execution_count > 0 {
        let avg_time = stats.total_execution_time / stats.execution_count as u64;
        if avg_time > threshold_ns {
            log::warn!("Plugin {} is slow: {}ms average", 
                name, avg_time / 1_000_000);
        }
    }
}
```

### 4. **Dependency Management**

Check plugin dependencies:

```rust
fn check_dependencies(&self, plugin: &dyn LightningPlugin) -> Result<(), PluginError> {
    for dep in &plugin.metadata().dependencies {
        if !self.plugins.contains_key(dep) {
            return Err(PluginError::DependencyError(
                format!("Missing dependency: {}", dep)
            ));
        }
    }
    Ok(())
}
```

---

## 🔗 Related APIs

- [`LightningPlugin`](./development.md#plugin-trait-definitions) - Plugin trait definition
- [`PluginConfig`](#configuration-management) - Plugin configuration
- [`PluginStats`](#query-methods) - Performance statistics
- [`PluginHook`](./development.md#lifecycle-hooks) - Lifecycle hooks
- [`PluginData`](#execution-methods) - Data types for plugins

---

## 📚 Additional Resources

- [Plugin Development Guide](./development.md)
- [Example Plugins](../../../examples/)
- [Performance Optimization](./development.md#performance-considerations)
- [Security Guidelines](./development.md#security-best-practices)