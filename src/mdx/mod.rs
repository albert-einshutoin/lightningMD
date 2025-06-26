//! MDX (Markdown + JSX) support for LightningMD
//!
//! This module provides comprehensive MDX parsing and rendering capabilities,
//! allowing seamless integration of React components within Markdown documents.

use crate::{AstNode, LMDResult, LMDError, Parser, ParserOptions};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

pub mod parser;
pub mod jsx;
pub mod components;
pub mod transformer;
pub mod renderer;

/// MDX parser that extends standard Markdown with JSX support
pub struct MdxParser {
    /// Base markdown parser
    markdown_parser: Parser,
    
    /// JSX parser for embedded components
    jsx_parser: jsx::JsxParser,
    
    /// Registered React components
    components: components::ComponentRegistry,
    
    /// MDX-specific options
    options: MdxOptions,
}

/// Configuration options for MDX processing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MdxOptions {
    /// Enable JSX expressions
    pub jsx_expressions: bool,
    
    /// Enable import/export statements
    pub imports_exports: bool,
    
    /// Enable component prop spreading
    pub prop_spreading: bool,
    
    /// Strict JSX validation
    pub strict_jsx: bool,
    
    /// Component naming convention (PascalCase, kebab-case, etc.)
    pub component_naming: ComponentNaming,
    
    /// Fragment wrapper for JSX
    pub fragment_wrapper: String,
    
    /// Development mode (includes source maps, prop validation)
    pub development_mode: bool,
    
    /// Runtime to use (React, Preact, Vue, etc.)
    pub jsx_runtime: JsxRuntime,
    
    /// Custom pragma for JSX transformation
    pub jsx_pragma: Option<String>,
    
    /// Fragment pragma
    pub jsx_fragment: Option<String>,
}

/// Component naming convention
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComponentNaming {
    /// PascalCase (React standard)
    PascalCase,
    
    /// kebab-case (Web Components)
    KebabCase,
    
    /// camelCase
    CamelCase,
    
    /// Mixed (allow all)
    Mixed,
}

/// JSX runtime environment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JsxRuntime {
    /// React 17+ automatic runtime
    ReactAutomatic,
    
    /// React classic runtime
    ReactClassic,
    
    /// Preact
    Preact,
    
    /// Vue 3
    Vue,
    
    /// Solid.js
    Solid,
    
    /// Custom runtime
    Custom(String),
}

/// MDX document structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MdxDocument {
    /// Imports at the top of the document
    pub imports: Vec<ImportStatement>,
    
    /// Exports at the top/bottom of the document
    pub exports: Vec<ExportStatement>,
    
    /// Main document content (Markdown + JSX)
    pub content: AstNode,
    
    /// Metadata extracted from frontmatter
    pub frontmatter: HashMap<String, serde_json::Value>,
    
    /// Component usage statistics
    pub component_usage: HashMap<String, usize>,
    
    /// MDX-specific metadata
    pub mdx_metadata: MdxMetadata,
}

/// Import statement in MDX
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportStatement {
    /// Import source (module path)
    pub source: String,
    
    /// Default import name
    pub default_import: Option<String>,
    
    /// Named imports
    pub named_imports: Vec<NamedImport>,
    
    /// Namespace import (import * as name)
    pub namespace_import: Option<String>,
    
    /// Import type (value, type, typeof)
    pub import_type: ImportType,
    
    /// Line number in source
    pub line: usize,
}

/// Named import specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamedImport {
    /// Original name in module
    pub name: String,
    
    /// Local alias
    pub alias: Option<String>,
}

/// Export statement in MDX
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportStatement {
    /// Export type
    pub export_type: ExportType,
    
    /// Exported name
    pub name: Option<String>,
    
    /// Default export value
    pub default_value: Option<String>,
    
    /// Named exports
    pub named_exports: Vec<NamedExport>,
    
    /// Line number in source
    pub line: usize,
}

/// Named export specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamedExport {
    /// Local name
    pub name: String,
    
    /// Export alias
    pub alias: Option<String>,
}

/// Import type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ImportType {
    /// Regular value import
    Value,
    
    /// TypeScript type import
    Type,
    
    /// TypeScript typeof import
    Typeof,
}

/// Export type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExportType {
    /// Default export
    Default,
    
    /// Named export
    Named,
    
    /// Re-export from another module
    ReExport,
}

/// MDX-specific metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MdxMetadata {
    /// JSX expression count
    pub jsx_expressions: usize,
    
    /// Component count
    pub components: usize,
    
    /// Import count
    pub imports: usize,
    
    /// Export count
    pub exports: usize,
    
    /// Complexity score
    pub complexity_score: f32,
    
    /// Interactive elements
    pub interactive_elements: Vec<String>,
    
    /// Props used across components
    pub props_usage: HashMap<String, Vec<String>>,
}

impl MdxParser {
    /// Create new MDX parser
    pub fn new() -> Self {
        Self {
            markdown_parser: Parser::new(),
            jsx_parser: jsx::JsxParser::new(),
            components: components::ComponentRegistry::new(),
            options: MdxOptions::default(),
        }
    }
    
    /// Create MDX parser with options
    pub fn with_options(options: MdxOptions) -> Self {
        let parser_options = ParserOptions {
            html: true, // Enable HTML for JSX
            ..ParserOptions::default()
        };
        
        Self {
            markdown_parser: Parser::with_options(parser_options.to_pulldown_options()),
            jsx_parser: jsx::JsxParser::with_options(jsx::JsxOptions::from_mdx(&options)),
            components: components::ComponentRegistry::new(),
            options,
        }
    }
    
    /// Register a React component
    pub fn register_component(
        &mut self, 
        name: String, 
        component: components::ComponentDefinition
    ) {
        self.components.register(name, component);
    }
    
    /// Parse MDX content into a structured document
    pub fn parse(&self, content: &str) -> LMDResult<MdxDocument> {
        // Step 1: Extract frontmatter
        let (frontmatter, content_without_frontmatter) = self.extract_frontmatter(content)?;
        
        // Step 2: Parse imports and exports
        let (imports, exports, main_content) = self.parse_imports_exports(&content_without_frontmatter)?;
        
        // Step 3: Transform JSX blocks and expressions
        let transformed_content = self.transform_jsx(&main_content)?;
        
        // Step 4: Parse the transformed content as enhanced Markdown
        let ast = self.parse_markdown_with_jsx(&transformed_content)?;
        
        // Step 5: Generate metadata
        let component_usage = self.analyze_component_usage(&ast);
        let mdx_metadata = self.generate_mdx_metadata(&ast, &imports, &exports);
        
        Ok(MdxDocument {
            imports,
            exports,
            content: ast,
            frontmatter,
            component_usage,
            mdx_metadata,
        })
    }
    
    /// Extract YAML frontmatter from content
    fn extract_frontmatter(&self, content: &str) -> LMDResult<(HashMap<String, serde_json::Value>, String)> {
        if !content.starts_with("---\n") {
            return Ok((HashMap::new(), content.to_string()));
        }
        
        let rest = &content[4..];
        if let Some(end_pos) = rest.find("\n---\n") {
            let frontmatter_str = &rest[..end_pos];
            let remaining_content = &rest[end_pos + 5..];
            
            // Parse YAML frontmatter
            let frontmatter: HashMap<String, serde_json::Value> = serde_yaml::from_str(frontmatter_str)
                .map_err(|e| LMDError::ParseError(format!("Invalid frontmatter: {}", e)))?;
            
            Ok((frontmatter, remaining_content.to_string()))
        } else {
            Err(LMDError::ParseError("Unclosed frontmatter block".to_string()))
        }
    }
    
    /// Parse import and export statements
    fn parse_imports_exports(&self, content: &str) -> LMDResult<(Vec<ImportStatement>, Vec<ExportStatement>, String)> {
        let mut imports = Vec::new();
        let mut exports = Vec::new();
        let mut main_content = String::new();
        let mut in_code_block = false;
        
        for (line_no, line) in content.lines().enumerate() {
            // Track code blocks to avoid parsing imports/exports inside them
            if line.trim().starts_with("```") {
                in_code_block = !in_code_block;
                main_content.push_str(line);
                main_content.push('\n');
                continue;
            }
            
            if in_code_block {
                main_content.push_str(line);
                main_content.push('\n');
                continue;
            }
            
            let trimmed = line.trim();
            
            if trimmed.starts_with("import ") && self.options.imports_exports {
                if let Ok(import_stmt) = self.parse_import_statement(trimmed, line_no + 1) {
                    imports.push(import_stmt);
                    continue;
                }
            }
            
            if trimmed.starts_with("export ") && self.options.imports_exports {
                if let Ok(export_stmt) = self.parse_export_statement(trimmed, line_no + 1) {
                    exports.push(export_stmt);
                    continue;
                }
            }
            
            main_content.push_str(line);
            main_content.push('\n');
        }
        
        Ok((imports, exports, main_content))
    }
    
    /// Parse a single import statement
    fn parse_import_statement(&self, line: &str, line_no: usize) -> LMDResult<ImportStatement> {
        // Simplified import parsing - would use proper JavaScript parser in production
        let line = line.trim_start_matches("import").trim();
        
        // Handle different import patterns
        if line.contains("from") {
            let parts: Vec<&str> = line.rsplitn(2, "from").collect();
            if parts.len() != 2 {
                return Err(LMDError::ParseError("Invalid import syntax".to_string()));
            }
            
            let source = parts[0].trim().trim_matches(['"', '\'']).to_string();
            let import_spec = parts[1].trim();
            
            let mut default_import = None;
            let mut named_imports = Vec::new();
            let mut namespace_import = None;
            
            if import_spec.starts_with('*') {
                // import * as name from 'module'
                if let Some(as_pos) = import_spec.find(" as ") {
                    namespace_import = Some(import_spec[as_pos + 4..].trim().to_string());
                }
            } else if import_spec.starts_with('{') && import_spec.ends_with('}') {
                // import { name1, name2 } from 'module'
                let names_str = &import_spec[1..import_spec.len()-1];
                for name in names_str.split(',') {
                    let name = name.trim();
                    if let Some(as_pos) = name.find(" as ") {
                        named_imports.push(NamedImport {
                            name: name[..as_pos].trim().to_string(),
                            alias: Some(name[as_pos + 4..].trim().to_string()),
                        });
                    } else {
                        named_imports.push(NamedImport {
                            name: name.to_string(),
                            alias: None,
                        });
                    }
                }
            } else {
                // import defaultName from 'module'
                default_import = Some(import_spec.to_string());
            }
            
            Ok(ImportStatement {
                source,
                default_import,
                named_imports,
                namespace_import,
                import_type: ImportType::Value,
                line: line_no,
            })
        } else {
            // import 'module' (side effect import)
            Ok(ImportStatement {
                source: line.trim_matches(['"', '\'']).to_string(),
                default_import: None,
                named_imports: Vec::new(),
                namespace_import: None,
                import_type: ImportType::Value,
                line: line_no,
            })
        }
    }
    
    /// Parse a single export statement
    fn parse_export_statement(&self, line: &str, line_no: usize) -> LMDResult<ExportStatement> {
        let line = line.trim_start_matches("export").trim();
        
        if line.starts_with("default") {
            Ok(ExportStatement {
                export_type: ExportType::Default,
                name: None,
                default_value: Some(line.trim_start_matches("default").trim().to_string()),
                named_exports: Vec::new(),
                line: line_no,
            })
        } else if line.starts_with('{') && line.contains('}') {
            let mut named_exports = Vec::new();
            let end_brace = line.find('}').unwrap();
            let names_str = &line[1..end_brace];
            
            for name in names_str.split(',') {
                let name = name.trim();
                if let Some(as_pos) = name.find(" as ") {
                    named_exports.push(NamedExport {
                        name: name[..as_pos].trim().to_string(),
                        alias: Some(name[as_pos + 4..].trim().to_string()),
                    });
                } else {
                    named_exports.push(NamedExport {
                        name: name.to_string(),
                        alias: None,
                    });
                }
            }
            
            Ok(ExportStatement {
                export_type: ExportType::Named,
                name: None,
                default_value: None,
                named_exports,
                line: line_no,
            })
        } else {
            // export const/function/etc
            Ok(ExportStatement {
                export_type: ExportType::Named,
                name: Some(line.to_string()),
                default_value: None,
                named_exports: Vec::new(),
                line: line_no,
            })
        }
    }
    
    /// Transform JSX blocks and expressions in content
    fn transform_jsx(&self, content: &str) -> LMDResult<String> {
        if !self.options.jsx_expressions {
            return Ok(content.to_string());
        }
        
        let transformer = transformer::JsxTransformer::new(&self.options);
        transformer.transform(content)
    }
    
    /// Parse Markdown with embedded JSX components
    fn parse_markdown_with_jsx(&self, content: &str) -> LMDResult<AstNode> {
        // Use the standard markdown parser, but post-process for JSX
        let mut ast = self.markdown_parser.parse(content)?;
        
        // Transform JSX elements in the AST
        self.transform_jsx_in_ast(&mut ast)?;
        
        Ok(ast)
    }
    
    /// Transform JSX elements in AST nodes
    fn transform_jsx_in_ast(&self, node: &mut AstNode) -> LMDResult<()> {
        match node {
            AstNode::HtmlBlock { content } | AstNode::HtmlInline { content } => {
                if self.jsx_parser.is_jsx_element(content) {
                    let jsx_element = self.jsx_parser.parse_jsx_element(content)?;
                    *content = self.render_jsx_element(&jsx_element)?;
                }
            }
            _ => {
                // Recursively process children
                if let Some(children) = node.children_mut() {
                    for child in children {
                        self.transform_jsx_in_ast(child)?;
                    }
                }
            }
        }
        Ok(())
    }
    
    /// Render a JSX element to HTML or placeholder
    fn render_jsx_element(&self, jsx_element: &jsx::JsxElement) -> LMDResult<String> {
        // Check if component is registered
        if let Some(component_def) = self.components.get(&jsx_element.tag_name) {
            component_def.render(jsx_element, &self.options)
        } else if jsx_element.tag_name.chars().next().unwrap().is_lowercase() {
            // Treat as HTML element
            Ok(jsx_element.to_html())
        } else {
            // Unknown component - generate placeholder or error
            if self.options.strict_jsx {
                Err(LMDError::ParseError(format!("Unknown component: {}", jsx_element.tag_name)))
            } else {
                Ok(format!("<div data-component=\"{}\" data-error=\"Component not found\">Unknown component: {}</div>", jsx_element.tag_name, jsx_element.tag_name))
            }
        }
    }
    
    /// Analyze component usage in AST
    fn analyze_component_usage(&self, ast: &AstNode) -> HashMap<String, usize> {
        let mut usage = HashMap::new();
        self.count_component_usage(ast, &mut usage);
        usage
    }
    
    /// Recursively count component usage
    fn count_component_usage(&self, node: &AstNode, usage: &mut HashMap<String, usize>) {
        match node {
            AstNode::HtmlBlock { content } | AstNode::HtmlInline { content } => {
                if let Ok(jsx_element) = self.jsx_parser.parse_jsx_element(content) {
                    *usage.entry(jsx_element.tag_name).or_insert(0) += 1;
                }
            }
            _ => {
                if let Some(children) = node.children() {
                    for child in children {
                        self.count_component_usage(child, usage);
                    }
                }
            }
        }
    }
    
    /// Generate MDX metadata
    fn generate_mdx_metadata(
        &self, 
        ast: &AstNode, 
        imports: &[ImportStatement], 
        exports: &[ExportStatement]
    ) -> MdxMetadata {
        let jsx_expressions = self.count_jsx_expressions(ast);
        let components = self.component_usage(ast).len();
        let complexity_score = self.calculate_complexity_score(ast, imports, exports);
        let interactive_elements = self.find_interactive_elements(ast);
        let props_usage = self.analyze_props_usage(ast);
        
        MdxMetadata {
            jsx_expressions,
            components,
            imports: imports.len(),
            exports: exports.len(),
            complexity_score,
            interactive_elements,
            props_usage,
        }
    }
    
    /// Count JSX expressions in AST
    fn count_jsx_expressions(&self, ast: &AstNode) -> usize {
        let mut count = 0;
        self.count_jsx_expressions_recursive(ast, &mut count);
        count
    }
    
    /// Recursively count JSX expressions
    fn count_jsx_expressions_recursive(&self, node: &AstNode, count: &mut usize) {
        match node {
            AstNode::HtmlBlock { content } | AstNode::HtmlInline { content } => {
                if content.contains('{') && content.contains('}') {
                    *count += content.matches('{').count();
                }
            }
            _ => {
                if let Some(children) = node.children() {
                    for child in children {
                        self.count_jsx_expressions_recursive(child, count);
                    }
                }
            }
        }
    }
    
    /// Get component usage statistics
    fn component_usage(&self, ast: &AstNode) -> HashMap<String, usize> {
        self.analyze_component_usage(ast)
    }
    
    /// Calculate complexity score
    fn calculate_complexity_score(
        &self, 
        ast: &AstNode, 
        imports: &[ImportStatement], 
        exports: &[ExportStatement]
    ) -> f32 {
        let jsx_count = self.count_jsx_expressions(ast) as f32;
        let component_count = self.component_usage(ast).len() as f32;
        let import_count = imports.len() as f32;
        let export_count = exports.len() as f32;
        
        // Complexity formula (weights can be adjusted)
        (jsx_count * 1.0 + component_count * 2.0 + import_count * 0.5 + export_count * 0.5) / 10.0
    }
    
    /// Find interactive elements
    fn find_interactive_elements(&self, ast: &AstNode) -> Vec<String> {
        let mut elements = Vec::new();
        self.find_interactive_elements_recursive(ast, &mut elements);
        elements
    }
    
    /// Recursively find interactive elements
    fn find_interactive_elements_recursive(&self, node: &AstNode, elements: &mut Vec<String>) {
        match node {
            AstNode::HtmlBlock { content } | AstNode::HtmlInline { content } => {
                // Look for event handlers (onClick, onSubmit, etc.)
                if content.contains("on") && (content.contains("Click") || content.contains("Submit") || content.contains("Change")) {
                    elements.push(content.clone());
                }
            }
            _ => {
                if let Some(children) = node.children() {
                    for child in children {
                        self.find_interactive_elements_recursive(child, elements);
                    }
                }
            }
        }
    }
    
    /// Analyze props usage across components
    fn analyze_props_usage(&self, ast: &AstNode) -> HashMap<String, Vec<String>> {
        let mut props_usage = HashMap::new();
        self.analyze_props_usage_recursive(ast, &mut props_usage);
        props_usage
    }
    
    /// Recursively analyze props usage
    fn analyze_props_usage_recursive(&self, node: &AstNode, props_usage: &mut HashMap<String, Vec<String>>) {
        match node {
            AstNode::HtmlBlock { content } | AstNode::HtmlInline { content } => {
                if let Ok(jsx_element) = self.jsx_parser.parse_jsx_element(content) {
                    let props: Vec<String> = jsx_element.props.keys().cloned().collect();
                    props_usage.insert(jsx_element.tag_name, props);
                }
            }
            _ => {
                if let Some(children) = node.children() {
                    for child in children {
                        self.analyze_props_usage_recursive(child, props_usage);
                    }
                }
            }
        }
    }
}

impl Default for MdxOptions {
    fn default() -> Self {
        Self {
            jsx_expressions: true,
            imports_exports: true,
            prop_spreading: true,
            strict_jsx: false,
            component_naming: ComponentNaming::PascalCase,
            fragment_wrapper: "React.Fragment".to_string(),
            development_mode: false,
            jsx_runtime: JsxRuntime::ReactAutomatic,
            jsx_pragma: None,
            jsx_fragment: None,
        }
    }
}

impl Default for MdxParser {
    fn default() -> Self {
        Self::new()
    }
}