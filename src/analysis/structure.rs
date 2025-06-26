use crate::analysis::*;
use std::collections::HashMap;

/// Document structure analyzer
pub struct StructureAnalyzer;

impl StructureAnalyzer {
    pub fn new() -> Self {
        Self
    }
    
    /// Analyze document structure from extracted content
    pub fn analyze_structure(&self, content: &ExtractedContent) -> DocumentStructure {
        let heading_hierarchy = self.build_heading_hierarchy(&content.headings);
        let max_heading_depth = content.headings.iter()
            .map(|h| h.level)
            .max()
            .unwrap_or(0);
        let sections = self.generate_sections(&content.headings);
        let table_of_contents = self.generate_toc(&heading_hierarchy);
        
        DocumentStructure {
            heading_hierarchy,
            max_heading_depth,
            sections,
            table_of_contents,
        }
    }
    
    /// Build hierarchical heading structure
    pub fn build_heading_hierarchy(&self, headings: &[HeadingInfo]) -> Vec<HeadingNode> {
        if headings.is_empty() {
            return Vec::new();
        }
        
        let mut root_nodes = Vec::new();
        let mut stack: Vec<HeadingNode> = Vec::new();
        
        for heading in headings {
            let mut heading_info = heading.clone();
            
            // Calculate child count
            heading_info.child_count = self.count_child_headings(headings, heading);
            
            let node = HeadingNode {
                heading: heading_info,
                children: Vec::new(),
            };
            
            // Find the appropriate parent level
            while let Some(last) = stack.last() {
                if last.heading.level < node.heading.level {
                    break;
                }
                if let Some(completed_node) = stack.pop() {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(completed_node);
                    } else {
                        root_nodes.push(completed_node);
                    }
                }
            }
            
            stack.push(node);
        }
        
        // Push remaining nodes to root
        while let Some(node) = stack.pop() {
            if let Some(parent) = stack.last_mut() {
                parent.children.push(node);
            } else {
                root_nodes.push(node);
            }
        }
        
        root_nodes
    }
    
    /// Generate table of contents from heading hierarchy
    pub fn generate_toc(&self, hierarchy: &[HeadingNode]) -> Vec<TocEntry> {
        let mut toc = Vec::new();
        self.collect_toc_entries(hierarchy, &mut toc, None);
        toc
    }
    
    fn collect_toc_entries(&self, nodes: &[HeadingNode], toc: &mut Vec<TocEntry>, page_number: Option<u32>) {
        for node in nodes {
            toc.push(TocEntry {
                level: node.heading.level,
                text: node.heading.text.clone(),
                anchor: node.heading.anchor.clone(),
                page_number,
            });
            
            // Recursively add children
            self.collect_toc_entries(&node.children, toc, page_number);
        }
    }
    
    /// Generate document sections
    pub fn generate_sections(&self, headings: &[HeadingInfo]) -> Vec<Section> {
        let mut sections = Vec::new();
        
        for (i, heading) in headings.iter().enumerate() {
            let subsection_count = if i + 1 < headings.len() {
                self.count_subsections(headings, i)
            } else {
                0
            };
            
            sections.push(Section {
                heading: Some(heading.clone()),
                content_length: heading.word_count * 5, // Rough estimate of character count
                subsection_count,
            });
        }
        
        // Add introduction section if document doesn't start with heading
        if !headings.is_empty() {
            sections.insert(0, Section {
                heading: None,
                content_length: 100, // Placeholder for introduction
                subsection_count: 0,
            });
        }
        
        sections
    }
    
    fn count_child_headings(&self, all_headings: &[HeadingInfo], parent: &HeadingInfo) -> usize {
        let parent_index = all_headings.iter().position(|h| {
            h.text == parent.text && h.level == parent.level && h.anchor == parent.anchor
        });
        
        if let Some(start_idx) = parent_index {
            let mut count = 0;
            
            for heading in &all_headings[start_idx + 1..] {
                if heading.level <= parent.level {
                    break; // Reached same or higher level, stop counting
                }
                if heading.level == parent.level + 1 {
                    count += 1;
                }
            }
            
            count
        } else {
            0
        }
    }
    
    fn count_subsections(&self, headings: &[HeadingInfo], current_index: usize) -> usize {
        let current_level = headings[current_index].level;
        let mut count = 0;
        
        for heading in &headings[current_index + 1..] {
            if heading.level <= current_level {
                break; // Reached same or higher level
            }
            if heading.level == current_level + 1 {
                count += 1;
            }
        }
        
        count
    }
}

impl Default for StructureAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

/// Document insights generator
pub struct InsightsGenerator;

impl InsightsGenerator {
    pub fn new() -> Self {
        Self
    }
    
    /// Generate comprehensive document insights
    pub fn generate_insights(&self, content: &ExtractedContent, source: &str) -> DocumentInsights {
        let language_distribution = self.analyze_code_languages(content);
        let link_domains = self.analyze_link_domains(content);
        let image_formats = self.analyze_image_formats(content);
        
        let writing_style = self.analyze_writing_style(content, source);
        let accessibility_score = self.calculate_accessibility_score(content);
        let seo_recommendations = self.generate_seo_recommendations(content);
        
        DocumentInsights {
            language_distribution,
            link_domains,
            image_formats,
            writing_style,
            accessibility_score,
            seo_recommendations,
        }
    }
    
    fn analyze_code_languages(&self, content: &ExtractedContent) -> HashMap<String, usize> {
        let mut distribution = HashMap::new();
        
        for code_block in &content.code_blocks {
            if !code_block.is_inline {
                if let Some(lang) = &code_block.language {
                    *distribution.entry(lang.clone()).or_insert(0) += 1;
                } else {
                    *distribution.entry("unknown".to_string()).or_insert(0) += 1;
                }
            }
        }
        
        distribution
    }
    
    fn analyze_link_domains(&self, content: &ExtractedContent) -> HashMap<String, usize> {
        let mut domains = HashMap::new();
        
        for link in &content.links {
            if let Some(domain) = &link.domain {
                *domains.entry(domain.clone()).or_insert(0) += 1;
            } else if link.link_type == LinkType::Internal {
                *domains.entry("internal".to_string()).or_insert(0) += 1;
            } else if link.link_type == LinkType::Anchor {
                *domains.entry("anchor".to_string()).or_insert(0) += 1;
            }
        }
        
        domains
    }
    
    fn analyze_image_formats(&self, content: &ExtractedContent) -> HashMap<String, usize> {
        let mut formats = HashMap::new();
        
        for image in &content.images {
            if let Some(format) = &image.format {
                *formats.entry(format.clone()).or_insert(0) += 1;
            } else {
                *formats.entry("unknown".to_string()).or_insert(0) += 1;
            }
        }
        
        formats
    }
    
    fn analyze_writing_style(&self, content: &ExtractedContent, source: &str) -> WritingStyle {
        let sentences = self.extract_sentences(source);
        let paragraphs: Vec<&str> = source.split("\n\n").filter(|p| !p.trim().is_empty()).collect();
        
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
            .filter(|s| !s.is_empty() && s.len() > 5)
            .collect()
    }
    
    fn calculate_content_balance(&self, content: &ExtractedContent, source: &str) -> ContentBalance {
        let total_chars = source.len() as f32;
        
        let code_chars: usize = content.code_blocks.iter().map(|c| c.char_count).sum();
        let media_chars = content.images.len() * 50;
        let list_chars = content.lists.iter().map(|l| l.item_count * 20).sum::<usize>();
        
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
    
    fn calculate_accessibility_score(&self, content: &ExtractedContent) -> f32 {
        let mut score = 10.0;
        
        // Deduct for images without alt text
        let images_without_alt = content.images.iter().filter(|img| !img.has_alt_text).count();
        score -= (images_without_alt as f32 * 0.5).min(2.0);
        
        // Deduct for poor heading hierarchy
        if self.has_heading_issues(&content.headings) {
            score -= 1.0;
        }
        
        // Deduct for generic link text
        let generic_links = content.links.iter().filter(|link| {
            let text = link.text.to_lowercase();
            text == "click here" || text == "read more" || text == "here" || text.len() < 3
        }).count();
        score -= (generic_links as f32 * 0.3).min(1.5);
        
        // Deduct for tables without headers
        let tables_without_headers = content.tables.iter().filter(|t| !t.has_header).count();
        score -= (tables_without_headers as f32 * 0.5).min(1.0);
        
        score.max(0.0)
    }
    
    fn has_heading_issues(&self, headings: &[HeadingInfo]) -> bool {
        if headings.is_empty() {
            return false;
        }
        
        let mut prev_level = 0;
        for heading in headings {
            if prev_level > 0 && heading.level > prev_level + 1 {
                return true;
            }
            prev_level = heading.level;
        }
        
        false
    }
    
    fn generate_seo_recommendations(&self, content: &ExtractedContent) -> Vec<String> {
        let mut recommendations = Vec::new();
        
        // Check for H1 headings
        let h1_count = content.headings.iter().filter(|h| h.level == 1).count();
        if h1_count == 0 {
            recommendations.push("Add an H1 heading for better SEO".to_string());
        } else if h1_count > 1 {
            recommendations.push("Use only one H1 heading per page".to_string());
        }
        
        // Check for meta description equivalent (first paragraph)
        if content.headings.is_empty() {
            recommendations.push("Add headings to improve content structure".to_string());
        }
        
        // Check for alt text on images
        let images_without_alt = content.images.iter().filter(|img| !img.has_alt_text).count();
        if images_without_alt > 0 {
            recommendations.push("Add alt text to images for better SEO".to_string());
        }
        
        // Check for internal links
        let internal_links = content.links.iter().filter(|l| l.link_type == LinkType::Internal).count();
        if internal_links == 0 && content.links.len() > 2 {
            recommendations.push("Consider adding internal links to improve site structure".to_string());
        }
        
        recommendations
    }
}

impl Default for InsightsGenerator {
    fn default() -> Self {
        Self::new()
    }
}