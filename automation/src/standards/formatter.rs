use crate::standards::enforcement_types::{StandardViolation, ViolationSeverity};
use std::collections::HashMap;

/// Trait for formatting violations into error messages
pub trait ViolationFormatter: Send + Sync {
    /// Format violations into a human-readable error message
    fn format_violations(&self, violations: &[StandardViolation]) -> String;

    /// Format a single violation
    fn format_violation(&self, violation: &StandardViolation, index: usize) -> String;

    /// Format violations grouped by standard
    fn format_by_standard(&self, violations: &[StandardViolation]) -> String;

    /// Format violations grouped by severity
    fn format_by_severity(&self, violations: &[StandardViolation]) -> String;

    /// Generate a summary of violations
    fn format_summary(&self, violations: &[StandardViolation]) -> String;
}

/// Default implementation of ViolationFormatter
pub struct DefaultViolationFormatter {
    /// Maximum violations to show in detail (rest are summarized)
    max_detailed_violations: usize,
    /// Include code snippets in output
    include_snippets: bool,
    /// Include remediation suggestions
    include_suggestions: bool,
}

impl DefaultViolationFormatter {
    /// Create a new DefaultViolationFormatter with default settings
    pub fn new() -> Self {
        Self {
            max_detailed_violations: 100,
            include_snippets: true,
            include_suggestions: true,
        }
    }

    /// Set maximum detailed violations
    pub fn with_max_detailed(mut self, max: usize) -> Self {
        self.max_detailed_violations = max;
        self
    }

    /// Set whether to include code snippets
    pub fn with_snippets(mut self, include: bool) -> Self {
        self.include_snippets = include;
        self
    }

    /// Set whether to include remediation suggestions
    pub fn with_suggestions(mut self, include: bool) -> Self {
        self.include_suggestions = include;
        self
    }

    /// Group violations by standard
    fn group_by_standard<'a>(
        &self,
        violations: &'a [StandardViolation],
    ) -> Vec<(String, Vec<&'a StandardViolation>)> {
        let mut groups: HashMap<String, Vec<&StandardViolation>> = HashMap::new();

        for violation in violations {
            groups
                .entry(violation.standard_id.clone())
                .or_insert_with(Vec::new)
                .push(violation);
        }

        let mut result: Vec<_> = groups.into_iter().collect();
        result.sort_by(|a, b| a.0.cmp(&b.0));
        result
    }

    /// Group violations by severity
    fn group_by_severity<'a>(
        &self,
        violations: &'a [StandardViolation],
    ) -> (Vec<&'a StandardViolation>, Vec<&'a StandardViolation>, Vec<&'a StandardViolation>, Vec<&'a StandardViolation>) {
        let mut critical = Vec::new();
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        let mut info = Vec::new();

        for violation in violations {
            match violation.severity {
                ViolationSeverity::Critical => critical.push(violation),
                ViolationSeverity::Error => errors.push(violation),
                ViolationSeverity::Warning => warnings.push(violation),
                ViolationSeverity::Info => info.push(violation),
            }
        }

        (critical, errors, warnings, info)
    }

    /// Format a code snippet with context
    fn format_snippet(&self, snippet: &str, line: usize, column: usize) -> String {
        if !self.include_snippets || snippet.is_empty() {
            return String::new();
        }

        let mut output = String::new();
        output.push_str("     Code:\n");

        for (idx, code_line) in snippet.lines().enumerate() {
            let line_num = line.saturating_add(idx);
            output.push_str(&format!("       {} | {}\n", line_num, code_line));
        }

        // Add column indicator
        if column > 0 {
            output.push_str(&format!("       {} | {}\n", " ".repeat(line.to_string().len()), " ".repeat(column - 1)));
            output.push_str(&format!("       {} | ^\n", " ".repeat(line.to_string().len())));
        }

        output
    }

    /// Format remediation suggestions
    fn format_suggestions(&self, suggestions: &[String]) -> String {
        if !self.include_suggestions || suggestions.is_empty() {
            return String::new();
        }

        let mut output = String::new();
        output.push_str("     Suggestions:\n");

        for (idx, suggestion) in suggestions.iter().enumerate() {
            output.push_str(&format!("       {}. {}\n", idx + 1, suggestion));
        }

        output
    }

    /// Collect unique suggestions from violations
    fn collect_suggestions(&self, violations: &[StandardViolation]) -> Vec<String> {
        let mut suggestions = Vec::new();
        let mut seen = std::collections::HashSet::new();

        for violation in violations {
            if let Some(suggestion) = &violation.remediation_suggestion {
                if !seen.contains(suggestion) {
                    suggestions.push(suggestion.clone());
                    seen.insert(suggestion.clone());
                }
            }
        }

        suggestions
    }
}

impl Default for DefaultViolationFormatter {
    fn default() -> Self {
        Self::new()
    }
}

impl ViolationFormatter for DefaultViolationFormatter {
    fn format_violations(&self, violations: &[StandardViolation]) -> String {
        if violations.is_empty() {
            return "No violations detected.".to_string();
        }

        let mut output = String::new();
        output.push_str("Standards Enforcement Report\n");
        output.push_str("============================\n\n");

        let (critical, errors, warnings, info) = self.group_by_severity(violations);

        // Format critical violations
        if !critical.is_empty() {
            output.push_str(&format!("Critical Violations ({}):\n", critical.len()));
            for (idx, violation) in critical.iter().enumerate() {
                if idx < self.max_detailed_violations {
                    output.push_str(&self.format_violation(violation, idx + 1));
                }
            }
            if critical.len() > self.max_detailed_violations {
                output.push_str(&format!(
                    "  ... and {} more critical violations\n",
                    critical.len() - self.max_detailed_violations
                ));
            }
            output.push('\n');
        }

        // Format error violations
        if !errors.is_empty() {
            output.push_str(&format!("Errors ({}):\n", errors.len()));
            for (idx, violation) in errors.iter().enumerate() {
                if idx < self.max_detailed_violations {
                    output.push_str(&self.format_violation(violation, idx + 1));
                }
            }
            if errors.len() > self.max_detailed_violations {
                output.push_str(&format!(
                    "  ... and {} more errors\n",
                    errors.len() - self.max_detailed_violations
                ));
            }
            output.push('\n');
        }

        // Format warnings
        if !warnings.is_empty() {
            output.push_str(&format!("Warnings ({}):\n", warnings.len()));
            for (idx, violation) in warnings.iter().enumerate() {
                if idx < self.max_detailed_violations {
                    output.push_str(&self.format_violation(violation, idx + 1));
                }
            }
            if warnings.len() > self.max_detailed_violations {
                output.push_str(&format!(
                    "  ... and {} more warnings\n",
                    warnings.len() - self.max_detailed_violations
                ));
            }
            output.push('\n');
        }

        // Format info
        if !info.is_empty() {
            output.push_str(&format!("Information ({}):\n", info.len()));
            for (idx, violation) in info.iter().enumerate() {
                if idx < self.max_detailed_violations {
                    output.push_str(&self.format_violation(violation, idx + 1));
                }
            }
            if info.len() > self.max_detailed_violations {
                output.push_str(&format!(
                    "  ... and {} more info messages\n",
                    info.len() - self.max_detailed_violations
                ));
            }
            output.push('\n');
        }

        // Add summary
        output.push_str(&self.format_summary(violations));

        // Add suggestions
        let suggestions = self.collect_suggestions(violations);
        if !suggestions.is_empty() {
            output.push('\n');
            output.push_str(&self.format_suggestions(&suggestions));
        }

        output
    }

    fn format_violation(&self, violation: &StandardViolation, index: usize) -> String {
        let mut output = String::new();

        output.push_str(&format!(
            "  {}. [{}] {}\n",
            index, violation.standard_id, violation.message
        ));
        output.push_str(&format!(
            "     Location: {}:{}:{}\n",
            violation.location.file, violation.location.line, violation.location.column
        ));

        // Add code snippet
        output.push_str(&self.format_snippet(
            &violation.code_snippet,
            violation.location.line,
            violation.location.column,
        ));

        // Add remediation suggestion if present
        if let Some(suggestion) = &violation.remediation_suggestion {
            if self.include_suggestions {
                output.push_str(&format!("     Suggestion: {}\n", suggestion));
            }
        }

        output.push('\n');
        output
    }

    fn format_by_standard(&self, violations: &[StandardViolation]) -> String {
        if violations.is_empty() {
            return "No violations detected.".to_string();
        }

        let mut output = String::new();
        output.push_str("Standards Enforcement Report (Grouped by Standard)\n");
        output.push_str("==================================================\n\n");

        let groups = self.group_by_standard(violations);

        for (standard_id, group_violations) in groups {
            output.push_str(&format!("Standard: {}\n", standard_id));
            output.push_str(&format!("Violations: {}\n", group_violations.len()));

            for (idx, violation) in group_violations.iter().enumerate() {
                output.push_str(&format!(
                    "  {}. {} ({})\n",
                    idx + 1,
                    violation.message,
                    violation.severity
                ));
                output.push_str(&format!(
                    "     Location: {}:{}:{}\n",
                    violation.location.file, violation.location.line, violation.location.column
                ));
            }

            output.push('\n');
        }

        output
    }

    fn format_by_severity(&self, violations: &[StandardViolation]) -> String {
        if violations.is_empty() {
            return "No violations detected.".to_string();
        }

        let mut output = String::new();
        output.push_str("Standards Enforcement Report (Grouped by Severity)\n");
        output.push_str("==================================================\n\n");

        let (critical, errors, warnings, info) = self.group_by_severity(violations);

        if !critical.is_empty() {
            output.push_str(&format!("Critical ({}):\n", critical.len()));
            for (idx, violation) in critical.iter().enumerate() {
                output.push_str(&format!(
                    "  {}. [{}] {}\n",
                    idx + 1,
                    violation.standard_id,
                    violation.message
                ));
            }
            output.push('\n');
        }

        if !errors.is_empty() {
            output.push_str(&format!("Errors ({}):\n", errors.len()));
            for (idx, violation) in errors.iter().enumerate() {
                output.push_str(&format!(
                    "  {}. [{}] {}\n",
                    idx + 1,
                    violation.standard_id,
                    violation.message
                ));
            }
            output.push('\n');
        }

        if !warnings.is_empty() {
            output.push_str(&format!("Warnings ({}):\n", warnings.len()));
            for (idx, violation) in warnings.iter().enumerate() {
                output.push_str(&format!(
                    "  {}. [{}] {}\n",
                    idx + 1,
                    violation.standard_id,
                    violation.message
                ));
            }
            output.push('\n');
        }

        if !info.is_empty() {
            output.push_str(&format!("Information ({}):\n", info.len()));
            for (idx, violation) in info.iter().enumerate() {
                output.push_str(&format!(
                    "  {}. [{}] {}\n",
                    idx + 1,
                    violation.standard_id,
                    violation.message
                ));
            }
            output.push('\n');
        }

        output
    }

    fn format_summary(&self, violations: &[StandardViolation]) -> String {
        let (critical, errors, warnings, info) = self.group_by_severity(violations);

        format!(
            "Summary: {} total violations ({} critical, {} errors, {} warnings, {} info)\n",
            violations.len(),
            critical.len(),
            errors.len(),
            warnings.len(),
            info.len()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::CodeLocation;

    fn create_test_violation(
        standard_id: &str,
        severity: ViolationSeverity,
        message: &str,
    ) -> StandardViolation {
        let location = CodeLocation::new(
            "test.rs".to_string(),
            42,
            10,
            "let x = 5;".to_string(),
        );
        StandardViolation::new(
            standard_id.to_string(),
            "Test Standard".to_string(),
            "test-rule".to_string(),
            severity,
            location,
            message.to_string(),
            "let x = 5;".to_string(),
        )
    }

    #[test]
    fn test_formatter_creation() {
        let formatter = DefaultViolationFormatter::new();
        assert_eq!(formatter.max_detailed_violations, 100);
        assert!(formatter.include_snippets);
        assert!(formatter.include_suggestions);
    }

    #[test]
    fn test_format_empty_violations() {
        let formatter = DefaultViolationFormatter::new();
        let result = formatter.format_violations(&[]);
        assert_eq!(result, "No violations detected.");
    }

    #[test]
    fn test_format_single_violation() {
        let formatter = DefaultViolationFormatter::new();
        let violations = vec![create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Variable names must use camelCase",
        )];

        let result = formatter.format_violations(&violations);
        assert!(result.contains("Standards Enforcement Report"));
        assert!(result.contains("Critical Violations (1)"));
        assert!(result.contains("Variable names must use camelCase"));
        assert!(result.contains("test.rs:42:10"));
    }

    #[test]
    fn test_format_multiple_violations() {
        let formatter = DefaultViolationFormatter::new();
        let violations = vec![
            create_test_violation(
                "naming",
                ViolationSeverity::Critical,
                "Variable names must use camelCase",
            ),
            create_test_violation(
                "formatting",
                ViolationSeverity::Warning,
                "Line exceeds maximum length",
            ),
            create_test_violation(
                "documentation",
                ViolationSeverity::Info,
                "Missing documentation",
            ),
        ];

        let result = formatter.format_violations(&violations);
        assert!(result.contains("Critical Violations (1)"));
        assert!(result.contains("Warnings (1)"));
        assert!(result.contains("Information (1)"));
        assert!(result.contains("Summary: 3 total violations"));
    }

    #[test]
    fn test_format_by_standard() {
        let formatter = DefaultViolationFormatter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1"),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2"),
            create_test_violation("naming", ViolationSeverity::Warning, "Violation 3"),
        ];

        let result = formatter.format_by_standard(&violations);
        assert!(result.contains("Grouped by Standard"));
        assert!(result.contains("Standard: formatting"));
        assert!(result.contains("Standard: naming"));
        assert!(result.contains("Violations: 2")); // naming has 2 violations
    }

    #[test]
    fn test_format_by_severity() {
        let formatter = DefaultViolationFormatter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1"),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2"),
            create_test_violation("documentation", ViolationSeverity::Info, "Violation 3"),
        ];

        let result = formatter.format_by_severity(&violations);
        assert!(result.contains("Grouped by Severity"));
        assert!(result.contains("Critical (1)"));
        assert!(result.contains("Warnings (1)"));
        assert!(result.contains("Information (1)"));
    }

    #[test]
    fn test_format_summary() {
        let formatter = DefaultViolationFormatter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1"),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2"),
        ];

        let summary = formatter.format_summary(&violations);
        assert!(summary.contains("Summary: 2 total violations"));
        assert!(summary.contains("1 critical"));
        assert!(summary.contains("1 warning"));
    }

    #[test]
    fn test_format_violation_with_suggestion() {
        let formatter = DefaultViolationFormatter::new();
        let mut violation = create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Variable names must use camelCase",
        );
        violation.remediation_suggestion = Some("Rename to camelCase".to_string());

        let result = formatter.format_violation(&violation, 1);
        assert!(result.contains("Rename to camelCase"));
    }

    #[test]
    fn test_formatter_without_snippets() {
        let formatter = DefaultViolationFormatter::new().with_snippets(false);
        let violations = vec![create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Variable names must use camelCase",
        )];

        let result = formatter.format_violations(&violations);
        assert!(!result.contains("Code:"));
    }

    #[test]
    fn test_formatter_without_suggestions() {
        let formatter = DefaultViolationFormatter::new().with_suggestions(false);
        let mut violation = create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Variable names must use camelCase",
        );
        violation.remediation_suggestion = Some("Rename to camelCase".to_string());

        let violations = vec![violation];
        let result = formatter.format_violations(&violations);
        assert!(!result.contains("Rename to camelCase"));
    }

    #[test]
    fn test_formatter_max_detailed_violations() {
        let formatter = DefaultViolationFormatter::new().with_max_detailed(2);
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1"),
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 2"),
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 3"),
        ];

        let result = formatter.format_violations(&violations);
        assert!(result.contains("... and 1 more critical violations"));
    }

    #[test]
    fn test_collect_suggestions() {
        let formatter = DefaultViolationFormatter::new();
        let mut violation1 = create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Violation 1",
        );
        violation1.remediation_suggestion = Some("Fix 1".to_string());

        let mut violation2 = create_test_violation(
            "formatting",
            ViolationSeverity::Warning,
            "Violation 2",
        );
        violation2.remediation_suggestion = Some("Fix 2".to_string());

        let violations = vec![violation1, violation2];
        let suggestions = formatter.collect_suggestions(&violations);
        assert_eq!(suggestions.len(), 2);
    }

    #[test]
    fn test_collect_suggestions_deduplication() {
        let formatter = DefaultViolationFormatter::new();
        let mut violation1 = create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Violation 1",
        );
        violation1.remediation_suggestion = Some("Fix".to_string());

        let mut violation2 = create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Violation 2",
        );
        violation2.remediation_suggestion = Some("Fix".to_string());

        let violations = vec![violation1, violation2];
        let suggestions = formatter.collect_suggestions(&violations);
        assert_eq!(suggestions.len(), 1);
    }

    #[test]
    fn test_group_by_standard() {
        let formatter = DefaultViolationFormatter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1"),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2"),
            create_test_violation("naming", ViolationSeverity::Warning, "Violation 3"),
        ];

        let groups = formatter.group_by_standard(&violations);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].0, "formatting");
        assert_eq!(groups[1].0, "naming");
    }

    #[test]
    fn test_group_by_severity() {
        let formatter = DefaultViolationFormatter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1"),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2"),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3"),
            create_test_violation("style", ViolationSeverity::Info, "Violation 4"),
        ];

        let (critical, errors, warnings, info) = formatter.group_by_severity(&violations);
        assert_eq!(critical.len(), 1);
        assert_eq!(errors.len(), 1);
        assert_eq!(warnings.len(), 1);
        assert_eq!(info.len(), 1);
    }
}
