#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::CodeLocation;

    fn create_test_violation(
        standard_id: &str,
        severity: ViolationSeverity,
        message: &str,
        line: usize,
    ) -> StandardViolation {
        let location = CodeLocation::new(
            "test.rs".to_string(),
            line,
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
    fn test_reporter_creation() {
        let reporter = DefaultMultiViolationReporter::new();
        assert_eq!(reporter.config.violations_per_page, 20);
        assert!(reporter.config.enable_pagination);
    }

    #[test]
    fn test_generate_report_empty() {
        let reporter = DefaultMultiViolationReporter::new();
        let result = reporter.generate_report(&[]);
        assert_eq!(result, "No violations detected.");
    }

    #[test]
    fn test_generate_report_single_violation() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Variable names must use camelCase",
            42,
        )];

        let result = reporter.generate_report(&violations);
        assert!(result.contains("Standards Enforcement Report"));
        assert!(result.contains("Summary: 1 total violations"));
        assert!(result.contains("1 critical"));
    }

    #[test]
    fn test_generate_report_multiple_violations() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation(
                "naming",
                ViolationSeverity::Critical,
                "Variable names must use camelCase",
                42,
            ),
            create_test_violation(
                "formatting",
                ViolationSeverity::Warning,
                "Line exceeds maximum length",
                45,
            ),
            create_test_violation(
                "documentation",
                ViolationSeverity::Info,
                "Missing documentation",
                50,
            ),
        ];

        let result = reporter.generate_report(&violations);
        assert!(result.contains("Summary: 3 total violations"));
        assert!(result.contains("1 critical"));
        assert!(result.contains("1 warning"));
        assert!(result.contains("1 info"));
        assert!(result.contains("Violations by Severity"));
        assert!(result.contains("Violations by Standard"));
    }

    #[test]
    fn test_group_by_standard() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2", 45),
            create_test_violation("naming", ViolationSeverity::Warning, "Violation 3", 50),
        ];

        let groups = reporter.group_by_standard(&violations);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].0, "formatting");
        assert_eq!(groups[1].0, "naming");
        assert_eq!(groups[1].1.len(), 2);
    }

    #[test]
    fn test_group_by_severity() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", 50),
            create_test_violation("style", ViolationSeverity::Info, "Violation 4", 55),
        ];

        let groups = reporter.group_by_severity(&violations);
        assert_eq!(groups.len(), 4);
        assert_eq!(groups.get(&ViolationSeverity::Critical).unwrap().len(), 1);
        assert_eq!(groups.get(&ViolationSeverity::Error).unwrap().len(), 1);
        assert_eq!(groups.get(&ViolationSeverity::Warning).unwrap().len(), 1);
        assert_eq!(groups.get(&ViolationSeverity::Info).unwrap().len(), 1);
    }

    #[test]
    fn test_generate_summary() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", 50),
        ];

        let summary = reporter.generate_summary(&violations);
        assert_eq!(summary.total_violations, 3);
        assert_eq!(summary.critical_count, 1);
        assert_eq!(summary.error_count, 1);
        assert_eq!(summary.warning_count, 1);
        assert_eq!(summary.info_count, 0);
        assert_eq!(summary.affected_files, 1);
        assert_eq!(summary.affected_standards, 3);
    }

    #[test]
    fn test_pagination_total_pages() {
        let reporter = DefaultMultiViolationReporter::new();
        let mut violations = Vec::new();

        // Create 50 violations
        for i in 0..50 {
            violations.push(create_test_violation(
                "naming",
                ViolationSeverity::Warning,
                &format!("Violation {}", i),
                42 + i,
            ));
        }

        // With 20 violations per page, should have 3 pages
        let total_pages = reporter.get_total_pages(&violations);
        assert_eq!(total_pages, 3);
    }

    #[test]
    fn test_pagination_single_page() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2", 45),
        ];

        let total_pages = reporter.get_total_pages(&violations);
        assert_eq!(total_pages, 1);
    }

    #[test]
    fn test_generate_paginated_report_page_1() {
        let reporter = DefaultMultiViolationReporter::new();
        let mut violations = Vec::new();

        // Create 25 violations
        for i in 0..25 {
            violations.push(create_test_violation(
                "naming",
                ViolationSeverity::Warning,
                &format!("Violation {}", i),
                42 + i,
            ));
        }

        let result = reporter.generate_paginated_report(&violations, 1);
        assert!(result.contains("Page 1 of 2"));
        assert!(result.contains("Showing violations 1 to 20 of 25"));
        assert!(result.contains("Next page: 2"));
        assert!(!result.contains("Previous page"));
    }

    #[test]
    fn test_generate_paginated_report_page_2() {
        let reporter = DefaultMultiViolationReporter::new();
        let mut violations = Vec::new();

        // Create 25 violations
        for i in 0..25 {
            violations.push(create_test_violation(
                "naming",
                ViolationSeverity::Warning,
                &format!("Violation {}", i),
                42 + i,
            ));
        }

        let result = reporter.generate_paginated_report(&violations, 2);
        assert!(result.contains("Page 2 of 2"));
        assert!(result.contains("Showing violations 21 to 25 of 25"));
        assert!(result.contains("Previous page: 1"));
        assert!(!result.contains("Next page"));
    }

    #[test]
    fn test_generate_paginated_report_invalid_page() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Violation 1",
            42,
        )];

        let result = reporter.generate_paginated_report(&violations, 5);
        assert!(result.contains("Invalid page number"));
    }

    #[test]
    fn test_violation_summary_from_violations() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", 50),
            create_test_violation("style", ViolationSeverity::Info, "Violation 4", 55),
        ];

        let summary = ViolationSummary::from_violations(&violations);
        assert_eq!(summary.total_violations, 4);
        assert_eq!(summary.critical_count, 1);
        assert_eq!(summary.error_count, 1);
        assert_eq!(summary.warning_count, 1);
        assert_eq!(summary.info_count, 1);
    }

    #[test]
    fn test_custom_config() {
        let config = MultiViolationReportConfig {
            max_detailed_violations: 50,
            enable_pagination: true,
            violations_per_page: 10,
            group_by_standard: true,
            sort_by_severity: true,
        };

        let reporter = DefaultMultiViolationReporter::with_config(config);
        assert_eq!(reporter.config.violations_per_page, 10);
    }

    #[test]
    fn test_format_grouped_by_standard() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2", 45),
            create_test_violation("naming", ViolationSeverity::Warning, "Violation 3", 50),
        ];

        let result = reporter.generate_report(&violations);
        assert!(result.contains("Violations by Standard"));
        assert!(result.contains("Standard: formatting"));
        assert!(result.contains("Standard: naming"));
    }

    #[test]
    fn test_format_grouped_by_severity() {
        let reporter = DefaultMultiViolationReporter::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", 42),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2", 45),
            create_test_violation("documentation", ViolationSeverity::Info, "Violation 3", 50),
        ];

        let result = reporter.generate_report(&violations);
        assert!(result.contains("Violations by Severity"));
        assert!(result.contains("critical"));
        assert!(result.contains("warning"));
        assert!(result.contains("info"));
    }
}

