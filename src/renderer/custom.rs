//! Custom renderer for flexible output generation
//! 
//! This module provides a framework for creating custom renderers that can generate
//! various output formats from the AST, including PDF, EPUB, LaTeX, custom HTML
//! templates, and more.

use crate::{AstNode, LMDResult, LMDError, Renderer};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

/// Custom renderer with template support and plugin system
pub struct CustomRenderer {
    /// Output format configuration
    format_config: OutputFormatConfig,
    
    /// Template engine
    template_engine: TemplateEngine,
    
    /// Rendering plugins
    plugins: Vec<Box<dyn RenderingPlugin>>,
    
    /// Global variables available to templates
    globals: HashMap<String, TemplateValue>,
    
    /// Rendering context
    context: RenderingContext,
}

/// Configuration for output format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputFormatConfig {
    /// Output format type
    pub format: OutputFormat,
    
    /// Format-specific options
    pub options: HashMap<String, TemplateValue>,
    
    /// Template files or inline templates
    pub templates: TemplateConfig,
    
    /// Asset handling configuration
    pub assets: AssetConfig,
    
    /// Post-processing options
    pub post_processing: PostProcessingConfig,
}

/// Supported output formats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OutputFormat {
    /// Custom HTML with templates
    Html,
    
    /// PDF generation
    Pdf,
    
    /// EPUB e-book format
    Epub,
    
    /// LaTeX document
    Latex,
    
    /// Microsoft Word (.docx)
    Docx,
    
    /// Plain text with formatting
    Text,
    
    /// XML format
    Xml,
    
    /// Custom format
    Custom(String),
}

/// Template configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateConfig {
    /// Main document template
    pub document_template: String,
    
    /// Element-specific templates
    pub element_templates: HashMap<String, String>,
    
    /// Partial templates for reuse
    pub partials: HashMap<String, String>,
    
    /// Template syntax configuration
    pub syntax: TemplateSyntax,
}

/// Template syntax options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TemplateSyntax {
    /// Handlebars-like syntax {{ variable }}
    Handlebars,
    
    /// Mustache syntax
    Mustache,
    
    /// Liquid-like syntax
    Liquid,
    
    /// Custom syntax
    Custom {
        variable_start: String,
        variable_end: String,
        block_start: String,
        block_end: String,
    },
}

/// Asset handling configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetConfig {
    /// Base path for assets
    pub base_path: String,
    
    /// Asset processing options
    pub processing: AssetProcessing,
    
    /// Image optimization settings
    pub image_optimization: ImageOptimization,
    
    /// CSS/JS bundling options
    pub bundling: BundlingConfig,
}

/// Asset processing options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetProcessing {
    /// Copy assets to output directory
    pub copy_assets: bool,
    
    /// Inline small assets
    pub inline_threshold: usize,
    
    /// Generate asset hashes for cache busting
    pub generate_hashes: bool,
    
    /// Compress assets
    pub compress: bool,
}

/// Image optimization settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageOptimization {
    /// Enable image optimization
    pub enabled: bool,
    
    /// Quality settings (0-100)
    pub quality: u8,
    
    /// Maximum dimensions
    pub max_width: Option<u32>,
    pub max_height: Option<u32>,
    
    /// Generate responsive images
    pub responsive: bool,
    
    /// Supported formats
    pub formats: Vec<String>,
}

/// CSS/JS bundling configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundlingConfig {
    /// Bundle CSS files
    pub bundle_css: bool,
    
    /// Bundle JavaScript files
    pub bundle_js: bool,
    
    /// Minify bundled files
    pub minify: bool,
    
    /// Source map generation
    pub source_maps: bool,
}

/// Post-processing configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostProcessingConfig {
    /// Minify output
    pub minify: bool,
    
    /// Validate output
    pub validate: bool,
    
    /// Pretty print
    pub pretty_print: bool,
    
    /// Custom post-processors
    pub custom_processors: Vec<String>,
}

/// Template value type
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TemplateValue {
    String(String),
    Number(f64),
    Boolean(bool),
    Array(Vec<TemplateValue>),
    Object(HashMap<String, TemplateValue>),
    Null,
}

/// Rendering context
#[derive(Debug, Clone)]
pub struct RenderingContext {
    /// Current depth in AST
    pub depth: usize,
    
    /// Parent node information
    pub parent: Option<String>,
    
    /// Generated IDs for elements
    pub element_ids: HashMap<String, usize>,
    
    /// TOC entries
    pub toc_entries: Vec<TocEntry>,
    
    /// Footnotes
    pub footnotes: Vec<FootnoteEntry>,
    
    /// Cross-references
    pub cross_refs: HashMap<String, String>,
    
    /// Metadata
    pub metadata: HashMap<String, TemplateValue>,
}

/// Table of contents entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TocEntry {
    /// Heading level (1-6)
    pub level: u8,
    
    /// Heading text
    pub text: String,
    
    /// Anchor ID
    pub id: String,
    
    /// Position in document
    pub position: usize,
}

/// Footnote entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FootnoteEntry {
    /// Footnote ID
    pub id: String,
    
    /// Footnote content
    pub content: String,
    
    /// Reference count
    pub ref_count: usize,
}

/// Template engine for processing templates
pub struct TemplateEngine {
    /// Template syntax
    syntax: TemplateSyntax,
    
    /// Compiled templates cache
    template_cache: HashMap<String, CompiledTemplate>,
    
    /// Helper functions
    helpers: HashMap<String, Box<dyn TemplateHelper>>,
}

/// Compiled template
#[derive(Debug, Clone)]
struct CompiledTemplate {
    /// Template tokens
    tokens: Vec<TemplateToken>,
    
    /// Dependencies
    dependencies: Vec<String>,
}

/// Template token
#[derive(Debug, Clone)]
enum TemplateToken {
    /// Literal text
    Text(String),
    
    /// Variable substitution
    Variable(String),
    
    /// Conditional block
    If {
        condition: String,
        then_tokens: Vec<TemplateToken>,
        else_tokens: Option<Vec<TemplateToken>>,
    },
    
    /// Loop block
    Loop {
        variable: String,
        iterable: String,
        tokens: Vec<TemplateToken>,
    },
    
    /// Include partial
    Include(String),
    
    /// Helper function call
    Helper {
        name: String,
        args: Vec<String>,
    },
}

/// Template helper function
pub trait TemplateHelper {
    /// Execute helper function
    fn execute(&self, args: &[TemplateValue], context: &RenderingContext) -> LMDResult<TemplateValue>;
}

/// Rendering plugin for extending functionality
pub trait RenderingPlugin {
    /// Plugin name
    fn name(&self) -> &str;
    
    /// Process AST node before rendering
    fn pre_render(&self, node: &mut AstNode, context: &mut RenderingContext) -> LMDResult<()>;
    
    /// Process rendered content
    fn post_render(&self, content: &str, context: &RenderingContext) -> LMDResult<String>;
    
    /// Get plugin-specific template variables
    fn template_variables(&self, context: &RenderingContext) -> HashMap<String, TemplateValue>;
}

/// Rendering result
#[derive(Debug, Clone)]
pub struct RenderingResult {
    /// Primary output content
    pub content: String,
    
    /// Additional files generated
    pub additional_files: HashMap<String, String>,
    
    /// Assets that need to be copied
    pub assets: Vec<AssetInfo>,
    
    /// Metadata extracted during rendering
    pub metadata: HashMap<String, TemplateValue>,
    
    /// Warnings generated during rendering
    pub warnings: Vec<String>,
}

/// Asset information
#[derive(Debug, Clone)]
pub struct AssetInfo {
    /// Original path
    pub source_path: String,
    
    /// Destination path
    pub dest_path: String,
    
    /// Asset type
    pub asset_type: AssetType,
    
    /// Processing options
    pub processing: AssetProcessing,
}

/// Asset type
#[derive(Debug, Clone)]
pub enum AssetType {
    Image,
    Css,
    Javascript,
    Font,
    Other(String),
}

impl CustomRenderer {
    /// Create new custom renderer
    pub fn new(format_config: OutputFormatConfig) -> Self {
        Self {
            format_config: format_config.clone(),
            template_engine: TemplateEngine::new(format_config.templates.syntax),
            plugins: Vec::new(),
            globals: HashMap::new(),
            context: RenderingContext::new(),
        }
    }
    
    /// Add rendering plugin
    pub fn add_plugin(mut self, plugin: Box<dyn RenderingPlugin>) -> Self {
        self.plugins.push(plugin);
        self
    }
    
    /// Set global template variable
    pub fn set_global(mut self, key: String, value: TemplateValue) -> Self {
        self.globals.insert(key, value);
        self
    }
    
    /// Load templates from configuration
    pub fn load_templates(&mut self) -> LMDResult<()> {
        // Load document template
        self.template_engine.compile_template(
            "document",
            &self.format_config.templates.document_template,
        )?;
        
        // Load element templates
        for (name, template) in &self.format_config.templates.element_templates {
            self.template_engine.compile_template(name, template)?;
        }
        
        // Load partials
        for (name, template) in &self.format_config.templates.partials {
            self.template_engine.compile_template(&format!("partial_{}", name), template)?;
        }
        
        Ok(())
    }
    
    /// Render AST with custom output format
    pub fn render_with_format(&mut self, ast: &AstNode) -> LMDResult<RenderingResult> {
        // Reset context
        self.context = RenderingContext::new();
        
        // Pre-processing: run plugins
        let mut working_ast = ast.clone();
        for plugin in &self.plugins {
            plugin.pre_render(&mut working_ast, &mut self.context)?;
        }
        
        // Extract metadata and build context
        self.build_rendering_context(&working_ast)?;
        
        // Render main content
        let content = match self.format_config.format {
            OutputFormat::Html => self.render_html(&working_ast)?,
            OutputFormat::Pdf => self.render_pdf(&working_ast)?,
            OutputFormat::Epub => self.render_epub(&working_ast)?,
            OutputFormat::Latex => self.render_latex(&working_ast)?,
            OutputFormat::Docx => self.render_docx(&working_ast)?,
            OutputFormat::Text => self.render_text(&working_ast)?,
            OutputFormat::Xml => self.render_xml(&working_ast)?,
            OutputFormat::Custom(ref format) => self.render_custom(&working_ast, format)?,
        };
        
        // Post-processing: run plugins
        let mut final_content = content;
        for plugin in &self.plugins {
            final_content = plugin.post_render(&final_content, &self.context)?;
        }
        
        // Apply post-processing
        if self.format_config.post_processing.minify {
            final_content = self.minify_content(&final_content)?;
        }
        
        if self.format_config.post_processing.validate {
            self.validate_output(&final_content)?;
        }
        
        // Collect assets
        let assets = self.collect_assets(&working_ast)?;
        
        // Generate additional files
        let additional_files = self.generate_additional_files()?;
        
        Ok(RenderingResult {
            content: final_content,
            additional_files,
            assets,
            metadata: self.context.metadata.clone(),
            warnings: Vec::new(),
        })
    }
    
    /// Build rendering context from AST
    fn build_rendering_context(&mut self, ast: &AstNode) -> LMDResult<()> {
        self.extract_toc_entries(ast)?;
        self.extract_footnotes(ast)?;
        self.extract_cross_references(ast)?;
        self.generate_element_ids(ast)?;
        Ok(())
    }
    
    /// Extract table of contents entries
    fn extract_toc_entries(&mut self, ast: &AstNode) -> LMDResult<()> {
        self.visit_headings(ast, &mut |heading, level, position| {
            let text = self.extract_heading_text(heading);
            let id = self.generate_heading_id(&text);
            
            self.context.toc_entries.push(TocEntry {
                level,
                text,
                id,
                position,
            });
        });
        Ok(())
    }
    
    /// Extract footnotes
    fn extract_footnotes(&mut self, _ast: &AstNode) -> LMDResult<()> {
        // Implementation for footnote extraction
        Ok(())
    }
    
    /// Extract cross-references
    fn extract_cross_references(&mut self, _ast: &AstNode) -> LMDResult<()> {
        // Implementation for cross-reference extraction
        Ok(())
    }
    
    /// Generate element IDs
    fn generate_element_ids(&mut self, _ast: &AstNode) -> LMDResult<()> {
        // Implementation for ID generation
        Ok(())
    }
    
    /// Visit headings in AST
    fn visit_headings<F>(&self, ast: &AstNode, callback: &mut F)
    where
        F: FnMut(&AstNode, u8, usize),
    {
        match ast {
            AstNode::Heading { level, .. } => {
                callback(ast, *level, 0); // Position would be calculated properly
            }
            _ => {
                if let Some(children) = ast.children() {
                    for child in children {
                        self.visit_headings(child, callback);
                    }
                }
            }
        }
    }
    
    /// Extract text from heading node
    fn extract_heading_text(&self, heading: &AstNode) -> String {
        match heading {
            AstNode::Heading { children, .. } => {
                children.iter()
                    .map(|child| self.extract_text_content(child))
                    .collect::<Vec<_>>()
                    .join("")
            }
            _ => String::new(),
        }
    }
    
    /// Extract text content from any node
    fn extract_text_content(&self, node: &AstNode) -> String {
        match node {
            AstNode::Text { content } => content.clone(),
            AstNode::Code { content, .. } => content.clone(),
            _ => {
                if let Some(children) = node.children() {
                    children.iter()
                        .map(|child| self.extract_text_content(child))
                        .collect::<Vec<_>>()
                        .join("")
                } else {
                    String::new()
                }
            }
        }
    }
    
    /// Generate heading ID
    fn generate_heading_id(&self, text: &str) -> String {
        text.chars()
            .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-')
            .collect::<String>()
            .replace(' ', "-")
            .to_lowercase()
    }
    
    /// Render as HTML
    fn render_html(&self, ast: &AstNode) -> LMDResult<String> {
        let content = self.render_node_content(ast)?;
        
        // Apply document template
        let mut template_vars = self.globals.clone();
        template_vars.insert("content".to_string(), TemplateValue::String(content));
        template_vars.insert("toc".to_string(), self.serialize_toc());
        template_vars.insert("metadata".to_string(), TemplateValue::Object(self.context.metadata.clone()));
        
        self.template_engine.render("document", &template_vars)
    }
    
    /// Render as PDF (placeholder)
    fn render_pdf(&self, _ast: &AstNode) -> LMDResult<String> {
        Err(LMDError::RenderError("PDF rendering not implemented".to_string()))
    }
    
    /// Render as EPUB (placeholder)
    fn render_epub(&self, _ast: &AstNode) -> LMDResult<String> {
        Err(LMDError::RenderError("EPUB rendering not implemented".to_string()))
    }
    
    /// Render as LaTeX
    fn render_latex(&self, _ast: &AstNode) -> LMDResult<String> {
        Err(LMDError::RenderError("LaTeX rendering not implemented".to_string()))
    }
    
    /// Render as DOCX (placeholder)
    fn render_docx(&self, _ast: &AstNode) -> LMDResult<String> {
        Err(LMDError::RenderError("DOCX rendering not implemented".to_string()))
    }
    
    /// Render as plain text
    fn render_text(&self, ast: &AstNode) -> LMDResult<String> {
        Ok(self.extract_text_content(ast))
    }
    
    /// Render as XML
    fn render_xml(&self, _ast: &AstNode) -> LMDResult<String> {
        Err(LMDError::RenderError("XML rendering not implemented".to_string()))
    }
    
    /// Render with custom format
    fn render_custom(&self, _ast: &AstNode, _format: &str) -> LMDResult<String> {
        Err(LMDError::RenderError("Custom rendering not implemented".to_string()))
    }
    
    /// Render node content based on template
    fn render_node_content(&self, node: &AstNode) -> LMDResult<String> {
        let template_name = self.get_template_name_for_node(node);
        
        if self.template_engine.has_template(&template_name) {
            let node_vars = self.extract_node_variables(node)?;
            self.template_engine.render(&template_name, &node_vars)
        } else {
            // Fallback to default rendering
            self.render_node_default(node)
        }
    }
    
    /// Get template name for AST node
    fn get_template_name_for_node(&self, node: &AstNode) -> String {
        match node {
            AstNode::Heading { level, .. } => format!("heading_{}", level),
            AstNode::Paragraph { .. } => "paragraph".to_string(),
            AstNode::CodeBlock { .. } => "code_block".to_string(),
            AstNode::List { ordered: true, .. } => "ordered_list".to_string(),
            AstNode::List { ordered: false, .. } => "unordered_list".to_string(),
            AstNode::ListItem { .. } => "list_item".to_string(),
            AstNode::Link { .. } => "link".to_string(),
            AstNode::Image { .. } => "image".to_string(),
            AstNode::Table { .. } => "table".to_string(),
            AstNode::TableRow { .. } => "table_row".to_string(),
            AstNode::TableCell { .. } => "table_cell".to_string(),
            AstNode::BlockQuote { .. } => "blockquote".to_string(),
            AstNode::Emphasis { .. } => "emphasis".to_string(),
            AstNode::Strong { .. } => "strong".to_string(),
            AstNode::Code { .. } => "inline_code".to_string(),
            AstNode::HtmlBlock { .. } => "html_block".to_string(),
            AstNode::HtmlInline { .. } => "html_inline".to_string(),
            AstNode::Text { .. } => "text".to_string(),
            _ => "default".to_string(),
        }
    }
    
    /// Extract variables from AST node for template
    fn extract_node_variables(&self, node: &AstNode) -> LMDResult<HashMap<String, TemplateValue>> {
        let mut vars = HashMap::new();
        
        match node {
            AstNode::Heading { level, children } => {
                vars.insert("level".to_string(), TemplateValue::Number(*level as f64));
                vars.insert("text".to_string(), TemplateValue::String(self.extract_heading_text(node)));
                vars.insert("id".to_string(), TemplateValue::String(self.generate_heading_id(&self.extract_heading_text(node))));
                vars.insert("children".to_string(), self.serialize_children(children)?);
            }
            AstNode::Link { url, title, children } => {
                vars.insert("url".to_string(), TemplateValue::String(url.clone()));
                vars.insert("title".to_string(), 
                    if let Some(t) = title {
                        TemplateValue::String(t.clone())
                    } else {
                        TemplateValue::Null
                    }
                );
                vars.insert("text".to_string(), TemplateValue::String(self.extract_text_content(node)));
                vars.insert("children".to_string(), self.serialize_children(children)?);
            }
            AstNode::Image { url, alt, title } => {
                vars.insert("url".to_string(), TemplateValue::String(url.clone()));
                vars.insert("alt".to_string(), TemplateValue::String(alt.clone()));
                vars.insert("title".to_string(), 
                    if let Some(t) = title {
                        TemplateValue::String(t.clone())
                    } else {
                        TemplateValue::Null
                    }
                );
            }
            AstNode::CodeBlock { content, language } => {
                vars.insert("content".to_string(), TemplateValue::String(content.clone()));
                vars.insert("language".to_string(), 
                    if let Some(lang) = language {
                        TemplateValue::String(lang.clone())
                    } else {
                        TemplateValue::Null
                    }
                );
            }
            AstNode::Text { content } => {
                vars.insert("content".to_string(), TemplateValue::String(content.clone()));
            }
            _ => {
                // Default variables for any node
                if let Some(children) = node.children() {
                    vars.insert("children".to_string(), self.serialize_children(children)?);
                }
                vars.insert("type".to_string(), TemplateValue::String(self.get_node_type_name(node)));
            }
        }
        
        Ok(vars)
    }
    
    /// Get node type name
    fn get_node_type_name(&self, node: &AstNode) -> String {
        match node {
            AstNode::Document { .. } => "document",
            AstNode::Heading { .. } => "heading",
            AstNode::Paragraph { .. } => "paragraph",
            AstNode::CodeBlock { .. } => "code_block",
            AstNode::List { .. } => "list",
            AstNode::ListItem { .. } => "list_item",
            AstNode::Link { .. } => "link",
            AstNode::Image { .. } => "image",
            AstNode::Table { .. } => "table",
            AstNode::TableRow { .. } => "table_row",
            AstNode::TableCell { .. } => "table_cell",
            AstNode::BlockQuote { .. } => "blockquote",
            AstNode::Emphasis { .. } => "emphasis",
            AstNode::Strong { .. } => "strong",
            AstNode::Code { .. } => "code",
            AstNode::HtmlBlock { .. } => "html_block",
            AstNode::HtmlInline { .. } => "html_inline",
            AstNode::Text { .. } => "text",
            AstNode::ThematicBreak => "thematic_break",
            AstNode::SoftBreak => "soft_break",
            AstNode::HardBreak => "hard_break",
        }.to_string()
    }
    
    /// Serialize children nodes
    fn serialize_children(&self, children: &[AstNode]) -> LMDResult<TemplateValue> {
        let mut child_array = Vec::new();
        
        for child in children {
            let child_vars = self.extract_node_variables(child)?;
            child_array.push(TemplateValue::Object(child_vars));
        }
        
        Ok(TemplateValue::Array(child_array))
    }
    
    /// Serialize table of contents
    fn serialize_toc(&self) -> TemplateValue {
        let toc_array: Vec<TemplateValue> = self.context.toc_entries.iter()
            .map(|entry| {
                let mut entry_map = HashMap::new();
                entry_map.insert("level".to_string(), TemplateValue::Number(entry.level as f64));
                entry_map.insert("text".to_string(), TemplateValue::String(entry.text.clone()));
                entry_map.insert("id".to_string(), TemplateValue::String(entry.id.clone()));
                entry_map.insert("position".to_string(), TemplateValue::Number(entry.position as f64));
                TemplateValue::Object(entry_map)
            })
            .collect();
        
        TemplateValue::Array(toc_array)
    }
    
    /// Default node rendering (fallback)
    fn render_node_default(&self, node: &AstNode) -> LMDResult<String> {
        // Simplified default rendering - would use existing HtmlRenderer logic
        Ok(format!("<!-- {} -->", self.get_node_type_name(node)))
    }
    
    /// Collect assets referenced in AST
    fn collect_assets(&self, _ast: &AstNode) -> LMDResult<Vec<AssetInfo>> {
        // Implementation for asset collection
        Ok(Vec::new())
    }
    
    /// Generate additional files (CSS, JS, etc.)
    fn generate_additional_files(&self) -> LMDResult<HashMap<String, String>> {
        let mut files = HashMap::new();
        
        // Generate CSS if configured
        if let Some(css_template) = self.format_config.templates.element_templates.get("styles") {
            let css_vars = self.globals.clone();
            let css_content = self.template_engine.render_template_string(css_template, &css_vars)?;
            files.insert("styles.css".to_string(), css_content);
        }
        
        // Generate JavaScript if configured
        if let Some(js_template) = self.format_config.templates.element_templates.get("scripts") {
            let js_vars = self.globals.clone();
            let js_content = self.template_engine.render_template_string(js_template, &js_vars)?;
            files.insert("scripts.js".to_string(), js_content);
        }
        
        Ok(files)
    }
    
    /// Minify content
    fn minify_content(&self, content: &str) -> LMDResult<String> {
        // Basic minification - remove extra whitespace
        let minified = content
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        
        Ok(minified)
    }
    
    /// Validate output
    fn validate_output(&self, _content: &str) -> LMDResult<()> {
        // Implementation for output validation
        Ok(())
    }
}

impl Renderer for CustomRenderer {
    fn render(&self, ast: &AstNode) -> LMDResult<String> {
        let mut renderer = self.clone();
        let result = renderer.render_with_format(ast)?;
        Ok(result.content)
    }
}

impl Clone for CustomRenderer {
    fn clone(&self) -> Self {
        Self {
            format_config: self.format_config.clone(),
            template_engine: self.template_engine.clone(),
            plugins: Vec::new(), // Plugins don't implement Clone
            globals: self.globals.clone(),
            context: self.context.clone(),
        }
    }
}

impl TemplateEngine {
    /// Create new template engine
    pub fn new(syntax: TemplateSyntax) -> Self {
        Self {
            syntax,
            template_cache: HashMap::new(),
            helpers: HashMap::new(),
        }
    }
    
    /// Compile template
    pub fn compile_template(&mut self, name: &str, template: &str) -> LMDResult<()> {
        let tokens = self.parse_template(template)?;
        let compiled = CompiledTemplate {
            tokens,
            dependencies: Vec::new(),
        };
        self.template_cache.insert(name.to_string(), compiled);
        Ok(())
    }
    
    /// Check if template exists
    pub fn has_template(&self, name: &str) -> bool {
        self.template_cache.contains_key(name)
    }
    
    /// Render template
    pub fn render(&self, template_name: &str, variables: &HashMap<String, TemplateValue>) -> LMDResult<String> {
        if let Some(template) = self.template_cache.get(template_name) {
            self.render_tokens(&template.tokens, variables)
        } else {
            Err(LMDError::RenderError(format!("Template '{}' not found", template_name)))
        }
    }
    
    /// Render template string directly
    pub fn render_template_string(&self, template: &str, variables: &HashMap<String, TemplateValue>) -> LMDResult<String> {
        let tokens = self.parse_template(template)?;
        self.render_tokens(&tokens, variables)
    }
    
    /// Parse template into tokens
    fn parse_template(&self, template: &str) -> LMDResult<Vec<TemplateToken>> {
        // Simplified template parsing - would implement full parser
        let mut tokens = Vec::new();
        
        // Basic variable substitution for now
        let mut current_text = String::new();
        let mut in_variable = false;
        let mut variable_name = String::new();
        
        for ch in template.chars() {
            match ch {
                '{' if !in_variable => {
                    if !current_text.is_empty() {
                        tokens.push(TemplateToken::Text(current_text.clone()));
                        current_text.clear();
                    }
                    in_variable = true;
                }
                '}' if in_variable => {
                    if !variable_name.is_empty() {
                        tokens.push(TemplateToken::Variable(variable_name.clone()));
                        variable_name.clear();
                    }
                    in_variable = false;
                }
                _ => {
                    if in_variable {
                        if ch != '{' && ch != '}' {
                            variable_name.push(ch);
                        }
                    } else {
                        current_text.push(ch);
                    }
                }
            }
        }
        
        if !current_text.is_empty() {
            tokens.push(TemplateToken::Text(current_text));
        }
        
        Ok(tokens)
    }
    
    /// Render tokens with variables
    fn render_tokens(&self, tokens: &[TemplateToken], variables: &HashMap<String, TemplateValue>) -> LMDResult<String> {
        let mut result = String::new();
        
        for token in tokens {
            match token {
                TemplateToken::Text(text) => {
                    result.push_str(text);
                }
                TemplateToken::Variable(name) => {
                    if let Some(value) = variables.get(name) {
                        result.push_str(&self.value_to_string(value));
                    }
                }
                TemplateToken::If { condition, then_tokens, else_tokens } => {
                    if self.evaluate_condition(condition, variables) {
                        result.push_str(&self.render_tokens(then_tokens, variables)?);
                    } else if let Some(else_tokens) = else_tokens {
                        result.push_str(&self.render_tokens(else_tokens, variables)?);
                    }
                }
                TemplateToken::Loop { variable, iterable, tokens } => {
                    if let Some(TemplateValue::Array(items)) = variables.get(iterable) {
                        for item in items {
                            let mut loop_vars = variables.clone();
                            loop_vars.insert(variable.clone(), item.clone());
                            result.push_str(&self.render_tokens(tokens, &loop_vars)?);
                        }
                    }
                }
                TemplateToken::Include(partial_name) => {
                    let partial_template_name = format!("partial_{}", partial_name);
                    if let Some(partial) = self.template_cache.get(&partial_template_name) {
                        result.push_str(&self.render_tokens(&partial.tokens, variables)?);
                    }
                }
                TemplateToken::Helper { name, args: _ } => {
                    // Simplified helper execution
                    if name == "json" {
                        result.push_str("{}"); // Placeholder
                    }
                }
            }
        }
        
        Ok(result)
    }
    
    /// Convert template value to string
    fn value_to_string(&self, value: &TemplateValue) -> String {
        match value {
            TemplateValue::String(s) => s.clone(),
            TemplateValue::Number(n) => n.to_string(),
            TemplateValue::Boolean(b) => b.to_string(),
            TemplateValue::Array(_) => "[Array]".to_string(),
            TemplateValue::Object(_) => "{Object}".to_string(),
            TemplateValue::Null => String::new(),
        }
    }
    
    /// Evaluate condition
    fn evaluate_condition(&self, _condition: &str, _variables: &HashMap<String, TemplateValue>) -> bool {
        // Simplified condition evaluation
        true
    }
}

impl Clone for TemplateEngine {
    fn clone(&self) -> Self {
        Self {
            syntax: self.syntax.clone(),
            template_cache: self.template_cache.clone(),
            helpers: HashMap::new(), // Helpers don't implement Clone
        }
    }
}

impl RenderingContext {
    /// Create new rendering context
    pub fn new() -> Self {
        Self {
            depth: 0,
            parent: None,
            element_ids: HashMap::new(),
            toc_entries: Vec::new(),
            footnotes: Vec::new(),
            cross_refs: HashMap::new(),
            metadata: HashMap::new(),
        }
    }
}

impl Default for RenderingContext {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for TemplateSyntax {
    fn default() -> Self {
        Self::Handlebars
    }
}

impl Default for AssetProcessing {
    fn default() -> Self {
        Self {
            copy_assets: true,
            inline_threshold: 4096, // 4KB
            generate_hashes: false,
            compress: false,
        }
    }
}

impl Default for ImageOptimization {
    fn default() -> Self {
        Self {
            enabled: false,
            quality: 85,
            max_width: None,
            max_height: None,
            responsive: false,
            formats: vec!["webp".to_string(), "jpg".to_string(), "png".to_string()],
        }
    }
}

impl Default for BundlingConfig {
    fn default() -> Self {
        Self {
            bundle_css: false,
            bundle_js: false,
            minify: false,
            source_maps: false,
        }
    }
}

impl Default for PostProcessingConfig {
    fn default() -> Self {
        Self {
            minify: false,
            validate: false,
            pretty_print: true,
            custom_processors: Vec::new(),
        }
    }
}

/// Predefined templates for common use cases
pub struct PredefinedTemplates;

impl PredefinedTemplates {
    /// Get blog template configuration
    pub fn blog() -> OutputFormatConfig {
        OutputFormatConfig {
            format: OutputFormat::Html,
            options: HashMap::new(),
            templates: TemplateConfig {
                document_template: r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{{title}}</title>
    <link rel="stylesheet" href="styles.css">
</head>
<body>
    <article class="blog-post">
        <header>
            <h1>{{title}}</h1>
            <time datetime="{{date}}">{{formatted_date}}</time>
        </header>
        <main>
            {{{content}}}
        </main>
    </article>
</body>
</html>
                "#.to_string(),
                element_templates: HashMap::new(),
                partials: HashMap::new(),
                syntax: TemplateSyntax::Handlebars,
            },
            assets: AssetConfig {
                base_path: "./assets".to_string(),
                processing: AssetProcessing::default(),
                image_optimization: ImageOptimization::default(),
                bundling: BundlingConfig::default(),
            },
            post_processing: PostProcessingConfig::default(),
        }
    }
    
    /// Get documentation template configuration
    pub fn documentation() -> OutputFormatConfig {
        OutputFormatConfig {
            format: OutputFormat::Html,
            options: HashMap::new(),
            templates: TemplateConfig {
                document_template: r##"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{{title}} - Documentation</title>
    <link rel="stylesheet" href="docs.css">
</head>
<body>
    <nav class="sidebar">
        <h2>Table of Contents</h2>
        {{#each toc}}
        <a href="#{{id}}" class="toc-level-{{level}}">{{text}}</a>
        {{/each}}
    </nav>
    <main class="documentation">
        {{{content}}}
    </main>
</body>
</html>
                "##.to_string(),
                element_templates: HashMap::new(),
                partials: HashMap::new(),
                syntax: TemplateSyntax::Handlebars,
            },
            assets: AssetConfig {
                base_path: "./docs/assets".to_string(),
                processing: AssetProcessing::default(),
                image_optimization: ImageOptimization::default(),
                bundling: BundlingConfig::default(),
            },
            post_processing: PostProcessingConfig {
                pretty_print: true,
                ..Default::default()
            },
        }
    }
    
    /// Get LaTeX template configuration  
    pub fn latex() -> OutputFormatConfig {
        OutputFormatConfig {
            format: OutputFormat::Latex,
            options: HashMap::new(),
            templates: TemplateConfig {
                document_template: r#"
\documentclass{article}
\usepackage[utf8]{inputenc}
\usepackage{graphicx}
\usepackage{hyperref}

\title{ {{title}} }
\author{ {{author}} }
\date{ {{date}} }

\begin{document}

\maketitle

{{{content}}}

\end{document}
                "#.to_string(),
                element_templates: HashMap::new(),
                partials: HashMap::new(),
                syntax: TemplateSyntax::Handlebars,
            },
            assets: AssetConfig {
                base_path: "./latex/assets".to_string(),
                processing: AssetProcessing::default(),
                image_optimization: ImageOptimization::default(),
                bundling: BundlingConfig::default(),
            },
            post_processing: PostProcessingConfig::default(),
        }
    }
}