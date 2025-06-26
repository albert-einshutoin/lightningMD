//! MDX rendering functionality
//!
//! This module provides rendering capabilities for MDX documents,
//! including React component integration and JSX runtime support.

use crate::{LMDResult, LMDError, Renderer};
use super::{MdxDocument, MdxOptions, JsxRuntime, jsx::JsxElement, components::ComponentRegistry};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

/// MDX renderer that outputs React/JSX-compatible code
pub struct MdxRenderer {
    /// Rendering options
    options: MdxRenderOptions,
    
    /// Component registry
    components: ComponentRegistry,
    
    /// Runtime-specific code generator
    runtime_generator: RuntimeCodeGenerator,
}

/// MDX rendering options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MdxRenderOptions {
    /// Target JSX runtime
    pub runtime: JsxRuntime,
    
    /// Include import statements
    pub include_imports: bool,
    
    /// Include export statements
    pub include_exports: bool,
    
    /// Generate TypeScript
    pub typescript: bool,
    
    /// Pretty print output
    pub pretty_print: bool,
    
    /// Include source maps
    pub source_maps: bool,
    
    /// Development mode
    pub development: bool,
    
    /// Output format
    pub output_format: OutputFormat,
    
    /// Component wrapping strategy
    pub component_wrapper: ComponentWrapper,
}

/// Output format for MDX rendering
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OutputFormat {
    /// JavaScript module (ESM)
    JavaScript,
    
    /// TypeScript module
    TypeScript,
    
    /// React component
    ReactComponent,
    
    /// Static HTML
    StaticHtml,
    
    /// JSON representation
    Json,
}

/// Component wrapping strategy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComponentWrapper {
    /// No wrapper
    None,
    
    /// Fragment wrapper
    Fragment,
    
    /// Div wrapper
    Div,
    
    /// Custom wrapper
    Custom(String),
}

/// Runtime code generator
pub struct RuntimeCodeGenerator {
    /// Target runtime
    runtime: JsxRuntime,
    
    /// Generated code buffer
    code_buffer: String,
    
    /// Import statements
    imports: Vec<String>,
    
    /// Component instances
    component_instances: HashMap<String, usize>,
}

/// MDX render result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MdxRenderResult {
    /// Generated code
    pub code: String,
    
    /// Import statements
    pub imports: Vec<String>,
    
    /// Export statements
    pub exports: Vec<String>,
    
    /// Component dependencies
    pub components: Vec<String>,
    
    /// Source map
    pub source_map: Option<String>,
    
    /// Metadata
    pub metadata: MdxRenderMetadata,
}

/// MDX render metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MdxRenderMetadata {
    /// Generated lines of code
    pub lines_of_code: usize,
    
    /// Component count
    pub component_count: usize,
    
    /// JSX elements count
    pub jsx_elements: usize,
    
    /// Interactive elements count
    pub interactive_elements: usize,
    
    /// Render time in milliseconds
    pub render_time_ms: u64,
}

impl MdxRenderer {
    /// Create new MDX renderer
    pub fn new() -> Self {
        Self {
            options: MdxRenderOptions::default(),
            components: ComponentRegistry::new(),
            runtime_generator: RuntimeCodeGenerator::new(JsxRuntime::ReactAutomatic),
        }
    }
    
    /// Create MDX renderer with options
    pub fn with_options(options: MdxRenderOptions) -> Self {
        Self {
            options: options.clone(),
            components: ComponentRegistry::new(),
            runtime_generator: RuntimeCodeGenerator::new(options.runtime),
        }
    }
    
    /// Register component
    pub fn register_component(&mut self, name: String, definition: super::components::ComponentDefinition) {
        self.components.register(name, definition);
    }
    
    /// Render MDX document
    pub fn render_mdx(&self, document: &MdxDocument) -> LMDResult<MdxRenderResult> {
        let start_time = std::time::Instant::now();
        
        let mut generator = self.runtime_generator.clone();
        
        // Generate imports
        if self.options.include_imports {
            for import in &document.imports {
                generator.add_import(import)?;
            }
        }
        
        // Add runtime imports
        generator.add_runtime_imports()?;
        
        // Generate main component
        let component_code = self.generate_component_code(document, &mut generator)?;
        
        // Generate exports
        let mut exports = Vec::new();
        if self.options.include_exports {
            for export in &document.exports {
                exports.push(self.generate_export_code(export)?);
            }
        }
        
        // Add default export
        exports.push(format!("export default {};", self.get_default_export_name()));
        
        // Combine all code
        let mut final_code = String::new();
        
        // Add imports
        for import in &generator.imports {
            final_code.push_str(import);
            final_code.push('\n');
        }
        
        if !generator.imports.is_empty() {
            final_code.push('\n');
        }
        
        // Add component code
        final_code.push_str(&component_code);
        final_code.push('\n');
        
        // Add exports
        for export in &exports {
            final_code.push_str(export);
            final_code.push('\n');
        }
        
        // Pretty print if requested
        if self.options.pretty_print {
            final_code = self.format_code(&final_code)?;
        }
        
        let render_time = start_time.elapsed().as_millis() as u64;
        
        // Generate metadata
        let metadata = MdxRenderMetadata {
            lines_of_code: final_code.lines().count(),
            component_count: document.component_usage.len(),
            jsx_elements: document.mdx_metadata.jsx_expressions,
            interactive_elements: document.mdx_metadata.interactive_elements.len(),
            render_time_ms: render_time,
        };
        
        Ok(MdxRenderResult {
            code: final_code,
            imports: generator.imports,
            exports,
            components: document.component_usage.keys().cloned().collect(),
            source_map: None, // Would generate source maps in production
            metadata,
        })
    }
    
    /// Generate component code
    fn generate_component_code(&self, document: &MdxDocument, generator: &mut RuntimeCodeGenerator) -> LMDResult<String> {
        let component_name = self.get_default_export_name();
        
        let mut code = String::new();
        
        // Function signature
        match self.options.output_format {
            OutputFormat::TypeScript => {
                code.push_str(&format!("function {}(props: any): JSX.Element {{\n", component_name));
            }
            _ => {
                code.push_str(&format!("function {}(props) {{\n", component_name));
            }
        }
        
        // Generate JSX return statement
        code.push_str("  return (\n");
        
        // Add wrapper if needed
        match self.options.component_wrapper {
            ComponentWrapper::Fragment => {
                code.push_str("    <>\n");
            }
            ComponentWrapper::Div => {
                code.push_str("    <div>\n");
            }
            ComponentWrapper::Custom(ref wrapper) => {
                code.push_str(&format!("    <{}>\n", wrapper));
            }
            ComponentWrapper::None => {}
        }
        
        // Generate content from AST
        let content_code = self.generate_ast_code(&document.content, generator, 2)?;
        code.push_str(&content_code);
        
        // Close wrapper
        match self.options.component_wrapper {
            ComponentWrapper::Fragment => {
                code.push_str("    </>\n");
            }
            ComponentWrapper::Div => {
                code.push_str("    </div>\n");
            }
            ComponentWrapper::Custom(ref wrapper) => {
                code.push_str(&format!("    </{}>\n", wrapper));
            }
            ComponentWrapper::None => {}
        }
        
        code.push_str("  );\n");
        code.push_str("}\n");
        
        Ok(code)
    }
    
    /// Generate code from AST
    fn generate_ast_code(&self, node: &crate::AstNode, generator: &mut RuntimeCodeGenerator, indent_level: usize) -> LMDResult<String> {
        let indent = "  ".repeat(indent_level);
        
        match node {
            crate::AstNode::Document { children } => {
                let mut code = String::new();
                for child in children {
                    code.push_str(&self.generate_ast_code(child, generator, indent_level)?);
                }
                Ok(code)
            }
            
            crate::AstNode::Heading { level, children } => {
                let mut code = format!("{}    <h{}>\n", indent, level);
                for child in children {
                    code.push_str(&self.generate_ast_code(child, generator, indent_level + 2)?);
                }
                code.push_str(&format!("{}    </h{}>\n", indent, level));
                Ok(code)
            }
            
            crate::AstNode::Paragraph { children } => {
                let mut code = format!("{}    <p>\n", indent);
                for child in children {
                    code.push_str(&self.generate_ast_code(child, generator, indent_level + 2)?);
                }
                code.push_str(&format!("{}    </p>\n", indent));
                Ok(code)
            }
            
            crate::AstNode::Text { content } => {
                Ok(format!("{}      {}\n", indent, self.escape_jsx_text(content)))
            }
            
            crate::AstNode::Strong { children } => {
                let mut code = format!("{}    <strong>\n", indent);
                for child in children {
                    code.push_str(&self.generate_ast_code(child, generator, indent_level + 2)?);
                }
                code.push_str(&format!("{}    </strong>\n", indent));
                Ok(code)
            }
            
            crate::AstNode::Emphasis { children } => {
                let mut code = format!("{}    <em>\n", indent);
                for child in children {
                    code.push_str(&self.generate_ast_code(child, generator, indent_level + 2)?);
                }
                code.push_str(&format!("{}    </em>\n", indent));
                Ok(code)
            }
            
            crate::AstNode::Code { content } => {
                Ok(format!("{}    <code>{}</code>\n", indent, self.escape_jsx_text(content)))
            }
            
            crate::AstNode::CodeBlock { language, content } => {
                let lang_prop = if let Some(lang) = language {
                    format!(" language=\"{}\"", lang)
                } else {
                    String::new()
                };
                Ok(format!("{}    <pre{}><code>{}</code></pre>\n", indent, lang_prop, self.escape_jsx_text(content)))
            }
            
            crate::AstNode::Link { url, title, children } => {
                let title_prop = if let Some(t) = title {
                    format!(" title=\"{}\"", self.escape_jsx_attribute(t))
                } else {
                    String::new()
                };
                
                let mut code = format!("{}    <a href=\"{}\"{}>", indent, self.escape_jsx_attribute(url), title_prop);
                for child in children {
                    let child_code = self.generate_ast_code(child, generator, 0)?;
                    code.push_str(&child_code.trim());
                }
                code.push_str("</a>\n");
                Ok(code)
            }
            
            crate::AstNode::Image { url, alt, title } => {
                let title_prop = if let Some(t) = title {
                    format!(" title=\"{}\"", self.escape_jsx_attribute(t))
                } else {
                    String::new()
                };
                Ok(format!("{}    <img src=\"{}\" alt=\"{}\"{} />\n", 
                    indent, 
                    self.escape_jsx_attribute(url), 
                    self.escape_jsx_attribute(alt), 
                    title_prop
                ))
            }
            
            crate::AstNode::List { ordered, children, .. } => {
                let tag = if *ordered { "ol" } else { "ul" };
                let mut code = format!("{}    <{}>\n", indent, tag);
                for child in children {
                    code.push_str(&self.generate_ast_code(child, generator, indent_level + 2)?);
                }
                code.push_str(&format!("{}    </{}>\n", indent, tag));
                Ok(code)
            }
            
            crate::AstNode::ListItem { children } => {
                let mut code = format!("{}    <li>\n", indent);
                for child in children {
                    code.push_str(&self.generate_ast_code(child, generator, indent_level + 2)?);
                }
                code.push_str(&format!("{}    </li>\n", indent));
                Ok(code)
            }
            
            crate::AstNode::BlockQuote { children } => {
                let mut code = format!("{}    <blockquote>\n", indent);
                for child in children {
                    code.push_str(&self.generate_ast_code(child, generator, indent_level + 2)?);
                }
                code.push_str(&format!("{}    </blockquote>\n", indent));
                Ok(code)
            }
            
            crate::AstNode::HtmlBlock { content } | crate::AstNode::HtmlInline { content } => {
                // Check if this is a JSX component
                if self.is_jsx_component(content) {
                    generator.track_component_usage(content);
                    Ok(format!("{}    {}\n", indent, content))
                } else {
                    // Regular HTML - need to escape for JSX
                    Ok(format!("{}    <div dangerouslySetInnerHTML={{{{ __html: {} }}}} />\n", 
                        indent, 
                        self.format_html_string(content)
                    ))
                }
            }
            
            _ => {
                // Handle other node types
                Ok(format!("{}    {/* Unsupported node type */}\n", indent))
            }
        }
    }
    
    /// Check if content is a JSX component
    fn is_jsx_component(&self, content: &str) -> bool {
        let trimmed = content.trim();
        if trimmed.starts_with('<') && trimmed.contains('>') {
            // Check if tag name starts with uppercase (React component convention)
            if let Some(space_or_gt) = trimmed[1..].find(|c: char| c.is_whitespace() || c == '>' || c == '/') {
                let tag_name = &trimmed[1..space_or_gt + 1];
                tag_name.chars().next().map_or(false, |c| c.is_uppercase())
            } else {
                false
            }
        } else {
            false
        }
    }
    
    /// Escape text for JSX
    fn escape_jsx_text(&self, text: &str) -> String {
        text.replace('{', "\\{")
            .replace('}', "\\}")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }
    
    /// Escape attribute for JSX
    fn escape_jsx_attribute(&self, attr: &str) -> String {
        attr.replace('"', "&quot;")
            .replace('{', "\\{")
            .replace('}', "\\}")
    }
    
    /// Format HTML string for dangerouslySetInnerHTML
    fn format_html_string(&self, html: &str) -> String {
        format!("\"{}\"", html.replace('"', "\\\"").replace('\n', "\\n"))
    }
    
    /// Generate export code
    fn generate_export_code(&self, export: &super::ExportStatement) -> LMDResult<String> {
        match export.export_type {
            super::ExportType::Default => {
                if let Some(ref value) = export.default_value {
                    Ok(format!("export default {};", value))
                } else {
                    Ok("export default {};".to_string())
                }
            }
            super::ExportType::Named => {
                if export.named_exports.is_empty() {
                    if let Some(ref name) = export.name {
                        Ok(format!("export {};", name))
                    } else {
                        Ok("export {};".to_string())
                    }
                } else {
                    let exports: Vec<String> = export.named_exports.iter()
                        .map(|exp| {
                            if let Some(ref alias) = exp.alias {
                                format!("{} as {}", exp.name, alias)
                            } else {
                                exp.name.clone()
                            }
                        })
                        .collect();
                    Ok(format!("export {{ {} }};", exports.join(", ")))
                }
            }
            super::ExportType::ReExport => {
                let exports: Vec<String> = export.named_exports.iter()
                    .map(|exp| {
                        if let Some(ref alias) = exp.alias {
                            format!("{} as {}", exp.name, alias)
                        } else {
                            exp.name.clone()
                        }
                    })
                    .collect();
                Ok(format!("export {{ {} }};", exports.join(", ")))
            }
        }
    }
    
    /// Get default export name
    fn get_default_export_name(&self) -> String {
        "MDXContent".to_string()
    }
    
    /// Format code (basic formatting)
    fn format_code(&self, code: &str) -> LMDResult<String> {
        // Basic code formatting - would use proper formatter in production
        let mut formatted = String::new();
        let mut indent_level = 0;
        
        for line in code.lines() {
            let trimmed = line.trim();
            
            if trimmed.ends_with('{') {
                formatted.push_str(&format!("{}{}\n", "  ".repeat(indent_level), trimmed));
                indent_level += 1;
            } else if trimmed == "};" || trimmed == "}" {
                indent_level = indent_level.saturating_sub(1);
                formatted.push_str(&format!("{}{}\n", "  ".repeat(indent_level), trimmed));
            } else if !trimmed.is_empty() {
                formatted.push_str(&format!("{}{}\n", "  ".repeat(indent_level), trimmed));
            } else {
                formatted.push('\n');
            }
        }
        
        Ok(formatted)
    }
}

impl RuntimeCodeGenerator {
    /// Create new runtime code generator
    pub fn new(runtime: JsxRuntime) -> Self {
        Self {
            runtime,
            code_buffer: String::new(),
            imports: Vec::new(),
            component_instances: HashMap::new(),
        }
    }
    
    /// Add import statement
    pub fn add_import(&mut self, import: &super::ImportStatement) -> LMDResult<()> {
        let import_code = self.generate_import_code(import)?;
        self.imports.push(import_code);
        Ok(())
    }
    
    /// Add runtime imports
    pub fn add_runtime_imports(&mut self) -> LMDResult<()> {
        match self.runtime {
            JsxRuntime::ReactAutomatic => {
                self.imports.push("import React from 'react';".to_string());
            }
            JsxRuntime::ReactClassic => {
                self.imports.push("import React from 'react';".to_string());
            }
            JsxRuntime::Preact => {
                self.imports.push("import { h, Fragment } from 'preact';".to_string());
            }
            JsxRuntime::Vue => {
                self.imports.push("import { h } from 'vue';".to_string());
            }
            JsxRuntime::Solid => {
                self.imports.push("import { createComponent } from 'solid-js';".to_string());
            }
            JsxRuntime::Custom(ref name) => {
                self.imports.push(format!("import {{ h }} from '{}';", name));
            }
        }
        Ok(())
    }
    
    /// Generate import code
    fn generate_import_code(&self, import: &super::ImportStatement) -> LMDResult<String> {
        let mut parts = Vec::new();
        
        // Default import
        if let Some(ref default) = import.default_import {
            parts.push(default.clone());
        }
        
        // Named imports
        if !import.named_imports.is_empty() {
            let named: Vec<String> = import.named_imports.iter()
                .map(|imp| {
                    if let Some(ref alias) = imp.alias {
                        format!("{} as {}", imp.name, alias)
                    } else {
                        imp.name.clone()
                    }
                })
                .collect();
            parts.push(format!("{{ {} }}", named.join(", ")));
        }
        
        // Namespace import
        if let Some(ref namespace) = import.namespace_import {
            parts.push(format!("* as {}", namespace));
        }
        
        if parts.is_empty() {
            // Side-effect import
            Ok(format!("import '{}';", import.source))
        } else {
            Ok(format!("import {} from '{}';", parts.join(", "), import.source))
        }
    }
    
    /// Track component usage
    pub fn track_component_usage(&mut self, content: &str) {
        if let Some(component_name) = self.extract_component_name(content) {
            *self.component_instances.entry(component_name).or_insert(0) += 1;
        }
    }
    
    /// Extract component name from JSX content
    fn extract_component_name(&self, content: &str) -> Option<String> {
        let trimmed = content.trim();
        if trimmed.starts_with('<') {
            if let Some(end) = trimmed[1..].find(|c: char| c.is_whitespace() || c == '>' || c == '/') {
                let component_name = &trimmed[1..end + 1];
                if component_name.chars().next().map_or(false, |c| c.is_uppercase()) {
                    return Some(component_name.to_string());
                }
            }
        }
        None
    }
}

impl Renderer for MdxRenderer {
    fn render(&self, _node: &crate::AstNode) -> LMDResult<String> {
        Err(LMDError::RenderError("Use render_mdx for MDX documents".to_string()))
    }
}

impl Clone for RuntimeCodeGenerator {
    fn clone(&self) -> Self {
        Self {
            runtime: self.runtime.clone(),
            code_buffer: self.code_buffer.clone(),
            imports: self.imports.clone(),
            component_instances: self.component_instances.clone(),
        }
    }
}

impl Default for MdxRenderOptions {
    fn default() -> Self {
        Self {
            runtime: JsxRuntime::ReactAutomatic,
            include_imports: true,
            include_exports: true,
            typescript: false,
            pretty_print: true,
            source_maps: false,
            development: false,
            output_format: OutputFormat::JavaScript,
            component_wrapper: ComponentWrapper::Fragment,
        }
    }
}

impl Default for MdxRenderer {
    fn default() -> Self {
        Self::new()
    }
}