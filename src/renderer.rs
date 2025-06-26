use crate::{ast::*, error::*, security, simd::SIMDTextProcessor, simd_enhanced::EnhancedSIMDProcessor};

pub mod custom;
pub mod plugins;

/// Trait for rendering AST nodes to different output formats
pub trait Renderer {
    fn render(&self, node: &AstNode) -> LMDResult<String>;
}

/// HTML renderer for AST nodes
pub struct HtmlRenderer {
    escape_html: bool,
    simd_processor: SIMDTextProcessor,
    enhanced_simd_processor: EnhancedSIMDProcessor,
    use_simd: bool,
    use_enhanced_simd: bool,
}

impl Default for HtmlRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl HtmlRenderer {
    pub fn new() -> Self {
        Self { 
            escape_html: true,
            simd_processor: SIMDTextProcessor::new(),
            enhanced_simd_processor: EnhancedSIMDProcessor::new(),
            use_simd: true,
            use_enhanced_simd: true,
        }
    }

    pub fn with_html_escaping(mut self, escape: bool) -> Self {
        self.escape_html = escape;
        self
    }
    
    /// SIMD最適化の有効/無効を設定
    pub fn with_simd(mut self, use_simd: bool) -> Self {
        self.use_simd = use_simd;
        if !use_simd {
            self.simd_processor = SIMDTextProcessor::with_fallback();
        }
        self
    }
    
    /// 拡張SIMD最適化の有効/無効を設定
    pub fn with_enhanced_simd(mut self, use_enhanced_simd: bool) -> Self {
        self.use_enhanced_simd = use_enhanced_simd;
        if !use_enhanced_simd {
            self.enhanced_simd_processor = EnhancedSIMDProcessor::with_fallback();
        }
        self
    }
    
    /// フォールバック実装を強制使用
    pub fn with_fallback() -> Self {
        Self {
            escape_html: true,
            simd_processor: SIMDTextProcessor::with_fallback(),
            enhanced_simd_processor: EnhancedSIMDProcessor::with_fallback(),
            use_simd: false,
            use_enhanced_simd: false,
        }
    }

    fn escape_html_text(&self, text: &str) -> String {
        if !self.escape_html {
            return text.to_string();
        }

        if self.use_enhanced_simd {
            // 拡張SIMD最適化版を使用（最高性能）
            self.enhanced_simd_processor.escape_html_fast(text)
        } else if self.use_simd {
            // 従来のSIMD最適化版を使用
            self.simd_processor.escape_html(text)
        } else {
            // フォールバック版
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
    }
    
    /// パフォーマンス統計を取得（拡張SIMD使用時のみ）
    pub fn get_simd_stats(&self) -> Option<String> {
        if self.use_enhanced_simd {
            Some(self.enhanced_simd_processor.stats().generate_report())
        } else {
            None
        }
    }

    fn escape_attr(&self, attr: &str) -> String {
        if !self.escape_html {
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

    fn render_children(&self, children: &[AstNode]) -> LMDResult<String> {
        children
            .iter()
            .map(|child| self.render(child))
            .collect::<Result<Vec<_>, _>>()
            .map(|parts| parts.join(""))
    }
}

impl Renderer for HtmlRenderer {
    fn render(&self, node: &AstNode) -> LMDResult<String> {
        match node {
            AstNode::Document { children } => self.render_children(children),

            AstNode::Heading { level, children } => {
                let content = self.render_children(children)?;
                Ok(format!("<h{level}>{content}</h{level}>"))
            }

            AstNode::Paragraph { children } => {
                let content = self.render_children(children)?;
                Ok(format!("<p>{content}</p>"))
            }

            AstNode::Text { content } => Ok(self.escape_html_text(content)),

            AstNode::Strong { children } => {
                let content = self.render_children(children)?;
                Ok(format!("<strong>{content}</strong>"))
            }

            AstNode::Emphasis { children } => {
                let content = self.render_children(children)?;
                Ok(format!("<em>{content}</em>"))
            }

            AstNode::Code { content } => {
                let escaped = self.escape_html_text(content);
                Ok(format!("<code>{escaped}</code>"))
            }

            AstNode::CodeBlock { language, content } => {
                let escaped = self.escape_html_text(content);
                if let Some(lang) = language {
                    let lang_attr = self.escape_attr(lang);
                    Ok(format!(
                        "<pre><code class=\"language-{lang_attr}\">{escaped}</code></pre>"
                    ))
                } else {
                    Ok(format!("<pre><code>{escaped}</code></pre>"))
                }
            }

            AstNode::Link { url, title, children } => {
                let content = self.render_children(children)?;
                let safe_url = security::sanitize_url_attribute(url);
                let url_attr = self.escape_attr(&safe_url);
                
                if let Some(title_text) = title {
                    let title_attr = self.escape_attr(title_text);
                    Ok(format!(
                        "<a href=\"{url_attr}\" title=\"{title_attr}\">{content}</a>"
                    ))
                } else {
                    Ok(format!("<a href=\"{url_attr}\">{content}</a>"))
                }
            }

            AstNode::Image { url, alt, title } => {
                let safe_url = security::sanitize_url_attribute(url);
                let url_attr = self.escape_attr(&safe_url);
                let alt_attr = self.escape_attr(alt);
                
                if let Some(title_text) = title {
                    let title_attr = self.escape_attr(title_text);
                    Ok(format!(
                        "<img src=\"{url_attr}\" alt=\"{alt_attr}\" title=\"{title_attr}\" />"
                    ))
                } else {
                    Ok(format!("<img src=\"{url_attr}\" alt=\"{alt_attr}\" />"))
                }
            }

            AstNode::List { ordered, start, children, .. } => {
                let content = self.render_children(children)?;
                if *ordered {
                    if let Some(start_num) = start {
                        Ok(format!("<ol start=\"{start_num}\">{content}</ol>"))
                    } else {
                        Ok(format!("<ol>{content}</ol>"))
                    }
                } else {
                    Ok(format!("<ul>{content}</ul>"))
                }
            }

            AstNode::ListItem { children } => {
                let content = self.render_children(children)?;
                Ok(format!("<li>{content}</li>"))
            }

            AstNode::BlockQuote { children } => {
                let content = self.render_children(children)?;
                Ok(format!("<blockquote>{content}</blockquote>"))
            }

            AstNode::ThematicBreak => Ok("<hr />".to_string()),

            AstNode::LineBreak => Ok("<br />".to_string()),

            AstNode::SoftBreak => Ok("\n".to_string()),

            AstNode::Table { children, .. } => {
                let content = self.render_children(children)?;
                Ok(format!("<table>{content}</table>"))
            }

            AstNode::TableHead { children } => {
                let content = self.render_children(children)?;
                Ok(format!("<thead>{content}</thead>"))
            }

            AstNode::TableRow { children } => {
                let content = self.render_children(children)?;
                Ok(format!("<tr>{content}</tr>"))
            }

            AstNode::TableCell { children } => {
                let content = self.render_children(children)?;
                Ok(format!("<td>{content}</td>"))
            }

            AstNode::HtmlBlock { content } => {
                if self.escape_html {
                    Ok(self.escape_html_text(content))
                } else {
                    Ok(content.clone())
                }
            }

            AstNode::HtmlInline { content } => {
                if self.escape_html {
                    Ok(self.escape_html_text(content))
                } else {
                    Ok(content.clone())
                }
            }

            AstNode::FootnoteReference { name } => {
                let name_attr = self.escape_attr(name);
                Ok(format!(
                    "<sup><a href=\"#fn-{}\" id=\"fnref-{}\">{}</a></sup>",
                    name_attr, name_attr, name_attr
                ))
            }

            AstNode::FootnoteDefinition { name, children } => {
                let name_attr = self.escape_attr(name);
                let content = self.render_children(children)?;
                Ok(format!(
                    "<div id=\"fn-{}\" class=\"footnote\">{}<a href=\"#fnref-{}\" class=\"footnote-backref\">↩</a></div>",
                    name_attr, content, name_attr
                ))
            }

            AstNode::TaskListMarker { checked } => {
                if *checked {
                    Ok("<input type=\"checkbox\" checked disabled />".to_string())
                } else {
                    Ok("<input type=\"checkbox\" disabled />".to_string())
                }
            }

            AstNode::Strikethrough { children } => {
                let content = self.render_children(children)?;
                Ok(format!("<del>{content}</del>"))
            }

            AstNode::InlineMath { content } => {
                let escaped = self.escape_html_text(content);
                Ok(format!("<span class=\"math inline\">{}</span>", escaped))
            }

            AstNode::DisplayMath { content } => {
                let escaped = self.escape_html_text(content);
                Ok(format!("<div class=\"math display\">{}</div>", escaped))
            }
        }
    }
}

/// JSON renderer for AST nodes
pub struct JsonRenderer {
    pretty: bool,
}

impl Default for JsonRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl JsonRenderer {
    pub fn new() -> Self {
        Self { pretty: false }
    }

    pub fn with_pretty_printing(mut self, pretty: bool) -> Self {
        self.pretty = pretty;
        self
    }
}

impl Renderer for JsonRenderer {
    fn render(&self, node: &AstNode) -> LMDResult<String> {
        if self.pretty {
            serde_json::to_string_pretty(node).map_err(LMDError::from)
        } else {
            serde_json::to_string(node).map_err(LMDError::from)
        }
    }
}