/// Security utilities for preventing XSS and other vulnerabilities
use crate::error::*;

pub mod sandbox;
pub mod policy;
pub mod fuzzing;

pub use sandbox::{Sandbox, SandboxConfig, SecurityViolation, SecurityReport, ViolationType, ResourceLimits};
pub use policy::{
    SecurityPolicyEngine, ContentSecurityPolicy, PolicyViolation, ViolationSeverity,
    ViolationCategory, SecurityAuditReport, AuditSummary, MaliciousUrlPatterns, XssTestPatterns
};
pub use fuzzing::{
    FuzzingEngine, FuzzingConfig, FuzzTestCase, FuzzResult, FuzzingReport, FuzzingSummary,
    MutationStrategy, TestOutcome, CrashInfo, CrashType, CoverageInfo
};

/// List of potentially dangerous URL schemes that should be blocked
const DANGEROUS_SCHEMES: &[&str] = &[
    "javascript:",
    "vbscript:",
    "data:",
    "blob:",
    "file:",
];

/// List of safe URL schemes that are always allowed
const SAFE_SCHEMES: &[&str] = &[
    "http:",
    "https:",
    "ftp:",
    "ftps:",
    "mailto:",
    "tel:",
    "sms:",
    "#", // Fragment links
    "/", // Relative URLs
    "./", // Relative URLs
    "../", // Relative URLs
];

/// Validates a URL to prevent XSS attacks
/// 
/// Returns Ok(true) if the URL is safe, Ok(false) if it should be blocked,
/// or Err if there's an error processing the URL.
pub fn validate_url(url: &str) -> LMDResult<bool> {
    if url.is_empty() {
        return Ok(false);
    }

    let url_lower = url.to_lowercase();
    
    // Check for dangerous schemes
    for dangerous_scheme in DANGEROUS_SCHEMES {
        if url_lower.starts_with(dangerous_scheme) {
            return Ok(false);
        }
    }
    
    // Check for safe schemes
    for safe_scheme in SAFE_SCHEMES {
        if url_lower.starts_with(safe_scheme) {
            return Ok(true);
        }
    }
    
    // If URL doesn't start with a scheme, it's likely a relative URL
    // Check if it contains dangerous patterns
    if !url_lower.contains(':') {
        // Relative URLs are generally safe
        return Ok(true);
    }
    
    // For unknown schemes, be conservative and block them
    Ok(false)
}

/// Sanitizes a URL by removing dangerous content
/// 
/// Returns the sanitized URL, or a safe fallback if the URL is dangerous
pub fn sanitize_url(url: &str) -> String {
    match validate_url(url) {
        Ok(true) => url.to_string(),
        Ok(false) => {
            // Replace dangerous URLs with a safe fallback
            "#unsafe-url-blocked".to_string()
        }
        Err(_) => {
            // On error, use safe fallback
            "#url-validation-error".to_string()
        }
    }
}

/// Additional validation for URL attributes to prevent attribute injection
pub fn validate_url_attribute(url: &str) -> LMDResult<bool> {
    // Check for dangerous characters that could break out of attributes
    let dangerous_chars = ['"', '\'', '<', '>', '\n', '\r', '\t'];
    
    if url.chars().any(|c| dangerous_chars.contains(&c)) {
        return Ok(false);
    }
    
    validate_url(url)
}

/// Sanitizes URL for use in HTML attributes
pub fn sanitize_url_attribute(url: &str) -> String {
    match validate_url_attribute(url) {
        Ok(true) => url.to_string(),
        Ok(false) => "#unsafe-url-blocked".to_string(),
        Err(_) => "#url-validation-error".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_urls() {
        assert!(validate_url("https://example.com").unwrap());
        assert!(validate_url("http://example.com").unwrap());
        assert!(validate_url("mailto:test@example.com").unwrap());
        assert!(validate_url("/relative/path").unwrap());
        assert!(validate_url("./relative/path").unwrap());
        assert!(validate_url("../relative/path").unwrap());
        assert!(validate_url("#fragment").unwrap());
        assert!(validate_url("ftp://example.com").unwrap());
    }

    #[test]
    fn test_dangerous_urls() {
        assert!(!validate_url("javascript:alert('xss')").unwrap());
        assert!(!validate_url("vbscript:msgbox('xss')").unwrap());
        assert!(!validate_url("data:text/html,<script>alert('xss')</script>").unwrap());
        assert!(!validate_url("javascript:void(0)").unwrap());
        assert!(!validate_url("JAVASCRIPT:alert('xss')").unwrap()); // Case insensitive
        assert!(!validate_url("blob:null").unwrap());
        assert!(!validate_url("file:///etc/passwd").unwrap());
    }

    #[test]
    fn test_edge_cases() {
        assert!(!validate_url("").unwrap());
        assert!(!validate_url("unknown-scheme:test").unwrap());
        assert!(validate_url("relative-without-scheme").unwrap());
    }

    #[test]
    fn test_attribute_injection() {
        assert!(!validate_url_attribute("http://example.com\"onclick=\"alert('xss')").unwrap());
        assert!(!validate_url_attribute("http://example.com'onclick='alert('xss')").unwrap());
        assert!(!validate_url_attribute("http://example.com<script>").unwrap());
        assert!(!validate_url_attribute("http://example.com\nonclick=alert").unwrap());
    }

    #[test]
    fn test_sanitization() {
        assert_eq!(sanitize_url("https://example.com"), "https://example.com");
        assert_eq!(sanitize_url("javascript:alert('xss')"), "#unsafe-url-blocked");
        assert_eq!(sanitize_url_attribute("http://example.com\""), "#unsafe-url-blocked");
    }
}