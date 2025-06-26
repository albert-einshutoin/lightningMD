use super::*;
use crate::{ast::AstNode, error::LMDResult};
use std::collections::VecDeque;

impl HtmlToMarkdownConverter {
    /// Create a new HTML to Markdown converter
    pub fn new() -> Self {
        Self {
            options: ConversionOptions::default(),
        }
    }
    
    /// Create converter with custom options
    pub fn with_options(options: ConversionOptions) -> Self {
        Self { options }
    }
    
    /// Convert HTML string to Markdown
    pub fn convert(&self, html: &str) -> LMDResult<String> {
        let cleaned_html = self.preprocess_html(html);
        let markdown = self.html_to_markdown(&cleaned_html)?;
        let formatted = self.postprocess_markdown(&markdown);
        Ok(formatted)
    }
    
    /// Convert HTML with cursor position tracking
    pub fn convert_with_cursor(&self, html: &str, cursor_pos: usize) -> LMDResult<(String, usize)> {
        let markdown = self.convert(html)?;
        let mapped_cursor = self.map_cursor_html_to_markdown(html, cursor_pos, &markdown)?;
        Ok((markdown, mapped_cursor))
    }
    
    /// Preprocess HTML to normalize structure
    fn preprocess_html(&self, html: &str) -> String {
        let mut result = html.to_string();
        
        // Normalize whitespace
        result = result.replace('\n', " ");
        result = result.replace('\t', " ");
        while result.contains("  ") {
            result = result.replace("  ", " ");
        }
        
        // Normalize common HTML patterns
        result = result.replace("<br/>", "<br>");
        result = result.replace("<br />", "<br>");
        result = result.replace("&nbsp;", " ");
        
        // Remove comments
        result = self.remove_html_comments(&result);
        
        // Clean up empty elements
        result = self.remove_empty_elements(&result);
        
        result
    }
    
    /// Main HTML to Markdown conversion logic
    fn html_to_markdown(&self, html: &str) -> LMDResult<String> {
        let mut result = String::new();
        let mut chars = html.chars().peekable();
        let mut in_tag = false;
        let mut current_tag = String::new();
        let mut text_content = String::new();
        let mut tag_stack: VecDeque<HtmlElement> = VecDeque::new();
        
        while let Some(ch) = chars.next() {
            match ch {
                '<' => {
                    if !text_content.is_empty() {
                        result.push_str(&self.process_text_content(&text_content, &tag_stack));
                        text_content.clear();
                    }
                    in_tag = true;
                    current_tag.clear();
                }
                '>' => {
                    if in_tag {
                        self.process_html_tag(&current_tag, &mut tag_stack, &mut result)?;
                        in_tag = false;
                    }
                }
                _ => {
                    if in_tag {
                        current_tag.push(ch);
                    } else {
                        text_content.push(ch);
                    }
                }
            }
        }
        
        // Process any remaining text
        if !text_content.is_empty() {
            result.push_str(&self.process_text_content(&text_content, &tag_stack));
        }
        
        Ok(result)
    }
    
    /// Process HTML tag and update state
    fn process_html_tag(
        &self,
        tag: &str,
        tag_stack: &mut VecDeque<HtmlElement>,
        result: &mut String,
    ) -> LMDResult<()> {
        let tag = tag.trim();
        
        if tag.is_empty() {
            return Ok(());
        }
        
        if tag.starts_with('/') {
            // Closing tag
            let tag_name = tag[1..].trim().to_lowercase();
            self.process_closing_tag(&tag_name, tag_stack, result)?;
        } else {
            // Opening tag or self-closing tag
            let is_self_closing = tag.ends_with('/');
            let element = self.parse_html_element(tag)?;
            
            if is_self_closing {
                self.process_self_closing_tag(&element, result)?;
            } else {
                self.process_opening_tag(&element, tag_stack, result)?;
            }
        }
        
        Ok(())
    }
    
    /// Parse HTML element from tag string
    fn parse_html_element(&self, tag: &str) -> LMDResult<HtmlElement> {
        let tag = tag.trim_end_matches('/').trim();
        let parts: Vec<&str> = tag.split_whitespace().collect();
        
        if parts.is_empty() {
            return Err("Invalid HTML element".into());
        }
        
        let tag_name = parts[0].to_lowercase();
        let mut attributes = std::collections::HashMap::new();
        
        // Parse attributes (simplified)
        for part in &parts[1..] {
            if let Some((key, value)) = part.split_once('=') {
                let key = key.trim().to_lowercase();
                let value = value.trim_matches(|c| c == '"' || c == '\'');
                attributes.insert(key, value.to_string());
            }
        }
        
        Ok(HtmlElement {
            tag_name,
            attributes,
            self_closing: false,
        })
    }
    
    /// Process opening HTML tag
    fn process_opening_tag(
        &self,
        element: &HtmlElement,
        tag_stack: &mut VecDeque<HtmlElement>,
        result: &mut String,
    ) -> LMDResult<()> {
        match element.tag_name.as_str() {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let level = element.tag_name.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                result.push_str(&format!("\n{} ", "#".repeat(level)));
            }
            "p" => {
                result.push_str("\n\n");
            }
            "br" => {
                result.push_str("  \n");
            }
            "strong" | "b" => {
                result.push_str("**");
            }
            "em" | "i" => {
                result.push_str("*");
            }
            "code" => {
                result.push('`');
            }
            "pre" => {
                result.push_str("\n```");
                if let Some(lang) = self.detect_code_language(element) {
                    result.push_str(&lang);
                }
                result.push('\n');
            }
            "blockquote" => {
                result.push_str("\n> ");
            }
            "ul" => {
                result.push('\n');
            }
            "ol" => {
                result.push('\n');
            }
            "li" => {
                let indent = self.calculate_list_indent(tag_stack);
                if self.is_in_ordered_list(tag_stack) {
                    result.push_str(&format!("{}1. ", indent));
                } else {
                    result.push_str(&format!("{}- ", indent));
                }
            }
            "a" => {
                result.push('[');
            }
            "img" => {
                result.push_str("![");
                if let Some(alt) = element.attributes.get("alt") {
                    result.push_str(alt);
                }
                result.push_str("](");
                if let Some(src) = element.attributes.get("src") {
                    result.push_str(src);
                }
                if let Some(title) = element.attributes.get("title") {
                    result.push_str(&format!(" \"{}\"", title));
                }
                result.push(')');
                return Ok(()); // img is self-closing in markdown
            }
            "table" => {
                result.push('\n');
            }
            "hr" => {
                result.push_str("\n---\n");
                return Ok(()); // hr is self-closing
            }
            _ => {
                // Preserve unknown HTML if option is set
                if self.options.preserve_html_blocks {
                    result.push_str(&format!("<{}>", self.reconstruct_tag(element)));
                }
            }
        }
        
        tag_stack.push_front(element.clone());
        Ok(())
    }
    
    /// Process closing HTML tag
    fn process_closing_tag(
        &self,
        tag_name: &str,
        tag_stack: &mut VecDeque<HtmlElement>,
        result: &mut String,
    ) -> LMDResult<()> {
        // Find and remove the matching opening tag
        if let Some(pos) = tag_stack.iter().position(|e| e.tag_name == tag_name) {
            let element = tag_stack.remove(pos).unwrap();
            
            match element.tag_name.as_str() {
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                    result.push('\n');
                }
                "p" => {
                    result.push('\n');
                }
                "strong" | "b" => {
                    result.push_str("**");
                }
                "em" | "i" => {
                    result.push('*');
                }
                "code" => {
                    result.push('`');
                }
                "pre" => {
                    result.push_str("\n```\n");
                }
                "blockquote" => {
                    result.push('\n');
                }
                "ul" | "ol" => {
                    result.push('\n');
                }
                "li" => {
                    result.push('\n');
                }
                "a" => {
                    result.push_str("](");
                    if let Some(href) = element.attributes.get("href") {
                        result.push_str(href);
                    }
                    if let Some(title) = element.attributes.get("title") {
                        result.push_str(&format!(" \"{}\"", title));
                    }
                    result.push(')');
                }
                "table" => {
                    result.push('\n');
                }
                _ => {
                    if self.options.preserve_html_blocks {
                        result.push_str(&format!("</{}>", element.tag_name));
                    }
                }
            }
        }
        
        Ok(())
    }
    
    /// Process self-closing HTML tag
    fn process_self_closing_tag(&self, element: &HtmlElement, result: &mut String) -> LMDResult<()> {
        match element.tag_name.as_str() {
            "br" => {
                result.push_str("  \n");
            }
            "hr" => {
                result.push_str("\n---\n");
            }
            "img" => {
                result.push_str("![");
                if let Some(alt) = element.attributes.get("alt") {
                    result.push_str(alt);
                }
                result.push_str("](");
                if let Some(src) = element.attributes.get("src") {
                    result.push_str(src);
                }
                if let Some(title) = element.attributes.get("title") {
                    result.push_str(&format!(" \"{}\"", title));
                }
                result.push(')');
            }
            _ => {
                if self.options.preserve_html_blocks {
                    result.push_str(&format!("<{}/>", self.reconstruct_tag(element)));
                }
            }
        }
        
        Ok(())
    }
    
    /// Process text content with current context
    fn process_text_content(&self, text: &str, tag_stack: &VecDeque<HtmlElement>) -> String {
        let mut result = text.trim().to_string();
        
        // Handle text in blockquotes
        if self.is_in_blockquote(tag_stack) {
            result = result.replace('\n', "\n> ");
        }
        
        // Escape markdown special characters in regular text
        if !self.is_in_code_block(tag_stack) {
            result = self.escape_markdown_chars(&result);
        }
        
        result
    }
    
    /// Map cursor position from HTML to Markdown
    fn map_cursor_html_to_markdown(&self, _html: &str, html_cursor: usize, _markdown: &str) -> LMDResult<usize> {
        // Simplified cursor mapping - in a real implementation, 
        // this would track position changes during conversion
        Ok(html_cursor.min(_markdown.len()))
    }
    
    /// Postprocess Markdown to improve formatting
    fn postprocess_markdown(&self, markdown: &str) -> String {
        let mut result = markdown.to_string();
        
        // Clean up excessive whitespace
        result = result.replace("\n\n\n", "\n\n");
        
        // Ensure proper line endings
        result = result.trim().to_string();
        
        // Apply line length limits if specified
        if let Some(max_length) = self.options.max_line_length {
            result = self.wrap_lines(&result, max_length);
        }
        
        result
    }
    
    // Helper methods
    
    fn remove_html_comments(&self, html: &str) -> String {
        let mut result = String::new();
        let mut chars = html.chars().peekable();
        
        while let Some(ch) = chars.next() {
            if ch == '<' && chars.peek() == Some(&'!') {
                // Skip HTML comment
                let mut comment_depth = 0;
                while let Some(ch) = chars.next() {
                    if ch == '<' && chars.peek() == Some(&'!') {
                        comment_depth += 1;
                    } else if ch == '>' && comment_depth == 0 {
                        break;
                    } else if ch == '>' {
                        comment_depth -= 1;
                    }
                }
            } else {
                result.push(ch);
            }
        }
        
        result
    }
    
    fn remove_empty_elements(&self, html: &str) -> String {
        // Simple implementation - remove common empty elements
        html.replace("<p></p>", "")
            .replace("<span></span>", "")
            .replace("<div></div>", "")
    }
    
    fn detect_code_language(&self, element: &HtmlElement) -> Option<String> {
        if !self.options.detect_code_language {
            return None;
        }
        
        // Check for language in class attribute
        if let Some(class) = element.attributes.get("class") {
            if let Some(lang) = class.strip_prefix("language-") {
                return Some(lang.to_string());
            }
            if let Some(lang) = class.strip_prefix("lang-") {
                return Some(lang.to_string());
            }
        }
        
        None
    }
    
    fn calculate_list_indent(&self, tag_stack: &VecDeque<HtmlElement>) -> String {
        let depth = tag_stack.iter().filter(|e| e.tag_name == "ul" || e.tag_name == "ol").count();
        self.options.list_indent.repeat(depth.saturating_sub(1))
    }
    
    fn is_in_ordered_list(&self, tag_stack: &VecDeque<HtmlElement>) -> bool {
        tag_stack.iter().any(|e| e.tag_name == "ol")
    }
    
    fn is_in_blockquote(&self, tag_stack: &VecDeque<HtmlElement>) -> bool {
        tag_stack.iter().any(|e| e.tag_name == "blockquote")
    }
    
    fn is_in_code_block(&self, tag_stack: &VecDeque<HtmlElement>) -> bool {
        tag_stack.iter().any(|e| e.tag_name == "pre" || e.tag_name == "code")
    }
    
    fn escape_markdown_chars(&self, text: &str) -> String {
        text.replace('*', "\\*")
            .replace('_', "\\_")
            .replace('`', "\\`")
            .replace('#', "\\#")
            .replace('[', "\\[")
            .replace(']', "\\]")
            .replace('(', "\\(")
            .replace(')', "\\)")
    }
    
    fn reconstruct_tag(&self, element: &HtmlElement) -> String {
        let mut tag = element.tag_name.clone();
        
        for (key, value) in &element.attributes {
            tag.push_str(&format!(" {}=\"{}\"", key, value));
        }
        
        tag
    }
    
    fn wrap_lines(&self, text: &str, max_length: usize) -> String {
        let mut result = String::new();
        
        for line in text.lines() {
            if line.len() <= max_length {
                result.push_str(line);
                result.push('\n');
            } else {
                // Simple word wrapping
                let words: Vec<&str> = line.split_whitespace().collect();
                let mut current_line = String::new();
                
                for word in words {
                    if current_line.len() + word.len() + 1 <= max_length {
                        if !current_line.is_empty() {
                            current_line.push(' ');
                        }
                        current_line.push_str(word);
                    } else {
                        if !current_line.is_empty() {
                            result.push_str(&current_line);
                            result.push('\n');
                        }
                        current_line = word.to_string();
                    }
                }
                
                if !current_line.is_empty() {
                    result.push_str(&current_line);
                    result.push('\n');
                }
            }
        }
        
        result
    }
}

/// HTML element representation
#[derive(Debug, Clone)]
struct HtmlElement {
    tag_name: String,
    attributes: std::collections::HashMap<String, String>,
    self_closing: bool,
}

impl Default for HtmlToMarkdownConverter {
    fn default() -> Self {
        Self::new()
    }
}