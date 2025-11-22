#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::CodeLocation;

    fn create_test_violation(
        rule_id: &str,
        severity: ViolationSeverity,
        message: &str,
        file: &str,
    ) -> StandardViolation {
        let location = CodeLocation::new(
            file.to_string(),
            42,
            10,
            "let x = 5;".to_string(),
        );
        StandardViolation::new(
            "test-standard".to_string(),
            "Test Standard".to_string(),
            rule_id.to_string(),
            severity,
            location,
            message.to_string(),
            "let x = 5;".to_string(),
        )
    }

    #[test]
    fn test_report_summary_creation() {
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Critical, "Critical issue", "file1.rs"),
            create_test_violation("rule2", ViolationSeverity::Error, "Error issue", "file1.rs"),
            create_test_violation("rule3", ViolationSeverity::Warning, "Warning issue", "file2.rs"),
        ];

        let summary = ReportSummary::from_violations(&violations);
        assert_eq!(summary.total_violations, 3);
        assert_eq!(summary.critical_count, 1);
        assert_eq!(summary.error_count, 1);
        assert_eq!(summary.warning_count, 1);
        assert_eq!(summary.files_affected, 2);
        assert_eq!(summary.rules_violated, 3);
    }

    #[test]
    fn test_generate_text_report_empty() {
        let generator = DefaultReportGenerator::new();
        let result = generator.generate_text(&[]);
        assert!(result.contains("No violations detected"));
    }

    #[test]
    fn test_generate_text_report_with_violations() {
        let generator = DefaultReportGenerator::new();
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Critical, "Critical issue", "file1.rs"),
            create_test_violation("rule2", ViolationSeverity::Warning, "Warning issue", "file2.rs"),
        ];

        let result = generator.generate_text(&violations);
        assert!(result.contains("Standards Validation Report"));
        assert!(result.contains("Summary"));
        assert!(result.contains("Total Violations: 2"));
        assert!(result.contains("Critical: 1"));
        assert!(result.contains("Warnings: 1"));
        assert!(result.contains("file1.rs"));
        assert!(result.contains("file2.rs"));
    }

    #[test]
    fn test_generate_json_report_empty() {
        let generator = DefaultReportGenerator::new();
        let result = generator.generate_json(&[]);
        assert!(result.contains("\"summary\""));
        assert!(result.contains("\"violations\""));
    }

    #[test]
    fn test_generate_json_report_with_violations() {
        let generator = DefaultReportGenerator::new();
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Critical, "Critical issue", "file1.rs"),
        ];

        let result = generator.generate_json(&violations);
        assert!(result.contains("\"rule_id\""));
        assert!(result.contains("\"rule1\""));
        assert!(result.contains("\"critical\""));
        assert!(result.contains("\"file1.rs\""));
    }

    #[test]
    fn test_generate_html_report_empty() {
        let generator = DefaultReportGenerator::new();
        let result = generator.generate_html(&[]);
        assert!(result.contains("<!DOCTYPE html>"));
        assert!(result.contains("No violations detected"));
    }

    #[test]
    fn test_generate_html_report_with_violations() {
        let generator = DefaultReportGenerator::new();
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Critical, "Critical issue", "file1.rs"),
        ];

        let result = generator.generate_html(&violations);
        assert!(result.contains("<!DOCTYPE html>"));
        assert!(result.contains("Standards Validation Report"));
        assert!(result.contains("file1.rs"));
        assert!(result.contains("Critical issue"));
    }

    #[test]
    fn test_generate_with_format_text() {
        let generator = DefaultReportGenerator::new();
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Warning, "Warning issue", "file1.rs"),
        ];

        let result = generator.generate(&violations, ReportFormat::PlainText);
        assert!(result.contains("Standards Validation Report"));
    }

    #[test]
    fn test_generate_with_format_json() {
        let generator = DefaultReportGenerator::new();
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Warning, "Warning issue", "file1.rs"),
        ];

        let result = generator.generate(&violations, ReportFormat::Json);
        assert!(result.contains("\"summary\""));
    }

    #[test]
    fn test_generate_with_format_html() {
        let generator = DefaultReportGenerator::new();
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Warning, "Warning issue", "file1.rs"),
        ];

        let result = generator.generate(&violations, ReportFormat::Html);
        assert!(result.contains("<!DOCTYPE html>"));
    }

    #[test]
    fn test_json_violation_creation() {
        let violation = create_test_violation("rule1", ViolationSeverity::Critical, "Critical issue", "file1.rs");
        let json_v = JsonViolation::from_violation(&violation);

        assert_eq!(json_v.rule_id, "rule1");
        assert_eq!(json_v.severity, "critical");
        assert_eq!(json_v.file, "file1.rs");
        assert_eq!(json_v.line, 42);
        assert_eq!(json_v.column, 10);
    }

    #[test]
    fn test_escape_html() {
        let input = "<script>alert('xss')</script>";
        let escaped = DefaultReportGenerator::escape_html(input);
        assert!(!escaped.contains("<script>"));
        assert!(escaped.contains("&lt;"));
        assert!(escaped.contains("&gt;"));
    }

    #[test]
    fn test_group_by_file() {
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Critical, "Issue 1", "file1.rs"),
            create_test_violation("rule2", ViolationSeverity::Warning, "Issue 2", "file1.rs"),
            create_test_violation("rule3", ViolationSeverity::Warning, "Issue 3", "file2.rs"),
        ];

        let groups = DefaultReportGenerator::group_by_file(&violations);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups["file1.rs"].len(), 2);
        assert_eq!(groups["file2.rs"].len(), 1);
    }

    #[test]
    fn test_group_by_severity() {
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Critical, "Issue 1", "file1.rs"),
            create_test_violation("rule2", ViolationSeverity::Warning, "Issue 2", "file1.rs"),
            create_test_violation("rule3", ViolationSeverity::Warning, "Issue 3", "file2.rs"),
        ];

        let groups = DefaultReportGenerator::group_by_severity(&violations);
        assert_eq!(groups["critical"].len(), 1);
        assert_eq!(groups["warning"].len(), 2);
    }

    #[test]
    fn test_text_report_with_suggestions() {
        let generator = DefaultReportGenerator::new();
        let mut violation = create_test_violation("rule1", ViolationSeverity::Warning, "Warning issue", "file1.rs");
        violation.remediation_suggestion = Some("Fix this by doing X".to_string());

        let result = generator.generate_text(&[violation]);
        assert!(result.contains("Fix this by doing X"));
    }

    #[test]
    fn test_html_report_with_suggestions() {
        let generator = DefaultReportGenerator::new();
        let mut violation = create_test_violation("rule1", ViolationSeverity::Warning, "Warning issue", "file1.rs");
        violation.remediation_suggestion = Some("Fix this by doing X".to_string());

        let result = generator.generate_html(&[violation]);
        assert!(result.contains("Suggestion"));
        assert!(result.contains("Fix this by doing X"));
    }
}

