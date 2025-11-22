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

