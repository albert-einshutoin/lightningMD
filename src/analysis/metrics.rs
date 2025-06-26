use crate::ast::AstNode;
use crate::analysis::*;
use std::collections::HashMap;

/// Document metrics calculator
pub struct MetricsCalculator;

impl MetricsCalculator {
    pub fn new() -> Self {
        Self
    }
    
    /// Calculate comprehensive document metrics
    pub fn calculate_metrics(&self, ast: &AstNode, source: &str) -> DocumentMetrics {
        let mut metrics = DocumentMetrics::default();
        
        // Basic text metrics from source
        metrics.char_count = source.chars().count();
        metrics.word_count = source.split_whitespace().count();
        metrics.line_count = source.lines().count();
        
        // Calculate AST-based metrics
        self.traverse_for_metrics(ast, &mut metrics);
        
        // Calculate reading time (average 250 words per minute)
        metrics.reading_time_minutes = ((metrics.word_count as f32) / 250.0).ceil() as u32;
        
        // Calculate complexity score
        metrics.complexity_score = self.calculate_complexity(&metrics);
        
        metrics
    }
    
    fn traverse_for_metrics(&self, node: &AstNode, metrics: &mut DocumentMetrics) {
        match node {
            AstNode::Paragraph { children } => {
                metrics.paragraph_count += 1;
                for child in children {
                    self.traverse_for_metrics(child, metrics);
                }
            }
            AstNode::Heading { children, .. } => {
                metrics.heading_count += 1;
                for child in children {
                    self.traverse_for_metrics(child, metrics);
                }
            }
            AstNode::Link { children, .. } => {
                metrics.link_count += 1;
                for child in children {
                    self.traverse_for_metrics(child, metrics);
                }
            }
            AstNode::Image { .. } => {
                metrics.image_count += 1;
            }
            AstNode::CodeBlock { .. } => {
                metrics.code_block_count += 1;
            }
            AstNode::List { children, .. } => {
                metrics.list_count += 1;
                for child in children {
                    self.traverse_for_metrics(child, metrics);
                }
            }
            AstNode::Table { children, .. } => {
                metrics.table_count += 1;
                for child in children {
                    self.traverse_for_metrics(child, metrics);
                }
            }
            _ => {
                // Recursively process children for other node types
                match node {
                    AstNode::Document { children } |
                    AstNode::Strong { children } |
                    AstNode::Emphasis { children } |
                    AstNode::ListItem { children } |
                    AstNode::BlockQuote { children } |
                    AstNode::TableHead { children } |
                    AstNode::TableRow { children } |
                    AstNode::TableCell { children } => {
                        for child in children {
                            self.traverse_for_metrics(child, metrics);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    
    fn calculate_complexity(&self, metrics: &DocumentMetrics) -> f32 {
        let mut complexity = 0.0;
        
        // Base complexity from content elements
        complexity += metrics.heading_count as f32 * 0.5;
        complexity += metrics.list_count as f32 * 0.3;
        complexity += metrics.table_count as f32 * 1.0;
        complexity += metrics.code_block_count as f32 * 0.8;
        complexity += metrics.link_count as f32 * 0.2;
        complexity += metrics.image_count as f32 * 0.4;
        
        // Adjust for document length
        let length_factor = (metrics.word_count as f32 / 1000.0).min(3.0);
        complexity *= 1.0 + length_factor * 0.2;
        
        // Normalize to 0-10 scale
        (complexity / 10.0).min(10.0)
    }
}

impl Default for MetricsCalculator {
    fn default() -> Self {
        Self::new()
    }
}

/// Writing style analyzer
pub struct WritingStyleAnalyzer;

impl WritingStyleAnalyzer {
    pub fn new() -> Self {
        Self
    }
    
    /// Analyze writing style from content and source
    pub fn analyze_style(&self, content: &ExtractedContent, source: &str) -> WritingStyle {
        let sentences = self.extract_sentences(source);
        let paragraphs = source.split("\n\n").collect::<Vec<_>>();
        
        let avg_sentence_length = if sentences.is_empty() {
            0.0
        } else {
            sentences.iter().map(|s| s.split_whitespace().count()).sum::<usize>() as f32 / sentences.len() as f32
        };
        
        let avg_paragraph_length = if paragraphs.is_empty() {
            0.0
        } else {
            paragraphs.iter().map(|p| p.split_whitespace().count()).sum::<usize>() as f32 / paragraphs.len() as f32
        };
        
        let mut heading_distribution = [0; 6];
        for heading in &content.headings {
            if heading.level >= 1 && heading.level <= 6 {
                heading_distribution[(heading.level - 1) as usize] += 1;
            }
        }
        
        let content_balance = self.calculate_content_balance(content, source);
        
        WritingStyle {
            avg_sentence_length,
            avg_paragraph_length,
            heading_distribution,
            content_balance,
        }
    }
    
    fn extract_sentences(&self, text: &str) -> Vec<String> {
        text.split(|c| c == '.' || c == '!' || c == '?')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s.len() > 5) // Filter out very short fragments
            .collect()
    }
    
    fn calculate_content_balance(&self, content: &ExtractedContent, source: &str) -> ContentBalance {
        let total_chars = source.len() as f32;
        
        // Estimate character counts for different content types
        let code_chars: usize = content.code_blocks.iter().map(|c| c.char_count).sum();
        let media_chars = content.images.len() * 50; // Rough estimate for image markdown
        let list_chars = content.lists.iter().map(|l| l.item_count * 20).sum::<usize>(); // Rough estimate
        
        let code_percentage = (code_chars as f32 / total_chars) * 100.0;
        let media_percentage = (media_chars as f32 / total_chars) * 100.0;
        let list_percentage = (list_chars as f32 / total_chars) * 100.0;
        let text_percentage = 100.0 - code_percentage - media_percentage - list_percentage;
        
        ContentBalance {
            text_percentage: text_percentage.max(0.0),
            code_percentage,
            media_percentage,
            list_percentage,
        }
    }
}

impl Default for WritingStyleAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

/// Accessibility analyzer for document content
pub struct AccessibilityAnalyzer;

impl AccessibilityAnalyzer {
    pub fn new() -> Self {
        Self
    }
    
    /// Calculate accessibility score (0-10)
    pub fn calculate_accessibility_score(&self, content: &ExtractedContent) -> f32 {
        let mut score = 10.0;
        let mut deductions = 0.0;
        
        // Check images without alt text
        let images_without_alt = content.images.iter().filter(|img| !img.has_alt_text).count();
        if images_without_alt > 0 {
            deductions += (images_without_alt as f32 * 0.5).min(2.0);
        }
        
        // Check heading hierarchy
        if self.has_heading_hierarchy_issues(&content.headings) {
            deductions += 1.0;
        }
        
        // Check for descriptive link text
        let generic_links = content.links.iter().filter(|link| {
            let text_lower = link.text.to_lowercase();
            text_lower == "click here" || text_lower == "read more" || text_lower == "here" || text_lower.len() < 3
        }).count();
        
        if generic_links > 0 {
            deductions += (generic_links as f32 * 0.3).min(1.5);
        }
        
        // Check for table headers
        let tables_without_headers = content.tables.iter().filter(|table| !table.has_header).count();
        if tables_without_headers > 0 {
            deductions += (tables_without_headers as f32 * 0.5).min(1.0);
        }
        
        (score - deductions).max(0.0)
    }
    
    /// Generate accessibility recommendations
    pub fn generate_recommendations(&self, content: &ExtractedContent) -> Vec<String> {
        let mut recommendations = Vec::new();
        
        // Image alt text recommendations
        let images_without_alt = content.images.iter().filter(|img| !img.has_alt_text).count();
        if images_without_alt > 0 {
            recommendations.push(format!("Add descriptive alt text to {} image(s)", images_without_alt));
        }
        
        // Heading hierarchy recommendations
        if self.has_heading_hierarchy_issues(&content.headings) {
            recommendations.push("Ensure proper heading hierarchy (don't skip heading levels)".to_string());
        }
        
        // Link text recommendations
        let generic_links = content.links.iter().filter(|link| {
            let text_lower = link.text.to_lowercase();
            text_lower == "click here" || text_lower == "read more" || text_lower == "here"
        }).count();
        
        if generic_links > 0 {
            recommendations.push("Use descriptive link text instead of generic phrases like 'click here'".to_string());
        }
        
        // Table header recommendations
        let tables_without_headers = content.tables.iter().filter(|table| !table.has_header).count();
        if tables_without_headers > 0 {
            recommendations.push("Add header rows to tables for better screen reader support".to_string());
        }
        
        recommendations
    }
    
    fn has_heading_hierarchy_issues(&self, headings: &[HeadingInfo]) -> bool {
        if headings.is_empty() {
            return false;
        }
        
        let mut prev_level = 0;
        for heading in headings {
            if prev_level > 0 && heading.level > prev_level + 1 {
                return true; // Skipped a level
            }
            prev_level = heading.level;
        }
        
        false
    }
}

impl Default for AccessibilityAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}