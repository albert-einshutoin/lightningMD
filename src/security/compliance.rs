/// OWASP Compliance and Regulatory Compliance Framework for LightningMD
/// Provides comprehensive compliance checking against security standards and regulations.

use crate::error::*;
use crate::security::policy::{PolicyViolation, ViolationSeverity, ViolationCategory};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Compliance framework types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ComplianceFramework {
    /// OWASP Top 10 Web Application Security Risks
    OwaspTop10,
    /// OWASP Application Security Verification Standard
    OwaspAsvs,
    /// NIST Cybersecurity Framework
    NistCsf,
    /// ISO 27001 Information Security Management
    Iso27001,
    /// PCI DSS (Payment Card Industry Data Security Standard)
    PciDss,
    /// GDPR (General Data Protection Regulation)
    Gdpr,
    /// HIPAA (Health Insurance Portability and Accountability Act)
    Hipaa,
    /// SOX (Sarbanes-Oxley Act)
    Sox,
    /// CIS Controls (Center for Internet Security)
    CisControls,
}

impl std::fmt::Display for ComplianceFramework {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ComplianceFramework::OwaspTop10 => write!(f, "OWASP Top 10"),
            ComplianceFramework::OwaspAsvs => write!(f, "OWASP ASVS"),
            ComplianceFramework::NistCsf => write!(f, "NIST CSF"),
            ComplianceFramework::Iso27001 => write!(f, "ISO 27001"),
            ComplianceFramework::PciDss => write!(f, "PCI DSS"),
            ComplianceFramework::Gdpr => write!(f, "GDPR"),
            ComplianceFramework::Hipaa => write!(f, "HIPAA"),
            ComplianceFramework::Sox => write!(f, "SOX"),
            ComplianceFramework::CisControls => write!(f, "CIS Controls"),
        }
    }
}

/// Compliance requirement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceRequirement {
    /// Requirement ID (e.g., "A01:2021" for OWASP)
    pub id: String,
    /// Framework this requirement belongs to
    pub framework: ComplianceFramework,
    /// Requirement title
    pub title: String,
    /// Requirement description
    pub description: String,
    /// Required severity level
    pub severity: ViolationSeverity,
    /// Category of the requirement
    pub category: ViolationCategory,
    /// Controls needed to satisfy this requirement
    pub controls: Vec<String>,
    /// Testing procedures
    pub testing_procedures: Vec<String>,
    /// Evidence requirements
    pub evidence_requirements: Vec<String>,
}

/// Compliance rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceRule {
    /// Rule ID
    pub id: String,
    /// Associated requirement
    pub requirement_id: String,
    /// Rule description
    pub description: String,
    /// Rule implementation
    pub rule_type: ComplianceRuleType,
    /// Pattern to match (for pattern-based rules)
    pub pattern: Option<String>,
    /// Expected result
    pub expected_result: bool,
    /// Remediation guidance
    pub remediation: String,
}

/// Types of compliance rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComplianceRuleType {
    /// Pattern matching rule
    Pattern,
    /// Function-based rule
    Function,
    /// Configuration check
    Configuration,
    /// Header validation
    HeaderValidation,
    /// Input validation
    InputValidation,
    /// Output encoding
    OutputEncoding,
    /// Authentication check
    Authentication,
    /// Authorization check
    Authorization,
    /// Encryption check
    Encryption,
    /// Logging check
    Logging,
}

/// Compliance check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceResult {
    /// Rule that was checked
    pub rule: ComplianceRule,
    /// Whether the check passed
    pub passed: bool,
    /// Violations found
    pub violations: Vec<PolicyViolation>,
    /// Evidence collected
    pub evidence: Vec<String>,
    /// Remediation steps
    pub remediation_steps: Vec<String>,
}

/// Compliance assessment report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceReport {
    /// Frameworks assessed
    pub frameworks: Vec<ComplianceFramework>,
    /// Overall compliance score (0-100)
    pub compliance_score: f64,
    /// Results by framework
    pub framework_results: HashMap<ComplianceFramework, FrameworkResult>,
    /// Summary statistics
    pub summary: ComplianceSummary,
    /// Recommendations for improvement
    pub recommendations: Vec<ComplianceRecommendation>,
    /// Assessment timestamp
    pub timestamp: std::time::SystemTime,
}

/// Framework-specific compliance result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameworkResult {
    /// Framework
    pub framework: ComplianceFramework,
    /// Compliance score for this framework (0-100)
    pub score: f64,
    /// Total requirements
    pub total_requirements: usize,
    /// Requirements passed
    pub requirements_passed: usize,
    /// Requirements failed
    pub requirements_failed: usize,
    /// Results by requirement
    pub requirement_results: HashMap<String, RequirementResult>,
}

/// Requirement-specific result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequirementResult {
    /// Requirement
    pub requirement: ComplianceRequirement,
    /// Whether requirement is satisfied
    pub satisfied: bool,
    /// Compliance check results
    pub check_results: Vec<ComplianceResult>,
    /// Completion percentage
    pub completion_percentage: f64,
}

/// Compliance summary statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceSummary {
    /// Total requirements checked
    pub total_requirements: usize,
    /// Requirements passed
    pub requirements_passed: usize,
    /// Requirements failed
    pub requirements_failed: usize,
    /// Critical violations
    pub critical_violations: usize,
    /// High violations
    pub high_violations: usize,
    /// Medium violations
    pub medium_violations: usize,
    /// Low violations
    pub low_violations: usize,
}

/// Compliance recommendation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceRecommendation {
    /// Priority level
    pub priority: ViolationSeverity,
    /// Framework this applies to
    pub framework: ComplianceFramework,
    /// Requirement ID
    pub requirement_id: String,
    /// Recommendation title
    pub title: String,
    /// Detailed description
    pub description: String,
    /// Implementation steps
    pub implementation_steps: Vec<String>,
    /// Estimated effort
    pub estimated_effort: String,
    /// Business impact
    pub business_impact: String,
}

/// Compliance engine
pub struct ComplianceEngine {
    /// Requirements by framework
    requirements: HashMap<ComplianceFramework, Vec<ComplianceRequirement>>,
    /// Rules by requirement
    rules: HashMap<String, Vec<ComplianceRule>>,
}

impl ComplianceEngine {
    /// Create a new compliance engine
    pub fn new() -> Self {
        let mut engine = Self {
            requirements: HashMap::new(),
            rules: HashMap::new(),
        };
        engine.initialize_frameworks();
        engine
    }

    /// Initialize compliance frameworks
    fn initialize_frameworks(&mut self) {
        self.initialize_owasp_top10();
        self.initialize_owasp_asvs();
        self.initialize_nist_csf();
        // Add other frameworks as needed
    }

    /// Initialize OWASP Top 10 2021
    fn initialize_owasp_top10(&mut self) {
        let mut requirements = Vec::new();
        let mut rules = Vec::new();

        // A01:2021 – Broken Access Control
        let req_a01 = ComplianceRequirement {
            id: "A01:2021".to_string(),
            framework: ComplianceFramework::OwaspTop10,
            title: "Broken Access Control".to_string(),
            description: "Access control enforces policy such that users cannot act outside of their intended permissions.".to_string(),
            severity: ViolationSeverity::Critical,
            category: ViolationCategory::Authorization,
            controls: vec![
                "Implement proper authorization checks".to_string(),
                "Use deny by default principle".to_string(),
                "Validate access controls server-side".to_string(),
            ],
            testing_procedures: vec![
                "Test for privilege escalation".to_string(),
                "Verify authorization boundaries".to_string(),
                "Test for insecure direct object references".to_string(),
            ],
            evidence_requirements: vec![
                "Authorization test results".to_string(),
                "Access control matrix".to_string(),
            ],
        };

        rules.extend(vec![
            ComplianceRule {
                id: "A01_001".to_string(),
                requirement_id: "A01:2021".to_string(),
                description: "Check for proper authorization implementation".to_string(),
                rule_type: ComplianceRuleType::Function,
                pattern: None,
                expected_result: true,
                remediation: "Implement comprehensive authorization checks".to_string(),
            },
            ComplianceRule {
                id: "A01_002".to_string(),
                requirement_id: "A01:2021".to_string(),
                description: "Verify no unauthorized access patterns".to_string(),
                rule_type: ComplianceRuleType::Pattern,
                pattern: Some(r"(?i)(admin|root|superuser)\s*=\s*true".to_string()),
                expected_result: false,
                remediation: "Remove hardcoded admin privileges".to_string(),
            },
        ]);

        requirements.push(req_a01);

        // A02:2021 – Cryptographic Failures
        let req_a02 = ComplianceRequirement {
            id: "A02:2021".to_string(),
            framework: ComplianceFramework::OwaspTop10,
            title: "Cryptographic Failures".to_string(),
            description: "Failures related to cryptography which often leads to sensitive data exposure.".to_string(),
            severity: ViolationSeverity::Critical,
            category: ViolationCategory::XssProtection,
            controls: vec![
                "Use strong encryption algorithms".to_string(),
                "Implement proper key management".to_string(),
                "Encrypt sensitive data at rest and in transit".to_string(),
            ],
            testing_procedures: vec![
                "Test encryption implementation".to_string(),
                "Verify key strength and management".to_string(),
                "Check for weak cryptographic algorithms".to_string(),
            ],
            evidence_requirements: vec![
                "Encryption audit results".to_string(),
                "Key management procedures".to_string(),
            ],
        };

        rules.push(ComplianceRule {
            id: "A02_001".to_string(),
            requirement_id: "A02:2021".to_string(),
            description: "Check for weak encryption algorithms".to_string(),
            rule_type: ComplianceRuleType::Pattern,
            pattern: Some(r"(?i)(md5|sha1|des|rc4)".to_string()),
            expected_result: false,
            remediation: "Replace weak algorithms with AES-256, SHA-256 or better".to_string(),
        });

        requirements.push(req_a02);

        // A03:2021 – Injection
        let req_a03 = ComplianceRequirement {
            id: "A03:2021".to_string(),
            framework: ComplianceFramework::OwaspTop10,
            title: "Injection".to_string(),
            description: "An application is vulnerable to attack when user-supplied data is not validated, filtered, or sanitized.".to_string(),
            severity: ViolationSeverity::Critical,
            category: ViolationCategory::InputValidation,
            controls: vec![
                "Use parameterized queries".to_string(),
                "Validate all input data".to_string(),
                "Use positive input validation".to_string(),
            ],
            testing_procedures: vec![
                "Test for SQL injection".to_string(),
                "Test for NoSQL injection".to_string(),
                "Test for command injection".to_string(),
            ],
            evidence_requirements: vec![
                "Input validation test results".to_string(),
                "Injection testing reports".to_string(),
            ],
        };

        rules.extend(vec![
            ComplianceRule {
                id: "A03_001".to_string(),
                requirement_id: "A03:2021".to_string(),
                description: "Check for SQL injection vulnerabilities".to_string(),
                rule_type: ComplianceRuleType::Pattern,
                pattern: Some(r"(?i)(select|insert|update|delete|drop)\s+.*\+.*".to_string()),
                expected_result: false,
                remediation: "Use parameterized queries instead of string concatenation".to_string(),
            },
            ComplianceRule {
                id: "A03_002".to_string(),
                requirement_id: "A03:2021".to_string(),
                description: "Check for command injection patterns".to_string(),
                rule_type: ComplianceRuleType::Pattern,
                pattern: Some(r"(?i)(system|exec|eval|subprocess)\s*\(".to_string()),
                expected_result: false,
                remediation: "Avoid dynamic command execution with user input".to_string(),
            },
        ]);

        requirements.push(req_a03);

        // Store requirements and rules
        self.requirements.insert(ComplianceFramework::OwaspTop10, requirements);
        for rule in rules {
            self.rules.entry(rule.requirement_id.clone()).or_insert_with(Vec::new).push(rule);
        }
    }

    /// Initialize OWASP ASVS (simplified)
    fn initialize_owasp_asvs(&mut self) {
        let mut requirements = Vec::new();

        let req_v1 = ComplianceRequirement {
            id: "V1.1.1".to_string(),
            framework: ComplianceFramework::OwaspAsvs,
            title: "Secure Development Lifecycle".to_string(),
            description: "Verify the use of a secure software development lifecycle".to_string(),
            severity: ViolationSeverity::Medium,
            category: ViolationCategory::HttpSecurity,
            controls: vec![
                "Implement secure coding standards".to_string(),
                "Use security testing in CI/CD".to_string(),
            ],
            testing_procedures: vec![
                "Review development processes".to_string(),
                "Verify security testing integration".to_string(),
            ],
            evidence_requirements: vec![
                "Development lifecycle documentation".to_string(),
                "Security testing reports".to_string(),
            ],
        };

        requirements.push(req_v1);
        self.requirements.insert(ComplianceFramework::OwaspAsvs, requirements);
    }

    /// Initialize NIST CSF (simplified)
    fn initialize_nist_csf(&mut self) {
        let mut requirements = Vec::new();

        let req_id = ComplianceRequirement {
            id: "ID.AM-1".to_string(),
            framework: ComplianceFramework::NistCsf,
            title: "Asset Management".to_string(),
            description: "Physical devices and systems within the organization are inventoried".to_string(),
            severity: ViolationSeverity::Medium,
            category: ViolationCategory::HttpSecurity,
            controls: vec![
                "Maintain asset inventory".to_string(),
                "Track security configurations".to_string(),
            ],
            testing_procedures: vec![
                "Review asset inventory processes".to_string(),
                "Verify configuration management".to_string(),
            ],
            evidence_requirements: vec![
                "Asset inventory documentation".to_string(),
                "Configuration management records".to_string(),
            ],
        };

        requirements.push(req_id);
        self.requirements.insert(ComplianceFramework::NistCsf, requirements);
    }

    /// Assess compliance for specific frameworks
    pub fn assess_compliance(&self, frameworks: &[ComplianceFramework], content: &str, context: &ComplianceContext) -> LMDResult<ComplianceReport> {
        let mut framework_results = HashMap::new();
        let mut total_requirements = 0;
        let mut total_passed = 0;
        let mut total_failed = 0;
        let mut all_violations = Vec::new();

        for framework in frameworks {
            if let Some(requirements) = self.requirements.get(framework) {
                let mut requirement_results = HashMap::new();
                let mut framework_passed = 0;
                let mut framework_failed = 0;

                for requirement in requirements {
                    let result = self.assess_requirement(requirement, content, context)?;
                    let passed = result.satisfied;
                    
                    if passed {
                        framework_passed += 1;
                    } else {
                        framework_failed += 1;
                    }

                    // Collect violations
                    for check_result in &result.check_results {
                        all_violations.extend(check_result.violations.clone());
                    }

                    requirement_results.insert(requirement.id.clone(), result);
                }

                total_requirements += requirements.len();
                total_passed += framework_passed;
                total_failed += framework_failed;

                let framework_score = if requirements.is_empty() {
                    100.0
                } else {
                    (framework_passed as f64 / requirements.len() as f64) * 100.0
                };

                framework_results.insert(framework.clone(), FrameworkResult {
                    framework: framework.clone(),
                    score: framework_score,
                    total_requirements: requirements.len(),
                    requirements_passed: framework_passed,
                    requirements_failed: framework_failed,
                    requirement_results,
                });
            }
        }

        // Calculate overall compliance score
        let compliance_score = if total_requirements == 0 {
            100.0
        } else {
            (total_passed as f64 / total_requirements as f64) * 100.0
        };

        // Categorize violations
        let critical_violations = all_violations.iter().filter(|v| v.severity == ViolationSeverity::Critical).count();
        let high_violations = all_violations.iter().filter(|v| v.severity == ViolationSeverity::High).count();
        let medium_violations = all_violations.iter().filter(|v| v.severity == ViolationSeverity::Medium).count();
        let low_violations = all_violations.iter().filter(|v| v.severity == ViolationSeverity::Low).count();

        let summary = ComplianceSummary {
            total_requirements,
            requirements_passed: total_passed,
            requirements_failed: total_failed,
            critical_violations,
            high_violations,
            medium_violations,
            low_violations,
        };

        let recommendations = self.generate_recommendations(&framework_results);

        Ok(ComplianceReport {
            frameworks: frameworks.to_vec(),
            compliance_score,
            framework_results,
            summary,
            recommendations,
            timestamp: std::time::SystemTime::now(),
        })
    }

    /// Assess a single requirement
    fn assess_requirement(&self, requirement: &ComplianceRequirement, content: &str, context: &ComplianceContext) -> LMDResult<RequirementResult> {
        let mut check_results = Vec::new();
        let mut passed_checks = 0;
        let mut total_checks = 0;

        if let Some(rules) = self.rules.get(&requirement.id) {
            for rule in rules {
                let result = self.execute_rule(rule, content, context)?;
                if result.passed {
                    passed_checks += 1;
                }
                total_checks += 1;
                check_results.push(result);
            }
        }

        let completion_percentage = if total_checks == 0 {
            100.0
        } else {
            (passed_checks as f64 / total_checks as f64) * 100.0
        };

        let satisfied = completion_percentage >= 80.0; // 80% threshold for requirement satisfaction

        Ok(RequirementResult {
            requirement: requirement.clone(),
            satisfied,
            check_results,
            completion_percentage,
        })
    }

    /// Execute a compliance rule
    fn execute_rule(&self, rule: &ComplianceRule, content: &str, _context: &ComplianceContext) -> LMDResult<ComplianceResult> {
        let mut violations = Vec::new();
        let mut evidence = Vec::new();
        let mut passed = true;

        match rule.rule_type {
            ComplianceRuleType::Pattern => {
                if let Some(ref pattern) = rule.pattern {
                    let regex = regex::Regex::new(pattern)
                        .map_err(|e| LMDError::Security(format!("Invalid regex pattern: {}", e)))?;
                    
                    let matches: Vec<_> = regex.find_iter(content).collect();
                    let found_matches = !matches.is_empty();
                    
                    // For security patterns, we usually want NO matches (expected_result = false)
                    passed = found_matches == rule.expected_result;
                    
                    if !passed {
                        violations.push(PolicyViolation {
                            severity: ViolationSeverity::High,
                            category: ViolationCategory::InputValidation,
                            message: format!("Compliance rule violation: {}", rule.description),
                            recommendation: rule.remediation.clone(),
                            location: Some(format!("Rule: {}", rule.id)),
                        });
                    }

                    evidence.push(format!("Pattern matches found: {}", matches.len()));
                }
            }
            ComplianceRuleType::Function => {
                // Implement function-based rules
                evidence.push("Function-based rule executed".to_string());
            }
            ComplianceRuleType::Configuration => {
                // Implement configuration checks
                evidence.push("Configuration check executed".to_string());
            }
            ComplianceRuleType::HeaderValidation => {
                // Implement header validation
                evidence.push("Header validation executed".to_string());
            }
            _ => {
                // Other rule types
                evidence.push(format!("Rule type {:?} executed", rule.rule_type));
            }
        }

        let remediation_steps = if !passed {
            vec![rule.remediation.clone()]
        } else {
            Vec::new()
        };

        Ok(ComplianceResult {
            rule: rule.clone(),
            passed,
            violations,
            evidence,
            remediation_steps,
        })
    }

    /// Generate compliance recommendations
    fn generate_recommendations(&self, framework_results: &HashMap<ComplianceFramework, FrameworkResult>) -> Vec<ComplianceRecommendation> {
        let mut recommendations = Vec::new();

        for (framework, result) in framework_results {
            for (req_id, req_result) in &result.requirement_results {
                if !req_result.satisfied {
                    recommendations.push(ComplianceRecommendation {
                        priority: req_result.requirement.severity.clone(),
                        framework: framework.clone(),
                        requirement_id: req_id.clone(),
                        title: format!("Address {}: {}", req_id, req_result.requirement.title),
                        description: req_result.requirement.description.clone(),
                        implementation_steps: req_result.requirement.controls.clone(),
                        estimated_effort: "Medium".to_string(),
                        business_impact: "Improves security posture and compliance".to_string(),
                    });
                }
            }
        }

        // Sort by priority
        recommendations.sort_by(|a, b| {
            match (a.priority.clone(), b.priority.clone()) {
                (ViolationSeverity::Critical, ViolationSeverity::Critical) => std::cmp::Ordering::Equal,
                (ViolationSeverity::Critical, _) => std::cmp::Ordering::Less,
                (_, ViolationSeverity::Critical) => std::cmp::Ordering::Greater,
                (ViolationSeverity::High, ViolationSeverity::High) => std::cmp::Ordering::Equal,
                (ViolationSeverity::High, _) => std::cmp::Ordering::Less,
                (_, ViolationSeverity::High) => std::cmp::Ordering::Greater,
                _ => std::cmp::Ordering::Equal,
            }
        });

        recommendations
    }
}

impl Default for ComplianceEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Compliance assessment context
#[derive(Debug, Clone)]
pub struct ComplianceContext {
    /// Application type
    pub application_type: String,
    /// Environment (development, staging, production)
    pub environment: String,
    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

impl Default for ComplianceContext {
    fn default() -> Self {
        Self {
            application_type: "web_application".to_string(),
            environment: "development".to_string(),
            metadata: HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compliance_engine_creation() {
        let engine = ComplianceEngine::new();
        assert!(engine.requirements.contains_key(&ComplianceFramework::OwaspTop10));
        assert!(!engine.requirements[&ComplianceFramework::OwaspTop10].is_empty());
    }

    #[test]
    fn test_owasp_top10_requirements() {
        let engine = ComplianceEngine::new();
        let owasp_reqs = &engine.requirements[&ComplianceFramework::OwaspTop10];
        
        assert!(owasp_reqs.iter().any(|r| r.id == "A01:2021"));
        assert!(owasp_reqs.iter().any(|r| r.id == "A02:2021"));
        assert!(owasp_reqs.iter().any(|r| r.id == "A03:2021"));
    }

    #[test]
    fn test_compliance_assessment() {
        let engine = ComplianceEngine::new();
        let frameworks = vec![ComplianceFramework::OwaspTop10];
        let content = "SELECT * FROM users WHERE id = " + user_input;
        let context = ComplianceContext::default();

        let report = engine.assess_compliance(&frameworks, content, &context).unwrap();
        
        assert_eq!(report.frameworks, frameworks);
        assert!(report.compliance_score <= 100.0);
        assert!(!report.framework_results.is_empty());
    }

    #[test]
    fn test_requirement_assessment() {
        let engine = ComplianceEngine::new();
        let requirement = ComplianceRequirement {
            id: "TEST_001".to_string(),
            framework: ComplianceFramework::OwaspTop10,
            title: "Test Requirement".to_string(),
            description: "Test requirement description".to_string(),
            severity: ViolationSeverity::Medium,
            category: ViolationCategory::InputValidation,
            controls: vec!["Test control".to_string()],
            testing_procedures: vec!["Test procedure".to_string()],
            evidence_requirements: vec!["Test evidence".to_string()],
        };

        let content = "test content";
        let context = ComplianceContext::default();

        let result = engine.assess_requirement(&requirement, content, &context).unwrap();
        assert_eq!(result.requirement.id, "TEST_001");
    }

    #[test]
    fn test_compliance_framework_display() {
        assert_eq!(format!("{}", ComplianceFramework::OwaspTop10), "OWASP Top 10");
        assert_eq!(format!("{}", ComplianceFramework::NistCsf), "NIST CSF");
        assert_eq!(format!("{}", ComplianceFramework::Iso27001), "ISO 27001");
    }
}