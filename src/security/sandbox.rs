use crate::{ast::AstNode, error::{LMDError, LMDResult}, config::SecurityConfig};
use std::collections::{HashSet, HashMap};
use serde::{Serialize, Deserialize};
use regex::Regex;

/// Sandboxed rendering environment for maximum security
#[derive(Debug, Clone)]
pub struct Sandbox {
    config: SandboxConfig,
    violations: Vec<SecurityViolation>,
    resource_limits: ResourceLimits,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxConfig {
    /// Allowed URL protocols (e.g., "https", "http")
    pub allowed_protocols: HashSet<String>,
    
    /// Allowed domains for external resources
    pub allowed_domains: HashSet<String>,
    
    /// Maximum nesting depth for nested structures
    pub max_nesting_depth: usize,
    
    /// Maximum output size in bytes
    pub max_output_size: usize,
    
    /// Patterns to block in content
    pub blocked_patterns: Vec<String>,
    
    /// Allow inline styles
    pub allow_inline_styles: bool,
    
    /// Allow data URLs for images
    pub allow_data_urls: bool,
    
    /// Strip all HTML
    pub strip_html: bool,
    
    /// Maximum number of links
    pub max_links: Option<usize>,
    
    /// Maximum number of images
    pub max_images: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct ResourceLimits {
    pub max_processing_time_ms: u64,
    pub max_memory_mb: usize,
    pub max_ast_nodes: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct SecurityViolation {
    pub violation_type: ViolationType,
    pub message: String,
    pub location: Option<String>,
    pub blocked_content: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub enum ViolationType {
    BlockedUrl,
    BlockedDomain,
    BlockedPattern,
    NestingDepthExceeded,
    OutputSizeExceeded,
    ResourceLimitExceeded,
    MalformedHtml,
    DangerousContent,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self::safe()
    }
}

impl SandboxConfig {
    /// Strictest security settings
    pub fn strict() -> Self {
        Self {
            allowed_protocols: ["https"].iter().map(|s| s.to_string()).collect(),
            allowed_domains: HashSet::new(), // No external domains allowed
            max_nesting_depth: 5,
            max_output_size: 512 * 1024, // 512KB
            blocked_patterns: vec![
                r"<script".to_string(),
                r"javascript:".to_string(),
                r"data:(?!image/)".to_string(),
                r"vbscript:".to_string(),
                r"onclick\s*=".to_string(),
                r"onerror\s*=".to_string(),
                r"onload\s*=".to_string(),
            ],
            allow_inline_styles: false,
            allow_data_urls: false,
            strip_html: true,
            max_links: Some(100),
            max_images: Some(50),
        }
    }
    
    /// Safe defaults for most use cases
    pub fn safe() -> Self {
        Self {
            allowed_protocols: ["https", "http", "mailto"].iter().map(|s| s.to_string()).collect(),
            allowed_domains: HashSet::new(), // Empty = all domains allowed
            max_nesting_depth: 10,
            max_output_size: 1024 * 1024, // 1MB
            blocked_patterns: vec![
                r"<script".to_string(),
                r"javascript:".to_string(),
                r"vbscript:".to_string(),
                r"on\w+\s*=".to_string(), // Block all event handlers
            ],
            allow_inline_styles: true,
            allow_data_urls: true,
            strip_html: false,
            max_links: Some(500),
            max_images: Some(200),
        }
    }
    
    /// Trusted mode with minimal restrictions
    pub fn trusted() -> Self {
        Self {
            allowed_protocols: ["https", "http", "mailto", "ftp", "file"].iter()
                .map(|s| s.to_string()).collect(),
            allowed_domains: HashSet::new(),
            max_nesting_depth: 20,
            max_output_size: 10 * 1024 * 1024, // 10MB
            blocked_patterns: vec![
                r"<script[^>]*>[^<]*<\/script>".to_string(), // Only block inline scripts
            ],
            allow_inline_styles: true,
            allow_data_urls: true,
            strip_html: false,
            max_links: None,
            max_images: None,
        }
    }
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_processing_time_ms: 5000, // 5 seconds
            max_memory_mb: 100,
            max_ast_nodes: 50000,
        }
    }
}

impl Sandbox {
    pub fn new(config: SandboxConfig) -> Self {
        Self {
            config,
            violations: Vec::new(),
            resource_limits: ResourceLimits::default(),
        }
    }
    
    pub fn with_resource_limits(mut self, limits: ResourceLimits) -> Self {
        self.resource_limits = limits;
        self
    }
    
    /// Validate and sanitize an AST within the sandbox
    pub fn process_ast(&mut self, ast: &mut AstNode, depth: usize) -> LMDResult<()> {
        // Check nesting depth
        if depth > self.config.max_nesting_depth {
            self.add_violation(ViolationType::NestingDepthExceeded, 
                "Maximum nesting depth exceeded", None);
            return Err(LMDError::SecurityViolation("Nesting depth exceeded".to_string()));
        }
        
        match ast {
            AstNode::Link { url, .. } => {
                self.validate_url(url)?;
            }
            AstNode::Image { url, .. } => {
                self.validate_image_url(url)?;
            }
            AstNode::HtmlBlock { content } | AstNode::HtmlInline { content } => {
                if self.config.strip_html {
                    *content = String::new();
                } else {
                    self.validate_html_content(content)?;
                }
            }
            AstNode::CodeBlock { content, .. } => {
                self.validate_code_content(content)?;
            }
            _ => {}
        }
        
        // Process children recursively
        if let Some(children) = ast.children_mut() {
            for child in children {
                self.process_ast(child, depth + 1)?;
            }
        }
        
        Ok(())
    }
    
    /// Validate a URL against sandbox rules
    fn validate_url(&mut self, url: &str) -> LMDResult<()> {
        let lower_url = url.to_lowercase();
        
        // Check protocol
        let protocol = self.extract_protocol(&lower_url);
        if let Some(proto) = protocol {
            if !self.config.allowed_protocols.contains(&proto) {
                self.add_violation(
                    ViolationType::BlockedUrl,
                    &format!("Blocked protocol: {}", proto),
                    Some(url.to_string())
                );
                return Err(LMDError::SecurityViolation(format!("Protocol '{}' not allowed", proto)));
            }
        }
        
        // Check domain if specified
        if !self.config.allowed_domains.is_empty() {
            if let Some(domain) = self.extract_domain(url) {
                if !self.config.allowed_domains.contains(&domain) {
                    self.add_violation(
                        ViolationType::BlockedDomain,
                        &format!("Blocked domain: {}", domain),
                        Some(url.to_string())
                    );
                    return Err(LMDError::SecurityViolation(format!("Domain '{}' not allowed", domain)));
                }
            }
        }
        
        // Check blocked patterns
        self.check_blocked_patterns(url)?;
        
        Ok(())
    }
    
    /// Special validation for image URLs
    fn validate_image_url(&mut self, url: &str) -> LMDResult<()> {
        // Check data URLs
        if url.starts_with("data:") && !self.config.allow_data_urls {
            self.add_violation(
                ViolationType::BlockedUrl,
                "Data URLs not allowed for images",
                Some(url.to_string())
            );
            return Err(LMDError::SecurityViolation("Data URLs not allowed".to_string()));
        }
        
        // Apply standard URL validation
        self.validate_url(url)
    }
    
    /// Validate HTML content
    fn validate_html_content(&mut self, content: &str) -> LMDResult<()> {
        // Check for inline styles
        if !self.config.allow_inline_styles && content.contains("style=") {
            self.add_violation(
                ViolationType::BlockedPattern,
                "Inline styles not allowed",
                Some(content.to_string())
            );
            return Err(LMDError::SecurityViolation("Inline styles not allowed".to_string()));
        }
        
        // Check blocked patterns
        self.check_blocked_patterns(content)?;
        
        Ok(())
    }
    
    /// Validate code block content
    fn validate_code_content(&mut self, content: &str) -> LMDResult<()> {
        // For now, just check size
        if content.len() > self.config.max_output_size / 10 {
            self.add_violation(
                ViolationType::OutputSizeExceeded,
                "Code block too large",
                None
            );
            return Err(LMDError::SecurityViolation("Code block too large".to_string()));
        }
        
        Ok(())
    }
    
    /// Check content against blocked patterns
    fn check_blocked_patterns(&mut self, content: &str) -> LMDResult<()> {
        for pattern in &self.config.blocked_patterns {
            if let Ok(regex) = Regex::new(pattern) {
                if regex.is_match(content) {
                    self.add_violation(
                        ViolationType::BlockedPattern,
                        &format!("Blocked pattern detected: {}", pattern),
                        Some(content.to_string())
                    );
                    return Err(LMDError::SecurityViolation(format!("Blocked pattern: {}", pattern)));
                }
            }
        }
        Ok(())
    }
    
    /// Extract protocol from URL
    fn extract_protocol(&self, url: &str) -> Option<String> {
        if let Some(colon_pos) = url.find(':') {
            let protocol = &url[..colon_pos];
            if protocol.chars().all(|c| c.is_ascii_alphabetic()) {
                return Some(protocol.to_string());
            }
        }
        None
    }
    
    /// Extract domain from URL
    fn extract_domain(&self, url: &str) -> Option<String> {
        // Simple domain extraction (can be improved with proper URL parsing)
        if let Some(start) = url.find("://") {
            let after_protocol = &url[start + 3..];
            if let Some(end) = after_protocol.find('/') {
                return Some(after_protocol[..end].to_string());
            } else {
                return Some(after_protocol.to_string());
            }
        }
        None
    }
    
    /// Add a security violation to the log
    fn add_violation(&mut self, violation_type: ViolationType, message: &str, location: Option<String>) {
        self.violations.push(SecurityViolation {
            violation_type,
            message: message.to_string(),
            location,
            blocked_content: None,
        });
    }
    
    /// Get all violations that occurred during processing
    pub fn get_violations(&self) -> &[SecurityViolation] {
        &self.violations
    }
    
    /// Check if processing resulted in any violations
    pub fn has_violations(&self) -> bool {
        !self.violations.is_empty()
    }
    
    /// Create a security report
    pub fn create_report(&self) -> SecurityReport {
        SecurityReport {
            total_violations: self.violations.len(),
            violations_by_type: self.group_violations_by_type(),
            blocked_urls: self.get_blocked_urls(),
            blocked_patterns: self.get_blocked_patterns(),
            recommendations: self.generate_recommendations(),
        }
    }
    
    fn group_violations_by_type(&self) -> HashMap<String, usize> {
        let mut counts = HashMap::new();
        for violation in &self.violations {
            let key = format!("{:?}", violation.violation_type);
            *counts.entry(key).or_insert(0) += 1;
        }
        counts
    }
    
    fn get_blocked_urls(&self) -> Vec<String> {
        self.violations
            .iter()
            .filter(|v| matches!(v.violation_type, ViolationType::BlockedUrl | ViolationType::BlockedDomain))
            .filter_map(|v| v.location.clone())
            .collect()
    }
    
    fn get_blocked_patterns(&self) -> Vec<String> {
        self.violations
            .iter()
            .filter(|v| matches!(v.violation_type, ViolationType::BlockedPattern))
            .map(|v| v.message.clone())
            .collect()
    }
    
    fn generate_recommendations(&self) -> Vec<String> {
        let mut recommendations = Vec::new();
        
        if self.violations.iter().any(|v| matches!(v.violation_type, ViolationType::BlockedUrl)) {
            recommendations.push("Consider using HTTPS URLs only for better security".to_string());
        }
        
        if self.violations.iter().any(|v| matches!(v.violation_type, ViolationType::BlockedPattern)) {
            recommendations.push("Remove or escape potentially dangerous HTML content".to_string());
        }
        
        recommendations
    }
}

#[derive(Debug, Serialize)]
pub struct SecurityReport {
    pub total_violations: usize,
    pub violations_by_type: HashMap<String, usize>,
    pub blocked_urls: Vec<String>,
    pub blocked_patterns: Vec<String>,
    pub recommendations: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_url_validation() {
        let config = SandboxConfig::strict();
        let mut sandbox = Sandbox::new(config);
        
        // HTTPS should be allowed
        assert!(sandbox.validate_url("https://example.com").is_ok());
        
        // HTTP should be blocked in strict mode
        assert!(sandbox.validate_url("http://example.com").is_err());
        
        // JavaScript URLs should always be blocked
        assert!(sandbox.validate_url("javascript:alert('xss')").is_err());
    }

    #[test]
    fn test_sandbox_domain_filtering() {
        let mut config = SandboxConfig::safe();
        config.allowed_domains.insert("example.com".to_string());
        config.allowed_domains.insert("trusted.org".to_string());
        
        let mut sandbox = Sandbox::new(config);
        
        assert!(sandbox.validate_url("https://example.com/page").is_ok());
        assert!(sandbox.validate_url("https://trusted.org/resource").is_ok());
        assert!(sandbox.validate_url("https://untrusted.com/bad").is_err());
    }

    #[test]
    fn test_blocked_patterns() {
        let config = SandboxConfig::safe();
        let mut sandbox = Sandbox::new(config);
        
        assert!(sandbox.validate_html_content("<div>Safe content</div>").is_ok());
        assert!(sandbox.validate_html_content("<div onclick='alert()'>Bad</div>").is_err());
        assert!(sandbox.validate_html_content("<script>alert('xss')</script>").is_err());
    }

    #[test]
    fn test_security_report() {
        let config = SandboxConfig::strict();
        let mut sandbox = Sandbox::new(config);
        
        // Generate some violations
        let _ = sandbox.validate_url("http://example.com");
        let _ = sandbox.validate_url("javascript:void(0)");
        let _ = sandbox.validate_html_content("<div onclick='alert()'>Test</div>");
        
        let report = sandbox.create_report();
        
        assert_eq!(report.total_violations, 3);
        assert!(!report.blocked_urls.is_empty());
        assert!(!report.recommendations.is_empty());
    }
}