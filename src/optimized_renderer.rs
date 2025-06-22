use crate::{ast::*, error::*};
use std::fmt::Write;

/// Optimized HTML renderer with performance improvements
pub struct OptimizedHtmlRenderer {
    escape_html: bool,
    buffer_capacity: usize,
}

impl Default for OptimizedHtmlRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl OptimizedHtmlRenderer {
    pub fn new() -> Self {
        Self {
            escape_html: true,
            buffer_capacity: 8192,
        }
    }

    pub fn with_html_escaping(mut self, escape: bool) -> Self {
        self.escape_html = escape;
        self
    }

    pub fn with_buffer_capacity(mut self, capacity: usize) -> Self {
        self.buffer_capacity = capacity;
        self
    }

    /// Render AST to HTML with optimizations
    pub fn render(&self, node: &AstNode) -> LMDResult<String> {
        let mut output = String::with_capacity(self.buffer_capacity);
        self.render_node(&mut output, node)?;
        Ok(output)
    }

    fn render_node(&self, output: &mut String, node: &AstNode) -> LMDResult<()> {
        match node {
            AstNode::Document { children } => {
                self.render_children(output, children)?;
            }

            AstNode::Heading { level, children } => {
                write!(output, "<h{}>", level)
                    .map_err(|_| LMDError::render_error("Failed to write heading start"))?;
                self.render_children(output, children)?;
                write!(output, "</h{}>", level)
                    .map_err(|_| LMDError::render_error("Failed to write heading end"))?;
            }

            AstNode::Paragraph { children } => {
                output.push_str("<p>");
                self.render_children(output, children)?;
                output.push_str("</p>");
            }

            AstNode::Text { content } => {
                self.write_escaped_text(output, content)?;
            }

            AstNode::Strong { children } => {
                output.push_str("<strong>");
                self.render_children(output, children)?;
                output.push_str("</strong>");
            }

            AstNode::Emphasis { children } => {
                output.push_str("<em>");
                self.render_children(output, children)?;
                output.push_str("</em>");
            }

            AstNode::Code { content } => {
                output.push_str("<code>");
                self.write_escaped_text(output, content)?;
                output.push_str("</code>");
            }

            AstNode::CodeBlock { language, content } => {
                output.push_str("<pre><code");
                if let Some(lang) = language {
                    if !lang.is_empty() {
                        write!(output, " class=\"language-{}\"", self.escape_attr(lang))
                            .map_err(|_| LMDError::render_error("Failed to write code language"))?;
                    }
                }
                output.push('>');
                self.write_escaped_text(output, content)?;
                output.push_str("</code></pre>");
            }

            AstNode::Link { url, title, children } => {
                write!(output, "<a href=\"{}\"", self.escape_attr(url))
                    .map_err(|_| LMDError::render_error("Failed to write link URL"))?;
                if let Some(title_text) = title {
                    write!(output, " title=\"{}\"", self.escape_attr(title_text))
                        .map_err(|_| LMDError::render_error("Failed to write link title"))?;
                }
                output.push('>');
                self.render_children(output, children)?;
                output.push_str("</a>");
            }

            AstNode::Image { url, alt, title } => {
                write!(output, "<img src=\"{}\" alt=\"{}\"", 
                       self.escape_attr(url), self.escape_attr(alt))
                    .map_err(|_| LMDError::render_error("Failed to write image"))?;
                if let Some(title_text) = title {
                    write!(output, " title=\"{}\"", self.escape_attr(title_text))
                        .map_err(|_| LMDError::render_error("Failed to write image title"))?;
                }
                output.push_str(" />");
            }

            AstNode::List { ordered, start, children, .. } => {
                if *ordered {
                    if let Some(start_num) = start {
                        if *start_num == 1 {
                            output.push_str("<ol>");
                        } else {
                            write!(output, "<ol start=\"{}\">", start_num)
                                .map_err(|_| LMDError::render_error("Failed to write list start"))?;
                        }
                    } else {
                        output.push_str("<ol>");
                    }
                } else {
                    output.push_str("<ul>");
                }
                
                self.render_children(output, children)?;
                
                if *ordered {
                    output.push_str("</ol>");
                } else {
                    output.push_str("</ul>");
                }
            }

            AstNode::ListItem { children } => {
                output.push_str("<li>");
                self.render_children(output, children)?;
                output.push_str("</li>");
            }

            AstNode::BlockQuote { children } => {
                output.push_str("<blockquote>");
                self.render_children(output, children)?;
                output.push_str("</blockquote>");
            }

            AstNode::ThematicBreak => {
                output.push_str("<hr />");
            }

            AstNode::LineBreak => {
                output.push_str("<br />");
            }

            AstNode::SoftBreak => {
                output.push('\n');
            }

            AstNode::Table { children, .. } => {
                output.push_str("<table>");
                self.render_children(output, children)?;
                output.push_str("</table>");
            }

            AstNode::TableHead { children } => {
                output.push_str("<thead>");
                self.render_children(output, children)?;
                output.push_str("</thead>");
            }

            AstNode::TableRow { children } => {
                output.push_str("<tr>");
                self.render_children(output, children)?;
                output.push_str("</tr>");
            }

            AstNode::TableCell { children } => {
                output.push_str("<td>");
                self.render_children(output, children)?;
                output.push_str("</td>");
            }

            AstNode::HtmlBlock { content } => {
                output.push_str(content);
            }

            AstNode::HtmlInline { content } => {
                output.push_str(content);
            }

            AstNode::FootnoteReference { name } => {
                output.push_str(&format!(
                    "<sup><a href=\"#fn-{}\" id=\"fnref-{}\">{}</a></sup>",
                    name, name, name
                ));
            }

            AstNode::FootnoteDefinition { name, children } => {
                output.push_str(&format!("<div id=\"fn-{}\" class=\"footnote\">", name));
                self.render_children(output, children)?;
                output.push_str(&format!("<a href=\"#fnref-{}\" class=\"footnote-backref\">↩</a></div>", name));
            }

            AstNode::TaskListMarker { checked } => {
                if *checked {
                    output.push_str("<input type=\"checkbox\" checked disabled />");
                } else {
                    output.push_str("<input type=\"checkbox\" disabled />");
                }
            }

            AstNode::Strikethrough { children } => {
                output.push_str("<del>");
                self.render_children(output, children)?;
                output.push_str("</del>");
            }
        }

        Ok(())
    }

    fn render_children(&self, output: &mut String, children: &[AstNode]) -> LMDResult<()> {
        for child in children {
            self.render_node(output, child)?;
        }
        Ok(())
    }

    /// Optimized HTML text escaping
    fn write_escaped_text(&self, output: &mut String, text: &str) -> LMDResult<()> {
        if !self.escape_html {
            output.push_str(text);
            return Ok(());
        }

        // Fast path: check if escaping is needed
        if !text.contains(['&', '<', '>', '"', '\'']) {
            output.push_str(text);
            return Ok(());
        }

        // Optimized escaping using byte iteration
        let bytes = text.as_bytes();
        let mut last_end = 0;

        for (i, &byte) in bytes.iter().enumerate() {
            let escape = match byte {
                b'&' => "&amp;",
                b'<' => "&lt;",
                b'>' => "&gt;",
                b'"' => "&quot;",
                b'\'' => "&#39;",
                _ => continue,
            };

            // Copy the safe part before this character
            if i > last_end {
                // Safety: We know this is valid UTF-8 because we're iterating by char boundaries
                // and the original string was valid UTF-8. The slice boundaries align with char boundaries.
                if let Ok(safe_str) = std::str::from_utf8(&bytes[last_end..i]) {
                    output.push_str(safe_str);
                } else {
                    // Fallback: use safe conversion which may be slightly slower
                    output.push_str(&text[last_end..i]);
                }
            }

            output.push_str(escape);
            last_end = i + 1;
        }

        // Copy any remaining safe part
        if last_end < bytes.len() {
            // Safety: Same as above - we know this is valid UTF-8
            if let Ok(safe_str) = std::str::from_utf8(&bytes[last_end..]) {
                output.push_str(safe_str);
            } else {
                // Fallback: use safe conversion
                output.push_str(&text[last_end..]);
            }
        }

        Ok(())
    }

    /// Fast attribute escaping
    fn escape_attr(&self, attr: &str) -> String {
        if !self.escape_html || !attr.contains(['&', '<', '>', '"', '\'']) {
            return attr.to_string();
        }

        // Use the same optimized approach as text escaping
        let mut output = String::with_capacity(attr.len() * 6 / 5);
        let bytes = attr.as_bytes();
        let mut last_end = 0;

        for (i, &byte) in bytes.iter().enumerate() {
            let escape = match byte {
                b'&' => "&amp;",
                b'<' => "&lt;",
                b'>' => "&gt;",
                b'"' => "&quot;",
                b'\'' => "&#39;",
                _ => continue,
            };

            if i > last_end {
                // Safety: Same as write_escaped_text - valid UTF-8 at char boundaries
                if let Ok(safe_str) = std::str::from_utf8(&bytes[last_end..i]) {
                    output.push_str(safe_str);
                } else {
                    output.push_str(&attr[last_end..i]);
                }
            }

            output.push_str(escape);
            last_end = i + 1;
        }

        if last_end < bytes.len() {
            // Safety: Same as above - valid UTF-8 guaranteed
            if let Ok(safe_str) = std::str::from_utf8(&bytes[last_end..]) {
                output.push_str(safe_str);
            } else {
                output.push_str(&attr[last_end..]);
            }
        }

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_optimized_rendering() {
        let renderer = OptimizedHtmlRenderer::new();
        
        let ast = AstNode::Document {
            children: vec![
                AstNode::Heading {
                    level: 1,
                    children: vec![AstNode::Text {
                        content: "Test".to_string(),
                    }],
                },
                AstNode::Paragraph {
                    children: vec![AstNode::Text {
                        content: "Hello <world>!".to_string(),
                    }],
                },
            ],
        };

        let html = renderer.render(&ast).unwrap();
        assert_eq!(html, "<h1>Test</h1><p>Hello &lt;world&gt;!</p>");
    }

    #[test]
    fn test_escape_optimization() {
        let renderer = OptimizedHtmlRenderer::new();
        let mut output = String::new();
        
        // Test fast path (no escaping needed)
        renderer.write_escaped_text(&mut output, "Hello world").unwrap();
        assert_eq!(output, "Hello world");
        
        output.clear();
        
        // Test slow path (escaping needed)
        renderer.write_escaped_text(&mut output, "Hello <world> & \"friends\"").unwrap();
        assert_eq!(output, "Hello &lt;world&gt; &amp; &quot;friends&quot;");
    }
}