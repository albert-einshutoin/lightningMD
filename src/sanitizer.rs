use crate::config::{SecurityConfig, SecurityMode};
use crate::error::LMDResult;
use std::collections::HashMap;

/// HTML sanitizer for secure rendering
pub struct HtmlSanitizer {
    config: SecurityConfig,
}

impl HtmlSanitizer {
    pub fn new(config: SecurityConfig) -> Self {
        Self { config }
    }
    
    /// Sanitize HTML content based on security configuration
    pub fn sanitize(&self, html: &str) -> LMDResult<String> {
        match self.config.mode {
            SecurityMode::Unsafe => Ok(html.to_string()),
            _ => Ok(self.sanitize_tags(html))
        }
    }
    
    /// Sanitize HTML tags and attributes
    fn sanitize_tags(&self, html: &str) -> String {
        // Simple regex-based sanitization for demonstration
        // In production, consider using a proper HTML parser like html5ever
        let mut result = html.to_string();
        
        // Remove script tags entirely
        result = regex::Regex::new(r"<script\b[^<]*(?:(?!<\/script>)<[^<]*)*<\/script>")
            .unwrap()
            .replace_all(&result, "")
            .to_string();
        
        // Remove dangerous event handlers
        result = regex::Regex::new(r#"\s+on\w+\s*=\s*["'][^"']*["']"#)
            .unwrap()
            .replace_all(&result, "")
            .to_string();
        
        // Sanitize URLs in href and src attributes
        result = self.sanitize_urls(&result);
        
        result
    }
    
    /// Sanitize URLs in attributes
    fn sanitize_urls(&self, html: &str) -> String {
        let href_regex = regex::Regex::new(r#"href\s*=\s*["']([^"']*)["']"#).unwrap();
        let src_regex = regex::Regex::new(r#"src\s*=\s*["']([^"']*)["']"#).unwrap();
        
        let mut result = html.to_string();
        
        // Sanitize href attributes
        result = href_regex.replace_all(&result, |caps: &regex::Captures| {
            let url = &caps[1];
            if self.config.is_safe_url(url) {
                caps[0].to_string()
            } else {
                r##"href="#""##.to_string()
            }
        }).to_string();
        
        // Sanitize src attributes
        result = src_regex.replace_all(&result, |caps: &regex::Captures| {
            let url = &caps[1];
            if self.config.is_safe_url(url) {
                caps[0].to_string()
            } else {
                r##"src="#""##.to_string()
            }
        }).to_string();
        
        result
    }
    
    /// Check if a tag is allowed
    pub fn is_tag_allowed(&self, tag: &str) -> bool {
        self.config.is_allowed_tag(tag)
    }
    
    /// Check if an attribute is allowed for a tag
    pub fn is_attribute_allowed(&self, tag: &str, attr: &str) -> bool {
        self.config.is_allowed_attribute(tag, attr)
    }
}

/// URL validation utilities
pub fn is_safe_url(url: &str, allowed_schemes: &[String]) -> bool {
    let lower_url = url.to_lowercase();
    
    // Block dangerous schemes
    if lower_url.starts_with("javascript:") || 
       lower_url.starts_with("data:") ||
       lower_url.starts_with("vbscript:") {
        return false;
    }
    
    // Allow relative URLs
    if url.starts_with('/') || url.starts_with('#') || url.starts_with('?') {
        return true;
    }
    
    // Check allowed schemes
    if allowed_schemes.is_empty() {
        return true; // No restrictions
    }
    
    allowed_schemes.iter().any(|scheme| {
        lower_url.starts_with(&format!("{}:", scheme))
    })
}

/// Escape HTML entities
pub fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

/// Escape HTML attribute values
pub fn escape_attribute(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::SecurityMode;

    #[test]
    fn test_sanitize_script_tags() {
        let config = SecurityConfig::default();
        let sanitizer = HtmlSanitizer::new(config);
        
        let html = r#"<p>Hello</p><script>alert('xss')</script><p>World</p>"#;
        let result = sanitizer.sanitize(html).unwrap();
        
        assert!(!result.contains("<script"));
        assert!(result.contains("<p>Hello</p>"));
        assert!(result.contains("<p>World</p>"));
    }

    #[test]
    fn test_sanitize_dangerous_urls() {
        let config = SecurityConfig::default();
        let sanitizer = HtmlSanitizer::new(config);
        
        let html = r#"<a href="javascript:alert('xss')">Link</a>"#;
        let result = sanitizer.sanitize(html).unwrap();
        
        assert!(result.contains(r#"href="#""#));
        assert!(!result.contains("javascript:"));
    }

    #[test]
    fn test_unsafe_mode() {
        let config = SecurityConfig::unsafe_mode();
        let sanitizer = HtmlSanitizer::new(config);
        
        let html = r#"<script>alert('xss')</script>"#;
        let result = sanitizer.sanitize(html).unwrap();
        
        assert_eq!(result, html); // Should be unchanged in unsafe mode
    }

    #[test]
    fn test_url_validation() {
        let schemes = vec!["https".to_string(), "http".to_string()];
        
        assert!(is_safe_url("https://example.com", &schemes));
        assert!(is_safe_url("/relative/path", &schemes));
        assert!(is_safe_url("#anchor", &schemes));
        assert!(!is_safe_url("javascript:alert('xss')", &schemes));
        assert!(!is_safe_url("data:text/html,<script>alert('xss')</script>", &schemes));
    }

    #[test]
    fn test_html_escaping() {
        let text = r#"<script>alert("xss & 'bad'");</script>"#;
        let escaped = escape_html(text);
        
        assert_eq!(escaped, "&lt;script&gt;alert(&quot;xss &amp; &#x27;bad&#x27;);&lt;/script&gt;");
    }

    #[test]
    fn test_attribute_escaping() {
        let attr = r#"value with "quotes" & 'apostrophes'"#;
        let escaped = escape_attribute(attr);
        
        assert_eq!(escaped, "value with &quot;quotes&quot; &amp; &#x27;apostrophes&#x27;");
    }
}