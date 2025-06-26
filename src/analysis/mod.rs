pub mod extractor;
pub mod metrics;
pub mod structure;

use crate::{ast::AstNode, error::LMDResult};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

pub use extractor::*;
pub use metrics::*;
pub use structure::*;

use extractor::ContentExtractor;
use metrics::{MetricsCalculator, WritingStyleAnalyzer, AccessibilityAnalyzer};
use structure::{StructureAnalyzer, InsightsGenerator};

/// Comprehensive document analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentAnalysis {
    /// Basic document metrics
    pub metrics: DocumentMetrics,
    
    /// Structural information
    pub structure: DocumentStructure,
    
    /// Extracted content elements
    pub content: ExtractedContent,
    
    /// Metadata and insights
    pub insights: DocumentInsights,
}

/// Basic document metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentMetrics {
    pub char_count: usize,
    pub word_count: usize,
    pub line_count: usize,
    pub paragraph_count: usize,
    pub heading_count: usize,
    pub link_count: usize,
    pub image_count: usize,
    pub code_block_count: usize,
    pub list_count: usize,
    pub table_count: usize,
    pub reading_time_minutes: u32,
    pub complexity_score: f32,
}

/// Document structure information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentStructure {
    pub heading_hierarchy: Vec<HeadingNode>,
    pub max_heading_depth: u8,
    pub sections: Vec<Section>,
    pub table_of_contents: Vec<TocEntry>,
}

/// Extracted content elements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedContent {
    pub headings: Vec<HeadingInfo>,
    pub links: Vec<LinkInfo>,
    pub images: Vec<ImageInfo>,
    pub code_blocks: Vec<CodeBlockInfo>,
    pub tables: Vec<TableInfo>,
    pub quotes: Vec<QuoteInfo>,
    pub lists: Vec<ListInfo>,
}

/// Document insights and analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentInsights {
    pub language_distribution: HashMap<String, usize>, // Code language usage
    pub link_domains: HashMap<String, usize>,
    pub image_formats: HashMap<String, usize>,
    pub writing_style: WritingStyle,
    pub accessibility_score: f32,
    pub seo_recommendations: Vec<String>,
}

/// Writing style analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WritingStyle {
    pub avg_sentence_length: f32,
    pub avg_paragraph_length: f32,
    pub heading_distribution: [usize; 6], // H1-H6 counts
    pub content_balance: ContentBalance,
}

/// Content balance analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentBalance {
    pub text_percentage: f32,
    pub code_percentage: f32,
    pub media_percentage: f32,
    pub list_percentage: f32,
}

/// Heading information with position and structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeadingInfo {
    pub level: u8,
    pub text: String,
    pub anchor: String,
    pub word_count: usize,
    pub child_count: usize, // Number of child headings
}

/// Link information with analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkInfo {
    pub url: String,
    pub text: String,
    pub title: Option<String>,
    pub link_type: LinkType,
    pub domain: Option<String>,
    pub is_external: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LinkType {
    External,
    Internal,
    Anchor,
    Email,
    Phone,
    File,
}

/// Image information with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageInfo {
    pub src: String,
    pub alt: String,
    pub title: Option<String>,
    pub format: Option<String>,
    pub is_external: bool,
    pub has_alt_text: bool,
}

/// Code block information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeBlockInfo {
    pub language: Option<String>,
    pub line_count: usize,
    pub char_count: usize,
    pub is_inline: bool,
}

/// Table information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableInfo {
    pub column_count: usize,
    pub row_count: usize,
    pub has_header: bool,
    pub alignment_info: Vec<String>,
}

/// Quote/blockquote information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteInfo {
    pub text: String,
    pub word_count: usize,
    pub nesting_level: u8,
}

/// List information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListInfo {
    pub list_type: ListType,
    pub item_count: usize,
    pub nesting_level: u8,
    pub is_task_list: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ListType {
    Ordered,
    Unordered,
    Task,
}

/// Hierarchical heading structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeadingNode {
    pub heading: HeadingInfo,
    pub children: Vec<HeadingNode>,
}

/// Document section
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Section {
    pub heading: Option<HeadingInfo>,
    pub content_length: usize,
    pub subsection_count: usize,
}

/// Table of contents entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TocEntry {
    pub level: u8,
    pub text: String,
    pub anchor: String,
    pub page_number: Option<u32>, // For PDF-like output
}

/// Main document analyzer
pub struct DocumentAnalyzer {
    options: AnalysisOptions,
}

#[derive(Debug, Clone)]
pub struct AnalysisOptions {
    pub include_metrics: bool,
    pub include_structure: bool,
    pub include_content: bool,
    pub include_insights: bool,
    pub generate_anchors: bool,
    pub estimate_reading_time: bool,
    pub analyze_accessibility: bool,
}

impl Default for AnalysisOptions {
    fn default() -> Self {
        Self {
            include_metrics: true,
            include_structure: true,
            include_content: true,
            include_insights: true,
            generate_anchors: true,
            estimate_reading_time: true,
            analyze_accessibility: true,
        }
    }
}

impl DocumentAnalyzer {
    pub fn new() -> Self {
        Self {
            options: AnalysisOptions::default(),
        }
    }
    
    pub fn with_options(options: AnalysisOptions) -> Self {
        Self { options }
    }
    
    /// Perform comprehensive document analysis
    pub fn analyze(&self, ast: &AstNode, source: &str) -> LMDResult<DocumentAnalysis> {
        let mut metrics = DocumentMetrics::default();
        let mut structure = DocumentStructure::default();
        let mut content = ExtractedContent::default();
        let mut insights = DocumentInsights::default();
        
        // Extract content using dedicated extractor
        if self.options.include_content {
            let extractor = ContentExtractor::new();
            content = extractor.extract_content(ast);
        }
        
        // Calculate metrics using dedicated calculator
        if self.options.include_metrics {
            let calculator = MetricsCalculator::new();
            metrics = calculator.calculate_metrics(ast, source);
        }
        
        // Analyze structure using dedicated analyzer
        if self.options.include_structure {
            let analyzer = StructureAnalyzer::new();
            structure = analyzer.analyze_structure(&content);
        }
        
        // Generate insights using dedicated generator
        if self.options.include_insights {
            let generator = InsightsGenerator::new();
            insights = generator.generate_insights(&content, source);
        }
        
        Ok(DocumentAnalysis {
            metrics,
            structure,
            content,
            insights,
        })
    }
    
}

impl Default for DocumentAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

// Default implementations for complex types
impl Default for DocumentMetrics {
    fn default() -> Self {
        Self {
            char_count: 0,
            word_count: 0,
            line_count: 0,
            paragraph_count: 0,
            heading_count: 0,
            link_count: 0,
            image_count: 0,
            code_block_count: 0,
            list_count: 0,
            table_count: 0,
            reading_time_minutes: 0,
            complexity_score: 0.0,
        }
    }
}

impl Default for DocumentStructure {
    fn default() -> Self {
        Self {
            heading_hierarchy: Vec::new(),
            max_heading_depth: 0,
            sections: Vec::new(),
            table_of_contents: Vec::new(),
        }
    }
}

impl Default for ExtractedContent {
    fn default() -> Self {
        Self {
            headings: Vec::new(),
            links: Vec::new(),
            images: Vec::new(),
            code_blocks: Vec::new(),
            tables: Vec::new(),
            quotes: Vec::new(),
            lists: Vec::new(),
        }
    }
}

impl Default for DocumentInsights {
    fn default() -> Self {
        Self {
            language_distribution: HashMap::new(),
            link_domains: HashMap::new(),
            image_formats: HashMap::new(),
            writing_style: WritingStyle {
                avg_sentence_length: 0.0,
                avg_paragraph_length: 0.0,
                heading_distribution: [0; 6],
                content_balance: ContentBalance {
                    text_percentage: 0.0,
                    code_percentage: 0.0,
                    media_percentage: 0.0,
                    list_percentage: 0.0,
                },
            },
            accessibility_score: 0.0,
            seo_recommendations: Vec::new(),
        }
    }
}