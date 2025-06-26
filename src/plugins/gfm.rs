use crate::{ast::AstNode, error::LMDResult, plugin::Plugin};
use std::collections::HashMap;
use regex::Regex;

/// GitHub Flavored Markdown auto-link plugin
pub struct AutoLinkPlugin {
    url_regex: Regex,
    email_regex: Regex,
}

impl Default for AutoLinkPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl AutoLinkPlugin {
    pub fn new() -> Self {
        // Simple URL regex - in production, use a more robust one
        let url_regex = Regex::new(r"https?://[^\s<>\"]+").unwrap();
        let email_regex = Regex::new(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Z|a-z]{2,}\b").unwrap();
        
        Self {
            url_regex,
            email_regex,
        }
    }
    
    fn process_text_node(&self, text: &str) -> Vec<AstNode> {
        let mut nodes = Vec::new();
        let mut last_end = 0;
        
        // Find all URLs in the text
        for mat in self.url_regex.find_iter(text) {
            // Add text before the URL
            if mat.start() > last_end {
                nodes.push(AstNode::Text {
                    content: text[last_end..mat.start()].to_string(),
                });
            }
            
            // Add the URL as a link
            nodes.push(AstNode::Link {
                url: mat.as_str().to_string(),
                title: None,
                children: vec![AstNode::Text {
                    content: mat.as_str().to_string(),
                }],
            });
            
            last_end = mat.end();
        }
        
        // Add remaining text
        if last_end < text.len() {
            let remaining = &text[last_end..];
            
            // Check for email addresses in remaining text
            let mut email_nodes = self.process_emails(remaining);
            if email_nodes.len() == 1 {
                // If only one node (no emails found), it's just text
                if let AstNode::Text { .. } = &email_nodes[0] {
                    nodes.extend(email_nodes);
                } else {
                    nodes.extend(email_nodes);
                }
            } else {
                nodes.extend(email_nodes);
            }
        }
        
        // If no URLs or emails found, return original text
        if nodes.is_empty() {
            nodes.push(AstNode::Text {
                content: text.to_string(),
            });
        }
        
        nodes
    }
    
    fn process_emails(&self, text: &str) -> Vec<AstNode> {
        let mut nodes = Vec::new();
        let mut last_end = 0;
        
        for mat in self.email_regex.find_iter(text) {
            // Add text before the email
            if mat.start() > last_end {
                nodes.push(AstNode::Text {
                    content: text[last_end..mat.start()].to_string(),
                });
            }
            
            // Add the email as a mailto link
            nodes.push(AstNode::Link {
                url: format!("mailto:{}", mat.as_str()),
                title: None,
                children: vec![AstNode::Text {
                    content: mat.as_str().to_string(),
                }],
            });
            
            last_end = mat.end();
        }
        
        // Add remaining text
        if last_end < text.len() {
            nodes.push(AstNode::Text {
                content: text[last_end..].to_string(),
            });
        }
        
        // If no emails found, return original text
        if nodes.is_empty() {
            nodes.push(AstNode::Text {
                content: text.to_string(),
            });
        }
        
        nodes
    }
}

impl Plugin for AutoLinkPlugin {
    fn name(&self) -> &str {
        "autolink"
    }
    
    fn process(&self, node: &mut AstNode) -> LMDResult<()> {
        match node {
            AstNode::Text { content } => {
                // Don't process text that's already inside a link
                return Ok(());
            }
            AstNode::Paragraph { children } => {
                let mut new_children = Vec::new();
                
                for child in children.iter() {
                    match child {
                        AstNode::Text { content } => {
                            new_children.extend(self.process_text_node(content));
                        }
                        _ => {
                            new_children.push(child.clone());
                        }
                    }
                }
                
                *children = new_children;
            }
            _ => {
                // Recursively process children
                if let Some(children) = node.children_mut() {
                    for child in children {
                        self.process(child)?;
                    }
                }
            }
        }
        
        Ok(())
    }
}

/// Emoji shortcode plugin
pub struct EmojiPlugin {
    emoji_map: HashMap<String, String>,
}

impl Default for EmojiPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl EmojiPlugin {
    pub fn new() -> Self {
        let mut emoji_map = HashMap::new();
        
        // Add common emoji mappings
        emoji_map.insert("smile".to_string(), "😊".to_string());
        emoji_map.insert("heart".to_string(), "❤️".to_string());
        emoji_map.insert("thumbsup".to_string(), "👍".to_string());
        emoji_map.insert("thumbsdown".to_string(), "👎".to_string());
        emoji_map.insert("fire".to_string(), "🔥".to_string());
        emoji_map.insert("rocket".to_string(), "🚀".to_string());
        emoji_map.insert("star".to_string(), "⭐".to_string());
        emoji_map.insert("warning".to_string(), "⚠️".to_string());
        emoji_map.insert("info".to_string(), "ℹ️".to_string());
        emoji_map.insert("check".to_string(), "✅".to_string());
        emoji_map.insert("x".to_string(), "❌".to_string());
        emoji_map.insert("lightning".to_string(), "⚡".to_string());
        emoji_map.insert("zap".to_string(), "⚡".to_string());
        
        Self { emoji_map }
    }
    
    pub fn with_custom_emoji(mut self, shortcode: String, emoji: String) -> Self {
        self.emoji_map.insert(shortcode, emoji);
        self
    }
    
    fn process_text(&self, text: &str) -> String {
        let emoji_regex = Regex::new(r":([a-zA-Z0-9_+-]+):").unwrap();
        
        emoji_regex.replace_all(text, |caps: &regex::Captures| {
            let shortcode = &caps[1];
            self.emoji_map.get(shortcode)
                .map(|emoji| emoji.as_str())
                .unwrap_or(&caps[0]) // Return original if not found
        }).to_string()
    }
}

impl Plugin for EmojiPlugin {
    fn name(&self) -> &str {
        "emoji"
    }
    
    fn process(&self, node: &mut AstNode) -> LMDResult<()> {
        match node {
            AstNode::Text { content } => {
                *content = self.process_text(content);
            }
            _ => {
                // Recursively process children
                if let Some(children) = node.children_mut() {
                    for child in children {
                        self.process(child)?;
                    }
                }
            }
        }
        
        Ok(())
    }
}

/// GitHub mentions plugin
pub struct MentionPlugin {
    base_url: String,
    issue_base_url: String,
}

impl Default for MentionPlugin {
    fn default() -> Self {
        Self::new("https://github.com".to_string())
    }
}

impl MentionPlugin {
    pub fn new(base_url: String) -> Self {
        Self {
            issue_base_url: format!("{}/issues", base_url.trim_end_matches('/')),
            base_url: base_url.trim_end_matches('/').to_string(),
        }
    }
    
    fn process_text_node(&self, text: &str) -> Vec<AstNode> {
        let mut nodes = Vec::new();
        let mut last_end = 0;
        
        // Regex for @mentions and #issue-references
        let mention_regex = Regex::new(r"@([a-zA-Z0-9]([a-zA-Z0-9-]{0,37}[a-zA-Z0-9])?)").unwrap();
        let issue_regex = Regex::new(r"#(\d+)").unwrap();
        
        // Process mentions
        for mat in mention_regex.find_iter(text) {
            if mat.start() > last_end {
                nodes.push(AstNode::Text {
                    content: text[last_end..mat.start()].to_string(),
                });
            }
            
            let username = &mat.as_str()[1..]; // Remove @
            nodes.push(AstNode::Link {
                url: format!("{}/{}", self.base_url, username),
                title: Some(format!("@{}", username)),
                children: vec![AstNode::Text {
                    content: mat.as_str().to_string(),
                }],
            });
            
            last_end = mat.end();
        }
        
        // Add remaining text or process for issue references
        if last_end < text.len() {
            let remaining = &text[last_end..];
            nodes.extend(self.process_issues(remaining));
        }
        
        if nodes.is_empty() {
            nodes.push(AstNode::Text {
                content: text.to_string(),
            });
        }
        
        nodes
    }
    
    fn process_issues(&self, text: &str) -> Vec<AstNode> {
        let mut nodes = Vec::new();
        let mut last_end = 0;
        
        let issue_regex = Regex::new(r"#(\d+)").unwrap();
        
        for mat in issue_regex.find_iter(text) {
            if mat.start() > last_end {
                nodes.push(AstNode::Text {
                    content: text[last_end..mat.start()].to_string(),
                });
            }
            
            let issue_number = &mat.as_str()[1..]; // Remove #
            nodes.push(AstNode::Link {
                url: format!("{}/{}", self.issue_base_url, issue_number),
                title: Some(format!("Issue #{}", issue_number)),
                children: vec![AstNode::Text {
                    content: mat.as_str().to_string(),
                }],
            });
            
            last_end = mat.end();
        }
        
        if last_end < text.len() {
            nodes.push(AstNode::Text {
                content: text[last_end..].to_string(),
            });
        }
        
        if nodes.is_empty() {
            nodes.push(AstNode::Text {
                content: text.to_string(),
            });
        }
        
        nodes
    }
}

impl Plugin for MentionPlugin {
    fn name(&self) -> &str {
        "mention"
    }
    
    fn process(&self, node: &mut AstNode) -> LMDResult<()> {
        match node {
            AstNode::Paragraph { children } => {
                let mut new_children = Vec::new();
                
                for child in children.iter() {
                    match child {
                        AstNode::Text { content } => {
                            new_children.extend(self.process_text_node(content));
                        }
                        _ => {
                            new_children.push(child.clone());
                        }
                    }
                }
                
                *children = new_children;
            }
            _ => {
                // Recursively process children
                if let Some(children) = node.children_mut() {
                    for child in children {
                        self.process(child)?;
                    }
                }
            }
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_autolink_plugin() {
        let plugin = AutoLinkPlugin::new();
        let mut node = AstNode::Paragraph {
            children: vec![AstNode::Text {
                content: "Visit https://example.com and email test@example.com".to_string(),
            }],
        };
        
        plugin.process(&mut node).unwrap();
        
        if let AstNode::Paragraph { children } = node {
            assert_eq!(children.len(), 5); // text, link, text, link, text
        }
    }

    #[test]
    fn test_emoji_plugin() {
        let plugin = EmojiPlugin::new();
        let mut node = AstNode::Text {
            content: "I :heart: this :rocket: feature!".to_string(),
        };
        
        plugin.process(&mut node).unwrap();
        
        if let AstNode::Text { content } = node {
            assert_eq!(content, "I ❤️ this 🚀 feature!");
        }
    }

    #[test]
    fn test_mention_plugin() {
        let plugin = MentionPlugin::new("https://github.com/owner/repo".to_string());
        let mut node = AstNode::Paragraph {
            children: vec![AstNode::Text {
                content: "Thanks @username for fixing #123!".to_string(),
            }],
        };
        
        plugin.process(&mut node).unwrap();
        
        if let AstNode::Paragraph { children } = node {
            assert!(children.len() > 3); // Should have links for mention and issue
        }
    }
}