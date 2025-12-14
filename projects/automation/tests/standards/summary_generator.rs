#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::CodeLocation;

    fn create_test_violation(
        standard_id: &str,
        severity: ViolationSeverity,
        message: &str,
        file: &str,
        line: usize,
        remediation: Option<&str>,
    ) -> StandardViolation {
        let location = CodeLocation::new(
            file.to_string(),
            line,
            10,
            "let x = 5;".to_string(),
        );
        let mut violation = StandardViolation::new(
            standard_id.to_string(),
            "Test Standard".to_string(),
            "test-rule".to_string(),
            severity,
            location,
            message.to_string(),
            "let x = 5;".to_string(),
        );
        if let Some(rem) = remediation {
            violation.remediation_suggestion = Some(rem.to_string());
        }
        violation
    }

    #[test]
    fn test_violation_counts_summary() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42, None),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45, None),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50, None),
        ];

        let summary = ViolationCountsSummary::from_violations(&violations);
        assert_eq!(summary.total_violations, 3);
        assert_eq!(summary.violations_by_standard.len(), 3);
        assert_eq!(summary.violations_by_severity.len(), 3);
    }

    #[test]
    fn test_severity_breakdown() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42, None),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45, None),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50, None),
            create_test_violation("style", ViolationSeverity::Info, "Violation 4", "file2.rs", 55, None),
        ];

        let breakdown = SeverityBreakdown::from_violations(&violations);
        assert_eq!(breakdown.critical_count, 1);
        assert_eq!(breakdown.error_count, 1);
        assert_eq!(breakdown.warning_count, 1);
        assert_eq!(breakdown.info_count, 1);
        assert!((breakdown.critical_percentage - 25.0).abs() < 0.1);
        assert!((breakdown.error_percentage - 25.0).abs() < 0.1);
        assert!((breakdown.warning_percentage - 25.0).abs() < 0.1);
        assert!((breakdown.info_percentage - 25.0).abs() < 0.1);
    }

    #[test]
    fn test_affected_files_summary() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42, None),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45, None),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50, None),
        ];

        let summary = AffectedFilesSummary::from_violations(&violations);
        assert_eq!(summary.total_files, 2);
        assert_eq!(summary.files_with_violations.len(), 2);
        assert_eq!(summary.most_affected_file, Some("file1.rs".to_string()));
        assert_eq!(summary.most_affected_file_count, 2);
    }

    #[test]
    fn test_remediation_summary() {
        let violations = vec![
            create_test_violation(
                "naming",
                ViolationSeverity::Critical,
                "Violation 1",
                "file1.rs",
                42,
                Some("Rename to camelCase"),
            ),
            create_test_violation(
                "formatting",
                ViolationSeverity::Error,
                "Violation 2",
                "file1.rs",
                45,
                Some("Rename to camelCase"),
            ),
            create_test_violation(
                "documentation",
                ViolationSeverity::Warning,
                "Violation 3",
                "file2.rs",
                50,
                Some("Add documentation"),
            ),
            create_test_violation("style", ViolationSeverity::Info, "Violation 4", "file2.rs", 55, None),
        ];

        let summary = RemediationSummary::from_violations(&violations);
        assert_eq!(summary.total_remediations, 3);
        assert_eq!(summary.remediations_by_standard.len(), 3);
        assert_eq!(summary.common_remediations.len(), 2);
    }

    #[test]
    fn test_complete_summary() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42, None),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45, None),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50, None),
        ];

        let summary = CompleteSummary::from_violations(&violations);
        assert_eq!(summary.violation_counts.total_violations, 3);
        assert_eq!(summary.severity_breakdown.critical_count, 1);
        assert_eq!(summary.affected_files.total_files, 2);
        assert_eq!(summary.statistics.total_violations, 3);
    }

    #[test]
    fn test_generator_violation_counts() {
        let generator = DefaultSummaryGenerator::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42, None),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45, None),
        ];

        let counts = generator.generate_violation_counts(&violations);
        assert_eq!(counts.total_violations, 2);
    }

    #[test]
    fn test_generator_severity_breakdown() {
        let generator = DefaultSummaryGenerator::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42, None),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45, None),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50, None),
        ];

        let breakdown = generator.generate_severity_breakdown(&violations);
        assert_eq!(breakdown.critical_count, 1);
        assert_eq!(breakdown.error_count, 1);
        assert_eq!(breakdown.warning_count, 1);
    }

    #[test]
    fn test_generator_affected_files() {
        let generator = DefaultSummaryGenerator::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42, None),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45, None),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50, None),
        ];

        let files = generator.generate_affected_files(&violations);
        assert_eq!(files.total_files, 2);
        assert_eq!(files.most_affected_file_count, 2);
    }

    #[test]
    fn test_generator_remediation_summary() {
        let generator = DefaultSummaryGenerator::new();
        let violations = vec![
            create_test_violation(
                "naming",
                ViolationSeverity::Critical,
                "Violation 1",
                "file1.rs",
                42,
                Some("Rename to camelCase"),
            ),
            create_test_violation(
                "formatting",
                ViolationSeverity::Error,
                "Violation 2",
                "file1.rs",
                45,
                Some("Rename to camelCase"),
            ),
        ];

        let summary = generator.generate_remediation_summary(&violations);
        assert_eq!(summary.total_remediations, 2);
    }

    #[test]
    fn test_generator_complete_summary() {
        let generator = DefaultSummaryGenerator::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42, None),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45, None),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50, None),
        ];

        let summary = generator.generate_complete_summary(&violations);
        assert_eq!(summary.violation_counts.total_violations, 3);
        assert_eq!(summary.severity_breakdown.critical_count, 1);
        assert_eq!(summary.affected_files.total_files, 2);
    }

    #[test]
    fn test_empty_violations() {
        let violations: Vec<StandardViolation> = vec![];

        let counts = ViolationCountsSummary::from_violations(&violations);
        assert_eq!(counts.total_violations, 0);

        let breakdown = SeverityBreakdown::from_violations(&violations);
        assert_eq!(breakdown.critical_count, 0);

        let files = AffectedFilesSummary::from_violations(&violations);
        assert_eq!(files.total_files, 0);
    }

    #[test]
    fn test_severity_breakdown_percentages() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42, None),
            create_test_violation("formatting", ViolationSeverity::Critical, "Violation 2", "file1.rs", 45, None),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50, None),
        ];

        let breakdown = SeverityBreakdown::from_violations(&violations);
        assert!((breakdown.critical_percentage - 66.67).abs() < 0.1);
        assert!((breakdown.warning_percentage - 33.33).abs() < 0.1);
    }
}

