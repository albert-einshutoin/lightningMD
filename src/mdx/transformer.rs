//! JSX transformation utilities for MDX
//!
//! This module handles transforming JSX syntax within Markdown content,
//! including expressions, components, and runtime-specific optimizations.

use crate::{LMDResult, LMDError};
use super::{MdxOptions, JsxRuntime};
use std::collections::HashMap;

/// JSX transformer for MDX content
pub struct JsxTransformer {
    /// Transformation options
    options: TransformOptions,
    
    /// Runtime-specific transformer
    runtime_transformer: RuntimeTransformer,
    
    /// Expression transformer
    expression_transformer: ExpressionTransformer,
}

/// Transformation options
#[derive(Debug, Clone)]
pub struct TransformOptions {
    /// Target JSX runtime
    pub runtime: JsxRuntime,
    
    /// Development mode
    pub development: bool,
    
    /// Preserve JSX (don't transform to React.createElement calls)
    pub preserve_jsx: bool,
    
    /// Custom pragma
    pub pragma: Option<String>,
    
    /// Fragment pragma
    pub fragment: Option<String>,
    
    /// Import source for JSX runtime
    pub import_source: Option<String>,
    
    /// Enable source maps
    pub source_maps: bool,
}

/// Runtime-specific transformer
pub struct RuntimeTransformer {
    /// Target runtime
    runtime: JsxRuntime,
    
    /// Pragma function name
    pragma: String,
    
    /// Fragment pragma
    fragment: String,
}

/// Expression transformer for JSX expressions
pub struct ExpressionTransformer {
    /// Variable scope tracking
    scope_stack: Vec<HashMap<String, VariableInfo>>,
    
    /// Import tracking
    imports: HashMap<String, ImportInfo>,
}

/// Variable information
#[derive(Debug, Clone)]
struct VariableInfo {
    /// Variable type
    var_type: VariableType,
    
    /// Scope level
    scope_level: usize,
    
    /// Is constant
    is_const: bool,
}

/// Variable type
#[derive(Debug, Clone)]
enum VariableType {
    /// React component
    Component,
    
    /// Hook
    Hook,
    
    /// Regular variable
    Variable,
    
    /// Function
    Function,
    
    /// Import
    Import,
}

/// Import information
#[derive(Debug, Clone)]
struct ImportInfo {
    /// Import source
    source: String,
    
    /// Import type (default, named, namespace)
    import_type: ImportType,
    
    /// Local name
    local_name: String,
}

/// Import type
#[derive(Debug, Clone)]
enum ImportType {
    Default,
    Named(String),
    Namespace,
}

/// Transformation result
#[derive(Debug, Clone)]
pub struct TransformResult {
    /// Transformed content
    pub content: String,
    
    /// Generated imports
    pub imports: Vec<String>,
    
    /// Extracted components
    pub components: Vec<String>,
    
    /// Source map
    pub source_map: Option<String>,
    
    /// Warnings
    pub warnings: Vec<String>,
}

impl JsxTransformer {
    /// Create new JSX transformer
    pub fn new(options: &MdxOptions) -> Self {
        let transform_options = TransformOptions {
            runtime: options.jsx_runtime.clone(),
            development: options.development_mode,
            preserve_jsx: false,
            pragma: options.jsx_pragma.clone(),
            fragment: options.jsx_fragment.clone(),
            import_source: None,
            source_maps: options.development_mode,
        };
        
        Self {
            options: transform_options.clone(),
            runtime_transformer: RuntimeTransformer::new(&transform_options),
            expression_transformer: ExpressionTransformer::new(),
        }
    }
    
    /// Transform MDX content
    pub fn transform(&self, content: &str) -> LMDResult<String> {
        let result = self.transform_with_result(content)?;
        Ok(result.content)
    }
    
    /// Transform with detailed result
    pub fn transform_with_result(&self, content: &str) -> LMDResult<TransformResult> {
        let mut result = TransformResult {
            content: String::new(),
            imports: Vec::new(),
            components: Vec::new(),
            source_map: None,
            warnings: Vec::new(),
        };
        
        // Process content line by line to handle different contexts
        let mut transformed_lines = Vec::new();
        let mut in_code_block = false;
        let mut code_block_lang = None;
        
        for line in content.lines() {
            if line.trim().starts_with("```") {
                if in_code_block {
                    in_code_block = false;
                    code_block_lang = None;
                } else {
                    in_code_block = true;
                    code_block_lang = line.trim_start_matches("```").trim();
                    if code_block_lang.is_empty() {
                        code_block_lang = None;
                    } else {
                        code_block_lang = Some(code_block_lang.to_string());
                    }
                }
                transformed_lines.push(line.to_string());
                continue;
            }
            
            if in_code_block {
                // Don't transform JSX inside code blocks unless it's a jsx/tsx block
                if let Some(ref lang) = code_block_lang {
                    if lang == "jsx" || lang == "tsx" {
                        let transformed_line = self.transform_line(line, &mut result)?;
                        transformed_lines.push(transformed_line);
                    } else {
                        transformed_lines.push(line.to_string());
                    }
                } else {
                    transformed_lines.push(line.to_string());
                }
            } else {
                // Transform JSX in regular content
                let transformed_line = self.transform_line(line, &mut result)?;
                transformed_lines.push(transformed_line);
            }
        }
        
        result.content = transformed_lines.join("\n");
        
        // Add runtime imports if needed
        self.add_runtime_imports(&mut result);
        
        Ok(result)
    }
    
    /// Transform a single line
    fn transform_line(&self, line: &str, result: &mut TransformResult) -> LMDResult<String> {
        let mut transformed = line.to_string();
        
        // Transform JSX expressions {expression}
        transformed = self.transform_jsx_expressions(&transformed, result)?;
        
        // Transform JSX elements
        transformed = self.transform_jsx_elements(&transformed, result)?;
        
        Ok(transformed)
    }
    
    /// Transform JSX expressions
    fn transform_jsx_expressions(&self, content: &str, result: &mut TransformResult) -> LMDResult<String> {
        let mut transformed = String::new();
        let mut chars = content.char_indices().peekable();
        
        while let Some((i, ch)) = chars.next() {
            if ch == '{' && !self.is_in_string(content, i) {
                // Find matching closing brace
                let expr_start = i + 1;
                if let Some(expr_end) = self.find_expression_end(&content[i..])? {
                    let expr_end_global = i + expr_end;
                    let expression = &content[expr_start..expr_end_global];
                    
                    // Transform the expression
                    let transformed_expr = self.expression_transformer.transform_expression(expression)?;
                    
                    // Add to result
                    transformed.push('{');
                    transformed.push_str(&transformed_expr);
                    transformed.push('}');
                    
                    // Skip to end of expression
                    chars.nth(expr_end - 1);
                } else {
                    transformed.push(ch);
                }
            } else {
                transformed.push(ch);
            }
        }
        
        Ok(transformed)
    }
    
    /// Transform JSX elements
    fn transform_jsx_elements(&self, content: &str, result: &mut TransformResult) -> LMDResult<String> {
        // Look for JSX element patterns
        if content.trim_start().starts_with('<') && content.contains('>') {
            return self.runtime_transformer.transform_element(content, result);
        }
        
        Ok(content.to_string())
    }
    
    /// Check if position is inside a string literal
    fn is_in_string(&self, content: &str, pos: usize) -> bool {
        let mut in_string = false;
        let mut string_char = '"';
        let mut escaped = false;
        
        for (i, ch) in content.char_indices() {
            if i >= pos {
                break;
            }
            
            if escaped {
                escaped = false;
                continue;
            }
            
            if ch == '\\' {
                escaped = true;
                continue;
            }
            
            if in_string {
                if ch == string_char {
                    in_string = false;
                }
            } else if ch == '"' || ch == '\'' || ch == '`' {
                in_string = true;
                string_char = ch;
            }
        }
        
        in_string
    }
    
    /// Find the end of a JSX expression
    fn find_expression_end(&self, content: &str) -> LMDResult<Option<usize>> {
        let mut brace_depth = 1;
        let mut in_string = false;
        let mut string_char = '"';
        let mut escaped = false;
        
        for (i, ch) in content[1..].char_indices() {
            if escaped {
                escaped = false;
                continue;
            }
            
            if ch == '\\' {
                escaped = true;
                continue;
            }
            
            if in_string {
                if ch == string_char {
                    in_string = false;
                }
                continue;
            }
            
            match ch {
                '"' | '\'' | '`' => {
                    in_string = true;
                    string_char = ch;
                }
                '{' => brace_depth += 1,
                '}' => {
                    brace_depth -= 1;
                    if brace_depth == 0 {
                        return Ok(Some(i + 1));
                    }
                }
                _ => {}
            }
        }
        
        if brace_depth > 0 {
            Err(LMDError::ParseError("Unclosed JSX expression".to_string()))
        } else {
            Ok(None)
        }
    }
    
    /// Add runtime imports
    fn add_runtime_imports(&self, result: &mut TransformResult) {
        match self.options.runtime {
            JsxRuntime::ReactAutomatic => {
                result.imports.push("import React from 'react';".to_string());
            }
            JsxRuntime::ReactClassic => {
                result.imports.push("import React from 'react';".to_string());
            }
            JsxRuntime::Preact => {
                result.imports.push("import { h, Fragment } from 'preact';".to_string());
            }
            JsxRuntime::Vue => {
                result.imports.push("import { h } from 'vue';".to_string());
            }
            JsxRuntime::Solid => {
                result.imports.push("import { createComponent } from 'solid-js';".to_string());
            }
            JsxRuntime::Custom(ref name) => {
                result.imports.push(format!("import {{ h }} from '{}';", name));
            }
        }
    }
}

impl RuntimeTransformer {
    /// Create new runtime transformer
    pub fn new(options: &TransformOptions) -> Self {
        let (pragma, fragment) = match &options.runtime {
            JsxRuntime::ReactAutomatic => ("React.createElement".to_string(), "React.Fragment".to_string()),
            JsxRuntime::ReactClassic => ("React.createElement".to_string(), "React.Fragment".to_string()),
            JsxRuntime::Preact => ("h".to_string(), "Fragment".to_string()),
            JsxRuntime::Vue => ("h".to_string(), "Fragment".to_string()),
            JsxRuntime::Solid => ("createComponent".to_string(), "Fragment".to_string()),
            JsxRuntime::Custom(_) => ("h".to_string(), "Fragment".to_string()),
        };
        
        Self {
            runtime: options.runtime.clone(),
            pragma: options.pragma.clone().unwrap_or(pragma),
            fragment: options.fragment.clone().unwrap_or(fragment),
        }
    }
    
    /// Transform JSX element
    pub fn transform_element(&self, content: &str, result: &mut TransformResult) -> LMDResult<String> {
        // Simple transformation - would use proper JSX parser in production
        let trimmed = content.trim();
        
        if trimmed.starts_with('<') && trimmed.ends_with('>') {
            // Extract component name
            if let Some(space_pos) = trimmed[1..].find(char::is_whitespace) {
                let component_name = &trimmed[1..space_pos + 1];
                
                // Track component usage
                if !result.components.contains(&component_name.to_string()) {
                    result.components.push(component_name.to_string());
                }
                
                // For now, keep JSX as-is (would transform to createElement calls in production)
                return Ok(content.to_string());
            } else if let Some(gt_pos) = trimmed[1..].find('>') {
                let component_name = &trimmed[1..gt_pos + 1].trim_end_matches('/');
                
                if !result.components.contains(&component_name.to_string()) {
                    result.components.push(component_name.to_string());
                }
                
                return Ok(content.to_string());
            }
        }
        
        Ok(content.to_string())
    }
}

impl ExpressionTransformer {
    /// Create new expression transformer
    pub fn new() -> Self {
        Self {
            scope_stack: vec![HashMap::new()],
            imports: HashMap::new(),
        }
    }
    
    /// Transform JSX expression
    pub fn transform_expression(&self, expression: &str) -> LMDResult<String> {
        let expr = expression.trim();
        
        // Handle different expression types
        if self.is_component_usage(expr) {
            self.transform_component_expression(expr)
        } else if self.is_hook_call(expr) {
            self.transform_hook_expression(expr)
        } else if expr.contains("=>") {
            self.transform_arrow_function(expr)
        } else if expr.contains('?') && expr.contains(':') {
            self.transform_conditional_expression(expr)
        } else {
            // Simple expression - pass through
            Ok(expr.to_string())
        }
    }
    
    /// Check if expression is a component usage
    fn is_component_usage(&self, expr: &str) -> bool {
        // Component usage patterns: <Component>, Component(), etc.
        expr.starts_with('<') || 
        (expr.chars().next().unwrap_or('a').is_uppercase() && expr.contains('('))
    }
    
    /// Check if expression is a hook call
    fn is_hook_call(&self, expr: &str) -> bool {
        expr.starts_with("use") && 
        expr.chars().nth(3).map_or(false, |c| c.is_uppercase())
    }
    
    /// Transform component expression
    fn transform_component_expression(&self, expr: &str) -> LMDResult<String> {
        // For now, pass through component expressions
        Ok(expr.to_string())
    }
    
    /// Transform hook expression
    fn transform_hook_expression(&self, expr: &str) -> LMDResult<String> {
        // Add hook validation in development mode
        if expr.starts_with("use") {
            // Would add hook rules validation here
        }
        
        Ok(expr.to_string())
    }
    
    /// Transform arrow function
    fn transform_arrow_function(&self, expr: &str) -> LMDResult<String> {
        // Transform arrow functions if needed
        Ok(expr.to_string())
    }
    
    /// Transform conditional expression
    fn transform_conditional_expression(&self, expr: &str) -> LMDResult<String> {
        // Transform ternary operators if needed
        Ok(expr.to_string())
    }
}

impl From<&MdxOptions> for TransformOptions {
    fn from(options: &MdxOptions) -> Self {
        Self {
            runtime: options.jsx_runtime.clone(),
            development: options.development_mode,
            preserve_jsx: false,
            pragma: options.jsx_pragma.clone(),
            fragment: options.jsx_fragment.clone(),
            import_source: None,
            source_maps: options.development_mode,
        }
    }
}

impl Default for TransformOptions {
    fn default() -> Self {
        Self {
            runtime: JsxRuntime::ReactAutomatic,
            development: false,
            preserve_jsx: false,
            pragma: None,
            fragment: None,
            import_source: None,
            source_maps: false,
        }
    }
}

impl Default for JsxTransformer {
    fn default() -> Self {
        let options = MdxOptions::default();
        Self::new(&options)
    }
}

impl Default for ExpressionTransformer {
    fn default() -> Self {
        Self::new()
    }
}