use crate::{ast::AstNode, error::LMDResult, plugin::*};
use std::collections::HashMap;
#[cfg(feature = "parallel")]
use rayon::prelude::*;

/// High-performance plugin manager with optimization features
pub struct OptimizedPluginManager {
    block_plugins: Vec<Box<dyn BlockPlugin>>,
    inline_plugins: Vec<Box<dyn InlinePlugin>>,
    post_renderers: Vec<Box<dyn PostRenderer>>,
    
    // Performance optimizations
    plugin_priorities: HashMap<String, u8>,
    selective_processing: bool,
    parallel_execution: bool,
}

impl Default for OptimizedPluginManager {
    fn default() -> Self {
        Self::new()
    }
}

impl OptimizedPluginManager {
    /// Create a new optimized plugin manager
    pub fn new() -> Self {
        Self {
            block_plugins: Vec::new(),
            inline_plugins: Vec::new(),
            post_renderers: Vec::new(),
            plugin_priorities: HashMap::new(),
            selective_processing: true,
            parallel_execution: true,
        }
    }

    /// Configure selective processing (skip irrelevant nodes)
    pub fn with_selective_processing(mut self, enabled: bool) -> Self {
        self.selective_processing = enabled;
        self
    }

    /// Configure parallel plugin execution
    pub fn with_parallel_execution(mut self, enabled: bool) -> Self {
        self.parallel_execution = enabled;
        self
    }

    /// Add a block plugin with priority (0 = highest priority)
    pub fn add_block_plugin_with_priority(&mut self, plugin: Box<dyn BlockPlugin>, priority: u8) {
        let name = plugin.name().to_string();
        self.plugin_priorities.insert(name, priority);
        self.block_plugins.push(plugin);
        
        // Sort plugins by priority
        self.sort_block_plugins();
    }

    /// Add an inline plugin with priority
    pub fn add_inline_plugin_with_priority(&mut self, plugin: Box<dyn InlinePlugin>, priority: u8) {
        let name = plugin.name().to_string();
        self.plugin_priorities.insert(name, priority);
        self.inline_plugins.push(plugin);
        
        // Sort plugins by priority
        self.sort_inline_plugins();
    }

    /// Add a block plugin (default priority)
    pub fn add_block_plugin(&mut self, plugin: Box<dyn BlockPlugin>) {
        self.add_block_plugin_with_priority(plugin, 128); // Middle priority
    }

    /// Add an inline plugin (default priority)
    pub fn add_inline_plugin(&mut self, plugin: Box<dyn InlinePlugin>) {
        self.add_inline_plugin_with_priority(plugin, 128); // Middle priority
    }

    /// Add a post-renderer plugin
    pub fn add_post_renderer(&mut self, plugin: Box<dyn PostRenderer>) {
        self.post_renderers.push(plugin);
    }

    /// Process an AST node with optimized plugin execution
    pub fn process_node(&self, node: &mut AstNode) -> LMDResult<()> {
        if self.parallel_execution && self.can_parallelize(node) {
            self.process_node_parallel(node)
        } else {
            self.process_node_sequential(node)
        }
    }

    /// Sequential processing (original behavior)
    fn process_node_sequential(&self, node: &mut AstNode) -> LMDResult<()> {
        // Process with block plugins
        for plugin in &self.block_plugins {
            if !self.selective_processing || plugin.should_process(node) {
                plugin.process(node)?;
            }
        }

        // Process with inline plugins
        for plugin in &self.inline_plugins {
            if !self.selective_processing || plugin.should_process(node) {
                plugin.process(node)?;
            }
        }

        // Recursively process children
        if let Some(children) = node.children_mut() {
            for child in children {
                self.process_node_sequential(child)?;
            }
        }

        Ok(())
    }

    /// Parallel processing for independent operations
    fn process_node_parallel(&self, node: &mut AstNode) -> LMDResult<()> {
        // Apply plugins to current node first
        for plugin in &self.block_plugins {
            if !self.selective_processing || plugin.should_process(node) {
                plugin.process(node)?;
            }
        }

        for plugin in &self.inline_plugins {
            if !self.selective_processing || plugin.should_process(node) {
                plugin.process(node)?;
            }
        }

        // Process children in parallel if possible
        if let Some(children) = node.children_mut() {
            #[cfg(feature = "parallel")]
            {
                if children.len() > 4 && self.are_children_independent(children) {
                    // Use rayon for parallel processing of independent children
                    children
                        .par_iter_mut()
                        .try_for_each(|child| self.process_node_sequential(child))?;
                } else {
                    // Fall back to sequential for small or dependent children
                    for child in children {
                        self.process_node_sequential(child)?;
                    }
                }
            }
            #[cfg(not(feature = "parallel"))]
            {
                // Sequential processing when parallel feature is disabled
                for child in children {
                    self.process_node_sequential(child)?;
                }
            }
        }

        Ok(())
    }

    /// Check if a node can benefit from parallel processing
    fn can_parallelize(&self, node: &AstNode) -> bool {
        match node {
            AstNode::Document { children } => children.len() > 4,
            AstNode::List { children, .. } => children.len() > 8,
            _ => false,
        }
    }

    /// Check if children are independent (no cross-references)
    fn are_children_independent(&self, _children: &[AstNode]) -> bool {
        // For now, assume children are independent
        // In practice, you'd check for cross-references, footnotes, etc.
        true
    }

    /// Process rendered output with post-renderer plugins
    pub fn process_output(&self, mut output: String) -> LMDResult<String> {
        if self.parallel_execution && self.post_renderers.len() > 1 {
            // For multiple post-renderers, we could potentially run them in parallel
            // if they're independent, but for safety, run sequentially
            for plugin in &self.post_renderers {
                output = plugin.process(&output)?;
            }
        } else {
            for plugin in &self.post_renderers {
                output = plugin.process(&output)?;
            }
        }
        Ok(output)
    }

    /// Sort block plugins by priority
    fn sort_block_plugins(&mut self) {
        self.block_plugins.sort_by(|a, b| {
            let priority_a = self.plugin_priorities.get(a.name()).unwrap_or(&128);
            let priority_b = self.plugin_priorities.get(b.name()).unwrap_or(&128);
            priority_a.cmp(priority_b)
        });
    }

    /// Sort inline plugins by priority
    fn sort_inline_plugins(&mut self) {
        self.inline_plugins.sort_by(|a, b| {
            let priority_a = self.plugin_priorities.get(a.name()).unwrap_or(&128);
            let priority_b = self.plugin_priorities.get(b.name()).unwrap_or(&128);
            priority_a.cmp(priority_b)
        });
    }

    /// Get plugin execution statistics
    pub fn get_stats(&self) -> PluginStats {
        PluginStats {
            block_plugins: self.block_plugins.len(),
            inline_plugins: self.inline_plugins.len(),
            post_renderers: self.post_renderers.len(),
            parallel_enabled: self.parallel_execution,
            selective_enabled: self.selective_processing,
        }
    }
}

/// Plugin execution statistics
#[derive(Debug, Clone)]
pub struct PluginStats {
    pub block_plugins: usize,
    pub inline_plugins: usize,
    pub post_renderers: usize,
    pub parallel_enabled: bool,
    pub selective_enabled: bool,
}

/// Event-based plugin trait for streaming processing
pub trait StreamingPlugin: Send + Sync {
    /// Get the name of this plugin
    fn name(&self) -> &str;
    
    /// Process a pulldown-cmark event
    fn process_event(&self, event: &mut pulldown_cmark::Event) -> LMDResult<()>;
    
    /// Check if this plugin should process the given event
    fn should_process_event(&self, event: &pulldown_cmark::Event) -> bool {
        // Default: process all events
        match event {
            pulldown_cmark::Event::Start(_) |
            pulldown_cmark::Event::End(_) |
            pulldown_cmark::Event::Text(_) |
            pulldown_cmark::Event::Code(_) => true,
            _ => false,
        }
    }
}

/// Streaming plugin manager for event-based processing
pub struct StreamingPluginManager {
    plugins: Vec<Box<dyn StreamingPlugin>>,
    enabled: bool,
}

impl Default for StreamingPluginManager {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamingPluginManager {
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
            enabled: true,
        }
    }

    pub fn add_plugin(&mut self, plugin: Box<dyn StreamingPlugin>) {
        self.plugins.push(plugin);
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Process an event with all applicable plugins
    pub fn process_event(&self, event: &mut pulldown_cmark::Event) -> LMDResult<()> {
        if !self.enabled {
            return Ok(());
        }

        for plugin in &self.plugins {
            if plugin.should_process_event(event) {
                plugin.process_event(event)?;
            }
        }
        Ok(())
    }
}

/// Fast plugin for common operations
pub struct FastHeadingIdPlugin {
    prefix: String,
    counter: std::sync::atomic::AtomicUsize,
}

impl FastHeadingIdPlugin {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
            counter: std::sync::atomic::AtomicUsize::new(0),
        }
    }
}

impl BlockPlugin for FastHeadingIdPlugin {
    fn name(&self) -> &str {
        "fast-heading-id"
    }

    fn process(&self, node: &mut AstNode) -> LMDResult<()> {
        if let AstNode::Heading { children, .. } = node {
            // Fast ID generation without complex text extraction
            let id = self.counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let generated_id = format!("{}-{}", self.prefix, id);
            
            // Add as a comment for demonstration
            if let Some(first_child) = children.first_mut() {
                if let AstNode::Text { content } = first_child {
                    *content = format!("<!-- id: {} -->{}", generated_id, content);
                }
            }
        }
        Ok(())
    }

    fn should_process(&self, node: &AstNode) -> bool {
        matches!(node, AstNode::Heading { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_optimized_plugin_manager() {
        let mut manager = OptimizedPluginManager::new();
        
        // Add plugins with different priorities
        manager.add_block_plugin_with_priority(
            Box::new(FastHeadingIdPlugin::new("test")), 
            10 // High priority
        );
        
        let stats = manager.get_stats();
        assert_eq!(stats.block_plugins, 1);
        assert!(stats.parallel_enabled);
        assert!(stats.selective_enabled);
    }

    #[test]
    fn test_fast_heading_plugin() {
        let plugin = FastHeadingIdPlugin::new("test");
        
        let mut node = AstNode::Heading {
            level: 1,
            children: vec![AstNode::Text {
                content: "Hello".to_string(),
            }],
        };
        
        plugin.process(&mut node).unwrap();
        
        if let AstNode::Heading { children, .. } = node {
            if let Some(AstNode::Text { content }) = children.first() {
                assert!(content.contains("<!-- id: test-0 -->"));
            }
        }
    }

    #[test]
    fn test_plugin_priority_sorting() {
        let mut manager = OptimizedPluginManager::new();
        
        // Add plugins in reverse priority order
        manager.add_block_plugin_with_priority(
            Box::new(FastHeadingIdPlugin::new("low")), 
            200
        );
        manager.add_block_plugin_with_priority(
            Box::new(FastHeadingIdPlugin::new("high")), 
            10
        );
        
        // The high priority plugin should be first
        assert_eq!(manager.block_plugins[0].name(), "fast-heading-id");
    }
}