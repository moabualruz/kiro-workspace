use crate::standards::enforcement_types::{CodeLocation, ViolationSeverity};
use crate::standards::validation_config_manager::StandardRule;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A correction suggestion for fixing a violation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CorrectionSuggestion {
    /// Description of the correction
    pub description: String,
    /// The corrected code snippet (if deterministic fix is available)
    pub corrected_code: Option<String>,
    /// Guidance for manual fixes (if non-deterministic)
    pub guidance: String,
    /// Whether this is a deterministic fix that can be applied automatically
    pub is_deterministic: bool,
    /// Rationale for the correction
    pub rationale: Option<String>,
    /// Estimated effort to apply the fix (low, medium, high)
    pub effort: Option<String>,
}

impl CorrectionSuggestion {
    /// Create a new deterministic correction suggestion
    pub fn deterministic(
        description: String,
        corrected_code: String,
        guidance: String,
    ) -> Self {
        Self {
            description,
            corrected_code: Some(corrected_code),
            guidance,
            is_deterministic: true,
            rationale: None,
            effort: None,
        }
    }

    /// Create a new non-deterministic correction suggestion
    pub fn guidance_only(description: String, guidance: String) -> Self {
        Self {
            description,
            corrected_code: None,
            guidance,
            is_deterministic: false,
            rationale: None,
            effort: None,
        }
    }

    /// Add rationale to the suggestion
    pub fn with_rationale(mut self, rationale: String) -> Self {
        self.rationale = Some(rationale);
        self
    }

    /// Set the estimated effort
    pub fn with_effort(mut self, effort: String) -> Self {
        self.effort = Some(effort);
        self
    }
}

/// A violation of a coding standard
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Violation {
    /// Unique identifier for this violation
    pub id: String,
    /// ID of the rule that was violated
    pub rule_id: String,
    /// Name of the rule that was violated
    pub rule_name: String,
    /// Severity of the violation
    pub severity: ViolationSeverity,
    /// Location of the violation in the code
    pub location: CodeLocation,
    /// Human-readable message describing the violation
    pub message: String,
    /// Code snippet showing the violation
    pub code_snippet: String,
    /// Suggested correction (if available)
    pub suggestion: Option<CorrectionSuggestion>,
    /// Additional metadata about the violation
    pub metadata: HashMap<String, String>,
}

impl Violation {
    /// Create a new violation
    pub fn new(
        rule_id: String,
        rule_name: String,
        severity: ViolationSeverity,
        location: CodeLocation,
        message: String,
        code_snippet: String,
    ) -> Self {
        let id = format!("{}-{}-{}", rule_id, location.line, location.column);
        Self {
            id,
            rule_id,
            rule_name,
            severity,
            location,
            message,
            code_snippet,
            suggestion: None,
            metadata: HashMap::new(),
        }
    }

    /// Add a correction suggestion to this violation
    pub fn with_suggestion(mut self, suggestion: CorrectionSuggestion) -> Self {
        self.suggestion = Some(suggestion);
        self
    }

    /// Add metadata to this violation
    pub fn with_metadata(mut self, key: String, value: String) -> Self {
        self.metadata.insert(key, value);
        self
    }
}

/// Report of all violations found during validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViolationReport {
    /// All violations found
    pub violations: Vec<Violation>,
    /// Total number of violations
    pub total_violations: usize,
    /// Number of violations by severity
    pub violations_by_severity: HashMap<String, usize>,
    /// Violations grouped by file
    pub violations_by_file: HashMap<String, Vec<Violation>>,
    /// Violations grouped by rule
    pub violations_by_rule: HashMap<String, Vec<Violation>>,
    /// Whether there are any critical violations
    pub has_critical_violations: bool,
    /// Whether there are any error violations
    pub has_error_violations: bool,
    /// Timestamp when the report was generated
    pub generated_at: String,
}

impl ViolationReport {
    /// Create a new empty violation report
    pub fn new() -> Self {
        Self {
            violations: Vec::new(),
            total_violations: 0,
            violations_by_severity: HashMap::new(),
            violations_by_file: HashMap::new(),
            violations_by_rule: HashMap::new(),
            has_critical_violations: false,
            has_error_violations: false,
            generated_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    /// Add a violation to the report
    pub fn add_violation(&mut self, violation: Violation) {
        // Track by severity
        let severity_str = violation.severity.to_string();
        *self
            .violations_by_severity
            .entry(severity_str.clone())
            .or_insert(0) += 1;

        // Track critical and error violations
        if violation.severity == ViolationSeverity::Critical {
            self.has_critical_violations = true;
        }
        if violation.severity == ViolationSeverity::Error {
            self.has_error_violations = true;
        }

        // Track by file
        self.violations_by_file
            .entry(violation.location.file.clone())
            .or_insert_with(Vec::new)
            .push(violation.clone());

        // Track by rule
        self.violations_by_rule
            .entry(violation.rule_id.clone())
            .or_insert_with(Vec::new)
            .push(violation.clone());

        self.violations.push(violation);
        self.total_violations += 1;
    }

    /// Check if the report has any blocking violations
    pub fn has_blocking_violations(&self) -> bool {
        self.has_critical_violations || self.has_error_violations
    }

    /// Get violations for a specific file
    pub fn violations_for_file(&self, file: &str) -> Vec<&Violation> {
        self.violations_by_file
            .get(file)
            .map(|v| v.iter().collect())
            .unwrap_or_default()
    }

    /// Get violations for a specific rule
    pub fn violations_for_rule(&self, rule_id: &str) -> Vec<&Violation> {
        self.violations_by_rule
            .get(rule_id)
            .map(|v| v.iter().collect())
            .unwrap_or_default()
    }

    /// Get violations of a specific severity
    pub fn violations_by_severity_level(&self, severity: ViolationSeverity) -> Vec<&Violation> {
        self.violations
            .iter()
            .filter(|v| v.severity == severity)
            .collect()
    }

    /// Sort violations by severity (critical first) and then by location
    pub fn sort_by_severity_and_location(&mut self) {
        self.violations.sort_by(|a, b| {
            match b.severity.cmp(&a.severity) {
                std::cmp::Ordering::Equal => {
                    match a.location.file.cmp(&b.location.file) {
                        std::cmp::Ordering::Equal => a.location.line.cmp(&b.location.line),
                        other => other,
                    }
                }
                other => other,
            }
        });
    }
}

impl Default for ViolationReport {
    fn default() -> Self {
        Self::new()
    }
}

/// Configuration for standards validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardsValidationConfig {
    /// Version of the configuration
    pub version: String,
    /// Map of language to standards rules
    pub standards_by_language: HashMap<String, Vec<StandardRule>>,
    /// Severity levels and their properties
    pub severity_levels: HashMap<String, SeverityLevelConfig>,
    /// Rules that are considered critical and block generation
    pub critical_rules: Vec<String>,
    /// Whether validation is enabled
    pub enabled: bool,
}

/// Configuration for a severity level
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeverityLevelConfig {
    /// Whether this severity blocks generation
    pub blocks_generation: bool,
    /// Display color for this severity
    pub color: Option<String>,
    /// Description of this severity level
    pub description: Option<String>,
}

impl StandardsValidationConfig {
    /// Create a new validation configuration
    pub fn new(version: String) -> Self {
        Self {
            version,
            standards_by_language: HashMap::new(),
            severity_levels: HashMap::new(),
            critical_rules: Vec::new(),
            enabled: true,
        }
    }

    /// Add standards rules for a language
    pub fn add_language_standards(mut self, language: String, rules: Vec<StandardRule>) -> Self {
        self.standards_by_language.insert(language, rules);
        self
    }

    /// Add a severity level configuration
    pub fn add_severity_level(
        mut self,
        severity: String,
        config: SeverityLevelConfig,
    ) -> Self {
        self.severity_levels.insert(severity, config);
        self
    }

    /// Mark a rule as critical
    pub fn mark_critical(mut self, rule_id: String) -> Self {
        self.critical_rules.push(rule_id);
        self
    }

    /// Get standards rules for a language
    pub fn get_language_standards(&self, language: &str) -> Option<&Vec<StandardRule>> {
        self.standards_by_language.get(language)
    }

    /// Check if a rule is critical
    pub fn is_critical_rule(&self, rule_id: &str) -> bool {
        self.critical_rules.iter().any(|r| {
            if r.ends_with('*') {
                rule_id.starts_with(&r[..r.len() - 1])
            } else {
                r == rule_id
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_correction_suggestion_deterministic() {
        let suggestion = CorrectionSuggestion::deterministic(
            "Rename to camelCase".to_string(),
            "let myVariable = 5;".to_string(),
            "Use camelCase for variable names".to_string(),
        );

        assert!(suggestion.is_deterministic);
        assert_eq!(
            suggestion.corrected_code,
            Some("let myVariable = 5;".to_string())
        );
    }

    #[test]
    fn test_correction_suggestion_guidance_only() {
        let suggestion = CorrectionSuggestion::guidance_only(
            "Reduce complexity".to_string(),
            "Break this function into smaller functions".to_string(),
        );

        assert!(!suggestion.is_deterministic);
        assert_eq!(suggestion.corrected_code, None);
    }

    #[test]
    fn test_violation_creation() {
        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let MyVar = 5;".to_string(),
        );

        let violation = Violation::new(
            "naming-camel".to_string(),
            "Camel Case Naming".to_string(),
            ViolationSeverity::Warning,
            location,
            "Variable names must use camelCase".to_string(),
            "let MyVar = 5;".to_string(),
        );

        assert_eq!(violation.rule_id, "naming-camel");
        assert_eq!(violation.severity, ViolationSeverity::Warning);
        assert_eq!(violation.suggestion, None);
    }

    #[test]
    fn test_violation_with_suggestion() {
        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let MyVar = 5;".to_string(),
        );

        let suggestion = CorrectionSuggestion::deterministic(
            "Rename to camelCase".to_string(),
            "let myVar = 5;".to_string(),
            "Use camelCase for variable names".to_string(),
        );

        let violation = Violation::new(
            "naming-camel".to_string(),
            "Camel Case Naming".to_string(),
            ViolationSeverity::Warning,
            location,
            "Variable names must use camelCase".to_string(),
            "let MyVar = 5;".to_string(),
        )
        .with_suggestion(suggestion);

        assert!(violation.suggestion.is_some());
        assert!(violation.suggestion.unwrap().is_deterministic);
    }

    #[test]
    fn test_violation_report_creation() {
        let mut report = ViolationReport::new();
        assert_eq!(report.total_violations, 0);
        assert!(!report.has_blocking_violations());

        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let MyVar = 5;".to_string(),
        );

        let violation = Violation::new(
            "naming-camel".to_string(),
            "Camel Case Naming".to_string(),
            ViolationSeverity::Warning,
            location,
            "Variable names must use camelCase".to_string(),
            "let MyVar = 5;".to_string(),
        );

        report.add_violation(violation);
        assert_eq!(report.total_violations, 1);
        assert!(!report.has_blocking_violations());
    }

    #[test]
    fn test_violation_report_critical_violations() {
        let mut report = ViolationReport::new();

        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let MyVar = 5;".to_string(),
        );

        let violation = Violation::new(
            "security-sql-injection".to_string(),
            "SQL Injection Prevention".to_string(),
            ViolationSeverity::Critical,
            location,
            "Potential SQL injection vulnerability".to_string(),
            "let query = `SELECT * FROM users WHERE id = ${id}`;".to_string(),
        );

        report.add_violation(violation);
        assert!(report.has_critical_violations);
        assert!(report.has_blocking_violations());
    }

    #[test]
    fn test_violation_report_grouping() {
        let mut report = ViolationReport::new();

        let location1 = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let MyVar = 5;".to_string(),
        );

        let location2 = CodeLocation::new(
            "src/utils.rs".to_string(),
            15,
            5,
            "let AnotherVar = 10;".to_string(),
        );

        let violation1 = Violation::new(
            "naming-camel".to_string(),
            "Camel Case Naming".to_string(),
            ViolationSeverity::Warning,
            location1,
            "Variable names must use camelCase".to_string(),
            "let MyVar = 5;".to_string(),
        );

        let violation2 = Violation::new(
            "naming-camel".to_string(),
            "Camel Case Naming".to_string(),
            ViolationSeverity::Warning,
            location2,
            "Variable names must use camelCase".to_string(),
            "let AnotherVar = 10;".to_string(),
        );

        report.add_violation(violation1);
        report.add_violation(violation2);

        assert_eq!(report.violations_by_file.len(), 2);
        assert_eq!(report.violations_by_rule.len(), 1);
        assert_eq!(report.violations_for_file("src/main.rs").len(), 1);
        assert_eq!(report.violations_for_rule("naming-camel").len(), 2);
    }

    #[test]
    fn test_standards_validation_config_creation() {
        let config = StandardsValidationConfig::new("1.0.0".to_string());
        assert_eq!(config.version, "1.0.0");
        assert!(config.enabled);
    }

    #[test]
    fn test_standards_validation_config_critical_rules() {
        let config = StandardsValidationConfig::new("1.0.0".to_string())
            .mark_critical("security-*".to_string());

        assert!(config.is_critical_rule("security-sql-injection"));
        assert!(config.is_critical_rule("security-xss"));
        assert!(!config.is_critical_rule("naming-camel"));
    }

    #[test]
    fn test_violation_report_sort_by_severity() {
        let mut report = ViolationReport::new();

        let location1 = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let MyVar = 5;".to_string(),
        );

        let location2 = CodeLocation::new(
            "src/main.rs".to_string(),
            10,
            5,
            "let AnotherVar = 10;".to_string(),
        );

        let violation1 = Violation::new(
            "naming-camel".to_string(),
            "Camel Case Naming".to_string(),
            ViolationSeverity::Warning,
            location1,
            "Variable names must use camelCase".to_string(),
            "let MyVar = 5;".to_string(),
        );

        let violation2 = Violation::new(
            "security-sql".to_string(),
            "SQL Injection".to_string(),
            ViolationSeverity::Critical,
            location2,
            "Potential SQL injection".to_string(),
            "let query = `SELECT * FROM users WHERE id = ${id}`;".to_string(),
        );

        report.add_violation(violation1);
        report.add_violation(violation2);

        report.sort_by_severity_and_location();

        // Critical should come first
        assert_eq!(report.violations[0].severity, ViolationSeverity::Critical);
        assert_eq!(report.violations[1].severity, ViolationSeverity::Warning);
    }
}
