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

        for event in parser {
            match event {
                Event::Start(tag) => {
                    event_stack.push(tag);
                    match event_stack.last().unwrap() {
                        Tag::Heading { level, .. } => {
                            node_stack.push(AstNode::Heading {
                                level: *level as u8,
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
                        Tag::Link { dest_url, title, .. } => {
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
                                start: first_item_number,
                                children: Vec::new(),
                            });
                        }
                        Tag::Item => {
                            node_stack.push(AstNode::ListItem {
                                children: Vec::new(),
                            });
                        }
                        Tag::BlockQuote => {
                            node_stack.push(AstNode::BlockQuote {
                                children: Vec::new(),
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
                        _ => {}
                    }
                }
                Event::End(tag_end) => {
                    event_stack.pop();
                    
                    if let Some(node) = node_stack.pop() {
                        if node_stack.is_empty() {
                            // This is the root node, wrap it in a document
                            return Ok(AstNode::Document {
                                children: vec![node],
                            });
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
                        | TagEnd::Item | TagEnd::BlockQuote | TagEnd::Table 
                        | TagEnd::TableHead | TagEnd::TableRow | TagEnd::TableCell => {
                            // Already handled above
                        }
                        _ => {}
                    }
                }
                Event::Text(text) => {
                    let text_node = AstNode::Text {
                        content: text.to_string(),
                    };
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(text_node);
                        }
                    } else {
                        node_stack.push(text_node);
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
                        node_stack.push(code_node);
                    }
                }
                Event::Rule => {
                    let hr_node = AstNode::ThematicBreak;
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(hr_node);
                        }
                    } else {
                        node_stack.push(hr_node);
                    }
                }
                Event::SoftBreak => {
                    let break_node = AstNode::SoftBreak;
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(break_node);
                        }
                    } else {
                        node_stack.push(break_node);
                    }
                }
                Event::HardBreak => {
                    let break_node = AstNode::LineBreak;
                    
                    if let Some(parent) = node_stack.last_mut() {
                        if let Some(children) = parent.children_mut() {
                            children.push(break_node);
                        }
                    } else {
                        node_stack.push(break_node);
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
                        node_stack.push(html_node);
                    }
                }
                Event::FootnoteReference(_) => {
                    // TODO: Implement footnote support
                }
                Event::TaskListMarker(_) => {
                    // TODO: Implement task list support
                }
                Event::InlineMath(_) | Event::DisplayMath(_) => {
                    // TODO: Implement math support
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
                        node_stack.push(html_node);
                    }
                }
            }
        }

        // If we have remaining nodes, wrap them in a document
        if !node_stack.is_empty() {
            Ok(AstNode::Document {
                children: node_stack,
            })
        } else {
            Ok(AstNode::Document {
                children: Vec::new(),
            })
        }
    }
}