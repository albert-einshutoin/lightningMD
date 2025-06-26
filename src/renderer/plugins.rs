//! Built-in rendering plugins for the custom renderer
//!
//! This module provides pre-built plugins that extend the functionality
//! of the custom renderer for common use cases.

use super::custom::*;
use crate::{AstNode, LMDResult};
use std::collections::HashMap;

/// Code syntax highlighting plugin
pub struct SyntaxHighlightPlugin {
    /// Supported languages
    languages: HashMap<String, String>,
    
    /// CSS class prefix
    class_prefix: String,
    
    /// Enable line numbers
    line_numbers: bool,
    
    /// Highlight specific lines
    highlight_lines: bool,
}

impl SyntaxHighlightPlugin {
    /// Create new syntax highlighting plugin
    pub fn new() -> Self {
        let mut languages = HashMap::new();
        languages.insert("rust".to_string(), "language-rust".to_string());
        languages.insert("javascript".to_string(), "language-javascript".to_string());
        languages.insert("python".to_string(), "language-python".to_string());
        languages.insert("html".to_string(), "language-html".to_string());
        languages.insert("css".to_string(), "language-css".to_string());
        languages.insert("json".to_string(), "language-json".to_string());
        
        Self {
            languages,
            class_prefix: "hljs-".to_string(),
            line_numbers: false,
            highlight_lines: false,
        }
    }
    
    /// Enable line numbers
    pub fn with_line_numbers(mut self, enabled: bool) -> Self {
        self.line_numbers = enabled;
        self
    }
    
    /// Enable line highlighting
    pub fn with_line_highlighting(mut self, enabled: bool) -> Self {
        self.highlight_lines = enabled;
        self
    }
    
    /// Add language mapping
    pub fn add_language(mut self, language: String, css_class: String) -> Self {
        self.languages.insert(language, css_class);
        self
    }
}

impl RenderingPlugin for SyntaxHighlightPlugin {
    fn name(&self) -> &str {
        "syntax_highlight"
    }
    
    fn pre_render(&self, node: &mut AstNode, _context: &mut RenderingContext) -> LMDResult<()> {
        if let AstNode::CodeBlock { language, content } = node {
            if let Some(lang) = language {
                if let Some(css_class) = self.languages.get(lang) {
                    // Add syntax highlighting classes
                    let wrapped_content = if self.line_numbers {
                        self.add_line_numbers(content)
                    } else {
                        content.clone()
                    };
                    
                    *content = format!(
                        "<pre class=\"{}\"><code class=\"{}\">{}</code></pre>",
                        css_class,
                        css_class,
                        wrapped_content
                    );
                }
            }
        }
        Ok(())
    }
    
    fn post_render(&self, content: &str, _context: &RenderingContext) -> LMDResult<String> {
        Ok(content.to_string())
    }
    
    fn template_variables(&self, _context: &RenderingContext) -> HashMap<String, TemplateValue> {
        let mut vars = HashMap::new();
        vars.insert("syntax_highlighting_enabled".to_string(), TemplateValue::Boolean(true));
        vars.insert("line_numbers_enabled".to_string(), TemplateValue::Boolean(self.line_numbers));
        vars
    }
}

impl SyntaxHighlightPlugin {
    /// Add line numbers to code content
    fn add_line_numbers(&self, content: &str) -> String {
        content
            .lines()
            .enumerate()
            .map(|(i, line)| format!("<span class=\"line-number\">{:3}</span> {}", i + 1, line))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Math formula rendering plugin
pub struct MathRenderingPlugin {
    /// Math renderer engine
    engine: MathEngine,
    
    /// Inline math delimiters
    inline_delimiters: (String, String),
    
    /// Block math delimiters
    block_delimiters: (String, String),
}

/// Math rendering engine
#[derive(Debug, Clone)]
pub enum MathEngine {
    /// MathJax
    MathJax,
    
    /// KaTeX
    KaTeX,
    
    /// Custom renderer
    Custom(String),
}

impl MathRenderingPlugin {
    /// Create new math rendering plugin
    pub fn new() -> Self {
        Self {
            engine: MathEngine::MathJax,
            inline_delimiters: ("$".to_string(), "$".to_string()),
            block_delimiters: ("$$".to_string(), "$$".to_string()),
        }
    }
    
    /// Set math engine
    pub fn with_engine(mut self, engine: MathEngine) -> Self {
        self.engine = engine;
        self
    }
    
    /// Set inline math delimiters
    pub fn with_inline_delimiters(mut self, start: String, end: String) -> Self {
        self.inline_delimiters = (start, end);
        self
    }
    
    /// Set block math delimiters
    pub fn with_block_delimiters(mut self, start: String, end: String) -> Self {
        self.block_delimiters = (start, end);
        self
    }
}

impl RenderingPlugin for MathRenderingPlugin {
    fn name(&self) -> &str {
        "math_rendering"
    }
    
    fn pre_render(&self, node: &mut AstNode, _context: &mut RenderingContext) -> LMDResult<()> {
        match node {
            AstNode::Text { content } => {
                *content = self.process_inline_math(content);
            }
            AstNode::CodeBlock { language, content } => {
                if language.as_deref() == Some("math") || language.as_deref() == Some("latex") {
                    *content = self.process_block_math(content);
                }
            }
            _ => {}
        }
        Ok(())
    }
    
    fn post_render(&self, content: &str, _context: &RenderingContext) -> LMDResult<String> {
        Ok(content.to_string())
    }
    
    fn template_variables(&self, _context: &RenderingContext) -> HashMap<String, TemplateValue> {
        let mut vars = HashMap::new();
        vars.insert("math_engine".to_string(), TemplateValue::String(
            match self.engine {
                MathEngine::MathJax => "mathjax".to_string(),
                MathEngine::KaTeX => "katex".to_string(),
                MathEngine::Custom(ref name) => name.clone(),
            }
        ));
        vars
    }
}

impl MathRenderingPlugin {
    /// Process inline math expressions
    fn process_inline_math(&self, content: &str) -> String {
        let start = &self.inline_delimiters.0;
        let end = &self.inline_delimiters.1;
        
        // Simple replacement - would use proper parser in real implementation
        content.replace(
            &format!("{start}([^{end}]+){end}"),
            &format!("<span class=\"math inline\">\\({}\\)</span>", "$1")
        )
    }
    
    /// Process block math expressions
    fn process_block_math(&self, content: &str) -> String {
        format!("<div class=\"math display\">\\[{}\\]</div>", content)
    }
}

/// Diagram rendering plugin for Mermaid, PlantUML, etc.
pub struct DiagramRenderingPlugin {
    /// Supported diagram types
    diagram_types: HashMap<String, DiagramRenderer>,
    
    /// Default renderer
    default_renderer: DiagramRenderer,
}

/// Diagram renderer configuration
#[derive(Debug, Clone)]
pub struct DiagramRenderer {
    /// Renderer name
    pub name: String,
    
    /// JavaScript library URL
    pub library_url: String,
    
    /// CSS class for container
    pub container_class: String,
    
    /// Additional configuration
    pub config: HashMap<String, String>,
}

impl DiagramRenderingPlugin {
    /// Create new diagram rendering plugin
    pub fn new() -> Self {
        let mut diagram_types = HashMap::new();
        
        diagram_types.insert("mermaid".to_string(), DiagramRenderer {
            name: "mermaid".to_string(),
            library_url: "https://cdn.jsdelivr.net/npm/mermaid/dist/mermaid.min.js".to_string(),
            container_class: "mermaid".to_string(),
            config: HashMap::new(),
        });
        
        diagram_types.insert("plantuml".to_string(), DiagramRenderer {
            name: "plantuml".to_string(),
            library_url: "https://cdn.jsdelivr.net/npm/plantuml-encoder/dist/plantuml-encoder.min.js".to_string(),
            container_class: "plantuml".to_string(),
            config: HashMap::new(),
        });
        
        let default_renderer = diagram_types.get("mermaid").unwrap().clone();
        
        Self {
            diagram_types,
            default_renderer,
        }
    }
    
    /// Add diagram type
    pub fn add_diagram_type(mut self, diagram_type: String, renderer: DiagramRenderer) -> Self {
        self.diagram_types.insert(diagram_type, renderer);
        self
    }
}

impl RenderingPlugin for DiagramRenderingPlugin {
    fn name(&self) -> &str {
        "diagram_rendering"
    }
    
    fn pre_render(&self, node: &mut AstNode, _context: &mut RenderingContext) -> LMDResult<()> {
        if let AstNode::CodeBlock { language, content } = node {
            if let Some(lang) = language {
                if let Some(renderer) = self.diagram_types.get(lang) {
                    *content = format!(
                        "<div class=\"diagram {}\" data-type=\"{}\">{}</div>",
                        renderer.container_class,
                        lang,
                        content
                    );
                }
            }
        }
        Ok(())
    }
    
    fn post_render(&self, content: &str, _context: &RenderingContext) -> LMDResult<String> {
        Ok(content.to_string())
    }
    
    fn template_variables(&self, _context: &RenderingContext) -> HashMap<String, TemplateValue> {
        let mut vars = HashMap::new();
        
        let diagram_libs: Vec<TemplateValue> = self.diagram_types.values()
            .map(|renderer| {
                let mut lib_info = HashMap::new();
                lib_info.insert("name".to_string(), TemplateValue::String(renderer.name.clone()));
                lib_info.insert("url".to_string(), TemplateValue::String(renderer.library_url.clone()));
                lib_info.insert("class".to_string(), TemplateValue::String(renderer.container_class.clone()));
                TemplateValue::Object(lib_info)
            })
            .collect();
        
        vars.insert("diagram_libraries".to_string(), TemplateValue::Array(diagram_libs));
        vars
    }
}

/// Table of contents generation plugin
pub struct TocGenerationPlugin {
    /// Maximum depth to include
    max_depth: u8,
    
    /// Minimum depth to include
    min_depth: u8,
    
    /// Include page numbers
    include_page_numbers: bool,
    
    /// Generate anchor links
    generate_anchors: bool,
    
    /// CSS class for TOC container
    toc_class: String,
}

impl TocGenerationPlugin {
    /// Create new TOC generation plugin
    pub fn new() -> Self {
        Self {
            max_depth: 6,
            min_depth: 1,
            include_page_numbers: false,
            generate_anchors: true,
            toc_class: "table-of-contents".to_string(),
        }
    }
    
    /// Set depth range
    pub fn with_depth_range(mut self, min: u8, max: u8) -> Self {
        self.min_depth = min;
        self.max_depth = max;
        self
    }
    
    /// Enable page numbers
    pub fn with_page_numbers(mut self, enabled: bool) -> Self {
        self.include_page_numbers = enabled;
        self
    }
    
    /// Set TOC CSS class
    pub fn with_css_class(mut self, class: String) -> Self {
        self.toc_class = class;
        self
    }
}

impl RenderingPlugin for TocGenerationPlugin {
    fn name(&self) -> &str {
        "toc_generation"
    }
    
    fn pre_render(&self, node: &mut AstNode, context: &mut RenderingContext) -> LMDResult<()> {
        if let AstNode::Heading { level, children } = node {
            if *level >= self.min_depth && *level <= self.max_depth {
                // Extract heading text
                let text = self.extract_heading_text(children);
                let id = self.generate_heading_id(&text);
                
                // Add ID to heading if generating anchors
                if self.generate_anchors {
                    // This would modify the heading to include an ID attribute
                    // For now, we just track it in the context
                    context.element_ids.insert(format!("heading_{}", context.toc_entries.len()), context.toc_entries.len());
                }
                
                // Add to TOC entries
                context.toc_entries.push(TocEntry {
                    level: *level,
                    text,
                    id,
                    position: 0, // Would track actual position
                });
            }
        }
        Ok(())
    }
    
    fn post_render(&self, content: &str, _context: &RenderingContext) -> LMDResult<String> {
        Ok(content.to_string())
    }
    
    fn template_variables(&self, context: &RenderingContext) -> HashMap<String, TemplateValue> {
        let mut vars = HashMap::new();
        
        // Generate TOC HTML
        let toc_html = self.generate_toc_html(&context.toc_entries);
        vars.insert("toc_html".to_string(), TemplateValue::String(toc_html));
        vars.insert("toc_class".to_string(), TemplateValue::String(self.toc_class.clone()));
        
        // Add TOC data as structured object
        let toc_data: Vec<TemplateValue> = context.toc_entries.iter()
            .map(|entry| {
                let mut entry_data = HashMap::new();
                entry_data.insert("level".to_string(), TemplateValue::Number(entry.level as f64));
                entry_data.insert("text".to_string(), TemplateValue::String(entry.text.clone()));
                entry_data.insert("id".to_string(), TemplateValue::String(entry.id.clone()));
                entry_data.insert("position".to_string(), TemplateValue::Number(entry.position as f64));
                TemplateValue::Object(entry_data)
            })
            .collect();
        
        vars.insert("toc_entries".to_string(), TemplateValue::Array(toc_data));
        vars
    }
}

impl TocGenerationPlugin {
    /// Extract text from heading children
    fn extract_heading_text(&self, children: &[AstNode]) -> String {
        children.iter()
            .map(|child| self.extract_text_from_node(child))
            .collect::<Vec<_>>()
            .join("")
    }
    
    /// Extract text from any AST node
    fn extract_text_from_node(&self, node: &AstNode) -> String {
        match node {
            AstNode::Text { content } => content.clone(),
            AstNode::Code { content } => content.clone(),
            _ => {
                if let Some(children) = node.children() {
                    children.iter()
                        .map(|child| self.extract_text_from_node(child))
                        .collect::<Vec<_>>()
                        .join("")
                } else {
                    String::new()
                }
            }
        }
    }
    
    /// Generate heading ID from text
    fn generate_heading_id(&self, text: &str) -> String {
        text.chars()
            .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-')
            .collect::<String>()
            .replace(' ', "-")
            .to_lowercase()
    }
    
    /// Generate TOC HTML
    fn generate_toc_html(&self, entries: &[TocEntry]) -> String {
        if entries.is_empty() {
            return String::new();
        }
        
        let mut html = format!("<nav class=\"{}\">\n<ul>\n", self.toc_class);
        
        for entry in entries {
            html.push_str(&format!(
                "  <li class=\"toc-level-{}\"><a href=\"#{}\">{}</a></li>\n",
                entry.level, entry.id, entry.text
            ));
        }
        
        html.push_str("</ul>\n</nav>");
        html
    }
}

/// Footnote processing plugin
pub struct FootnoteProcessingPlugin {
    /// Footnote number format
    number_format: FootnoteNumberFormat,
    
    /// Backlink symbol
    backlink_symbol: String,
    
    /// CSS class for footnotes
    footnote_class: String,
}

/// Footnote numbering format
#[derive(Debug, Clone)]
pub enum FootnoteNumberFormat {
    /// Arabic numerals (1, 2, 3, ...)
    Arabic,
    
    /// Roman numerals (i, ii, iii, ...)
    RomanLower,
    
    /// Roman numerals (I, II, III, ...)
    RomanUpper,
    
    /// Letters (a, b, c, ...)
    LetterLower,
    
    /// Letters (A, B, C, ...)
    LetterUpper,
    
    /// Symbols (*, †, ‡, ...)
    Symbols,
}

impl FootnoteProcessingPlugin {
    /// Create new footnote processing plugin
    pub fn new() -> Self {
        Self {
            number_format: FootnoteNumberFormat::Arabic,
            backlink_symbol: "↩".to_string(),
            footnote_class: "footnote".to_string(),
        }
    }
    
    /// Set number format
    pub fn with_number_format(mut self, format: FootnoteNumberFormat) -> Self {
        self.number_format = format;
        self
    }
    
    /// Set backlink symbol
    pub fn with_backlink_symbol(mut self, symbol: String) -> Self {
        self.backlink_symbol = symbol;
        self
    }
}

impl RenderingPlugin for FootnoteProcessingPlugin {
    fn name(&self) -> &str {
        "footnote_processing"
    }
    
    fn pre_render(&self, node: &mut AstNode, context: &mut RenderingContext) -> LMDResult<()> {
        match node {
            AstNode::FootnoteReference { name } => {
                let display_number = self.format_footnote_number(context.footnotes.len() + 1);
                
                // Track footnote reference
                if let Some(footnote) = context.footnotes.iter_mut().find(|f| f.id == *name) {
                    footnote.ref_count += 1;
                } else {
                    context.footnotes.push(FootnoteEntry {
                        id: name.clone(),
                        content: String::new(),
                        ref_count: 1,
                    });
                }
            }
            AstNode::FootnoteDefinition { name, children } => {
                let content = self.extract_footnote_content(children);
                
                if let Some(footnote) = context.footnotes.iter_mut().find(|f| f.id == *name) {
                    footnote.content = content;
                }
            }
            _ => {}
        }
        Ok(())
    }
    
    fn post_render(&self, content: &str, context: &RenderingContext) -> LMDResult<String> {
        let mut result = content.to_string();
        
        // Append footnotes section
        if !context.footnotes.is_empty() {
            let footnotes_html = self.generate_footnotes_html(&context.footnotes);
            result.push_str(&footnotes_html);
        }
        
        Ok(result)
    }
    
    fn template_variables(&self, context: &RenderingContext) -> HashMap<String, TemplateValue> {
        let mut vars = HashMap::new();
        
        let footnotes_data: Vec<TemplateValue> = context.footnotes.iter()
            .enumerate()
            .map(|(i, footnote)| {
                let mut footnote_data = HashMap::new();
                footnote_data.insert("id".to_string(), TemplateValue::String(footnote.id.clone()));
                footnote_data.insert("content".to_string(), TemplateValue::String(footnote.content.clone()));
                footnote_data.insert("number".to_string(), TemplateValue::String(self.format_footnote_number(i + 1)));
                footnote_data.insert("ref_count".to_string(), TemplateValue::Number(footnote.ref_count as f64));
                TemplateValue::Object(footnote_data)
            })
            .collect();
        
        vars.insert("footnotes".to_string(), TemplateValue::Array(footnotes_data));
        vars.insert("footnote_count".to_string(), TemplateValue::Number(context.footnotes.len() as f64));
        vars
    }
}

impl FootnoteProcessingPlugin {
    /// Format footnote number
    fn format_footnote_number(&self, number: usize) -> String {
        match self.number_format {
            FootnoteNumberFormat::Arabic => number.to_string(),
            FootnoteNumberFormat::RomanLower => self.to_roman_lower(number),
            FootnoteNumberFormat::RomanUpper => self.to_roman_upper(number),
            FootnoteNumberFormat::LetterLower => self.to_letter_lower(number),
            FootnoteNumberFormat::LetterUpper => self.to_letter_upper(number),
            FootnoteNumberFormat::Symbols => self.to_symbol(number),
        }
    }
    
    /// Convert to lowercase roman numeral
    fn to_roman_lower(&self, mut num: usize) -> String {
        let vals = [1000, 900, 500, 400, 100, 90, 50, 40, 10, 9, 5, 4, 1];
        let sybs = ["m", "cm", "d", "cd", "c", "xc", "l", "xl", "x", "ix", "v", "iv", "i"];
        let mut result = String::new();
        
        for (i, &val) in vals.iter().enumerate() {
            while num >= val {
                result.push_str(sybs[i]);
                num -= val;
            }
        }
        
        result
    }
    
    /// Convert to uppercase roman numeral
    fn to_roman_upper(&self, num: usize) -> String {
        self.to_roman_lower(num).to_uppercase()
    }
    
    /// Convert to lowercase letter
    fn to_letter_lower(&self, num: usize) -> String {
        if num <= 26 {
            ((b'a' + num as u8 - 1) as char).to_string()
        } else {
            format!("{}{}",
                ((b'a' + (num - 1) / 26 as u8 - 1) as char),
                ((b'a' + (num - 1) % 26 as u8) as char)
            )
        }
    }
    
    /// Convert to uppercase letter
    fn to_letter_upper(&self, num: usize) -> String {
        self.to_letter_lower(num).to_uppercase()
    }
    
    /// Convert to symbol
    fn to_symbol(&self, num: usize) -> String {
        let symbols = ["*", "†", "‡", "§", "‖", "¶"];
        if num <= symbols.len() {
            symbols[num - 1].to_string()
        } else {
            "*".repeat((num - 1) / symbols.len() + 1)
        }
    }
    
    /// Extract content from footnote definition children
    fn extract_footnote_content(&self, children: &[AstNode]) -> String {
        children.iter()
            .map(|child| self.extract_text_from_node(child))
            .collect::<Vec<_>>()
            .join("")
    }
    
    /// Extract text from any AST node
    fn extract_text_from_node(&self, node: &AstNode) -> String {
        match node {
            AstNode::Text { content } => content.clone(),
            AstNode::Code { content } => content.clone(),
            _ => {
                if let Some(children) = node.children() {
                    children.iter()
                        .map(|child| self.extract_text_from_node(child))
                        .collect::<Vec<_>>()
                        .join("")
                } else {
                    String::new()
                }
            }
        }
    }
    
    /// Generate footnotes HTML section
    fn generate_footnotes_html(&self, footnotes: &[FootnoteEntry]) -> String {
        if footnotes.is_empty() {
            return String::new();
        }
        
        let mut html = format!("\n<section class=\"footnotes {}\">\n<ol>\n", self.footnote_class);
        
        for (i, footnote) in footnotes.iter().enumerate() {
            let number = self.format_footnote_number(i + 1);
            html.push_str(&format!(
                "  <li id=\"fn-{}\">{} <a href=\"#fnref-{}\" class=\"footnote-backref\">{}</a></li>\n",
                footnote.id, footnote.content, footnote.id, self.backlink_symbol
            ));
        }
        
        html.push_str("</ol>\n</section>");
        html
    }
}

impl Default for SyntaxHighlightPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for MathRenderingPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for DiagramRenderingPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for TocGenerationPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for FootnoteProcessingPlugin {
    fn default() -> Self {
        Self::new()
    }
}