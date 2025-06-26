use serde::{Deserialize, Serialize};

/// AST node representing a Markdown element
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AstNode {
    Document {
        children: Vec<AstNode>,
    },
    Heading {
        level: u8,
        children: Vec<AstNode>,
    },
    Paragraph {
        children: Vec<AstNode>,
    },
    Text {
        content: String,
    },
    Strong {
        children: Vec<AstNode>,
    },
    Emphasis {
        children: Vec<AstNode>,
    },
    Code {
        content: String,
    },
    CodeBlock {
        language: Option<String>,
        content: String,
    },
    Link {
        url: String,
        title: Option<String>,
        children: Vec<AstNode>,
    },
    Image {
        url: String,
        alt: String,
        title: Option<String>,
    },
    List {
        ordered: bool,
        tight: bool,
        start: Option<u32>,
        children: Vec<AstNode>,
    },
    ListItem {
        children: Vec<AstNode>,
    },
    BlockQuote {
        children: Vec<AstNode>,
    },
    ThematicBreak,
    LineBreak,
    SoftBreak,
    Table {
        alignments: Vec<TableAlignment>,
        children: Vec<AstNode>,
    },
    TableHead {
        children: Vec<AstNode>,
    },
    TableRow {
        children: Vec<AstNode>,
    },
    TableCell {
        children: Vec<AstNode>,
    },
    HtmlBlock {
        content: String,
    },
    HtmlInline {
        content: String,
    },
    FootnoteReference {
        name: String,
    },
    FootnoteDefinition {
        name: String,
        children: Vec<AstNode>,
    },
    TaskListMarker {
        checked: bool,
    },
    Strikethrough {
        children: Vec<AstNode>,
    },
    /// Inline math (LaTeX) - $...$
    InlineMath {
        content: String,
    },
    /// Display math (LaTeX) - $$...$$
    DisplayMath {
        content: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TableAlignment {
    None,
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NodeType {
    Block,
    Inline,
}

impl AstNode {
    /// Get the node type (block or inline)
    pub fn node_type(&self) -> NodeType {
        match self {
            Self::Document { .. }
            | Self::Heading { .. }
            | Self::Paragraph { .. }
            | Self::CodeBlock { .. }
            | Self::List { .. }
            | Self::ListItem { .. }
            | Self::BlockQuote { .. }
            | Self::ThematicBreak
            | Self::Table { .. }
            | Self::TableHead { .. }
            | Self::TableRow { .. }
            | Self::TableCell { .. }
            | Self::HtmlBlock { .. }
            | Self::FootnoteDefinition { .. } => NodeType::Block,

            Self::Text { .. }
            | Self::Strong { .. }
            | Self::Emphasis { .. }
            | Self::Code { .. }
            | Self::Link { .. }
            | Self::Image { .. }
            | Self::LineBreak
            | Self::SoftBreak
            | Self::HtmlInline { .. }
            | Self::FootnoteReference { .. }
            | Self::TaskListMarker { .. }
            | Self::Strikethrough { .. }
            | Self::InlineMath { .. } => NodeType::Inline,

            Self::DisplayMath { .. } => NodeType::Block,
        }
    }

    /// Get mutable reference to children if the node has any
    pub fn children_mut(&mut self) -> Option<&mut Vec<AstNode>> {
        match self {
            Self::Document { children }
            | Self::Heading { children, .. }
            | Self::Paragraph { children }
            | Self::Strong { children }
            | Self::Emphasis { children }
            | Self::Link { children, .. }
            | Self::List { children, .. }
            | Self::ListItem { children }
            | Self::BlockQuote { children }
            | Self::Table { children, .. }
            | Self::TableHead { children }
            | Self::TableRow { children }
            | Self::TableCell { children }
            | Self::FootnoteDefinition { children, .. }
            | Self::Strikethrough { children } => Some(children),

            Self::Text { .. }
            | Self::Code { .. }
            | Self::CodeBlock { .. }
            | Self::Image { .. }
            | Self::ThematicBreak
            | Self::LineBreak
            | Self::SoftBreak
            | Self::HtmlBlock { .. }
            | Self::HtmlInline { .. }
            | Self::FootnoteReference { .. }
            | Self::TaskListMarker { .. }
            | Self::InlineMath { .. }
            | Self::DisplayMath { .. } => None,
        }
    }

    /// Get immutable reference to children if the node has any
    pub fn children(&self) -> Option<&[AstNode]> {
        match self {
            Self::Document { children }
            | Self::Heading { children, .. }
            | Self::Paragraph { children }
            | Self::Strong { children }
            | Self::Emphasis { children }
            | Self::Link { children, .. }
            | Self::List { children, .. }
            | Self::ListItem { children }
            | Self::BlockQuote { children }
            | Self::Table { children, .. }
            | Self::TableHead { children }
            | Self::TableRow { children }
            | Self::TableCell { children }
            | Self::FootnoteDefinition { children, .. }
            | Self::Strikethrough { children } => Some(children),

            Self::Text { .. }
            | Self::Code { .. }
            | Self::CodeBlock { .. }
            | Self::Image { .. }
            | Self::ThematicBreak
            | Self::LineBreak
            | Self::SoftBreak
            | Self::HtmlBlock { .. }
            | Self::HtmlInline { .. }
            | Self::FootnoteReference { .. }
            | Self::TaskListMarker { .. }
            | Self::InlineMath { .. }
            | Self::DisplayMath { .. } => None,
        }
    }
}