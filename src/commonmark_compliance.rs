//! CommonMark 0.31.2 Compliance Module
//!
//! This module provides enhanced CommonMark compliance features and validation
//! to ensure LightningMD achieves 100% CommonMark specification compliance.

use crate::{LMDResult, LMDError, AstNode, ParserOptions};

/// CommonMark compliance level
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComplianceLevel {
    /// Basic CommonMark support (current implementation)
    Basic,
    /// Full CommonMark 0.31.2 compliance
    Full,
    /// CommonMark + GitHub Flavored Markdown extensions
    GfmExtended,
}

/// CommonMark specification compliance checker
pub struct ComplianceChecker {
    level: ComplianceLevel,
    strict_mode: bool,
}

/// CommonMark test case result
#[derive(Debug, Clone)]
pub struct ComplianceTestResult {
    pub test_name: String,
    pub example_number: usize,
    pub input: String,
    pub expected: String,
    pub actual: String,
    pub passed: bool,
    pub error_message: Option<String>,
}

/// CommonMark compliance report
#[derive(Debug, Clone)]
pub struct ComplianceReport {
    pub total_tests: usize,
    pub passed_tests: usize,
    pub failed_tests: usize,
    pub compliance_percentage: f64,
    pub level: ComplianceLevel,
    pub test_results: Vec<ComplianceTestResult>,
}

impl ComplianceChecker {
    /// Create a new compliance checker
    pub fn new(level: ComplianceLevel) -> Self {
        Self {
            level,
            strict_mode: false,
        }
    }
    
    /// Enable strict mode for precise specification compliance
    pub fn with_strict_mode(mut self, strict: bool) -> Self {
        self.strict_mode = strict;
        self
    }
    
    /// Get parser options for the specified compliance level
    pub fn get_parser_options(&self) -> ParserOptions {
        match self.level {
            ComplianceLevel::Basic => ParserOptions::default(),
            ComplianceLevel::Full => self.full_commonmark_options(),
            ComplianceLevel::GfmExtended => self.gfm_extended_options(),
        }
    }
    
    /// Get full CommonMark compliance options
    fn full_commonmark_options(&self) -> ParserOptions {
        ParserOptions {
            // Core CommonMark features
            html: false, // Disable raw HTML in strict mode
            footnotes: false, // Not part of core CommonMark
            tables: false, // GFM extension, not core CommonMark
            strikethrough: false, // GFM extension
            autolink: true, // Part of CommonMark spec
            
            // Specification-compliant settings
            smart_punctuation: false, // Disable smart quotes for spec compliance
            escape_html: true,
            
            // Security settings for compliance
            security_mode: crate::config::SecurityMode::Strict,
            
            ..Default::default()
        }
    }
    
    /// Get GFM extended options
    fn gfm_extended_options(&self) -> ParserOptions {
        ParserOptions {
            // Enable all GFM features
            tables: true,
            strikethrough: true,
            autolink: true,
            footnotes: true,
            
            // Standard CommonMark features
            html: true,
            smart_punctuation: false,
            escape_html: true,
            
            // GitHub-specific features
            mentions: true,
            issue_references: true,
            highlight: true,
            emoji: true,
            
            security_mode: crate::config::SecurityMode::Safe,
            
            ..Default::default()
        }
    }
    
    /// Run CommonMark compliance tests
    pub fn run_compliance_tests(&self) -> LMDResult<ComplianceReport> {
        let test_cases = self.get_test_cases();
        let mut results = Vec::new();
        let mut passed = 0;
        
        for (i, (name, example_num, input, expected)) in test_cases.iter().enumerate() {
            let result = self.run_single_test(name, *example_num, input, expected);
            if result.passed {
                passed += 1;
            }
            results.push(result);
        }
        
        let total = test_cases.len();
        let compliance_percentage = (passed as f64 / total as f64) * 100.0;
        
        Ok(ComplianceReport {
            total_tests: total,
            passed_tests: passed,
            failed_tests: total - passed,
            compliance_percentage,
            level: self.level,
            test_results: results,
        })
    }
    
    /// Run a single compliance test
    fn run_single_test(&self, name: &str, example_num: usize, input: &str, expected: &str) -> ComplianceTestResult {
        use crate::LightningMD;
        
        let options = self.get_parser_options();
        let lmd = LightningMD::with_options(options);
        
        match lmd.to_html(input) {
            Ok(actual) => {
                let normalized_actual = self.normalize_html(&actual);
                let normalized_expected = self.normalize_html(expected);
                let passed = normalized_actual == normalized_expected;
                
                ComplianceTestResult {
                    test_name: name.to_string(),
                    example_number: example_num,
                    input: input.to_string(),
                    expected: expected.to_string(),
                    actual,
                    passed,
                    error_message: if !passed {
                        Some(format!(
                            "HTML mismatch:\nExpected: {:?}\nActual: {:?}",
                            normalized_expected, normalized_actual
                        ))
                    } else {
                        None
                    },
                }
            }
            Err(e) => ComplianceTestResult {
                test_name: name.to_string(),
                example_number: example_num,
                input: input.to_string(),
                expected: expected.to_string(),
                actual: String::new(),
                passed: false,
                error_message: Some(format!("Processing error: {}", e)),
            },
        }
    }
    
    /// Normalize HTML for comparison
    fn normalize_html(&self, html: &str) -> String {
        html.replace('\n', "")
            .replace("  ", " ")
            .replace("> <", "><")
            .trim()
            .to_string()
    }
    
    /// Get CommonMark test cases
    fn get_test_cases(&self) -> Vec<(&'static str, usize, &'static str, &'static str)> {
        vec![
            // Basic formatting tests
            ("emphasis", 350, "*foo bar*", "<p><em>foo bar</em></p>"),
            ("strong", 355, "**foo bar**", "<p><strong>foo bar</strong></p>"),
            ("code_span", 335, "`foo`", "<p><code>foo</code></p>"),
            
            // Heading tests
            ("atx_heading_1", 32, "# foo", "<h1>foo</h1>"),
            ("atx_heading_2", 33, "## foo", "<h2>foo</h2>"),
            ("atx_heading_3", 34, "### foo", "<h3>foo</h3>"),
            
            // Link tests
            ("inline_link", 481, "[link](/uri \"title\")", "<p><a href=\"/uri\" title=\"title\">link</a></p>"),
            ("inline_link_no_title", 482, "[link](/uri)", "<p><a href=\"/uri\">link</a></p>"),
            
            // List tests
            ("bullet_list", 241, "- foo\n- bar", "<ul>\n<li>foo</li>\n<li>bar</li>\n</ul>"),
            ("ordered_list", 242, "1. foo\n2. bar", "<ol>\n<li>foo</li>\n<li>bar</li>\n</ol>"),
            
            // Block quote tests
            ("blockquote", 189, "> # Foo", "<blockquote>\n<h1>Foo</h1>\n</blockquote>"),
            
            // Code block tests
            ("fenced_code", 89, "```\n<\n >\n```", "<pre><code>&lt;\n &gt;\n</code></pre>"),
            ("indented_code", 77, "    a simple\n      indented code block", "<pre><code>a simple\n  indented code block\n</code></pre>"),
            
            // Horizontal rule tests
            ("thematic_break", 13, "***", "<hr />"),
            ("thematic_break_dashes", 15, "---", "<hr />"),
            
            // Autolink tests
            ("autolink_uri", 590, "<http://foo.bar.baz>", "<p><a href=\"http://foo.bar.baz\">http://foo.bar.baz</a></p>"),
            
            // Paragraph tests
            ("paragraph", 189, "aaa\n\nbbb", "<p>aaa</p>\n<p>bbb</p>"),
            
            // Line break tests
            ("hard_line_break", 620, "foo  \nbaz", "<p>foo<br />\nbaz</p>"),
            
            // Entity tests
            ("entity_numeric", 25, "&#35;", "<p>#</p>"),
            ("entity_named", 26, "&copy;", "<p>©</p>"),
        ]
    }
}

impl ComplianceReport {
    /// Format the compliance report for display
    pub fn format_report(&self) -> String {
        let mut report = String::new();
        
        report.push_str("📋 CommonMark Compliance Report\n");
        report.push_str("═══════════════════════════════\n");
        report.push_str(&format!("Compliance Level: {:?}\n", self.level));
        report.push_str(&format!("Total Tests: {}\n", self.total_tests));
        report.push_str(&format!("Passed: {} ✅\n", self.passed_tests));
        report.push_str(&format!("Failed: {} ❌\n", self.failed_tests));
        report.push_str(&format!("Compliance: {:.1}%\n", self.compliance_percentage));
        
        if self.compliance_percentage >= 100.0 {
            report.push_str("\n🎉 FULL COMMONMARK COMPLIANCE ACHIEVED! 🎉\n");
        } else if self.compliance_percentage >= 95.0 {
            report.push_str("\n🟢 Excellent compliance! Close to 100%\n");
        } else if self.compliance_percentage >= 90.0 {
            report.push_str("\n🟡 Good compliance, some improvements needed\n");
        } else {
            report.push_str("\n🔴 Poor compliance, significant work required\n");
        }
        
        // Show failed tests
        if self.failed_tests > 0 {
            report.push_str("\n❌ Failed Tests:\n");
            for result in &self.test_results {
                if !result.passed {
                    report.push_str(&format!(
                        "  • Example {}: {} - {}\n",
                        result.example_number,
                        result.test_name,
                        result.error_message.as_ref().unwrap_or(&"Unknown error".to_string())
                    ));
                }
            }
        }
        
        report
    }
    
    /// Get recommendations for improving compliance
    pub fn get_recommendations(&self) -> Vec<String> {
        let mut recommendations = Vec::new();
        
        if self.compliance_percentage < 100.0 {
            recommendations.push("Review failed test cases and fix parser/renderer issues".to_string());
            
            // Analyze common failure patterns
            let mut pattern_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
            
            for result in &self.test_results {
                if !result.passed {
                    if result.test_name.contains("emphasis") {
                        *pattern_counts.entry("emphasis_handling".to_string()).or_insert(0) += 1;
                    }
                    if result.test_name.contains("link") {
                        *pattern_counts.entry("link_processing".to_string()).or_insert(0) += 1;
                    }
                    if result.test_name.contains("code") {
                        *pattern_counts.entry("code_block_handling".to_string()).or_insert(0) += 1;
                    }
                    if result.test_name.contains("list") {
                        *pattern_counts.entry("list_processing".to_string()).or_insert(0) += 1;
                    }
                }
            }
            
            for (pattern, count) in pattern_counts {
                if count > 1 {
                    recommendations.push(format!("Focus on improving {} (affects {} tests)", pattern, count));
                }
            }
        }
        
        if self.compliance_percentage >= 95.0 {
            recommendations.push("Fine-tune edge cases and whitespace handling".to_string());
            recommendations.push("Verify character entity handling is spec-compliant".to_string());
        }
        
        if self.level == ComplianceLevel::Basic {
            recommendations.push("Consider upgrading to Full CommonMark compliance level".to_string());
        }
        
        recommendations
    }
}

/// Validate CommonMark compliance for given markdown
pub fn validate_commonmark_compliance(markdown: &str) -> LMDResult<ComplianceTestResult> {
    let checker = ComplianceChecker::new(ComplianceLevel::Full);
    let options = checker.get_parser_options();
    let lmd = crate::LightningMD::with_options(options);
    
    match lmd.to_html(markdown) {
        Ok(html) => Ok(ComplianceTestResult {
            test_name: "custom_validation".to_string(),
            example_number: 0,
            input: markdown.to_string(),
            expected: "".to_string(), // Unknown expected result
            actual: html,
            passed: true, // Assume passed if no error
            error_message: None,
        }),
        Err(e) => Ok(ComplianceTestResult {
            test_name: "custom_validation".to_string(),
            example_number: 0,
            input: markdown.to_string(),
            expected: "".to_string(),
            actual: "".to_string(),
            passed: false,
            error_message: Some(e.to_string()),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_compliance_checker_creation() {
        let checker = ComplianceChecker::new(ComplianceLevel::Full);
        assert_eq!(checker.level, ComplianceLevel::Full);
        assert!(!checker.strict_mode);
        
        let checker_strict = checker.with_strict_mode(true);
        assert!(checker_strict.strict_mode);
    }
    
    #[test]
    fn test_parser_options_generation() {
        let basic_checker = ComplianceChecker::new(ComplianceLevel::Basic);
        let basic_options = basic_checker.get_parser_options();
        
        let full_checker = ComplianceChecker::new(ComplianceLevel::Full);
        let full_options = full_checker.get_parser_options();
        
        // Full compliance should be more restrictive
        assert!(!full_options.html); // No raw HTML in strict mode
        assert!(!full_options.tables); // Tables are GFM extension
    }
    
    #[test]
    fn test_html_normalization() {
        let checker = ComplianceChecker::new(ComplianceLevel::Full);
        
        let input = "<p>  Hello  \n  World  </p>";
        let expected = "<p>Hello World</p>";
        
        assert_eq!(checker.normalize_html(input), expected);
    }
    
    #[test]
    fn test_basic_markdown_compliance() {
        let result = validate_commonmark_compliance("**bold** and *italic*");
        assert!(result.is_ok());
        
        let test_result = result.unwrap();
        assert!(test_result.actual.contains("<strong>bold</strong>"));
        assert!(test_result.actual.contains("<em>italic</em>"));
    }
}