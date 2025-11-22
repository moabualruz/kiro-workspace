#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn create_test_report() -> ComplianceReport {
        let mut report = ComplianceReport::new("report-001".to_string(), "admin".to_string());

        let mut violations_by_standard = HashMap::new();
        violations_by_standard.insert("std-001".to_string(), 5);
        violations_by_standard.insert("std-002".to_string(), 3);

        let mut violations_by_severity = HashMap::new();
        violations_by_severity.insert("High".to_string(), 4);
        violations_by_severity.insert("Medium".to_string(), 4);

        let project = ProjectCompliance {
            project_id: "proj-001".to_string(),
            project_name: "Project 1".to_string(),
            compliance_percentage: 80.0,
            violation_count: 8,
            violations_by_severity: violations_by_severity.clone(),
            violations_by_standard: violations_by_standard.clone(),
            remediation_status: RemediationStatus {
                resolved: 2,
                pending: 5,
                blocked: 1,
            },
            last_updated: chrono::Utc::now(),
        };

        report.projects.push(project);
        report.violations_by_standard = violations_by_standard;
        report.violations_by_severity = violations_by_severity;
        report.overall_compliance = 80.0;

        report
    }

    #[test]
    fn test_validate_filters_valid() {
        let now = chrono::Utc::now();
        let filters = ReportFilters {
            projects: None,
            standards: None,
            date_range: Some(DateRange::new(
                now - chrono::Duration::days(7),
                now,
            )),
        };

        assert!(ReportFilter::validate_filters(&filters).is_ok());
    }

    #[test]
    fn test_validate_filters_invalid_date_range() {
        let now = chrono::Utc::now();
        let filters = ReportFilters {
            projects: None,
            standards: None,
            date_range: Some(DateRange::new(now, now - chrono::Duration::days(7))),
        };

        assert!(ReportFilter::validate_filters(&filters).is_err());
    }

    #[test]
    fn test_filter_by_projects_match() {
        let report = create_test_report();
        let project_ids = vec!["proj-001".to_string()];

        let result = ReportFilter::filter_by_projects(&report, &project_ids);
        assert!(result.is_ok());

        let filtered = result.unwrap();
        assert_eq!(filtered.projects.len(), 1);
        assert_eq!(filtered.projects[0].project_id, "proj-001");
    }

    #[test]
    fn test_filter_by_projects_no_match() {
        let report = create_test_report();
        let project_ids = vec!["proj-999".to_string()];

        let result = ReportFilter::filter_by_projects(&report, &project_ids);
        assert!(result.is_err());
    }

    #[test]
    fn test_filter_by_projects_empty() {
        let report = create_test_report();
        let project_ids = vec![];

        let result = ReportFilter::filter_by_projects(&report, &project_ids);
        assert!(result.is_ok());

        let filtered = result.unwrap();
        assert_eq!(filtered.projects.len(), 1);
    }

    #[test]
    fn test_filter_by_standards() {
        let report = create_test_report();
        let standard_ids = vec!["std-001".to_string()];

        let result = ReportFilter::filter_by_standards(&report, &standard_ids);
        assert!(result.is_ok());

        let filtered = result.unwrap();
        assert_eq!(filtered.projects.len(), 1);
        assert_eq!(filtered.violations_by_standard.get("std-001"), Some(&5));
        assert_eq!(filtered.violations_by_standard.get("std-002"), None);
    }

    #[test]
    fn test_filter_by_standards_no_match() {
        let report = create_test_report();
        let standard_ids = vec!["std-999".to_string()];

        let result = ReportFilter::filter_by_standards(&report, &standard_ids);
        assert!(result.is_err());
    }

    #[test]
    fn test_filter_by_date_range_match() {
        let report = create_test_report();
        let now = chrono::Utc::now();
        let date_range = DateRange::new(
            now - chrono::Duration::days(1),
            now + chrono::Duration::days(1),
        );

        let result = ReportFilter::filter_by_date_range(&report, &date_range);
        assert!(result.is_ok());
    }

    #[test]
    fn test_filter_by_date_range_no_match() {
        let report = create_test_report();
        let now = chrono::Utc::now();
        let date_range = DateRange::new(
            now + chrono::Duration::days(1),
            now + chrono::Duration::days(2),
        );

        let result = ReportFilter::filter_by_date_range(&report, &date_range);
        assert!(result.is_err());
    }

    #[test]
    fn test_apply_filters_all() {
        let report = create_test_report();
        let now = chrono::Utc::now();
        let filters = ReportFilters {
            projects: Some(vec!["proj-001".to_string()]),
            standards: Some(vec!["std-001".to_string()]),
            date_range: Some(DateRange::new(
                now - chrono::Duration::days(1),
                now + chrono::Duration::days(1),
            )),
        };

        let result = ReportFilter::apply_filters(&report, &filters);
        assert!(result.is_ok());

        let filtered = result.unwrap();
        assert_eq!(filtered.projects.len(), 1);
        assert_eq!(filtered.violations_by_standard.get("std-001"), Some(&5));
    }

    #[test]
    fn test_filter_violations_by_standard() {
        let violations = vec![
            Violation {
                id: "v1".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-001".to_string(),
                severity: Severity::High,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
            Violation {
                id: "v2".to_string(),
                standard_id: "std-002".to_string(),
                rule_id: "rule-002".to_string(),
                severity: Severity::Medium,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
        ];

        let filters = ViolationFilters {
            standards: Some(vec!["std-001".to_string()]),
            severities: None,
            violation_types: None,
        };

        let filtered = ReportFilter::filter_violations(&violations, &filters);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].standard_id, "std-001");
    }

    #[test]
    fn test_filter_violations_by_severity() {
        let violations = vec![
            Violation {
                id: "v1".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-001".to_string(),
                severity: Severity::Critical,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
            Violation {
                id: "v2".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-002".to_string(),
                severity: Severity::Low,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
        ];

        let filters = ViolationFilters {
            standards: None,
            severities: Some(vec![Severity::Critical]),
            violation_types: None,
        };

        let filtered = ReportFilter::filter_violations(&violations, &filters);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].severity, Severity::Critical);
    }

    #[test]
    fn test_filter_violations_multiple_criteria() {
        let violations = vec![
            Violation {
                id: "v1".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-001".to_string(),
                severity: Severity::Critical,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
            Violation {
                id: "v2".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-002".to_string(),
                severity: Severity::Critical,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
            Violation {
                id: "v3".to_string(),
                standard_id: "std-002".to_string(),
                rule_id: "rule-003".to_string(),
                severity: Severity::High,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
        ];

        let filters = ViolationFilters {
            standards: Some(vec!["std-001".to_string()]),
            severities: Some(vec![Severity::Critical]),
            violation_types: None,
        };

        let filtered = ReportFilter::filter_violations(&violations, &filters);
        assert_eq!(filtered.len(), 2);
    }
}

