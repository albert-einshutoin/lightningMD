/// Security module for LightningMD
/// Provides comprehensive security features including sandboxing, policy enforcement,
/// and vulnerability detection.

pub mod sandbox;
pub mod policy;
pub mod fuzzing;
pub mod monitoring;
pub mod compliance;

pub use sandbox::{Sandbox, SandboxConfig, SecurityViolation, SecurityReport, ViolationType, ResourceLimits};
pub use policy::{
    SecurityPolicyEngine, ContentSecurityPolicy, PolicyViolation, ViolationSeverity,
    ViolationCategory, SecurityAuditReport, AuditSummary, MaliciousUrlPatterns, XssTestPatterns
};
pub use fuzzing::{
    FuzzingEngine, FuzzingConfig, FuzzTestCase, FuzzResult, FuzzingReport, FuzzingSummary,
    MutationStrategy, TestOutcome, CrashInfo, CrashType, CoverageInfo
};
pub use monitoring::{
    SecurityMonitor, MonitoringConfig, SecurityEvent, SecurityEventType, SecurityMetrics,
    ThreatLevel, SecurityAlert, AlertType, AlertHandler, ConsoleAlertHandler, LogAlertHandler,
    WebhookAlertHandler
};
pub use compliance::{
    ComplianceEngine, ComplianceFramework, ComplianceRequirement, ComplianceRule,
    ComplianceResult, ComplianceReport, ComplianceContext, ComplianceRecommendation
};

use crate::error::*;

/// Comprehensive security validator that combines all security features
pub struct SecurityValidator {
    /// Sandbox for safe execution
    pub sandbox: Sandbox,
    /// Policy engine for security rules
    pub policy_engine: SecurityPolicyEngine,
}

impl Default for SecurityValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl SecurityValidator {
    /// Create a new security validator with default configuration
    pub fn new() -> Self {
        Self {
            sandbox: Sandbox::new(),
            policy_engine: SecurityPolicyEngine::new(),
        }
    }

    /// Create a security validator with custom configuration
    pub fn with_config(sandbox_config: SandboxConfig, csp: ContentSecurityPolicy) -> Self {
        Self {
            sandbox: Sandbox::with_config(sandbox_config),
            policy_engine: SecurityPolicyEngine::with_csp(csp),
        }
    }

    /// Perform comprehensive security validation
    pub fn validate_content(&self, content: &str, urls: &[&str]) -> LMDResult<ValidationResult> {
        // Run sandbox analysis
        let sandbox_report = self.sandbox.analyze_content(content)?;
        
        // Run policy engine audit
        let policy_report = self.policy_engine.security_audit(content, urls)?;
        
        // Combine results
        let mut all_violations = Vec::new();
        
        // Convert sandbox violations to policy violations
        for violation in &sandbox_report.violations {
            all_violations.push(PolicyViolation {
                severity: match violation.violation_type {
                    ViolationType::XssAttempt => ViolationSeverity::Critical,
                    ViolationType::ResourceExhaustion => ViolationSeverity::High,
                    ViolationType::UnauthorizedAccess => ViolationSeverity::High,
                    ViolationType::MaliciousCode => ViolationSeverity::Critical,
                    ViolationType::PolicyViolation => ViolationSeverity::Medium,
                },
                category: ViolationCategory::XssProtection,
                message: violation.message.clone(),
                recommendation: violation.recommendation.clone(),
                location: violation.location.clone(),
            });
        }
        
        // Add policy violations
        all_violations.extend(policy_report.violations);
        
        // Calculate overall security score
        let total_critical = all_violations.iter().filter(|v| v.severity == ViolationSeverity::Critical).count();
        let total_high = all_violations.iter().filter(|v| v.severity == ViolationSeverity::High).count();
        let total_medium = all_violations.iter().filter(|v| v.severity == ViolationSeverity::Medium).count();
        let total_low = all_violations.iter().filter(|v| v.severity == ViolationSeverity::Low).count();
        
        let security_score = if total_critical > 0 || total_high > 0 {
            0
        } else if total_medium > 5 {
            50
        } else if total_medium > 0 || total_low > 10 {
            75
        } else {
            100
        };

        Ok(ValidationResult {
            passed: total_critical == 0 && total_high == 0,
            security_score,
            violations: all_violations,
            sandbox_report,
            policy_report,
        })
    }

    /// Quick security check for common vulnerabilities
    pub fn quick_check(&self, content: &str) -> LMDResult<bool> {
        // Check for obvious XSS patterns
        let xss_violations = self.policy_engine.test_xss_vulnerability(content)?;
        if !xss_violations.is_empty() {
            return Ok(false);
        }

        // Check for malicious patterns in sandbox
        let sandbox_violations = self.sandbox.quick_scan(content)?;
        if !sandbox_violations.is_empty() {
            return Ok(false);
        }

        Ok(true)
    }

    /// Generate security recommendations
    pub fn generate_recommendations(&self, violations: &[PolicyViolation]) -> Vec<SecurityRecommendation> {
        let mut recommendations = Vec::new();
        let mut seen_recommendations = std::collections::HashSet::new();

        for violation in violations {
            // Avoid duplicate recommendations
            if seen_recommendations.contains(&violation.recommendation) {
                continue;
            }
            seen_recommendations.insert(violation.recommendation.clone());

            let priority = match violation.severity {
                ViolationSeverity::Critical => RecommendationPriority::Urgent,
                ViolationSeverity::High => RecommendationPriority::High,
                ViolationSeverity::Medium => RecommendationPriority::Medium,
                ViolationSeverity::Low => RecommendationPriority::Low,
                ViolationSeverity::Info => RecommendationPriority::Info,
            };

            recommendations.push(SecurityRecommendation {
                priority,
                category: violation.category.clone(),
                title: format!("Fix {}", violation.category),
                description: violation.recommendation.clone(),
                affected_locations: vec![violation.location.clone().unwrap_or_default()],
            });
        }

        // Sort by priority
        recommendations.sort_by(|a, b| {
            let a_priority = match a.priority {
                RecommendationPriority::Urgent => 0,
                RecommendationPriority::High => 1,
                RecommendationPriority::Medium => 2,
                RecommendationPriority::Low => 3,
                RecommendationPriority::Info => 4,
            };
            let b_priority = match b.priority {
                RecommendationPriority::Urgent => 0,
                RecommendationPriority::High => 1,
                RecommendationPriority::Medium => 2,
                RecommendationPriority::Low => 3,
                RecommendationPriority::Info => 4,
            };
            a_priority.cmp(&b_priority)
        });

        recommendations
    }
}

/// Complete validation result
#[derive(Debug)]
pub struct ValidationResult {
    pub passed: bool,
    pub security_score: u8,
    pub violations: Vec<PolicyViolation>,
    pub sandbox_report: SecurityReport,
    pub policy_report: SecurityAuditReport,
}

/// Security recommendation
#[derive(Debug, Clone)]
pub struct SecurityRecommendation {
    pub priority: RecommendationPriority,
    pub category: ViolationCategory,
    pub title: String,
    pub description: String,
    pub affected_locations: Vec<String>,
}

/// Recommendation priority levels
#[derive(Debug, Clone, PartialEq)]
pub enum RecommendationPriority {
    Urgent,
    High,
    Medium,
    Low,
    Info,
}

impl std::fmt::Display for RecommendationPriority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RecommendationPriority::Urgent => write!(f, "URGENT"),
            RecommendationPriority::High => write!(f, "HIGH"),
            RecommendationPriority::Medium => write!(f, "MEDIUM"),
            RecommendationPriority::Low => write!(f, "LOW"),
            RecommendationPriority::Info => write!(f, "INFO"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_validator_creation() {
        let validator = SecurityValidator::new();
        assert!(validator.quick_check("Hello world").unwrap());
    }

    #[test]
    fn test_security_validator_xss_detection() {
        let validator = SecurityValidator::new();
        assert!(!validator.quick_check("<script>alert('xss')</script>").unwrap());
    }

    #[test]
    fn test_comprehensive_validation() {
        let validator = SecurityValidator::new();
        let content = "<script>alert('xss')</script>";
        let urls = vec!["javascript:alert(1)"];
        
        let result = validator.validate_content(content, &urls).unwrap();
        assert!(!result.passed);
        assert!(result.security_score < 100);
        assert!(!result.violations.is_empty());
    }

    #[test]
    fn test_recommendations_generation() {
        let validator = SecurityValidator::new();
        let violations = vec![
            PolicyViolation {
                severity: ViolationSeverity::Critical,
                category: ViolationCategory::XssProtection,
                message: "XSS vulnerability found".to_string(),
                recommendation: "Escape user input".to_string(),
                location: Some("line 1".to_string()),
            }
        ];

        let recommendations = validator.generate_recommendations(&violations);
        assert!(!recommendations.is_empty());
        assert_eq!(recommendations[0].priority, RecommendationPriority::Urgent);
    }
}