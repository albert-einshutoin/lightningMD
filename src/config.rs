use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use pulldown_cmark::Options;

/// Security modes for HTML handling
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecurityMode {
    /// Complete HTML prohibition, strict link validation
    Strict,
    /// Default: sanitized HTML allowed, safe URLs only
    Safe,
    /// Trusted HTML allowed with extended tag support
    Trusted,
    /// Raw HTML pass-through (developer responsibility)
    Unsafe,
}

impl Default for SecurityMode {
    fn default() -> Self {
        SecurityMode::Safe
    }
}

/// Comprehensive parser configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParserOptions {
    // Core Markdown features
    pub tables: bool,
    pub footnotes: bool,
    pub strikethrough: bool,
    pub tasklists: bool,
    pub smart_punctuation: bool,
    
    // HTML and security
    pub html: bool,
    pub security_mode: SecurityMode,
    
    // GFM extensions
    pub autolink: bool,
    pub emoji: bool,
    pub mentions: bool,
    pub issue_references: bool,
    
    // Advanced features
    pub math: bool,
    pub highlight: bool,
    pub linkify: bool,
}

impl Default for ParserOptions {
    fn default() -> Self {
        Self {
            // Core features (enabled by default)
            tables: true,
            footnotes: true,
            strikethrough: true,
            tasklists: true,
            smart_punctuation: true,
            
            // HTML disabled by default for security
            html: false,
            security_mode: SecurityMode::Safe,
            
            // GFM extensions (disabled by default for compatibility)
            autolink: false,
            emoji: false,
            mentions: false,
            issue_references: false,
            
            // Advanced features
            math: false,
            highlight: false,
            linkify: false,
        }
    }
}

impl ParserOptions {
    /// Convert to pulldown-cmark Options
    pub fn to_pulldown_options(&self) -> Options {
        let mut options = Options::empty();
        
        if self.tables {
            options.insert(Options::ENABLE_TABLES);
        }
        if self.footnotes {
            options.insert(Options::ENABLE_FOOTNOTES);
        }
        if self.strikethrough {
            options.insert(Options::ENABLE_STRIKETHROUGH);
        }
        if self.tasklists {
            options.insert(Options::ENABLE_TASKLISTS);
        }
        if self.smart_punctuation {
            options.insert(Options::ENABLE_SMART_PUNCTUATION);
        }
        if self.html {
            options.insert(Options::ENABLE_HTML_TAGS);
        }
        
        options
    }
    
    /// Create options for blog use case
    pub fn blog() -> Self {
        Self {
            html: true,
            security_mode: SecurityMode::Safe,
            autolink: true,
            emoji: true,
            linkify: true,
            highlight: true,
            ..Default::default()
        }
    }
    
    /// Create options for documentation
    pub fn docs() -> Self {
        Self {
            html: false,
            security_mode: SecurityMode::Strict,
            math: true,
            ..Default::default()
        }
    }
    
    /// Create GitHub-compatible options
    pub fn github() -> Self {
        Self {
            html: false,
            autolink: true,
            emoji: true,
            mentions: true,
            issue_references: true,
            linkify: true,
            ..Default::default()
        }
    }
}

/// Security configuration for HTML sanitization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub mode: SecurityMode,
    pub allowed_tags: HashSet<String>,
    pub allowed_attributes: HashMap<String, Vec<String>>,
    pub allowed_url_schemes: Vec<String>,
    pub csp_nonce: Option<String>,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            mode: SecurityMode::Safe,
            allowed_tags: [
                "p", "br", "strong", "em", "code", "pre", "h1", "h2", "h3", "h4", "h5", "h6",
                "ul", "ol", "li", "blockquote", "a", "img", "table", "thead", "tbody", "tr", "td", "th"
            ].iter().map(|s| s.to_string()).collect(),
            allowed_attributes: {
                let mut attrs = HashMap::new();
                attrs.insert("a".to_string(), vec!["href".to_string(), "title".to_string()]);
                attrs.insert("img".to_string(), vec!["src".to_string(), "alt".to_string(), "title".to_string()]);
                attrs.insert("code".to_string(), vec!["class".to_string()]);
                attrs.insert("pre".to_string(), vec!["class".to_string()]);
                attrs
            },
            allowed_url_schemes: vec![
                "http".to_string(),
                "https".to_string(),
                "mailto".to_string(),
                "ftp".to_string()
            ],
            csp_nonce: None,
        }
    }
}

impl SecurityConfig {
    pub fn strict() -> Self {
        Self {
            mode: SecurityMode::Strict,
            allowed_tags: [
                "p", "br", "strong", "em", "code", "pre", "h1", "h2", "h3", "h4", "h5", "h6",
                "ul", "ol", "li", "blockquote"
            ].iter().map(|s| s.to_string()).collect(),
            allowed_attributes: HashMap::new(),
            allowed_url_schemes: vec!["https".to_string()],
            csp_nonce: None,
        }
    }
    
    pub fn trusted() -> Self {
        let mut config = Self::default();
        config.mode = SecurityMode::Trusted;
        
        // Add more tags for trusted mode
        config.allowed_tags.extend([
            "iframe", "video", "audio", "source", "div", "span", "section", "article"
        ].iter().map(|s| s.to_string()));
        
        // Add more attributes
        config.allowed_attributes.insert(
            "iframe".to_string(), 
            vec!["src".to_string(), "width".to_string(), "height".to_string(), "frameborder".to_string()]
        );
        config.allowed_attributes.insert(
            "video".to_string(),
            vec!["src".to_string(), "controls".to_string(), "width".to_string(), "height".to_string()]
        );
        
        config
    }
    
    pub fn unsafe_mode() -> Self {
        Self {
            mode: SecurityMode::Unsafe,
            allowed_tags: HashSet::new(), // Empty means allow all
            allowed_attributes: HashMap::new(), // Empty means allow all
            allowed_url_schemes: vec![], // Empty means allow all
            csp_nonce: None,
        }
    }
    
    pub fn is_allowed_tag(&self, tag: &str) -> bool {
        match self.mode {
            SecurityMode::Unsafe => true,
            _ => self.allowed_tags.is_empty() || self.allowed_tags.contains(tag)
        }
    }
    
    pub fn is_allowed_attribute(&self, tag: &str, attr: &str) -> bool {
        match self.mode {
            SecurityMode::Unsafe => true,
            _ => {
                if let Some(allowed) = self.allowed_attributes.get(tag) {
                    allowed.contains(&attr.to_string())
                } else {
                    false
                }
            }
        }
    }
    
    pub fn is_safe_url(&self, url: &str) -> bool {
        match self.mode {
            SecurityMode::Unsafe => true,
            _ => {
                if self.allowed_url_schemes.is_empty() {
                    return true; // If no restrictions, allow all
                }
                
                // Check for dangerous schemes
                let lower_url = url.to_lowercase();
                if lower_url.starts_with("javascript:") || 
                   lower_url.starts_with("data:") ||
                   lower_url.starts_with("vbscript:") {
                    return false;
                }
                
                // Check allowed schemes
                self.allowed_url_schemes.iter().any(|scheme| {
                    lower_url.starts_with(&format!("{}:", scheme))
                }) || url.starts_with('/') || url.starts_with('#') // Relative URLs are OK
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_options() {
        let options = ParserOptions::default();
        assert!(options.tables);
        assert!(!options.html);
        assert_eq!(options.security_mode, SecurityMode::Safe);
    }

    #[test]
    fn test_preset_options() {
        let blog_opts = ParserOptions::blog();
        assert!(blog_opts.html);
        assert!(blog_opts.autolink);
        assert!(blog_opts.emoji);

        let docs_opts = ParserOptions::docs();
        assert!(!docs_opts.html);
        assert!(docs_opts.math);
        assert_eq!(docs_opts.security_mode, SecurityMode::Strict);

        let github_opts = ParserOptions::github();
        assert!(!github_opts.html);
        assert!(github_opts.mentions);
        assert!(github_opts.issue_references);
    }

    #[test]
    fn test_security_config() {
        let config = SecurityConfig::default();
        assert!(config.is_allowed_tag("p"));
        assert!(!config.is_allowed_tag("script"));
        assert!(config.is_safe_url("https://example.com"));
        assert!(!config.is_safe_url("javascript:alert('xss')"));

        let strict_config = SecurityConfig::strict();
        assert!(!strict_config.is_allowed_tag("iframe"));
        assert!(!strict_config.is_safe_url("http://example.com"));

        let unsafe_config = SecurityConfig::unsafe_mode();
        assert!(unsafe_config.is_allowed_tag("script"));
        assert!(unsafe_config.is_safe_url("javascript:alert('xss')"));
    }

    #[test]
    fn test_pulldown_options_conversion() {
        let options = ParserOptions {
            tables: true,
            html: true,
            footnotes: false,
            ..Default::default()
        };
        
        let pulldown_opts = options.to_pulldown_options();
        assert!(pulldown_opts.contains(Options::ENABLE_TABLES));
        assert!(pulldown_opts.contains(Options::ENABLE_HTML_TAGS));
        assert!(!pulldown_opts.contains(Options::ENABLE_FOOTNOTES));
    }
}