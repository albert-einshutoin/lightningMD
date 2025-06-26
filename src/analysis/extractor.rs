use crate::ast::AstNode;
use crate::analysis::*;

/// Content extractor for document analysis
pub struct ContentExtractor;

impl ContentExtractor {
    pub fn new() -> Self {
        Self
    }
    
    /// Extract all content elements from AST
    pub fn extract_content(&self, ast: &AstNode) -> ExtractedContent {
        let mut content = ExtractedContent::default();
        self.extract_from_node(ast, &mut content, 0);
        content
    }
    
    fn extract_from_node(&self, node: &AstNode, content: &mut ExtractedContent, depth: usize) {
        match node {
            AstNode::Heading { level, children } => {
                let text = self.extract_text_from_children(children);
                let anchor = self.generate_anchor(&text);
                let word_count = text.split_whitespace().count();
                
                content.headings.push(HeadingInfo {
                    level: *level,
                    text,
                    anchor,
                    word_count,
                    child_count: 0, // Will be calculated later
                });
                
                for child in children {
                    self.extract_from_node(child, content, depth + 1);
                }
            }
            AstNode::Link { url, children, title } => {
                let text = self.extract_text_from_children(children);
                let link_info = self.analyze_link(url, &text, title.as_deref());
                content.links.push(link_info);
                
                for child in children {
                    self.extract_from_node(child, content, depth + 1);
                }
            }
            AstNode::Image { url, alt, title } => {
                content.images.push(ImageInfo {
                    src: url.clone(),
                    alt: alt.clone(),
                    title: title.clone(),
                    format: self.extract_image_format(url),
                    is_external: self.is_external_url(url),
                    has_alt_text: !alt.is_empty(),
                });
            }
            AstNode::CodeBlock { language, content: code } => {
                content.code_blocks.push(CodeBlockInfo {
                    language: language.clone(),
                    line_count: code.lines().count(),
                    char_count: code.len(),
                    is_inline: false,
                });
            }
            AstNode::Code { content: code } => {
                content.code_blocks.push(CodeBlockInfo {
                    language: None,
                    line_count: 1,
                    char_count: code.len(),
                    is_inline: true,
                });
            }
            AstNode::Table { children, .. } => {
                let table_info = self.analyze_table(children);
                content.tables.push(table_info);
                
                for child in children {
                    self.extract_from_node(child, content, depth + 1);
                }
            }
            AstNode::BlockQuote { children } => {
                let text = self.extract_text_from_children(children);
                content.quotes.push(QuoteInfo {
                    text: text.clone(),
                    word_count: text.split_whitespace().count(),
                    nesting_level: depth as u8,
                });
                
                for child in children {
                    self.extract_from_node(child, content, depth + 1);
                }
            }
            AstNode::List { children, ordered, .. } => {
                let is_task_list = children.iter().any(|child| {
                    if let AstNode::ListItem { children } = child {
                        children.iter().any(|item| {
                            if let AstNode::Paragraph { children } = item {
                                children.iter().any(|p| {
                                    if let AstNode::Text { content } = p {
                                        content.trim_start().starts_with("[ ]") || content.trim_start().starts_with("[x]")
                                    } else {
                                        false
                                    }
                                })
                            } else {
                                false
                            }
                        })
                    } else {
                        false
                    }
                });
                
                content.lists.push(ListInfo {
                    list_type: if is_task_list {
                        ListType::Task
                    } else if *ordered {
                        ListType::Ordered
                    } else {
                        ListType::Unordered
                    },
                    item_count: children.len(),
                    nesting_level: depth as u8,
                    is_task_list,
                });
                
                for child in children {
                    self.extract_from_node(child, content, depth + 1);
                }
            }
            _ => {
                // Recursively process children for other node types
                match node {
                    AstNode::Document { children } |
                    AstNode::Paragraph { children } |
                    AstNode::Strong { children } |
                    AstNode::Emphasis { children } |
                    AstNode::ListItem { children } |
                    AstNode::TableHead { children } |
                    AstNode::TableRow { children } |
                    AstNode::TableCell { children } => {
                        for child in children {
                            self.extract_from_node(child, content, depth + 1);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    
    fn extract_text_from_children(&self, children: &[AstNode]) -> String {
        children.iter()
            .map(|child| self.extract_text_from_node(child))
            .collect::<Vec<_>>()
            .join("")
    }
    
    fn extract_text_from_node(&self, node: &AstNode) -> String {
        match node {
            AstNode::Text { content } => content.clone(),
            AstNode::Code { content } => content.clone(),
            _ => {
                match node {
                    AstNode::Strong { children } |
                    AstNode::Emphasis { children } |
                    AstNode::Link { children, .. } => {
                        self.extract_text_from_children(children)
                    }
                    _ => String::new()
                }
            }
        }
    }
    
    fn generate_anchor(&self, text: &str) -> String {
        text.to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-")
    }
    
    fn analyze_link(&self, url: &str, text: &str, title: Option<&str>) -> LinkInfo {
        let link_type = if url.starts_with("mailto:") {
            LinkType::Email
        } else if url.starts_with("tel:") {
            LinkType::Phone
        } else if url.starts_with('#') {
            LinkType::Anchor
        } else if url.starts_with("http://") || url.starts_with("https://") {
            LinkType::External
        } else if url.contains('.') && (url.ends_with(".pdf") || url.ends_with(".doc") || url.ends_with(".zip")) {
            LinkType::File
        } else {
            LinkType::Internal
        };
        
        LinkInfo {
            url: url.to_string(),
            text: text.to_string(),
            title: title.map(|s| s.to_string()),
            link_type,
            domain: self.extract_domain(url),
            is_external: self.is_external_url(url),
        }
    }
    
    fn is_external_url(&self, url: &str) -> bool {
        url.starts_with("http://") || url.starts_with("https://")
    }
    
    fn extract_domain(&self, url: &str) -> Option<String> {
        if let Some(start) = url.find("://") {
            let after_protocol = &url[start + 3..];
            if let Some(end) = after_protocol.find('/') {
                Some(after_protocol[..end].to_string())
            } else {
                Some(after_protocol.to_string())
            }
        } else {
            None
        }
    }
    
    fn extract_image_format(&self, url: &str) -> Option<String> {
        if let Some(ext_start) = url.rfind('.') {
            let ext = &url[ext_start + 1..];
            if let Some(query_start) = ext.find('?') {
                Some(ext[..query_start].to_lowercase())
            } else {
                Some(ext.to_lowercase())
            }
        } else {
            None
        }
    }
    
    fn analyze_table(&self, children: &[AstNode]) -> TableInfo {
        let mut row_count = 0;
        let mut column_count = 0;
        let mut has_header = false;
        let mut alignment_info = Vec::new();
        
        for child in children {
            match child {
                AstNode::TableHead { children } => {
                    has_header = true;
                    row_count += 1;
                    column_count = children.len();
                    // TODO: Extract alignment information from table head
                    alignment_info = vec!["left".to_string(); column_count];
                }
                AstNode::TableRow { children } => {
                    row_count += 1;
                    if column_count == 0 {
                        column_count = children.len();
                    }
                }
                _ => {}
            }
        }
        
        TableInfo {
            column_count,
            row_count,
            has_header,
            alignment_info,
        }
    }
}

impl Default for ContentExtractor {
    fn default() -> Self {
        Self::new()
    }
}