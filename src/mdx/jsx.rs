//! JSX parsing and processing for MDX
//! 
//! This module handles JSX element parsing, validation, and transformation
//! within MDX documents.

use crate::{LMDResult, LMDError};
use super::{MdxOptions, JsxRuntime};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

/// JSX parser for processing JSX elements in MDX
pub struct JsxParser {
    /// JSX parsing options
    options: JsxOptions,
    
    /// Expression parser for JSX expressions
    expression_parser: ExpressionParser,
}

/// Options for JSX parsing
#[derive(Debug, Clone)]
pub struct JsxOptions {
    /// Allow spread props (...props)
    pub allow_spread: bool,
    
    /// Validate prop types
    pub validate_props: bool,
    
    /// JSX runtime configuration
    pub runtime: JsxRuntime,
    
    /// Custom pragma function
    pub pragma: Option<String>,
    
    /// Fragment pragma
    pub fragment: Option<String>,
    
    /// Preserve whitespace
    pub preserve_whitespace: bool,
}

/// JSX element representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsxElement {
    /// Tag name (component or HTML element)
    pub tag_name: String,
    
    /// Element props/attributes
    pub props: HashMap<String, JsxProp>,
    
    /// Child elements and content
    pub children: Vec<JsxNode>,
    
    /// Whether this is a self-closing element
    pub self_closing: bool,
    
    /// Source location information
    pub location: SourceLocation,
}

/// JSX node (element, text, or expression)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JsxNode {
    /// JSX element
    Element(JsxElement),
    
    /// Text content
    Text(String),
    
    /// JSX expression {expression}
    Expression(JsxExpression),
    
    /// JSX fragment <>...</>
    Fragment(Vec<JsxNode>),
}

/// JSX prop value
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JsxProp {
    /// String literal "value"
    String(String),
    
    /// JSX expression {expression}
    Expression(JsxExpression),
    
    /// Boolean prop (presence indicates true)
    Boolean(bool),
    
    /// Spread props {...props}
    Spread(String),
}

/// JSX expression
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsxExpression {
    /// JavaScript expression code
    pub code: String,
    
    /// Expression type
    pub expression_type: ExpressionType,
    
    /// Dependencies (variables referenced)
    pub dependencies: Vec<String>,
    
    /// Source location
    pub location: SourceLocation,
}

/// Type of JSX expression
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExpressionType {
    /// Simple identifier (variable)
    Identifier,
    
    /// Member expression (object.property)
    MemberExpression,
    
    /// Function call
    CallExpression,
    
    /// Binary operation
    BinaryExpression,
    
    /// Conditional expression (ternary)
    ConditionalExpression,
    
    /// Arrow function
    ArrowFunction,
    
    /// Object literal
    ObjectExpression,
    
    /// Array literal
    ArrayExpression,
    
    /// Template literal
    TemplateLiteral,
    
    /// Unknown/complex expression
    Unknown,
}

/// Source location information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceLocation {
    /// Line number (1-based)
    pub line: usize,
    
    /// Column number (1-based)
    pub column: usize,
    
    /// Character offset in source
    pub offset: usize,
    
    /// Length of the element
    pub length: usize,
}

/// Expression parser for JSX expressions
pub struct ExpressionParser {
    /// Strict mode parsing
    strict_mode: bool,
}

impl JsxParser {
    /// Create new JSX parser
    pub fn new() -> Self {
        Self {
            options: JsxOptions::default(),
            expression_parser: ExpressionParser::new(),
        }
    }
    
    /// Create JSX parser with options
    pub fn with_options(options: JsxOptions) -> Self {
        Self {
            options,
            expression_parser: ExpressionParser::new(),
        }
    }
    
    /// Check if content contains JSX elements
    pub fn is_jsx_element(&self, content: &str) -> bool {
        let trimmed = content.trim();
        
        // Check for JSX-like syntax
        if trimmed.starts_with('<') && (trimmed.contains('>') || trimmed.contains("/>")) {
            // Further validation - must have proper JSX structure
            self.validate_jsx_syntax(trimmed)
        } else {
            false
        }
    }
    
    /// Validate JSX syntax
    fn validate_jsx_syntax(&self, content: &str) -> bool {
        // Basic JSX validation
        let mut bracket_count = 0;
        let mut in_string = false;
        let mut string_char = '"';
        let mut escaped = false;
        
        for ch in content.chars() {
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
                '"' | '\'' => {
                    in_string = true;
                    string_char = ch;
                }
                '<' => bracket_count += 1,
                '>' => bracket_count -= 1,
                _ => {}
            }
        }
        
        bracket_count == 0 && !in_string
    }
    
    /// Parse JSX element from content
    pub fn parse_jsx_element(&self, content: &str) -> LMDResult<JsxElement> {
        let content = content.trim();
        
        if !content.starts_with('<') {
            return Err(LMDError::ParseError("Not a JSX element".to_string()));
        }
        
        // Find the end of the opening tag
        let tag_end = self.find_tag_end(content)?;
        let tag_content = &content[1..tag_end];
        
        // Check if self-closing
        let self_closing = content[..tag_end + 1].ends_with("/>");
        
        // Parse tag name and props
        let (tag_name, props) = self.parse_tag_and_props(tag_content)?;
        
        // Parse children if not self-closing
        let children = if self_closing {
            Vec::new()
        } else {
            let children_start = tag_end + 1;
            let closing_tag = format!("</{}>", tag_name);
            
            if let Some(closing_pos) = content.rfind(&closing_tag) {
                let children_content = &content[children_start..closing_pos];
                self.parse_jsx_children(children_content)?
            } else {
                return Err(LMDError::ParseError(format!("Missing closing tag for <{}>", tag_name)));
            }
        };
        
        Ok(JsxElement {
            tag_name,
            props,
            children,
            self_closing,
            location: SourceLocation {
                line: 1,
                column: 1,
                offset: 0,
                length: content.len(),
            },
        })
    }
    
    /// Find the end of the opening tag
    fn find_tag_end(&self, content: &str) -> LMDResult<usize> {
        let mut bracket_depth = 0;
        let mut in_string = false;
        let mut string_char = '"';
        let mut escaped = false;
        
        for (i, ch) in content.char_indices() {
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
                '"' | '\'' => {
                    in_string = true;
                    string_char = ch;
                }
                '<' => bracket_depth += 1,
                '>' => {
                    bracket_depth -= 1;
                    if bracket_depth == 0 {
                        return Ok(i);
                    }
                }
                '{' => {
                    // JSX expression - need to find matching }
                    let expr_end = self.find_expression_end(&content[i..])?;
                    // Skip to end of expression
                    return self.find_tag_end(&content[i + expr_end..]).map(|pos| i + expr_end + pos);
                }
                _ => {}
            }
        }
        
        Err(LMDError::ParseError("Unclosed JSX tag".to_string()))
    }
    
    /// Find the end of a JSX expression
    fn find_expression_end(&self, content: &str) -> LMDResult<usize> {
        let mut brace_depth = 0;
        let mut in_string = false;
        let mut string_char = '"';
        let mut escaped = false;
        
        for (i, ch) in content.char_indices() {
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
                '"' | '\'' => {
                    in_string = true;
                    string_char = ch;
                }
                '{' => brace_depth += 1,
                '}' => {
                    brace_depth -= 1;
                    if brace_depth == 0 {
                        return Ok(i);
                    }
                }
                _ => {}
            }
        }
        
        Err(LMDError::ParseError("Unclosed JSX expression".to_string()))
    }
    
    /// Parse tag name and props from tag content
    fn parse_tag_and_props(&self, tag_content: &str) -> LMDResult<(String, HashMap<String, JsxProp>)> {
        let tag_content = tag_content.trim_end_matches('/').trim();
        
        // Split into tag name and props
        let mut parts = tag_content.splitn(2, char::is_whitespace);
        let tag_name = parts.next().unwrap_or("").to_string();
        let props_str = parts.next().unwrap_or("").trim();
        
        let props = if props_str.is_empty() {
            HashMap::new()
        } else {
            self.parse_props(props_str)?
        };
        
        Ok((tag_name, props))
    }
    
    /// Parse JSX props
    fn parse_props(&self, props_str: &str) -> LMDResult<HashMap<String, JsxProp>> {
        let mut props = HashMap::new();
        let mut current_prop = String::new();
        let mut in_string = false;
        let mut string_char = '"';
        let mut in_expression = false;
        let mut brace_depth = 0;
        let mut escaped = false;
        
        for ch in props_str.chars() {
            if escaped {
                escaped = false;
                current_prop.push(ch);
                continue;
            }
            
            if ch == '\\' {
                escaped = true;
                current_prop.push(ch);
                continue;
            }
            
            if in_string {
                current_prop.push(ch);
                if ch == string_char {
                    in_string = false;
                }
                continue;
            }
            
            if in_expression {
                current_prop.push(ch);
                if ch == '{' {
                    brace_depth += 1;
                } else if ch == '}' {
                    brace_depth -= 1;
                    if brace_depth == 0 {
                        in_expression = false;
                    }
                }
                continue;
            }
            
            match ch {
                '"' | '\'' => {
                    in_string = true;
                    string_char = ch;
                    current_prop.push(ch);
                }
                '{' => {
                    in_expression = true;
                    brace_depth = 1;
                    current_prop.push(ch);
                }
                ' ' | '\t' | '\n' => {
                    if !current_prop.is_empty() {
                        self.parse_single_prop(&current_prop, &mut props)?;
                        current_prop.clear();
                    }
                }
                _ => {
                    current_prop.push(ch);
                }
            }
        }
        
        // Handle last prop
        if !current_prop.is_empty() {
            self.parse_single_prop(&current_prop, &mut props)?;
        }
        
        Ok(props)
    }
    
    /// Parse a single prop
    fn parse_single_prop(&self, prop_str: &str, props: &mut HashMap<String, JsxProp>) -> LMDResult<()> {
        let prop_str = prop_str.trim();
        
        if prop_str.starts_with("...") {
            // Spread props
            if self.options.allow_spread {
                let spread_expr = prop_str[3..].trim();
                props.insert("...spread".to_string(), JsxProp::Spread(spread_expr.to_string()));
            } else {
                return Err(LMDError::ParseError("Spread props not allowed".to_string()));
            }
        } else if let Some(eq_pos) = prop_str.find('=') {
            // Key=value prop
            let key = prop_str[..eq_pos].trim().to_string();
            let value_str = prop_str[eq_pos + 1..].trim();
            
            let value = if value_str.starts_with('{') && value_str.ends_with('}') {
                // JSX expression
                let expr_code = &value_str[1..value_str.len() - 1];
                let expression = self.expression_parser.parse_expression(expr_code)?;
                JsxProp::Expression(expression)
            } else if (value_str.starts_with('"') && value_str.ends_with('"')) ||
                      (value_str.starts_with('\'') && value_str.ends_with('\'')) {
                // String literal
                let string_value = &value_str[1..value_str.len() - 1];
                JsxProp::String(string_value.to_string())
            } else {
                // Unquoted value (treat as string)
                JsxProp::String(value_str.to_string())
            };
            
            props.insert(key, value);
        } else {
            // Boolean prop (just the name)
            props.insert(prop_str.to_string(), JsxProp::Boolean(true));
        }
        
        Ok(())
    }
    
    /// Parse JSX children
    fn parse_jsx_children(&self, content: &str) -> LMDResult<Vec<JsxNode>> {
        let mut children = Vec::new();
        let mut current_text = String::new();
        let mut pos = 0;
        
        while pos < content.len() {
            let remaining = &content[pos..];
            
            if remaining.starts_with('<') {
                // JSX element
                if !current_text.trim().is_empty() {
                    children.push(JsxNode::Text(current_text.trim().to_string()));
                    current_text.clear();
                }
                
                let element_end = self.find_element_end(remaining)?;
                let element_content = &remaining[..element_end + 1];
                
                if element_content.starts_with("</") {
                    // Closing tag - stop parsing
                    break;
                } else if element_content.starts_with("<>") {
                    // Fragment start
                    let fragment_content = self.parse_fragment(remaining)?;
                    children.push(JsxNode::Fragment(fragment_content.children));
                    pos += fragment_content.length;
                } else {
                    // Regular element
                    let element = self.parse_jsx_element(element_content)?;
                    children.push(JsxNode::Element(element));
                    pos += element_end + 1;
                }
            } else if remaining.starts_with('{') {
                // JSX expression
                if !current_text.trim().is_empty() {
                    children.push(JsxNode::Text(current_text.trim().to_string()));
                    current_text.clear();
                }
                
                let expr_end = self.find_expression_end(remaining)?;
                let expr_content = &remaining[1..expr_end];
                let expression = self.expression_parser.parse_expression(expr_content)?;
                children.push(JsxNode::Expression(expression));
                pos += expr_end + 1;
            } else {
                // Text content
                current_text.push(remaining.chars().next().unwrap());
                pos += 1;
            }
        }
        
        // Add remaining text
        if !current_text.trim().is_empty() {
            children.push(JsxNode::Text(current_text.trim().to_string()));
        }
        
        Ok(children)
    }
    
    /// Find the end of a JSX element
    fn find_element_end(&self, content: &str) -> LMDResult<usize> {
        if content.starts_with("</") {
            // Closing tag
            if let Some(end_pos) = content.find('>') {
                return Ok(end_pos);
            }
        } else if content.starts_with("<>") {
            // Fragment start
            return Ok(1); // Just the <>
        } else {
            // Regular element - find matching closing tag or self-closing end
            let tag_end = self.find_tag_end(content)?;
            
            if content[..tag_end + 1].ends_with("/>") {
                // Self-closing
                return Ok(tag_end);
            } else {
                // Find matching closing tag
                let tag_start_end = self.find_tag_end(content)?;
                let tag_content = &content[1..tag_start_end];
                let tag_name = tag_content.split_whitespace().next().unwrap_or("");
                let closing_tag = format!("</{}>", tag_name);
                
                if let Some(closing_pos) = content.find(&closing_tag) {
                    return Ok(closing_pos + closing_tag.len() - 1);
                }
            }
        }
        
        Err(LMDError::ParseError("Could not find element end".to_string()))
    }
    
    /// Parse JSX fragment
    fn parse_fragment(&self, content: &str) -> LMDResult<FragmentParseResult> {
        if !content.starts_with("<>") {
            return Err(LMDError::ParseError("Not a fragment".to_string()));
        }
        
        let fragment_start = 2; // Skip <>
        
        if let Some(fragment_end) = content.find("</>") {
            let fragment_content = &content[fragment_start..fragment_end];
            let children = self.parse_jsx_children(fragment_content)?;
            
            Ok(FragmentParseResult {
                children,
                length: fragment_end + 3, // Include </>
            })
        } else {
            Err(LMDError::ParseError("Unclosed fragment".to_string()))
        }
    }
}

/// Result of parsing a JSX fragment
struct FragmentParseResult {
    children: Vec<JsxNode>,
    length: usize,
}

impl ExpressionParser {
    /// Create new expression parser
    pub fn new() -> Self {
        Self {
            strict_mode: false,
        }
    }
    
    /// Parse JSX expression
    pub fn parse_expression(&self, code: &str) -> LMDResult<JsxExpression> {
        let code = code.trim();
        
        let expression_type = self.classify_expression(code);
        let dependencies = self.extract_dependencies(code);
        
        Ok(JsxExpression {
            code: code.to_string(),
            expression_type,
            dependencies,
            location: SourceLocation {
                line: 1,
                column: 1,
                offset: 0,
                length: code.len(),
            },
        })
    }
    
    /// Classify expression type
    fn classify_expression(&self, code: &str) -> ExpressionType {
        let code = code.trim();
        
        if code.contains('?') && code.contains(':') {
            ExpressionType::ConditionalExpression
        } else if code.contains("=>") {
            ExpressionType::ArrowFunction
        } else if code.contains('(') && code.contains(')') {
            ExpressionType::CallExpression
        } else if code.contains('.') {
            ExpressionType::MemberExpression
        } else if code.starts_with('{') && code.ends_with('}') {
            ExpressionType::ObjectExpression
        } else if code.starts_with('[') && code.ends_with(']') {
            ExpressionType::ArrayExpression
        } else if code.starts_with('`') && code.ends_with('`') {
            ExpressionType::TemplateLiteral
        } else if code.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$') {
            ExpressionType::Identifier
        } else if code.contains("&&") || code.contains("||") || code.contains("==") || code.contains("!=") {
            ExpressionType::BinaryExpression
        } else {
            ExpressionType::Unknown
        }
    }
    
    /// Extract variable dependencies from expression
    fn extract_dependencies(&self, code: &str) -> Vec<String> {
        let mut dependencies = Vec::new();
        let mut current_word = String::new();
        let mut in_string = false;
        let mut string_char = '"';
        
        for ch in code.chars() {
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
                    if !current_word.is_empty() {
                        self.add_dependency(&current_word, &mut dependencies);
                        current_word.clear();
                    }
                }
                c if c.is_alphanumeric() || c == '_' || c == '$' => {
                    current_word.push(c);
                }
                _ => {
                    if !current_word.is_empty() {
                        self.add_dependency(&current_word, &mut dependencies);
                        current_word.clear();
                    }
                }
            }
        }
        
        if !current_word.is_empty() {
            self.add_dependency(&current_word, &mut dependencies);
        }
        
        dependencies.sort();
        dependencies.dedup();
        dependencies
    }
    
    /// Add dependency if it's a valid identifier
    fn add_dependency(&self, word: &str, dependencies: &mut Vec<String>) {
        // Filter out JavaScript keywords and literals
        match word {
            "true" | "false" | "null" | "undefined" |
            "const" | "let" | "var" | "function" | "return" |
            "if" | "else" | "for" | "while" | "do" | "switch" |
            "case" | "default" | "break" | "continue" |
            "try" | "catch" | "finally" | "throw" |
            "new" | "this" | "super" | "class" | "extends" |
            "import" | "export" | "from" | "default" |
            "async" | "await" | "yield" | "typeof" | "instanceof" => {}
            _ => {
                if !word.is_empty() && (word.chars().next().unwrap().is_alphabetic() || word.starts_with('_') || word.starts_with('$')) {
                    dependencies.push(word.to_string());
                }
            }
        }
    }
}

impl JsxElement {
    /// Convert JSX element to HTML
    pub fn to_html(&self) -> String {
        let mut html = format!("<{}", self.tag_name);
        
        // Add props as attributes
        for (key, value) in &self.props {
            if key == "...spread" {
                continue; // Skip spread props in HTML output
            }
            
            match value {
                JsxProp::String(s) => {
                    html.push_str(&format!(" {}=\"{}\"", key, html_escape(s)));
                }
                JsxProp::Boolean(true) => {
                    html.push_str(&format!(" {}", key));
                }
                JsxProp::Expression(expr) => {
                    html.push_str(&format!(" {}=\"{{{}}}\"", key, expr.code));
                }
                _ => {}
            }
        }
        
        if self.self_closing {
            html.push_str(" />");
        } else {
            html.push('>');
            
            // Add children
            for child in &self.children {
                html.push_str(&child.to_html());
            }
            
            html.push_str(&format!("</{}>", self.tag_name));
        }
        
        html
    }
}

impl JsxNode {
    /// Convert JSX node to HTML
    pub fn to_html(&self) -> String {
        match self {
            JsxNode::Element(element) => element.to_html(),
            JsxNode::Text(text) => html_escape(text),
            JsxNode::Expression(expr) => format!("{{{}}}", expr.code),
            JsxNode::Fragment(children) => {
                children.iter().map(|child| child.to_html()).collect::<Vec<_>>().join("")
            }
        }
    }
}

impl JsxOptions {
    /// Create JSX options from MDX options
    pub fn from_mdx(mdx_options: &MdxOptions) -> Self {
        Self {
            allow_spread: mdx_options.prop_spreading,
            validate_props: mdx_options.strict_jsx,
            runtime: mdx_options.jsx_runtime.clone(),
            pragma: mdx_options.jsx_pragma.clone(),
            fragment: mdx_options.jsx_fragment.clone(),
            preserve_whitespace: false,
        }
    }
}

impl Default for JsxOptions {
    fn default() -> Self {
        Self {
            allow_spread: true,
            validate_props: false,
            runtime: JsxRuntime::ReactAutomatic,
            pragma: None,
            fragment: None,
            preserve_whitespace: false,
        }
    }
}

impl Default for JsxParser {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for ExpressionParser {
    fn default() -> Self {
        Self::new()
    }
}

/// HTML escape function
fn html_escape(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            '\'' => "&#39;".to_string(),
            _ => c.to_string(),
        })
        .collect()
}