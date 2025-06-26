//! Advanced MDX parsing utilities
//!
//! This module provides specialized parsing functionality for MDX documents,
//! including frontmatter extraction, import/export handling, and JSX integration.

use crate::{LMDResult, LMDError};
use super::{MdxOptions, ImportStatement, ExportStatement, ImportType, ExportType, NamedImport, NamedExport};
use std::collections::HashMap;

/// Specialized MDX parser utilities
pub struct MdxParserUtils;

/// Frontmatter parser
pub struct FrontmatterParser {
    /// Supported formats
    formats: Vec<FrontmatterFormat>,
}

/// Import/Export parser
pub struct ImportExportParser {
    /// Parsing options
    options: ParseOptions,
}

/// Frontmatter format
#[derive(Debug, Clone)]
pub enum FrontmatterFormat {
    /// YAML frontmatter (---)
    Yaml,
    
    /// TOML frontmatter (+++)
    Toml,
    
    /// JSON frontmatter (;;; json)
    Json,
}

/// Parse options
#[derive(Debug, Clone)]
pub struct ParseOptions {
    /// Allow dynamic imports
    pub dynamic_imports: bool,
    
    /// Allow re-exports
    pub re_exports: bool,
    
    /// Strict syntax checking
    pub strict_syntax: bool,
    
    /// TypeScript support
    pub typescript: bool,
}

/// Parse result for imports/exports
#[derive(Debug, Clone)]
pub struct ImportExportResult {
    /// Found imports
    pub imports: Vec<ImportStatement>,
    
    /// Found exports
    pub exports: Vec<ExportStatement>,
    
    /// Remaining content (without imports/exports)
    pub content: String,
    
    /// Parse warnings
    pub warnings: Vec<String>,
}

/// Frontmatter result
#[derive(Debug, Clone)]
pub struct FrontmatterResult {
    /// Parsed frontmatter data
    pub data: HashMap<String, serde_json::Value>,
    
    /// Frontmatter format
    pub format: FrontmatterFormat,
    
    /// Content without frontmatter
    pub content: String,
    
    /// Line count of frontmatter
    pub frontmatter_lines: usize,
}

impl MdxParserUtils {
    /// Parse MDX content with full processing
    pub fn parse_mdx_content(content: &str, options: &MdxOptions) -> LMDResult<super::MdxDocument> {
        // Step 1: Extract frontmatter
        let frontmatter_parser = FrontmatterParser::new();
        let frontmatter_result = frontmatter_parser.parse(content)?;
        
        // Step 2: Parse imports and exports
        let import_export_parser = ImportExportParser::new();
        let import_export_result = import_export_parser.parse(&frontmatter_result.content)?;
        
        // Step 3: Process remaining content
        let markdown_parser = crate::Parser::new();
        let ast = markdown_parser.parse(&import_export_result.content)?;
        
        // Step 4: Generate metadata
        let component_usage = Self::analyze_component_usage(&ast);
        let mdx_metadata = Self::generate_metadata(&ast, &import_export_result);
        
        Ok(super::MdxDocument {
            imports: import_export_result.imports,
            exports: import_export_result.exports,
            content: ast,
            frontmatter: frontmatter_result.data,
            component_usage,
            mdx_metadata,
        })
    }
    
    /// Analyze component usage in AST
    fn analyze_component_usage(ast: &crate::AstNode) -> HashMap<String, usize> {
        let mut usage = HashMap::new();
        Self::count_components_recursive(ast, &mut usage);
        usage
    }
    
    /// Recursively count component usage
    fn count_components_recursive(node: &crate::AstNode, usage: &mut HashMap<String, usize>) {
        match node {
            crate::AstNode::HtmlBlock { content } | crate::AstNode::HtmlInline { content } => {
                if let Some(component_name) = Self::extract_component_name(content) {
                    *usage.entry(component_name).or_insert(0) += 1;
                }
            }
            _ => {
                if let Some(children) = node.children() {
                    for child in children {
                        Self::count_components_recursive(child, usage);
                    }
                }
            }
        }
    }
    
    /// Extract component name from HTML content
    fn extract_component_name(content: &str) -> Option<String> {
        let trimmed = content.trim();
        if trimmed.starts_with('<') {
            let tag_end = trimmed.find(char::is_whitespace).or_else(|| trimmed.find('>'));
            if let Some(end) = tag_end {
                let tag_name = &trimmed[1..end];
                // Check if it's a component (starts with uppercase)
                if tag_name.chars().next().map_or(false, |c| c.is_uppercase()) {
                    return Some(tag_name.to_string());
                }
            }
        }
        None
    }
    
    /// Generate MDX metadata
    fn generate_metadata(ast: &crate::AstNode, import_export_result: &ImportExportResult) -> super::MdxMetadata {
        let jsx_expressions = Self::count_jsx_expressions(ast);
        let components = Self::count_components(ast);
        let complexity_score = Self::calculate_complexity(ast, import_export_result);
        let interactive_elements = Self::find_interactive_elements(ast);
        let props_usage = Self::analyze_props_usage(ast);
        
        super::MdxMetadata {
            jsx_expressions,
            components,
            imports: import_export_result.imports.len(),
            exports: import_export_result.exports.len(),
            complexity_score,
            interactive_elements,
            props_usage,
        }
    }
    
    /// Count JSX expressions
    fn count_jsx_expressions(ast: &crate::AstNode) -> usize {
        let mut count = 0;
        Self::count_jsx_expressions_recursive(ast, &mut count);
        count
    }
    
    /// Recursively count JSX expressions
    fn count_jsx_expressions_recursive(node: &crate::AstNode, count: &mut usize) {
        match node {
            crate::AstNode::HtmlBlock { content } | crate::AstNode::HtmlInline { content } => {
                // Count JSX expressions (content with braces)
                *count += content.matches('{').count();
            }
            _ => {
                if let Some(children) = node.children() {
                    for child in children {
                        Self::count_jsx_expressions_recursive(child, count);
                    }
                }
            }
        }
    }
    
    /// Count components
    fn count_components(ast: &crate::AstNode) -> usize {
        let usage = Self::analyze_component_usage(ast);
        usage.len()
    }
    
    /// Calculate complexity score
    fn calculate_complexity(ast: &crate::AstNode, import_export_result: &ImportExportResult) -> f32 {
        let jsx_count = Self::count_jsx_expressions(ast) as f32;
        let component_count = Self::count_components(ast) as f32;
        let import_count = import_export_result.imports.len() as f32;
        let export_count = import_export_result.exports.len() as f32;
        
        // Complexity formula
        (jsx_count * 1.0 + component_count * 2.0 + import_count * 0.5 + export_count * 0.5) / 10.0
    }
    
    /// Find interactive elements
    fn find_interactive_elements(ast: &crate::AstNode) -> Vec<String> {
        let mut elements = Vec::new();
        Self::find_interactive_elements_recursive(ast, &mut elements);
        elements
    }
    
    /// Recursively find interactive elements
    fn find_interactive_elements_recursive(node: &crate::AstNode, elements: &mut Vec<String>) {
        match node {
            crate::AstNode::HtmlBlock { content } | crate::AstNode::HtmlInline { content } => {
                // Look for event handlers
                if content.contains("onClick") || content.contains("onSubmit") || 
                   content.contains("onChange") || content.contains("onFocus") {
                    elements.push(content.clone());
                }
            }
            _ => {
                if let Some(children) = node.children() {
                    for child in children {
                        Self::find_interactive_elements_recursive(child, elements);
                    }
                }
            }
        }
    }
    
    /// Analyze props usage
    fn analyze_props_usage(ast: &crate::AstNode) -> HashMap<String, Vec<String>> {
        let mut props_usage = HashMap::new();
        Self::analyze_props_usage_recursive(ast, &mut props_usage);
        props_usage
    }
    
    /// Recursively analyze props usage
    fn analyze_props_usage_recursive(node: &crate::AstNode, props_usage: &mut HashMap<String, Vec<String>>) {
        match node {
            crate::AstNode::HtmlBlock { content } | crate::AstNode::HtmlInline { content } => {
                if let Some(component_name) = Self::extract_component_name(content) {
                    let props = Self::extract_props_from_content(content);
                    props_usage.insert(component_name, props);
                }
            }
            _ => {
                if let Some(children) = node.children() {
                    for child in children {
                        Self::analyze_props_usage_recursive(child, props_usage);
                    }
                }
            }
        }
    }
    
    /// Extract props from HTML content
    fn extract_props_from_content(content: &str) -> Vec<String> {
        let mut props = Vec::new();
        
        // Simple prop extraction - would use proper parser in production
        if let Some(start) = content.find(' ') {
            if let Some(end) = content.find('>') {
                let props_section = &content[start..end];
                
                // Extract prop names (simplified)
                for word in props_section.split_whitespace() {
                    if word.contains('=') {
                        if let Some(eq_pos) = word.find('=') {
                            let prop_name = &word[..eq_pos];
                            if !prop_name.is_empty() {
                                props.push(prop_name.to_string());
                            }
                        }
                    } else if !word.is_empty() && word.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
                        props.push(word.to_string());
                    }
                }
            }
        }
        
        props
    }
}

impl FrontmatterParser {
    /// Create new frontmatter parser
    pub fn new() -> Self {
        Self {
            formats: vec![
                FrontmatterFormat::Yaml,
                FrontmatterFormat::Toml,
                FrontmatterFormat::Json,
            ],
        }
    }
    
    /// Parse frontmatter from content
    pub fn parse(&self, content: &str) -> LMDResult<FrontmatterResult> {
        // Check for YAML frontmatter (---)
        if content.starts_with("---\n") {
            return self.parse_yaml_frontmatter(content);
        }
        
        // Check for TOML frontmatter (+++)
        if content.starts_with("+++\n") {
            return self.parse_toml_frontmatter(content);
        }
        
        // Check for JSON frontmatter (;;; json)
        if content.starts_with(";;; json\n") {
            return self.parse_json_frontmatter(content);
        }
        
        // No frontmatter found
        Ok(FrontmatterResult {
            data: HashMap::new(),
            format: FrontmatterFormat::Yaml, // Default
            content: content.to_string(),
            frontmatter_lines: 0,
        })
    }
    
    /// Parse YAML frontmatter
    fn parse_yaml_frontmatter(&self, content: &str) -> LMDResult<FrontmatterResult> {
        let content_lines: Vec<&str> = content.lines().collect();
        
        // Find the closing ---
        let mut end_line = None;
        for (i, line) in content_lines.iter().enumerate().skip(1) {
            if line.trim() == "---" {
                end_line = Some(i);
                break;
            }
        }
        
        if let Some(end) = end_line {
            let frontmatter_lines: Vec<&str> = content_lines[1..end].to_vec();
            let frontmatter_str = frontmatter_lines.join("\n");
            
            // Parse YAML
            let data: HashMap<String, serde_json::Value> = serde_yaml::from_str(&frontmatter_str)
                .map_err(|e| LMDError::ParseError(format!("Invalid YAML frontmatter: {}", e)))?;
            
            // Get remaining content
            let remaining_lines = content_lines[end + 1..].to_vec();
            let remaining_content = remaining_lines.join("\n");
            
            Ok(FrontmatterResult {
                data,
                format: FrontmatterFormat::Yaml,
                content: remaining_content,
                frontmatter_lines: end + 1,
            })
        } else {
            Err(LMDError::ParseError("Unclosed YAML frontmatter".to_string()))
        }
    }
    
    /// Parse TOML frontmatter
    fn parse_toml_frontmatter(&self, content: &str) -> LMDResult<FrontmatterResult> {
        let content_lines: Vec<&str> = content.lines().collect();
        
        // Find the closing +++
        let mut end_line = None;
        for (i, line) in content_lines.iter().enumerate().skip(1) {
            if line.trim() == "+++" {
                end_line = Some(i);
                break;
            }
        }
        
        if let Some(end) = end_line {
            let frontmatter_lines: Vec<&str> = content_lines[1..end].to_vec();
            let frontmatter_str = frontmatter_lines.join("\n");
            
            // Parse TOML
            let toml_value: toml::Value = frontmatter_str.parse()
                .map_err(|e| LMDError::ParseError(format!("Invalid TOML frontmatter: {}", e)))?;
            
            // Convert to JSON value for consistency
            let json_str = serde_json::to_string(&toml_value)
                .map_err(|e| LMDError::ParseError(format!("TOML conversion error: {}", e)))?;
            let data: HashMap<String, serde_json::Value> = serde_json::from_str(&json_str)
                .map_err(|e| LMDError::ParseError(format!("JSON conversion error: {}", e)))?;
            
            // Get remaining content
            let remaining_lines = content_lines[end + 1..].to_vec();
            let remaining_content = remaining_lines.join("\n");
            
            Ok(FrontmatterResult {
                data,
                format: FrontmatterFormat::Toml,
                content: remaining_content,
                frontmatter_lines: end + 1,
            })
        } else {
            Err(LMDError::ParseError("Unclosed TOML frontmatter".to_string()))
        }
    }
    
    /// Parse JSON frontmatter
    fn parse_json_frontmatter(&self, content: &str) -> LMDResult<FrontmatterResult> {
        let content_lines: Vec<&str> = content.lines().collect();
        
        // Find the closing ;;;
        let mut end_line = None;
        for (i, line) in content_lines.iter().enumerate().skip(1) {
            if line.trim() == ";;;" {
                end_line = Some(i);
                break;
            }
        }
        
        if let Some(end) = end_line {
            let frontmatter_lines: Vec<&str> = content_lines[1..end].to_vec();
            let frontmatter_str = frontmatter_lines.join("\n");
            
            // Parse JSON
            let data: HashMap<String, serde_json::Value> = serde_json::from_str(&frontmatter_str)
                .map_err(|e| LMDError::ParseError(format!("Invalid JSON frontmatter: {}", e)))?;
            
            // Get remaining content
            let remaining_lines = content_lines[end + 1..].to_vec();
            let remaining_content = remaining_lines.join("\n");
            
            Ok(FrontmatterResult {
                data,
                format: FrontmatterFormat::Json,
                content: remaining_content,
                frontmatter_lines: end + 1,
            })
        } else {
            Err(LMDError::ParseError("Unclosed JSON frontmatter".to_string()))
        }
    }
}

impl ImportExportParser {
    /// Create new import/export parser
    pub fn new() -> Self {
        Self {
            options: ParseOptions::default(),
        }
    }
    
    /// Create parser with options
    pub fn with_options(options: ParseOptions) -> Self {
        Self { options }
    }
    
    /// Parse imports and exports from content
    pub fn parse(&self, content: &str) -> LMDResult<ImportExportResult> {
        let mut imports = Vec::new();
        let mut exports = Vec::new();
        let mut remaining_lines = Vec::new();
        let mut warnings = Vec::new();
        let mut in_code_block = false;
        
        for (line_no, line) in content.lines().enumerate() {
            let line_no = line_no + 1; // 1-based line numbers
            
            // Track code blocks to avoid parsing imports/exports inside them
            if line.trim().starts_with("```") {
                in_code_block = !in_code_block;
                remaining_lines.push(line.to_string());
                continue;
            }
            
            if in_code_block {
                remaining_lines.push(line.to_string());
                continue;
            }
            
            let trimmed = line.trim();
            
            // Parse import statements
            if trimmed.starts_with("import ") {
                match self.parse_import_line(trimmed, line_no) {
                    Ok(import) => imports.push(import),
                    Err(e) => {
                        warnings.push(format!("Line {}: {}", line_no, e));
                        remaining_lines.push(line.to_string());
                    }
                }
                continue;
            }
            
            // Parse export statements
            if trimmed.starts_with("export ") {
                match self.parse_export_line(trimmed, line_no) {
                    Ok(export) => exports.push(export),
                    Err(e) => {
                        warnings.push(format!("Line {}: {}", line_no, e));
                        remaining_lines.push(line.to_string());
                    }
                }
                continue;
            }
            
            // Regular content line
            remaining_lines.push(line.to_string());
        }
        
        Ok(ImportExportResult {
            imports,
            exports,
            content: remaining_lines.join("\n"),
            warnings,
        })
    }
    
    /// Parse single import line
    fn parse_import_line(&self, line: &str, line_no: usize) -> LMDResult<ImportStatement> {
        let import_content = line.trim_start_matches("import").trim();
        
        // Parse different import patterns
        if import_content.starts_with('"') || import_content.starts_with('\'') {
            // Side-effect import: import "module"
            let source = import_content.trim_matches(['"', '\'']);
            Ok(ImportStatement {
                source: source.to_string(),
                default_import: None,
                named_imports: Vec::new(),
                namespace_import: None,
                import_type: ImportType::Value,
                line: line_no,
            })
        } else if let Some(from_pos) = import_content.rfind(" from ") {
            // Import with source: import ... from "module"
            let import_spec = import_content[..from_pos].trim();
            let source_spec = import_content[from_pos + 6..].trim();
            let source = source_spec.trim_matches(['"', '\'']);
            
            self.parse_import_specifier(import_spec, source, line_no)
        } else {
            Err(LMDError::ParseError("Invalid import syntax".to_string()))
        }
    }
    
    /// Parse import specifier
    fn parse_import_specifier(&self, spec: &str, source: &str, line_no: usize) -> LMDResult<ImportStatement> {
        let mut default_import = None;
        let mut named_imports = Vec::new();
        let mut namespace_import = None;
        let import_type = if self.options.typescript && spec.starts_with("type ") {
            ImportType::Type
        } else {
            ImportType::Value
        };
        
        let spec = if import_type == ImportType::Type {
            spec.trim_start_matches("type ").trim()
        } else {
            spec
        };
        
        if spec.starts_with("* as ") {
            // Namespace import: import * as name from "module"
            namespace_import = Some(spec[5..].trim().to_string());
        } else if spec.starts_with('{') && spec.ends_with('}') {
            // Named imports: import { name1, name2 } from "module"
            let names_content = &spec[1..spec.len() - 1];
            named_imports = self.parse_named_imports(names_content)?;
        } else if spec.contains(',') {
            // Mixed import: import defaultName, { named } from "module"
            let parts: Vec<&str> = spec.splitn(2, ',').collect();
            default_import = Some(parts[0].trim().to_string());
            
            let named_part = parts[1].trim();
            if named_part.starts_with('{') && named_part.ends_with('}') {
                let names_content = &named_part[1..named_part.len() - 1];
                named_imports = self.parse_named_imports(names_content)?;
            }
        } else {
            // Default import: import defaultName from "module"
            default_import = Some(spec.to_string());
        }
        
        Ok(ImportStatement {
            source: source.to_string(),
            default_import,
            named_imports,
            namespace_import,
            import_type,
            line: line_no,
        })
    }
    
    /// Parse named imports
    fn parse_named_imports(&self, content: &str) -> LMDResult<Vec<NamedImport>> {
        let mut named_imports = Vec::new();
        
        for item in content.split(',') {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            
            if let Some(as_pos) = item.find(" as ") {
                // Import with alias: name as alias
                let name = item[..as_pos].trim().to_string();
                let alias = item[as_pos + 4..].trim().to_string();
                named_imports.push(NamedImport {
                    name,
                    alias: Some(alias),
                });
            } else {
                // Simple import: name
                named_imports.push(NamedImport {
                    name: item.to_string(),
                    alias: None,
                });
            }
        }
        
        Ok(named_imports)
    }
    
    /// Parse single export line
    fn parse_export_line(&self, line: &str, line_no: usize) -> LMDResult<ExportStatement> {
        let export_content = line.trim_start_matches("export").trim();
        
        if export_content.starts_with("default ") {
            // Default export
            let value = export_content[8..].trim();
            Ok(ExportStatement {
                export_type: ExportType::Default,
                name: None,
                default_value: Some(value.to_string()),
                named_exports: Vec::new(),
                line: line_no,
            })
        } else if export_content.starts_with('{') {
            // Named exports
            let end_brace = export_content.find('}')
                .ok_or_else(|| LMDError::ParseError("Unclosed export braces".to_string()))?;
            
            let exports_content = &export_content[1..end_brace];
            let named_exports = self.parse_named_exports(exports_content)?;
            
            // Check for re-export
            let remaining = export_content[end_brace + 1..].trim();
            let export_type = if remaining.starts_with(" from ") {
                ExportType::ReExport
            } else {
                ExportType::Named
            };
            
            Ok(ExportStatement {
                export_type,
                name: None,
                default_value: None,
                named_exports,
                line: line_no,
            })
        } else {
            // Declaration export (export const, export function, etc.)
            Ok(ExportStatement {
                export_type: ExportType::Named,
                name: Some(export_content.to_string()),
                default_value: None,
                named_exports: Vec::new(),
                line: line_no,
            })
        }
    }
    
    /// Parse named exports
    fn parse_named_exports(&self, content: &str) -> LMDResult<Vec<NamedExport>> {
        let mut named_exports = Vec::new();
        
        for item in content.split(',') {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            
            if let Some(as_pos) = item.find(" as ") {
                // Export with alias: name as alias
                let name = item[..as_pos].trim().to_string();
                let alias = item[as_pos + 4..].trim().to_string();
                named_exports.push(NamedExport {
                    name,
                    alias: Some(alias),
                });
            } else {
                // Simple export: name
                named_exports.push(NamedExport {
                    name: item.to_string(),
                    alias: None,
                });
            }
        }
        
        Ok(named_exports)
    }
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            dynamic_imports: true,
            re_exports: true,
            strict_syntax: false,
            typescript: false,
        }
    }
}

impl Default for FrontmatterParser {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for ImportExportParser {
    fn default() -> Self {
        Self::new()
    }
}

impl PartialEq for ImportType {
    fn eq(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (ImportType::Value, ImportType::Value) |
            (ImportType::Type, ImportType::Type) |
            (ImportType::Typeof, ImportType::Typeof)
        )
    }
}