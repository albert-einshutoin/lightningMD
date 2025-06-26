use crate::{ast::*, error::*};
use pulldown_cmark::{Event, Options, Parser as CMarkParser, Tag, TagEnd};

/// Markdown parser using pulldown-cmark
pub struct Parser {
    options: Options,
}

impl Default for Parser {
    fn default() -> Self {
        Self::new()
    }
}

impl Parser {
    /// Create a new parser with default options
    pub fn new() -> Self {
        let mut options = Options::empty();
        options.insert(Options::ENABLE_TABLES);
        options.insert(Options::ENABLE_FOOTNOTES);
        options.insert(Options::ENABLE_STRIKETHROUGH);
        options.insert(Options::ENABLE_TASKLISTS);
        options.insert(Options::ENABLE_SMART_PUNCTUATION);
        options.insert(Options::ENABLE_MATH);

        Self { options }
    }

    /// Get the current parser options
    pub fn options(&self) -> Options {
        self.options
    }

    /// Create a new parser with custom options
    pub fn with_options(options: Options) -> Self {
        Self { options }
    }

    /// Parse Markdown text into an AST
    pub fn parse(&self, markdown: &str) -> LMDResult<AstNode> {
        let parser = CMarkParser::new_ext(markdown, self.options);
        let mut event_stack = Vec::new();
        let mut node_stack = Vec::new();
        let mut document_children = Vec::new();

        for event in parser {
            match event {
                Event::Start(tag) => {
                    event_stack.push(tag.clone());
                    match &tag {
                        Tag::Heading { level, id: _, classes: _, attrs: _ } => {
                            let level_num = match level {
                                pulldown_cmark::HeadingLevel::H1 => 1,
                                pulldown_cmark::HeadingLevel::H2 => 2,
                                pulldown_cmark::HeadingLevel::H3 => 3,
                                pulldown_cmark::HeadingLevel::H4 => 4,
                                pulldown_cmark::HeadingLevel::H5 => 5,
                                pulldown_cmark::HeadingLevel::H6 => 6,
                            };
                            node_stack.push(AstNode::Heading {
                                level: level_num,
                                children: Vec::new(),
                            });
                        }
                        Tag::Paragraph => {
                            node_stack.push(AstNode::Paragraph {
                                children: Vec::new(),
                            });
                        }
                        Tag::Strong => {
                            node_stack.push(AstNode::Strong {
                                children: Vec::new(),
                            });
                        }
                        Tag::Emphasis => {
                            node_stack.push(AstNode::Emphasis {
                                children: Vec::new(),
                            });
                        }
                        Tag::Link { link_type: _, dest_url, title, id: _ } => {
                            node_stack.push(AstNode::Link {
                                url: dest_url.to_string(),
                                title: if title.is_empty() {
                                    None
                                } else {
                                    Some(title.to_string())
                                },
                                children: Vec::new(),
                            });
                        }
                        Tag::List(first_item_number) => {
                            let ordered = first_item_number.is_some();
                            node_stack.push(AstNode::List {
                                ordered,
                                tight: true, // Will be determined later
                                start: first_item_number.map(|n| n as u32),
                                children: Vec::new(),
                            });
                        }
                        Tag::Item => {
                            node_stack.push(AstNode::ListItem {
                                children: Vec::new(),
                            });
                        }
                        Tag::BlockQuote(_) => {
                            node_stack.push(AstNode::BlockQuote {
                                children: Vec::new(),
                            });
                        }
                        Tag::CodeBlock(info) => {
                            let language = match info {
                                pulldown_cmark::CodeBlockKind::Fenced(info_str) => {
                                    let parts: Vec<&str> = info_str.split_whitespace().collect();
                                    parts.first().map(|s| s.to_string())
                                }
                                pulldown_cmark::CodeBlockKind::Indented => None,
                            };
                            
                            node_stack.push(AstNode::CodeBlock {
                                language,
                                content: String::new(), // Will be filled by text events
                            });
                        }
                        Tag::Table(alignments) => {
                            let table_alignments = alignments
                                .iter()
                                .map(|a| match a {
                                    pulldown_cmark::Alignment::None => TableAlignment::None,
                                    pulldown_cmark::Alignment::Left => TableAlignment::Left,
                                    pulldown_cmark::Alignment::Center => TableAlignment::Center,
                                    pulldown_cmark::Alignment::Right => TableAlignment::Right,
                                })
                                .collect();
                            
                            node_stack.push(AstNode::Table {
                                alignments: table_alignments,
                                children: Vec::new(),
                            });
                        }
                        Tag::TableHead => {
                            node_stack.push(AstNode::TableHead {
                                children: Vec::new(),
                            });
                        }
                        Tag::TableRow => {
                            node_stack.push(AstNode::TableRow {
                                children: Vec::new(),
                            });
                        }
                        Tag::TableCell => {
                            node_stack.push(AstNode::TableCell {
                                children: Vec::new(),
                            });
                        }
                        Tag::Image { link_type: _, dest_url, title, id: _ } => {
                            // Images are self-closing in Markdown, but we need to collect alt text
                            // from the content between the start and end tags
                            node_stack.push(AstNode::Image {
                                url: dest_url.to_string(),
                                alt: String::new(), // Will be filled by text events
                                title: if title.is_empty() {
                                    None
                                } else {
                                    Some(title.to_string())
                                },
                            });
                        }
                        Tag::Strikethrough => {
                            node_stack.push(AstNode::Strikethrough {
                                children: Vec::new(),
                            });
                        }
                        _ => {}
                    }
                }
                Event::End(tag_end) => {
                    event_stack.pop();
                    
                    if let Some(node) = node_stack.pop() {
                        if node_stack.is_empty() {
                            // This is a top-level node, add it to document children
                            document_children.push(node);
                        } else {
                            // Add this node to its parent
                            if let Some(parent) = node_stack.last_mut() {
                                if let Some(children) = parent.children_mut() {
                                    children.push(node);
                                }
                            }
                        }
                    }

                    match tag_end {
                        TagEnd::Heading(_) | TagEnd::Paragraph | TagEnd::Strong 
                        | TagEnd::Emphasis | TagEnd::Link | TagEnd::List(_) 
                        | TagEnd::Item | TagEnd::BlockQuote(_) | TagEnd::CodeBlock 
                        | TagEnd::Table | TagEnd::TableHead | TagEnd::TableRow | TagEnd::TableCell
                        | TagEnd::Image | TagEnd::Strikethrough => {
                            // Already handled above
                        }
                        _ => {}
                    }
                }
                Event::Text(text) => {
                    if let Some(parent) = node_stack.last_mut() {
                        match parent {
                            AstNode::CodeBlock { content, .. } => {
                                // For code blocks, append text directly to content
                                content.push_str(&text);
                            }
                            AstNode::Image { alt, .. } => {
                                // For images, append text to alt attribute
                                alt.push_str(&text);
                            }
                            _ => {
                                // For other nodes, create a text node child
                                let text_node = AstNode::Text {
                                    content: text.to_string(),
                                };
                                if let Some(children) = parent.children_mut() {
                                    children.push(text_node);
                                }
                            }
                        }
                    } else {
                        // Top-level text
                        let text_node = AstNode::Text {
                            content: text.to_string(),
                        };
                        document_children.push(text_node);
                    }
                }
                Event::Code(code) => {
                    let code_node = AstNode::Code {
                        content: code.to_string(),
                    };
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(code_node);
                        }
                    } else {
                        document_children.push(code_node);
                    }
                }
                Event::Rule => {
                    let hr_node = AstNode::ThematicBreak;
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(hr_node);
                        }
                    } else {
                        document_children.push(hr_node);
                    }
                }
                Event::SoftBreak => {
                    let break_node = AstNode::SoftBreak;
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(break_node);
                        }
                    } else {
                        document_children.push(break_node);
                    }
                }
                Event::HardBreak => {
                    let break_node = AstNode::LineBreak;
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(break_node);
                        }
                    } else {
                        document_children.push(break_node);
                    }
                }
                Event::Html(html) => {
                    let html_node = if event_stack.is_empty() {
                        AstNode::HtmlBlock {
                            content: html.to_string(),
                        }
                    } else {
                        AstNode::HtmlInline {
                            content: html.to_string(),
                        }
                    };
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(html_node);
                        }
                    } else {
                        document_children.push(html_node);
                    }
                }
                Event::FootnoteReference(name) => {
                    let footnote_node = AstNode::FootnoteReference {
                        name: name.to_string(),
                    };
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(footnote_node);
                        }
                    } else {
                        document_children.push(footnote_node);
                    }
                }
                Event::TaskListMarker(checked) => {
                    let task_node = AstNode::TaskListMarker {
                        checked,
                    };
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(task_node);
                        }
                    } else {
                        document_children.push(task_node);
                    }
                }
                Event::InlineMath(math) => {
                    // Inline math support: $...$
                    let math_node = AstNode::InlineMath {
                        content: math.into(),
                    };
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(math_node);
                        }
                    } else {
                        document_children.push(math_node);
                    }
                }
                Event::DisplayMath(math) => {
                    // Display math support: $$...$$
                    let math_node = AstNode::DisplayMath {
                        content: math.into(),
                    };
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(math_node);
                        }
                    } else {
                        document_children.push(math_node);
                    }
                }
                Event::InlineHtml(html) => {
                    let html_node = AstNode::HtmlInline {
                        content: html.to_string(),
                    };
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(html_node);
                        }
                    } else {
                        document_children.push(html_node);
                    }
                }
            }
        }

        // Validate that no unclosed elements remain
        if !node_stack.is_empty() {
            // Log remaining unclosed elements for debugging
            eprintln!("Warning: {} unclosed elements detected during parsing", node_stack.len());
            for (i, node) in node_stack.iter().enumerate() {
                match node {
                    AstNode::Heading { level, .. } => eprintln!("  {}: Unclosed heading level {}", i, level),
                    AstNode::Paragraph { .. } => eprintln!("  {}: Unclosed paragraph", i),
                    AstNode::List { .. } => eprintln!("  {}: Unclosed list", i),
                    AstNode::BlockQuote { .. } => eprintln!("  {}: Unclosed blockquote", i),
                    _ => eprintln!("  {}: Unclosed element {:?}", i, std::mem::discriminant(node)),
                }
            }
            
            // For robustness, add them to document but consider it a parsing warning
            document_children.extend(node_stack);
        }
        
        Ok(AstNode::Document {
            children: document_children,
        })
    }
}