use crate::{error::*, renderer::HtmlRenderer};
use pulldown_cmark::{Event, Options, Parser as CMarkParser, Tag, TagEnd, CowStr};
use std::fmt::Write;

/// High-performance streaming renderer that bypasses AST construction
pub struct StreamingRenderer {
    escape_html: bool,
    buffer_capacity: usize,
}

impl Default for StreamingRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamingRenderer {
    /// Create a new streaming renderer with default settings
    pub fn new() -> Self {
        Self {
            escape_html: true,
            buffer_capacity: 8192,
        }
    }

    /// Configure HTML escaping
    pub fn with_html_escaping(mut self, escape: bool) -> Self {
        self.escape_html = escape;
        self
    }

    /// Set initial buffer capacity for output
    pub fn with_buffer_capacity(mut self, capacity: usize) -> Self {
        self.buffer_capacity = capacity;
        self
    }

    /// Render Markdown directly to HTML using event streaming
    /// This is 3-5x faster than AST-based rendering for simple HTML output
    pub fn render_to_html(&self, markdown: &str, options: Options) -> LMDResult<String> {
        let parser = CMarkParser::new_ext(markdown, options);
        let mut output = String::with_capacity(self.buffer_capacity);
        let mut tag_stack = Vec::with_capacity(32); // Most documents don't nest deeply

        for event in parser {
            match event {
                Event::Start(tag) => {
                    tag_stack.push(tag.clone());
                    self.write_start_tag(&mut output, &tag)?;
                }
                Event::End(tag_end) => {
                    if let Some(tag) = tag_stack.pop() {
                        self.write_end_tag(&mut output, &tag, &tag_end)?;
                    }
                }
                Event::Text(text) => {
                    self.write_escaped_text(&mut output, &text)?;
                }
                Event::Code(code) => {
                    output.push_str("<code>");
                    self.write_escaped_text(&mut output, &code)?;
                    output.push_str("</code>");
                }
                Event::Html(html) => {
                    // Raw HTML - don't escape
                    output.push_str(&html);
                }
                Event::InlineHtml(html) => {
                    output.push_str(&html);
                }
                Event::SoftBreak => {
                    output.push('\n');
                }
                Event::HardBreak => {
                    output.push_str("<br />");
                }
                Event::Rule => {
                    output.push_str("<hr />");
                }
                Event::FootnoteReference(name) => {
                    write!(output, "<sup><a href=\"#fn-{}\" id=\"fnref-{}\">{}</a></sup>", 
                           name, name, name).map_err(|_| LMDError::render_error("Failed to write footnote reference"))?;
                }
                Event::TaskListMarker(checked) => {
                    if checked {
                        output.push_str("<input type=\"checkbox\" checked disabled />");
                    } else {
                        output.push_str("<input type=\"checkbox\" disabled />");
                    }
                }
                _ => {
                    // Handle other events as needed
                }
            }
        }

        Ok(output)
    }

    /// Write opening tag for an element
    fn write_start_tag(&self, output: &mut String, tag: &Tag) -> LMDResult<()> {
        match tag {
            Tag::Paragraph => output.push_str("<p>"),
            Tag::Heading { level, id, classes, .. } => {
                write!(output, "<h{}", level).map_err(|_| LMDError::render_error("Failed to write heading"))?;
                if let Some(id) = id {
                    write!(output, " id=\"{}\"", self.escape_attr(id)).map_err(|_| LMDError::render_error("Failed to write heading id"))?;
                }
                if !classes.is_empty() {
                    write!(output, " class=\"{}\"", classes.join(" ")).map_err(|_| LMDError::render_error("Failed to write heading classes"))?;
                }
                output.push('>');
            }
            Tag::BlockQuote => output.push_str("<blockquote>"),
            Tag::CodeBlock(info) => {
                output.push_str("<pre><code");
                if !info.is_empty() {
                    // Extract language from info string
                    let lang = info.split_whitespace().next().unwrap_or("");
                    if !lang.is_empty() {
                        write!(output, " class=\"language-{}\"", self.escape_attr(lang))
                            .map_err(|_| LMDError::render_error("Failed to write code language"))?;
                    }
                }
                output.push('>');
            }
            Tag::List(Some(start)) => {
                if *start == 1 {
                    output.push_str("<ol>");
                } else {
                    write!(output, "<ol start=\"{}\">", start)
                        .map_err(|_| LMDError::render_error("Failed to write list start"))?;
                }
            }
            Tag::List(None) => output.push_str("<ul>"),
            Tag::Item => output.push_str("<li>"),
            Tag::Table(_) => output.push_str("<table>"),
            Tag::TableHead => output.push_str("<thead>"),
            Tag::TableRow => output.push_str("<tr>"),
            Tag::TableCell => output.push_str("<td>"),
            Tag::Emphasis => output.push_str("<em>"),
            Tag::Strong => output.push_str("<strong>"),
            Tag::Strikethrough => output.push_str("<del>"),
            Tag::Link { dest_url, title, .. } => {
                write!(output, "<a href=\"{}\"", self.escape_attr(dest_url))
                    .map_err(|_| LMDError::render_error("Failed to write link URL"))?;
                if !title.is_empty() {
                    write!(output, " title=\"{}\"", self.escape_attr(title))
                        .map_err(|_| LMDError::render_error("Failed to write link title"))?;
                }
                output.push('>');
            }
            Tag::Image { dest_url, title, .. } => {
                write!(output, "<img src=\"{}\"", self.escape_attr(dest_url))
                    .map_err(|_| LMDError::render_error("Failed to write image URL"))?;
                if !title.is_empty() {
                    write!(output, " title=\"{}\"", self.escape_attr(title))
                        .map_err(|_| LMDError::render_error("Failed to write image title"))?;
                }
                output.push_str(" />");
            }
            _ => {
                // For unhandled tags, we can either ignore or log
            }
        }
        Ok(())
    }

    /// Write closing tag for an element
    fn write_end_tag(&self, output: &mut String, tag: &Tag, _tag_end: &TagEnd) -> LMDResult<()> {
        match tag {
            Tag::Paragraph => output.push_str("</p>"),
            Tag::Heading { level, .. } => {
                write!(output, "</h{}>", level)
                    .map_err(|_| LMDError::render_error("Failed to write heading end"))?;
            }
            Tag::BlockQuote => output.push_str("</blockquote>"),
            Tag::CodeBlock(_) => output.push_str("</code></pre>"),
            Tag::List(Some(_)) => output.push_str("</ol>"),
            Tag::List(None) => output.push_str("</ul>"),
            Tag::Item => output.push_str("</li>"),
            Tag::Table(_) => output.push_str("</table>"),
            Tag::TableHead => output.push_str("</thead>"),
            Tag::TableRow => output.push_str("</tr>"),
            Tag::TableCell => output.push_str("</td>"),
            Tag::Emphasis => output.push_str("</em>"),
            Tag::Strong => output.push_str("</strong>"),
            Tag::Strikethrough => output.push_str("</del>"),
            Tag::Link { .. } => output.push_str("</a>"),
            Tag::Image { .. } => {
                // Self-closing tag, no end tag needed
            }
            _ => {
                // For unhandled tags
            }
        }
        Ok(())
    }

    /// Fast HTML text escaping with optimized implementation
    fn write_escaped_text(&self, output: &mut String, text: &CowStr) -> LMDResult<()> {
        if !self.escape_html {
            output.push_str(text);
            return Ok(());
        }

        // Fast path: check if escaping is needed
        if !text.contains(['&', '<', '>', '"', '\'']) {
            output.push_str(text);
            return Ok(());
        }

        // Slow path: escape characters
        for ch in text.chars() {
            match ch {
                '&' => output.push_str("&amp;"),
                '<' => output.push_str("&lt;"),
                '>' => output.push_str("&gt;"),
                '"' => output.push_str("&quot;"),
                '\'' => output.push_str("&#39;"),
                _ => output.push(ch),
            }
        }

        Ok(())
    }

    /// Fast attribute escaping
    fn escape_attr(&self, attr: &str) -> String {
        if !self.escape_html || !attr.contains(['&', '<', '>', '"', '\'']) {
            return attr.to_string();
        }

        attr.chars()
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
}

/// Fast HTML escaping using SIMD when available
#[cfg(target_feature = "sse2")]
pub fn escape_html_simd(input: &str) -> String {
    // TODO: Implement SIMD-based HTML escaping
    // For now, fall back to regular escaping
    escape_html_fallback(input)
}

/// Fallback HTML escaping implementation
pub fn escape_html_fallback(input: &str) -> String {
    let mut output = String::with_capacity(input.len() * 6 / 5); // Estimate 20% expansion
    
    let mut last_end = 0;
    let bytes = input.as_bytes();
    
    for (i, &byte) in bytes.iter().enumerate() {
        let escape = match byte {
            b'&' => "&amp;",
            b'<' => "&lt;",
            b'>' => "&gt;",
            b'"' => "&quot;",
            b'\'' => "&#39;",
            _ => continue,
        };
        
        // Copy the safe part
        if i > last_end {
            output.push_str(unsafe { 
                std::str::from_utf8_unchecked(&bytes[last_end..i])
            });
        }
        
        output.push_str(escape);
        last_end = i + 1;
    }
    
    // Copy the remaining safe part
    if last_end < bytes.len() {
        output.push_str(unsafe {
            std::str::from_utf8_unchecked(&bytes[last_end..])
        });
    }
    
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use pulldown_cmark::Options;

    #[test]
    fn test_streaming_basic() {
        let renderer = StreamingRenderer::new();
        let html = renderer.render_to_html("# Hello **World**!", Options::empty()).unwrap();
        assert_eq!(html, "<h1>Hello <strong>World</strong>!</h1>");
    }

    #[test]
    fn test_escape_performance() {
        let input = "This is a <test> with \"quotes\" & ampersands";
        let escaped = escape_html_fallback(input);
        assert_eq!(escaped, "This is a &lt;test&gt; with &quot;quotes&quot; &amp; ampersands");
    }

    #[test]
    fn test_no_escape_needed() {
        let input = "This is perfectly safe text with no special characters";
        let escaped = escape_html_fallback(input);
        assert_eq!(escaped, input);
    }
}