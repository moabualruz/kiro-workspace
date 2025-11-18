//! Template Integrity Monitor
//!
//! Continuously monitors template and boilerplate integrity including:
//! - Syntax validation
//! - Completeness checking
//! - Corruption detection (checksum validation)
//! - Dependency validation

use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Template integrity issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrityIssue {
    /// Issue type
    pub issue_type: IntegrityIssueType,
    /// Severity level
    pub severity: IntegritySeverity,
    /// Template or boilerplate name
    pub template_name: String,
    /// Description of the issue
    pub description: String,
    /// Suggested remediation
    pub remediation: String,
    /// Timestamp when issue was detected
    pub detected_at: String,
}

/// Types of integrity issues
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IntegrityIssueType {
    /// Template syntax is invalid
    InvalidSyntax,
    /// Template is incomplete or missing sections
    Incomplete,
    /// Template file is corrupted
    Corrupted,
    /// Template dependency is missing
    MissingDependency,
    /// Template version mismatch
    VersionMismatch,
    /// Template file not found
    FileNotFound,
    /// Template encoding issue
    EncodingIssue,
    /// Template size exceeds limits
    SizeExceeded,
}

impl std::fmt::Display for IntegrityIssueType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IntegrityIssueType::InvalidSyntax => write!(f, "Invalid Syntax"),
            IntegrityIssueType::Incomplete => write!(f, "Incomplete"),
            IntegrityIssueType::Corrupted => write!(f, "Corrupted"),
            IntegrityIssueType::MissingDependency => write!(f, "Missing Dependency"),
            IntegrityIssueType::VersionMismatch => write!(f, "Version Mismatch"),
            IntegrityIssueType::FileNotFound => write!(f, "File Not Found"),
            IntegrityIssueType::EncodingIssue => write!(f, "Encoding Issue"),
            IntegrityIssueType::SizeExceeded => write!(f, "Size Exceeded"),
        }
    }
}

/// Integrity severity
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum IntegritySeverity {
    /// Low priority issue
    Low,
    /// Medium priority issue
    Medium,
    /// High priority issue
    High,
    /// Critical issue
    Critical,
}

impl std::fmt::Display for IntegritySeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IntegritySeverity::Low => write!(f, "Low"),
            IntegritySeverity::Medium => write!(f, "Medium"),
            IntegritySeverity::High => write!(f, "High"),
            IntegritySeverity::Critical => write!(f, "Critical"),
        }
    }
}

/// Template integrity check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrityCheckResult {
    /// Timestamp of check
    pub timestamp: String,
    /// Issues found
    pub issues: Vec<IntegrityIssue>,
    /// Total issues count
    pub total_issues: usize,
    /// Critical issues count
    pub critical_count: usize,
    /// High priority issues count
    pub high_count: usize,
    /// Check passed (no critical/high issues)
    pub passed: bool,
    /// Execution time in milliseconds
    pub execution_time_ms: u64,
}

impl IntegrityCheckResult {
    /// Create a new integrity check result
    pub fn new() -> Self {
        IntegrityCheckResult {
            timestamp: Local::now().to_rfc3339(),
            issues: Vec::new(),
            total_issues: 0,
            critical_count: 0,
            high_count: 0,
            passed: true,
            execution_time_ms: 0,
        }
    }

    /// Add an issue to the result
    pub fn add_issue(&mut self, issue: IntegrityIssue) {
        match issue.severity {
            IntegritySeverity::Critical => {
                self.critical_count += 1;
                self.passed = false;
            }
            IntegritySeverity::High => {
                self.high_count += 1;
                self.passed = false;
            }
            _ => {}
        }
        self.total_issues += 1;
        self.issues.push(issue);
    }
}

impl Default for IntegrityCheckResult {
    fn default() -> Self {
        Self::new()
    }
}

/// Template syntax validator
pub struct TemplateSyntaxValidator;

impl TemplateSyntaxValidator {
    /// Validate template syntax
    pub fn validate_syntax(template_path: &Path, template_name: &str) -> Vec<IntegrityIssue> {
        let mut issues = Vec::new();

        // Check if file exists
        if !template_path.exists() {
            issues.push(IntegrityIssue {
                issue_type: IntegrityIssueType::FileNotFound,
                severity: IntegritySeverity::Critical,
                template_name: template_name.to_string(),
                description: format!("Template file not found at: {}", template_path.display()),
                remediation: format!("Create the template file at: {}", template_path.display()),
                detected_at: Local::now().to_rfc3339(),
            });
            return issues;
        }

        // Read file content
        match fs::read_to_string(template_path) {
            Ok(content) => {
                // Check for encoding issues
                if !content.is_ascii() && !Self::is_valid_utf8(&content) {
                    issues.push(IntegrityIssue {
                        issue_type: IntegrityIssueType::EncodingIssue,
                        severity: IntegritySeverity::High,
                        template_name: template_name.to_string(),
                        description: "Template file has encoding issues".to_string(),
                        remediation: "Ensure template file is valid UTF-8 encoded".to_string(),
                        detected_at: Local::now().to_rfc3339(),
                    });
                }

                // Check for basic syntax issues
                if content.is_empty() {
                    issues.push(IntegrityIssue {
                        issue_type: IntegrityIssueType::InvalidSyntax,
                        severity: IntegritySeverity::Medium,
                        template_name: template_name.to_string(),
                        description: "Template file is empty".to_string(),
                        remediation: "Add content to the template file".to_string(),
                        detected_at: Local::now().to_rfc3339(),
                    });
                }

                // Check for unmatched braces/brackets
                if !Self::check_balanced_braces(&content) {
                    issues.push(IntegrityIssue {
                        issue_type: IntegrityIssueType::InvalidSyntax,
                        severity: IntegritySeverity::High,
                        template_name: template_name.to_string(),
                        description: "Template has unmatched braces or brackets".to_string(),
                        remediation: "Fix unmatched braces/brackets in template".to_string(),
                        detected_at: Local::now().to_rfc3339(),
                    });
                }
            }
            Err(e) => {
                issues.push(IntegrityIssue {
                    issue_type: IntegrityIssueType::InvalidSyntax,
                    severity: IntegritySeverity::High,
                    template_name: template_name.to_string(),
                    description: format!("Failed to read template file: {}", e),
                    remediation: "Ensure template file is readable and not corrupted".to_string(),
                    detected_at: Local::now().to_rfc3339(),
                });
            }
        }

        issues
    }

    /// Check if string is valid UTF-8
    fn is_valid_utf8(_s: &str) -> bool {
        // All strings in Rust are guaranteed to be valid UTF-8
        true
    }

    /// Check if braces and brackets are balanced
    fn check_balanced_braces(content: &str) -> bool {
        let mut brace_count = 0;
        let mut bracket_count = 0;
        let mut paren_count = 0;

        for ch in content.chars() {
            match ch {
                '{' => brace_count += 1,
                '}' => {
                    brace_count -= 1;
                    if brace_count < 0 {
                        return false;
                    }
                }
                '[' => bracket_count += 1,
                ']' => {
                    bracket_count -= 1;
                    if bracket_count < 0 {
                        return false;
                    }
                }
                '(' => paren_count += 1,
                ')' => {
                    paren_count -= 1;
                    if paren_count < 0 {
                        return false;
                    }
                }
                _ => {}
            }
        }

        brace_count == 0 && bracket_count == 0 && paren_count == 0
    }
}

/// Template completeness checker
pub struct TemplateCompletenessChecker;

impl TemplateCompletenessChecker {
    /// Check if template is complete
    pub fn check_completeness(
        template_path: &Path,
        template_name: &str,
        required_sections: &[&str],
    ) -> Vec<IntegrityIssue> {
        let mut issues = Vec::new();

        match fs::read_to_string(template_path) {
            Ok(content) => {
                let mut missing_sections = Vec::new();

                for section in required_sections {
                    if !content.contains(section) {
                        missing_sections.push(section.to_string());
                    }
                }

                if !missing_sections.is_empty() {
                    issues.push(IntegrityIssue {
                        issue_type: IntegrityIssueType::Incomplete,
                        severity: IntegritySeverity::Medium,
                        template_name: template_name.to_string(),
                        description: format!(
                            "Template missing required sections: {}",
                            missing_sections.join(", ")
                        ),
                        remediation: format!(
                            "Add missing sections to template: {}",
                            missing_sections.join(", ")
                        ),
                        detected_at: Local::now().to_rfc3339(),
                    });
                }
            }
            Err(e) => {
                issues.push(IntegrityIssue {
                    issue_type: IntegrityIssueType::Incomplete,
                    severity: IntegritySeverity::High,
                    template_name: template_name.to_string(),
                    description: format!("Failed to read template for completeness check: {}", e),
                    remediation: "Ensure template file is readable".to_string(),
                    detected_at: Local::now().to_rfc3339(),
                });
            }
        }

        issues
    }
}

/// Template corruption detector
pub struct TemplateCorruptionDetector;

impl TemplateCorruptionDetector {
    /// Detect template corruption using checksum validation
    pub fn detect_corruption(
        template_path: &Path,
        template_name: &str,
        expected_checksum: Option<&str>,
    ) -> Vec<IntegrityIssue> {
        let mut issues = Vec::new();

        if let Some(expected) = expected_checksum {
            match fs::read(template_path) {
                Ok(content) => {
                    let actual_checksum = Self::calculate_checksum(&content);
                    if actual_checksum != expected {
                        issues.push(IntegrityIssue {
                            issue_type: IntegrityIssueType::Corrupted,
                            severity: IntegritySeverity::Critical,
                            template_name: template_name.to_string(),
                            description: format!(
                                "Template checksum mismatch. Expected: {}, Actual: {}",
                                expected, actual_checksum
                            ),
                            remediation: "Restore template from backup or recreate it".to_string(),
                            detected_at: Local::now().to_rfc3339(),
                        });
                    }
                }
                Err(e) => {
                    issues.push(IntegrityIssue {
                        issue_type: IntegrityIssueType::Corrupted,
                        severity: IntegritySeverity::Critical,
                        template_name: template_name.to_string(),
                        description: format!("Failed to read template for corruption check: {}", e),
                        remediation: "Restore template from backup".to_string(),
                        detected_at: Local::now().to_rfc3339(),
                    });
                }
            }
        }

        issues
    }

    /// Calculate checksum of template content
    fn calculate_checksum(content: &[u8]) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        format!("{:x}", hasher.finish())
    }
}

/// Template dependency validator
pub struct TemplateDependencyValidator;

impl TemplateDependencyValidator {
    /// Validate template dependencies
    pub fn validate_dependencies(
        template_metadata: &HashMap<String, serde_json::Value>,
        template_name: &str,
    ) -> Vec<IntegrityIssue> {
        let mut issues = Vec::new();

        if let Some(deps_value) = template_metadata.get("dependencies") {
            if let Some(deps) = deps_value.as_array() {
                for dep in deps {
                    if let Some(dep_str) = dep.as_str() {
                        // Check if dependency is available
                        if !Self::is_dependency_available(dep_str) {
                            issues.push(IntegrityIssue {
                                issue_type: IntegrityIssueType::MissingDependency,
                                severity: IntegritySeverity::High,
                                template_name: template_name.to_string(),
                                description: format!(
                                    "Template dependency '{}' is not available",
                                    dep_str
                                ),
                                remediation: format!(
                                    "Install or configure dependency: {}",
                                    dep_str
                                ),
                                detected_at: Local::now().to_rfc3339(),
                            });
                        }
                    }
                }
            }
        }

        issues
    }

    /// Check if a dependency is available
    fn is_dependency_available(dependency: &str) -> bool {
        // This is a simplified check - in production, would check actual availability
        !dependency.is_empty()
    }
}

/// Template integrity monitor
pub struct TemplateIntegrityMonitor;

impl TemplateIntegrityMonitor {
    /// Run comprehensive template integrity check
    pub fn check_integrity(
        template_path: &Path,
        template_name: &str,
        template_metadata: &HashMap<String, serde_json::Value>,
    ) -> IntegrityCheckResult {
        let start = std::time::Instant::now();
        let mut result = IntegrityCheckResult::new();

        // Run syntax validation
        let syntax_issues = TemplateSyntaxValidator::validate_syntax(template_path, template_name);
        for issue in syntax_issues {
            result.add_issue(issue);
        }

        // Run completeness check
        let required_sections = vec!["{{", "}}"];
        let completeness_issues = TemplateCompletenessChecker::check_completeness(
            template_path,
            template_name,
            &required_sections,
        );
        for issue in completeness_issues {
            result.add_issue(issue);
        }

        // Run corruption detection
        let expected_checksum = template_metadata.get("checksum").and_then(|v| v.as_str());
        let corruption_issues = TemplateCorruptionDetector::detect_corruption(
            template_path,
            template_name,
            expected_checksum,
        );
        for issue in corruption_issues {
            result.add_issue(issue);
        }

        // Run dependency validation
        let dependency_issues =
            TemplateDependencyValidator::validate_dependencies(template_metadata, template_name);
        for issue in dependency_issues {
            result.add_issue(issue);
        }

        result.execution_time_ms = start.elapsed().as_millis() as u64;
        result
    }

    /// Check integrity for multiple templates
    pub fn check_integrity_batch(
        templates: &[(String, &Path, &HashMap<String, serde_json::Value>)],
    ) -> Vec<IntegrityCheckResult> {
        templates
            .iter()
            .map(|(name, path, metadata)| Self::check_integrity(path, name, metadata))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_integrity_issue_creation() {
        let issue = IntegrityIssue {
            issue_type: IntegrityIssueType::InvalidSyntax,
            severity: IntegritySeverity::High,
            template_name: "test-template".to_string(),
            description: "Test issue".to_string(),
            remediation: "Fix it".to_string(),
            detected_at: Local::now().to_rfc3339(),
        };

        assert_eq!(issue.issue_type, IntegrityIssueType::InvalidSyntax);
        assert_eq!(issue.severity, IntegritySeverity::High);
    }

    #[test]
    fn test_integrity_check_result_add_issue() {
        let mut result = IntegrityCheckResult::new();
        let issue = IntegrityIssue {
            issue_type: IntegrityIssueType::Corrupted,
            severity: IntegritySeverity::Critical,
            template_name: "test".to_string(),
            description: "Corrupted".to_string(),
            remediation: "Restore".to_string(),
            detected_at: Local::now().to_rfc3339(),
        };

        result.add_issue(issue);

        assert_eq!(result.total_issues, 1);
        assert_eq!(result.critical_count, 1);
        assert!(!result.passed);
    }

    #[test]
    fn test_balanced_braces() {
        assert!(TemplateSyntaxValidator::check_balanced_braces(
            "{ [ ( ) ] }"
        ));
        assert!(!TemplateSyntaxValidator::check_balanced_braces("{ [ ( ] }"));
        assert!(!TemplateSyntaxValidator::check_balanced_braces("{ [ ( ) }"));
    }

    #[test]
    fn test_template_syntax_validator_empty_file() {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(b"").unwrap();

        let issues = TemplateSyntaxValidator::validate_syntax(file.path(), "test-template");
        assert!(!issues.is_empty());
        assert_eq!(issues[0].issue_type, IntegrityIssueType::InvalidSyntax);
    }

    #[test]
    fn test_template_syntax_validator_valid_file() {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(b"{{ template content }}").unwrap();

        let issues = TemplateSyntaxValidator::validate_syntax(file.path(), "test-template");
        assert!(issues.is_empty());
    }

    #[test]
    fn test_integrity_severity_ordering() {
        assert!(IntegritySeverity::Low < IntegritySeverity::Medium);
        assert!(IntegritySeverity::Medium < IntegritySeverity::High);
        assert!(IntegritySeverity::High < IntegritySeverity::Critical);
    }

    #[test]
    fn test_integrity_issue_type_display() {
        assert_eq!(
            IntegrityIssueType::InvalidSyntax.to_string(),
            "Invalid Syntax"
        );
        assert_eq!(IntegrityIssueType::Corrupted.to_string(), "Corrupted");
    }
}
