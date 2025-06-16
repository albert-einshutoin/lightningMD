use crate::{ast::AstNode, error::LMDResult};

/// Trait for block-level plugins that process AST nodes
pub trait BlockPlugin: Send + Sync {
    /// Get the name of this plugin
    fn name(&self) -> &str;
    
    /// Process a block-level AST node
    /// 
    /// The plugin can modify the node in place or return an error
    /// if processing fails.
    fn process(&self, node: &mut AstNode) -> LMDResult<()>;
    
    /// Check if this plugin should process the given node
    /// 
    /// Default implementation returns true for all block nodes
    fn should_process(&self, node: &AstNode) -> bool {
        matches!(node.node_type(), crate::ast::NodeType::Block)
    }
}

/// Trait for inline-level plugins that process AST nodes
pub trait InlinePlugin: Send + Sync {
    /// Get the name of this plugin
    fn name(&self) -> &str;
    
    /// Process an inline-level AST node
    /// 
    /// The plugin can modify the node in place or return an error
    /// if processing fails.
    fn process(&self, node: &mut AstNode) -> LMDResult<()>;
    
    /// Check if this plugin should process the given node
    /// 
    /// Default implementation returns true for all inline nodes
    fn should_process(&self, node: &AstNode) -> bool {
        matches!(node.node_type(), crate::ast::NodeType::Inline)
    }
}

/// Trait for post-processing plugins that run after rendering
pub trait PostRenderer: Send + Sync {
    /// Get the name of this plugin
    fn name(&self) -> &str;
    
    /// Process the rendered output
    /// 
    /// This allows plugins to modify the final output after
    /// AST rendering is complete.
    fn process(&self, output: &str) -> LMDResult<String>;
}

/// Plugin manager for handling multiple plugins
pub struct PluginManager {
    block_plugins: Vec<Box<dyn BlockPlugin>>,
    inline_plugins: Vec<Box<dyn InlinePlugin>>,
    post_renderers: Vec<Box<dyn PostRenderer>>,
}

impl Default for PluginManager {
    fn default() -> Self {
        Self::new()
    }
}

impl PluginManager {
    /// Create a new empty plugin manager
    pub fn new() -> Self {
        Self {
            block_plugins: Vec::new(),
            inline_plugins: Vec::new(),
            post_renderers: Vec::new(),
        }
    }

    /// Add a block plugin
    pub fn add_block_plugin(&mut self, plugin: Box<dyn BlockPlugin>) {
        self.block_plugins.push(plugin);
    }

    /// Add an inline plugin
    pub fn add_inline_plugin(&mut self, plugin: Box<dyn InlinePlugin>) {
        self.inline_plugins.push(plugin);
    }

    /// Add a post-renderer plugin
    pub fn add_post_renderer(&mut self, plugin: Box<dyn PostRenderer>) {
        self.post_renderers.push(plugin);
    }

    /// Process an AST node with all applicable plugins
    pub fn process_node(&self, node: &mut AstNode) -> LMDResult<()> {
        // Process with block plugins
        for plugin in &self.block_plugins {
            if plugin.should_process(node) {
                plugin.process(node)?;
            }
        }

        // Process with inline plugins
        for plugin in &self.inline_plugins {
            if plugin.should_process(node) {
                plugin.process(node)?;
            }
        }

        // Recursively process children
        if let Some(children) = node.children_mut() {
            for child in children {
                self.process_node(child)?;
            }
        }

        Ok(())
    }

    /// Process rendered output with post-renderer plugins
    pub fn process_output(&self, mut output: String) -> LMDResult<String> {
        for plugin in &self.post_renderers {
            output = plugin.process(&output)?;
        }
        Ok(output)
    }

    /// Get list of registered block plugin names
    pub fn block_plugin_names(&self) -> Vec<&str> {
        self.block_plugins.iter().map(|p| p.name()).collect()
    }

    /// Get list of registered inline plugin names
    pub fn inline_plugin_names(&self) -> Vec<&str> {
        self.inline_plugins.iter().map(|p| p.name()).collect()
    }

    /// Get list of registered post-renderer plugin names
    pub fn post_renderer_names(&self) -> Vec<&str> {
        self.post_renderers.iter().map(|p| p.name()).collect()
    }
}

/// Example plugin that adds custom CSS classes to headings
pub struct HeadingIdPlugin {
    prefix: String,
}

impl HeadingIdPlugin {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
        }
    }
}

impl BlockPlugin for HeadingIdPlugin {
    fn name(&self) -> &str {
        "heading-id"
    }

    fn process(&self, node: &mut AstNode) -> LMDResult<()> {
        if let AstNode::Heading { children, .. } = node {
            // Extract text content for ID generation
            let text_content = extract_text_content(children);
            let id = format!("{}-{}", self.prefix, slugify(&text_content));
            
            // In a real implementation, we might add this as metadata
            // For now, we'll just add it as a comment in the text
            if let Some(first_child) = children.first_mut() {
                if let AstNode::Text { content } = first_child {
                    *content = format!("<!-- id: {} -->{}", id, content);
                }
            }
        }
        Ok(())
    }

    fn should_process(&self, node: &AstNode) -> bool {
        matches!(node, AstNode::Heading { .. })
    }
}

/// Extract plain text content from AST nodes
fn extract_text_content(nodes: &[AstNode]) -> String {
    nodes
        .iter()
        .map(|node| match node {
            AstNode::Text { content } => content.clone(),
            AstNode::Strong { children } | AstNode::Emphasis { children } => {
                extract_text_content(children)
            }
            _ => String::new(),
        })
        .collect::<Vec<_>>()
        .join("")
}

/// Simple slugify function for generating IDs
fn slugify(text: &str) -> String {
    text.chars()
        .filter_map(|c| {
            if c.is_alphanumeric() {
                Some(c.to_ascii_lowercase())
            } else if c.is_whitespace() {
                Some('-')
            } else {
                None
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}