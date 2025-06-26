/// Security Policy Automation for LightningMD
/// Provides automated enforcement of security policies, CSP validation,
/// and comprehensive security testing capabilities.

use crate::error::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use regex::Regex;
use std::fmt;

/// Content Security Policy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentSecurityPolicy {
    /// Default source policy
    pub default_src: Vec<String>,
    /// Script source policy
    pub script_src: Vec<String>,
    /// Style source policy
    pub style_src: Vec<String>,
    /// Image source policy
    pub img_src: Vec<String>,
    /// Font source policy
    pub font_src: Vec<String>,
    /// Connect source policy
    pub connect_src: Vec<String>,
    /// Media source policy
    pub media_src: Vec<String>,
    /// Object source policy
    pub object_src: Vec<String>,
    /// Frame source policy
    pub frame_src: Vec<String>,
    /// Base URI policy
    pub base_uri: Vec<String>,
    /// Form action policy
    pub form_action: Vec<String>,
    /// Frame ancestors policy
    pub frame_ancestors: Vec<String>,
    /// Report URI for violations
    pub report_uri: Option<String>,
    /// Report to endpoint
    pub report_to: Option<String>,
    /// Upgrade insecure requests
    pub upgrade_insecure_requests: bool,
    /// Block all mixed content
    pub block_all_mixed_content: bool,
}

impl Default for ContentSecurityPolicy {
    fn default() -> Self {
        Self {
            default_src: vec!["'self'".to_string()],
            script_src: vec!["'self'".to_string()],
            style_src: vec!["'self'".to_string(), "'unsafe-inline'".to_string()],
            img_src: vec!["'self'".to_string(), "data:".to_string()],
            font_src: vec!["'self'".to_string()],
            connect_src: vec!["'self'".to_string()],
            media_src: vec!["'self'".to_string()],
            object_src: vec!["'none'".to_string()],
            frame_src: vec!["'none'".to_string()],
            base_uri: vec!["'self'".to_string()],
            form_action: vec!["'self'".to_string()],
            frame_ancestors: vec!["'none'".to_string()],
            report_uri: None,
            report_to: None,
            upgrade_insecure_requests: true,
            block_all_mixed_content: true,
        }
    }
}

impl ContentSecurityPolicy {
    /// Generate CSP header string
    pub fn to_header_string(&self) -> String {
        let mut directives = Vec::new();

        if !self.default_src.is_empty() {
            directives.push(format!("default-src {}", self.default_src.join(" ")));
        }
        if !self.script_src.is_empty() {
            directives.push(format!("script-src {}", self.script_src.join(" ")));
        }
        if !self.style_src.is_empty() {
            directives.push(format!("style-src {}", self.style_src.join(" ")));
        }
        if !self.img_src.is_empty() {
            directives.push(format!("img-src {}", self.img_src.join(" ")));
        }
        if !self.font_src.is_empty() {
            directives.push(format!("font-src {}", self.font_src.join(" ")));
        }
        if !self.connect_src.is_empty() {
            directives.push(format!("connect-src {}", self.connect_src.join(" ")));
        }
        if !self.media_src.is_empty() {
            directives.push(format!("media-src {}", self.media_src.join(" ")));
        }
        if !self.object_src.is_empty() {
            directives.push(format!("object-src {}", self.object_src.join(" ")));
        }
        if !self.frame_src.is_empty() {
            directives.push(format!("frame-src {}", self.frame_src.join(" ")));
        }
        if !self.base_uri.is_empty() {
            directives.push(format!("base-uri {}", self.base_uri.join(" ")));
        }
        if !self.form_action.is_empty() {
            directives.push(format!("form-action {}", self.form_action.join(" ")));
        }
        if !self.frame_ancestors.is_empty() {
            directives.push(format!("frame-ancestors {}", self.frame_ancestors.join(" ")));
        }
        
        if let Some(ref report_uri) = self.report_uri {
            directives.push(format!("report-uri {}", report_uri));
        }
        if let Some(ref report_to) = self.report_to {
            directives.push(format!("report-to {}", report_to));
        }
        
        if self.upgrade_insecure_requests {
            directives.push("upgrade-insecure-requests".to_string());
        }
        if self.block_all_mixed_content {
            directives.push("block-all-mixed-content".to_string());
        }

        directives.join("; ")
    }

    /// Validate CSP against best practices
    pub fn validate(&self) -> Vec<PolicyViolation> {
        let mut violations = Vec::new();

        // Check for unsafe-inline in script-src
        for src in &self.script_src {
            if src == "'unsafe-inline'" {
                violations.push(PolicyViolation {
                    severity: ViolationSeverity::Critical,
                    category: ViolationCategory::ContentSecurityPolicy,
                    message: "Unsafe inline scripts allowed in script-src".to_string(),
                    recommendation: "Remove 'unsafe-inline' and use nonces or hashes".to_string(),
                    location: Some("script-src".to_string()),
                });
            }
            if src == "'unsafe-eval'" {
                violations.push(PolicyViolation {
                    severity: ViolationSeverity::Critical,
                    category: ViolationCategory::ContentSecurityPolicy,
                    message: "Unsafe eval allowed in script-src".to_string(),
                    recommendation: "Remove 'unsafe-eval' from script-src".to_string(),
                    location: Some("script-src".to_string()),
                });
            }
        }

        // Check for wildcard sources
        for directive in [
            ("default-src", &self.default_src),
            ("script-src", &self.script_src),
            ("style-src", &self.style_src),
            ("img-src", &self.img_src),
        ] {
            for src in directive.1 {
                if src == "*" {
                    violations.push(PolicyViolation {
                        severity: ViolationSeverity::High,
                        category: ViolationCategory::ContentSecurityPolicy,
                        message: format!("Wildcard source '*' used in {}", directive.0),
                        recommendation: "Replace wildcard with specific domains".to_string(),
                        location: Some(directive.0.to_string()),
                    });
                }
            }
        }

        // Check for missing important directives
        if self.object_src.is_empty() || !self.object_src.contains(&"'none'".to_string()) {
            violations.push(PolicyViolation {
                severity: ViolationSeverity::Medium,
                category: ViolationCategory::ContentSecurityPolicy,
                message: "object-src should be set to 'none'".to_string(),
                recommendation: "Add object-src 'none' to prevent plugin execution".to_string(),
                location: Some("object-src".to_string()),
            });
        }

        if self.base_uri.is_empty() {
            violations.push(PolicyViolation {
                severity: ViolationSeverity::Medium,
                category: ViolationCategory::ContentSecurityPolicy,
                message: "base-uri directive is missing".to_string(),
                recommendation: "Add base-uri 'self' to prevent base tag injection".to_string(),
                location: Some("base-uri".to_string()),
            });
        }

        violations
    }
}

/// Security policy violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyViolation {
    pub severity: ViolationSeverity,
    pub category: ViolationCategory,
    pub message: String,
    pub recommendation: String,
    pub location: Option<String>,
}

/// Violation severity levels
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ViolationSeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

impl fmt::Display for ViolationSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ViolationSeverity::Critical => write!(f, "CRITICAL"),
            ViolationSeverity::High => write!(f, "HIGH"),
            ViolationSeverity::Medium => write!(f, "MEDIUM"),
            ViolationSeverity::Low => write!(f, "LOW"),
            ViolationSeverity::Info => write!(f, "INFO"),
        }
    }
}

/// Violation categories
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ViolationCategory {
    ContentSecurityPolicy,
    XssProtection,
    InputValidation,
    OutputEncoding,
    UrlValidation,
    HttpSecurity,
    Authentication,
    Authorization,
}

impl fmt::Display for ViolationCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ViolationCategory::ContentSecurityPolicy => write!(f, "Content Security Policy"),
            ViolationCategory::XssProtection => write!(f, "XSS Protection"),
            ViolationCategory::InputValidation => write!(f, "Input Validation"),
            ViolationCategory::OutputEncoding => write!(f, "Output Encoding"),
            ViolationCategory::UrlValidation => write!(f, "URL Validation"),
            ViolationCategory::HttpSecurity => write!(f, "HTTP Security"),
            ViolationCategory::Authentication => write!(f, "Authentication"),
            ViolationCategory::Authorization => write!(f, "Authorization"),
        }
    }
}

/// Malicious URL patterns for detection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaliciousUrlPatterns {
    /// Known malicious domains
    pub blacklisted_domains: HashSet<String>,
    /// Suspicious URL patterns
    pub suspicious_patterns: Vec<String>,
    /// Known phishing patterns
    pub phishing_patterns: Vec<String>,
    /// Malware distribution patterns
    pub malware_patterns: Vec<String>,
}

impl Default for MaliciousUrlPatterns {
    fn default() -> Self {
        Self {
            blacklisted_domains: [
                "bit.ly",
                "tinyurl.com",
                "t.co",
                "shortened.link",
                "malware-test.com",
                "phishing-test.com",
            ].iter().map(|s| s.to_string()).collect(),
            
            suspicious_patterns: vec![
                r"javascript:".to_string(),
                r"vbscript:".to_string(),
                r"data:text/html".to_string(),
                r"data:application/".to_string(),
                r"file://".to_string(),
                r"ftp://.*:\w+@".to_string(), // FTP with credentials
            ],
            
            phishing_patterns: vec![
                r"(?i)paypal.*login".to_string(),
                r"(?i)amazon.*signin".to_string(),
                r"(?i)microsoft.*login".to_string(),
                r"(?i)google.*accounts".to_string(),
                r"(?i)facebook.*login".to_string(),
                r"(?i)apple.*signin".to_string(),
            ],
            
            malware_patterns: vec![
                r"\.exe(\?|$)".to_string(),
                r"\.scr(\?|$)".to_string(),
                r"\.bat(\?|$)".to_string(),
                r"\.cmd(\?|$)".to_string(),
                r"\.pif(\?|$)".to_string(),
                r"\.com(\?|$)".to_string(),
            ],
        }
    }
}

/// XSS attack patterns for testing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XssTestPatterns {
    /// Basic XSS payloads
    pub basic_payloads: Vec<String>,
    /// Advanced XSS payloads
    pub advanced_payloads: Vec<String>,
    /// Event handler payloads
    pub event_handler_payloads: Vec<String>,
    /// Encoded payloads
    pub encoded_payloads: Vec<String>,
}

impl Default for XssTestPatterns {
    fn default() -> Self {
        Self {
            basic_payloads: vec![
                "<script>alert('xss')</script>".to_string(),
                "<img src=x onerror=alert(1)>".to_string(),
                "<svg onload=alert(1)>".to_string(),
                "<iframe src=javascript:alert(1)>".to_string(),
                "<body onload=alert(1)>".to_string(),
                "<input autofocus onfocus=alert(1)>".to_string(),
            ],
            
            advanced_payloads: vec![
                "javascript:alert(String.fromCharCode(88,83,83))".to_string(),
                "<img src=# style=\"-moz-binding:url(data:text/xml;base64,PHhtbCB2ZXJzaW9uPSIxLjAiPz4KPGJpbmRpbmdzIHhtbG5zPSJodHRwOi8vd3d3Lm1vemlsbGEub3JnL3hibCI+CiAgPGJpbmRpbmcgaWQ9ImxvYWRlciI+CiAgICA8aW1wbGVtZW50YXRpb24+CiAgICAgIDxjb25zdHJ1Y3Rvcj4KICAgICAgICBhbGVydCgnWFNTJyk7CiAgICAgIDwvY29uc3RydWN0b3I+CiAgICA8L2ltcGxlbWVudGF0aW9uPgogIDwvYmluZGluZz4KPC9iaW5kaW5ncz4=\")>".to_string(),
                "<script>eval(String.fromCharCode(97,108,101,114,116,40,39,88,83,83,39,41))</script>".to_string(),
                "<img src=x onerror=\"&#97;&#108;&#101;&#114;&#116;&#40;&#49;&#41;\">".to_string(),
            ],
            
            event_handler_payloads: vec![
                "' onmouseover='alert(1)'".to_string(),
                "\" onload=\"alert(1)\"".to_string(),
                "' autofocus onfocus='alert(1)'".to_string(),
                "\" onclick=\"alert(1)\"".to_string(),
                "' onanimationstart='alert(1)'".to_string(),
            ],
            
            encoded_payloads: vec![
                "%3Cscript%3Ealert%28%27xss%27%29%3C%2Fscript%3E".to_string(),
                "&lt;script&gt;alert(&#39;xss&#39;)&lt;/script&gt;".to_string(),
                "\\u003cscript\\u003ealert(\\u0027xss\\u0027)\\u003c/script\\u003e".to_string(),
                "\\x3cscript\\x3ealert(\\x27xss\\x27)\\x3c/script\\x3e".to_string(),
            ],
        }
    }
}

/// Security policy enforcement engine
#[derive(Debug)]
pub struct SecurityPolicyEngine {
    /// Content Security Policy
    pub csp: ContentSecurityPolicy,
    /// Malicious URL patterns
    pub url_patterns: MaliciousUrlPatterns,
    /// XSS test patterns
    pub xss_patterns: XssTestPatterns,
    /// Compiled regex patterns for performance
    compiled_patterns: HashMap<String, Regex>,
}

impl Default for SecurityPolicyEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl SecurityPolicyEngine {
    /// Create a new security policy engine
    pub fn new() -> Self {
        let mut engine = Self {
            csp: ContentSecurityPolicy::default(),
            url_patterns: MaliciousUrlPatterns::default(),
            xss_patterns: XssTestPatterns::default(),
            compiled_patterns: HashMap::new(),
        };
        engine.compile_patterns();
        engine
    }

    /// Create engine with custom CSP
    pub fn with_csp(csp: ContentSecurityPolicy) -> Self {
        let mut engine = Self {
            csp,
            url_patterns: MaliciousUrlPatterns::default(),
            xss_patterns: XssTestPatterns::default(),
            compiled_patterns: HashMap::new(),
        };
        engine.compile_patterns();
        engine
    }

    /// Compile regex patterns for performance
    fn compile_patterns(&mut self) {
        // Compile suspicious URL patterns
        for (i, pattern) in self.url_patterns.suspicious_patterns.iter().enumerate() {
            if let Ok(regex) = Regex::new(pattern) {
                self.compiled_patterns.insert(format!("suspicious_{}", i), regex);
            }
        }

        // Compile phishing patterns
        for (i, pattern) in self.url_patterns.phishing_patterns.iter().enumerate() {
            if let Ok(regex) = Regex::new(pattern) {
                self.compiled_patterns.insert(format!("phishing_{}", i), regex);
            }
        }

        // Compile malware patterns
        for (i, pattern) in self.url_patterns.malware_patterns.iter().enumerate() {
            if let Ok(regex) = Regex::new(pattern) {
                self.compiled_patterns.insert(format!("malware_{}", i), regex);
            }
        }
    }

    /// Validate URL against malicious patterns
    pub fn validate_url(&self, url: &str) -> LMDResult<Vec<PolicyViolation>> {
        let mut violations = Vec::new();
        let url_lower = url.to_lowercase();

        // Check blacklisted domains
        for domain in &self.url_patterns.blacklisted_domains {
            if url_lower.contains(domain) {
                violations.push(PolicyViolation {
                    severity: ViolationSeverity::Critical,
                    category: ViolationCategory::UrlValidation,
                    message: format!("URL contains blacklisted domain: {}", domain),
                    recommendation: "Remove or replace with trusted domain".to_string(),
                    location: Some(url.to_string()),
                });
            }
        }

        // Check suspicious patterns
        for (key, regex) in &self.compiled_patterns {
            if key.starts_with("suspicious_") && regex.is_match(url) {
                violations.push(PolicyViolation {
                    severity: ViolationSeverity::High,
                    category: ViolationCategory::UrlValidation,
                    message: "URL matches suspicious pattern".to_string(),
                    recommendation: "Review URL for potential security risks".to_string(),
                    location: Some(url.to_string()),
                });
            } else if key.starts_with("phishing_") && regex.is_match(url) {
                violations.push(PolicyViolation {
                    severity: ViolationSeverity::Critical,
                    category: ViolationCategory::UrlValidation,
                    message: "URL matches known phishing pattern".to_string(),
                    recommendation: "Block this URL immediately".to_string(),
                    location: Some(url.to_string()),
                });
            } else if key.starts_with("malware_") && regex.is_match(url) {
                violations.push(PolicyViolation {
                    severity: ViolationSeverity::Critical,
                    category: ViolationCategory::UrlValidation,
                    message: "URL matches malware distribution pattern".to_string(),
                    recommendation: "Block this URL immediately".to_string(),
                    location: Some(url.to_string()),
                });
            }
        }

        Ok(violations)
    }

    /// Test content for XSS vulnerabilities
    pub fn test_xss_vulnerability(&self, content: &str) -> LMDResult<Vec<PolicyViolation>> {
        let mut violations = Vec::new();

        // Test basic payloads
        for payload in &self.xss_patterns.basic_payloads {
            if content.contains(payload) {
                violations.push(PolicyViolation {
                    severity: ViolationSeverity::Critical,
                    category: ViolationCategory::XssProtection,
                    message: "Content contains unescaped XSS payload".to_string(),
                    recommendation: "Properly escape or sanitize user input".to_string(),
                    location: Some(payload.clone()),
                });
            }
        }

        // Test advanced payloads
        for payload in &self.xss_patterns.advanced_payloads {
            if content.contains(payload) {
                violations.push(PolicyViolation {
                    severity: ViolationSeverity::Critical,
                    category: ViolationCategory::XssProtection,
                    message: "Content contains advanced XSS payload".to_string(),
                    recommendation: "Implement comprehensive input sanitization".to_string(),
                    location: Some(payload.clone()),
                });
            }
        }

        // Test event handler payloads
        for payload in &self.xss_patterns.event_handler_payloads {
            if content.contains(payload) {
                violations.push(PolicyViolation {
                    severity: ViolationSeverity::High,
                    category: ViolationCategory::XssProtection,
                    message: "Content contains event handler XSS payload".to_string(),
                    recommendation: "Strip or escape event handlers from user input".to_string(),
                    location: Some(payload.clone()),
                });
            }
        }

        // Test encoded payloads
        for payload in &self.xss_patterns.encoded_payloads {
            if content.contains(payload) {
                violations.push(PolicyViolation {
                    severity: ViolationSeverity::High,
                    category: ViolationCategory::XssProtection,
                    message: "Content contains encoded XSS payload".to_string(),
                    recommendation: "Decode and sanitize user input before processing".to_string(),
                    location: Some(payload.clone()),
                });
            }
        }

        Ok(violations)
    }

    /// Validate CSP configuration
    pub fn validate_csp(&self) -> Vec<PolicyViolation> {
        self.csp.validate()
    }

    /// Generate security headers
    pub fn generate_security_headers(&self) -> HashMap<String, String> {
        let mut headers = HashMap::new();
        
        // Content Security Policy
        headers.insert(
            "Content-Security-Policy".to_string(),
            self.csp.to_header_string(),
        );
        
        // X-Content-Type-Options
        headers.insert(
            "X-Content-Type-Options".to_string(),
            "nosniff".to_string(),
        );
        
        // X-Frame-Options
        headers.insert(
            "X-Frame-Options".to_string(),
            "DENY".to_string(),
        );
        
        // X-XSS-Protection
        headers.insert(
            "X-XSS-Protection".to_string(),
            "1; mode=block".to_string(),
        );
        
        // Referrer Policy
        headers.insert(
            "Referrer-Policy".to_string(),
            "strict-origin-when-cross-origin".to_string(),
        );
        
        // Permissions Policy
        headers.insert(
            "Permissions-Policy".to_string(),
            "geolocation=(), microphone=(), camera=()".to_string(),
        );

        headers
    }

    /// Comprehensive security audit
    pub fn security_audit(&self, html_content: &str, urls: &[&str]) -> LMDResult<SecurityAuditReport> {
        let mut violations = Vec::new();

        // Validate CSP
        violations.extend(self.validate_csp());

        // Test for XSS vulnerabilities
        violations.extend(self.test_xss_vulnerability(html_content)?);

        // Validate URLs
        for url in urls {
            violations.extend(self.validate_url(url)?);
        }

        // Categorize violations by severity
        let mut critical_count = 0;
        let mut high_count = 0;
        let mut medium_count = 0;
        let mut low_count = 0;
        let mut info_count = 0;

        for violation in &violations {
            match violation.severity {
                ViolationSeverity::Critical => critical_count += 1,
                ViolationSeverity::High => high_count += 1,
                ViolationSeverity::Medium => medium_count += 1,
                ViolationSeverity::Low => low_count += 1,
                ViolationSeverity::Info => info_count += 1,
            }
        }

        Ok(SecurityAuditReport {
            violations,
            summary: AuditSummary {
                total_violations: critical_count + high_count + medium_count + low_count + info_count,
                critical_count,
                high_count,
                medium_count,
                low_count,
                info_count,
            },
            security_headers: self.generate_security_headers(),
            csp_header: self.csp.to_header_string(),
        })
    }
}

/// Security audit report
#[derive(Debug, Serialize, Deserialize)]
pub struct SecurityAuditReport {
    pub violations: Vec<PolicyViolation>,
    pub summary: AuditSummary,
    pub security_headers: HashMap<String, String>,
    pub csp_header: String,
}

/// Audit summary statistics
#[derive(Debug, Serialize, Deserialize)]
pub struct AuditSummary {
    pub total_violations: usize,
    pub critical_count: usize,
    pub high_count: usize,
    pub medium_count: usize,
    pub low_count: usize,
    pub info_count: usize,
}

impl SecurityAuditReport {
    /// Check if audit passed (no critical or high severity violations)
    pub fn passed(&self) -> bool {
        self.summary.critical_count == 0 && self.summary.high_count == 0
    }

    /// Get security score (0-100)
    pub fn security_score(&self) -> u8 {
        let total_weighted = self.summary.critical_count * 10 
            + self.summary.high_count * 5 
            + self.summary.medium_count * 2 
            + self.summary.low_count * 1;
        
        if total_weighted == 0 {
            100
        } else {
            std::cmp::max(0, 100 - total_weighted as i32) as u8
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_csp() {
        let csp = ContentSecurityPolicy::default();
        let header = csp.to_header_string();
        
        assert!(header.contains("default-src 'self'"));
        assert!(header.contains("script-src 'self'"));
        assert!(header.contains("object-src 'none'"));
        assert!(header.contains("upgrade-insecure-requests"));
    }

    #[test]
    fn test_csp_validation() {
        let mut csp = ContentSecurityPolicy::default();
        csp.script_src.push("'unsafe-inline'".to_string());
        
        let violations = csp.validate();
        assert!(!violations.is_empty());
        
        let has_unsafe_inline_violation = violations.iter()
            .any(|v| v.message.contains("Unsafe inline scripts"));
        assert!(has_unsafe_inline_violation);
    }

    #[test]
    fn test_url_validation() {
        let engine = SecurityPolicyEngine::new();
        
        // Test malicious JavaScript URL
        let violations = engine.validate_url("javascript:alert('xss')").unwrap();
        assert!(!violations.is_empty());
        
        // Test safe HTTPS URL
        let violations = engine.validate_url("https://example.com").unwrap();
        assert!(violations.is_empty());
    }

    #[test]
    fn test_xss_detection() {
        let engine = SecurityPolicyEngine::new();
        
        // Test XSS payload detection
        let violations = engine.test_xss_vulnerability("<script>alert('xss')</script>").unwrap();
        assert!(!violations.is_empty());
        
        // Test safe content
        let violations = engine.test_xss_vulnerability("Hello world").unwrap();
        assert!(violations.is_empty());
    }

    #[test]
    fn test_security_audit() {
        let engine = SecurityPolicyEngine::new();
        let html_content = "<script>alert('xss')</script>";
        let urls = vec!["javascript:alert(1)", "https://example.com"];
        
        let report = engine.security_audit(html_content, &urls).unwrap();
        
        assert!(!report.passed());
        assert!(report.summary.total_violations > 0);
        assert!(report.security_score() < 100);
    }

    #[test]
    fn test_security_headers() {
        let engine = SecurityPolicyEngine::new();
        let headers = engine.generate_security_headers();
        
        assert!(headers.contains_key("Content-Security-Policy"));
        assert!(headers.contains_key("X-Content-Type-Options"));
        assert!(headers.contains_key("X-Frame-Options"));
        assert!(headers.contains_key("X-XSS-Protection"));
        
        assert_eq!(headers.get("X-Content-Type-Options").unwrap(), "nosniff");
        assert_eq!(headers.get("X-Frame-Options").unwrap(), "DENY");
    }
}