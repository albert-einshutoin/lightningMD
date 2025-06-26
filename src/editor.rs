use crate::{ast::AstNode, error::LMDResult};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Editor integration module for WYSIWYG and bidirectional conversion
pub mod converter;
pub mod wysiwyg;
pub mod diff;
pub mod sync;

pub use converter::*;
pub use wysiwyg::*;
pub use diff::*;
pub use sync::*;

/// HTML to Markdown converter
pub struct HtmlToMarkdownConverter {
    options: ConversionOptions,
}

/// Options for HTML to Markdown conversion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionOptions {
    /// Preserve original formatting where possible
    pub preserve_formatting: bool,
    
    /// Convert HTML tables to Markdown tables
    pub convert_tables: bool,
    
    /// Convert HTML links to Markdown links
    pub convert_links: bool,
    
    /// Convert HTML images to Markdown images
    pub convert_images: bool,
    
    /// Preserve HTML blocks that can't be converted
    pub preserve_html_blocks: bool,
    
    /// Maximum line length for wrapping
    pub max_line_length: Option<usize>,
    
    /// Indentation style for lists
    pub list_indent: String,
    
    /// Convert code blocks with language detection
    pub detect_code_language: bool,
    
    /// Preserve custom attributes as HTML
    pub preserve_attributes: bool,
}

/// Bidirectional editing session
#[derive(Debug, Clone)]
pub struct EditingSession {
    /// Original markdown content
    pub original_markdown: String,
    
    /// Current markdown content
    pub current_markdown: String,
    
    /// Current HTML content
    pub current_html: String,
    
    /// Session ID for tracking
    pub session_id: String,
    
    /// Cursor position in markdown
    pub markdown_cursor: Option<usize>,
    
    /// Cursor position in HTML
    pub html_cursor: Option<usize>,
    
    /// Change history
    pub change_history: Vec<EditChange>,
    
    /// Conflict resolution mode
    pub conflict_mode: ConflictResolution,
}

/// Individual edit change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditChange {
    /// Change type
    pub change_type: ChangeType,
    
    /// Source of the change (markdown or html)
    pub source: EditSource,
    
    /// Start position
    pub start: usize,
    
    /// End position
    pub end: usize,
    
    /// Old content
    pub old_content: String,
    
    /// New content
    pub new_content: String,
    
    /// Timestamp
    pub timestamp: u64,
    
    /// Change ID
    pub id: String,
}

/// Type of edit change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ChangeType {
    Insert,
    Delete,
    Replace,
    Move,
    Format,
}

/// Source of edit change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EditSource {
    Markdown,
    Html,
    Wysiwyg,
}

/// Conflict resolution strategy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictResolution {
    /// Markdown takes precedence
    MarkdownWins,
    
    /// HTML takes precedence
    HtmlWins,
    
    /// Manual resolution required
    Manual,
    
    /// Attempt automatic merge
    AutoMerge,
}

/// Synchronization result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResult {
    /// Synchronized markdown content
    pub markdown: String,
    
    /// Synchronized HTML content
    pub html: String,
    
    /// Whether conflicts were detected
    pub has_conflicts: bool,
    
    /// List of conflicts if any
    pub conflicts: Vec<SyncConflict>,
    
    /// Applied changes
    pub applied_changes: Vec<EditChange>,
    
    /// Cursor position after sync
    pub cursor_position: Option<CursorPosition>,
}

/// Synchronization conflict
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConflict {
    /// Conflict type
    pub conflict_type: ConflictType,
    
    /// Position in markdown
    pub markdown_range: (usize, usize),
    
    /// Position in HTML
    pub html_range: (usize, usize),
    
    /// Markdown version
    pub markdown_version: String,
    
    /// HTML version
    pub html_version: String,
    
    /// Suggested resolution
    pub suggested_resolution: String,
}

/// Type of synchronization conflict
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictType {
    /// Content mismatch
    ContentMismatch,
    
    /// Structure mismatch
    StructureMismatch,
    
    /// Formatting conflict
    FormattingConflict,
    
    /// Unsupported HTML element
    UnsupportedElement,
}

/// Cursor position in both formats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorPosition {
    /// Position in markdown
    pub markdown_pos: usize,
    
    /// Position in HTML
    pub html_pos: usize,
    
    /// Line number in markdown
    pub markdown_line: usize,
    
    /// Column number in markdown
    pub markdown_column: usize,
}

/// WYSIWYG editing capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WysiwygCapabilities {
    /// Supported formatting options
    pub formatting: Vec<FormatOption>,
    
    /// Supported block types
    pub block_types: Vec<BlockType>,
    
    /// Supported list types
    pub list_types: Vec<ListType>,
    
    /// Table editing support
    pub table_support: TableSupport,
    
    /// Image handling capabilities
    pub image_support: ImageSupport,
    
    /// Link editing capabilities
    pub link_support: LinkSupport,
    
    /// Code block support
    pub code_support: CodeSupport,
}

/// Formatting option
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FormatOption {
    Bold,
    Italic,
    Strikethrough,
    Code,
    Underline,
    Highlight,
    Subscript,
    Superscript,
}

/// Block type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BlockType {
    Paragraph,
    Heading(u8),
    Blockquote,
    CodeBlock,
    List,
    Table,
    HorizontalRule,
    HtmlBlock,
}

/// List type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ListType {
    Unordered,
    Ordered,
    Task,
}

/// Table editing support
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableSupport {
    pub can_add_rows: bool,
    pub can_add_columns: bool,
    pub can_delete_rows: bool,
    pub can_delete_columns: bool,
    pub can_merge_cells: bool,
    pub can_set_alignment: bool,
    pub can_sort: bool,
}

/// Image handling support
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageSupport {
    pub can_upload: bool,
    pub can_resize: bool,
    pub can_set_alt_text: bool,
    pub can_set_title: bool,
    pub supported_formats: Vec<String>,
    pub max_file_size: Option<usize>,
}

/// Link editing support
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkSupport {
    pub can_edit_url: bool,
    pub can_edit_text: bool,
    pub can_set_title: bool,
    pub can_set_target: bool,
    pub auto_link_detection: bool,
    pub link_validation: bool,
}

/// Code block support
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeSupport {
    pub syntax_highlighting: bool,
    pub language_detection: bool,
    pub supported_languages: Vec<String>,
    pub can_edit_language: bool,
    pub line_numbers: bool,
    pub code_folding: bool,
}

impl Default for ConversionOptions {
    fn default() -> Self {
        Self {
            preserve_formatting: true,
            convert_tables: true,
            convert_links: true,
            convert_images: true,
            preserve_html_blocks: true,
            max_line_length: Some(80),
            list_indent: "  ".to_string(),
            detect_code_language: true,
            preserve_attributes: false,
        }
    }
}

impl Default for WysiwygCapabilities {
    fn default() -> Self {
        Self {
            formatting: vec![
                FormatOption::Bold,
                FormatOption::Italic,
                FormatOption::Strikethrough,
                FormatOption::Code,
            ],
            block_types: vec![
                BlockType::Paragraph,
                BlockType::Heading(1),
                BlockType::Heading(2),
                BlockType::Heading(3),
                BlockType::Heading(4),
                BlockType::Heading(5),
                BlockType::Heading(6),
                BlockType::Blockquote,
                BlockType::CodeBlock,
                BlockType::List,
                BlockType::Table,
                BlockType::HorizontalRule,
            ],
            list_types: vec![
                ListType::Unordered,
                ListType::Ordered,
                ListType::Task,
            ],
            table_support: TableSupport {
                can_add_rows: true,
                can_add_columns: true,
                can_delete_rows: true,
                can_delete_columns: true,
                can_merge_cells: false,
                can_set_alignment: true,
                can_sort: false,
            },
            image_support: ImageSupport {
                can_upload: true,
                can_resize: false,
                can_set_alt_text: true,
                can_set_title: true,
                supported_formats: vec!["jpg".to_string(), "png".to_string(), "gif".to_string(), "webp".to_string()],
                max_file_size: Some(5 * 1024 * 1024), // 5MB
            },
            link_support: LinkSupport {
                can_edit_url: true,
                can_edit_text: true,
                can_set_title: true,
                can_set_target: false,
                auto_link_detection: true,
                link_validation: true,
            },
            code_support: CodeSupport {
                syntax_highlighting: true,
                language_detection: true,
                supported_languages: vec![
                    "javascript".to_string(), "typescript".to_string(), "rust".to_string(),
                    "python".to_string(), "java".to_string(), "c".to_string(), "cpp".to_string(),
                    "html".to_string(), "css".to_string(), "json".to_string(), "yaml".to_string(),
                    "markdown".to_string(), "bash".to_string(), "shell".to_string(),
                ],
                can_edit_language: true,
                line_numbers: true,
                code_folding: false,
            },
        }
    }
}