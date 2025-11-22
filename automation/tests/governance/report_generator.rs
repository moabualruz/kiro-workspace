#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_report_generator_creation() {
        let generator = DefaultReportGenerator::new();
        assert_eq!(std::mem::size_of_val(&generator), 0); // Zero-sized type
    }

    #[test]
    fn test_calculate_compliance_percentage() {
        let generator = DefaultReportGenerator::new();

        // No violations
        assert_eq!(generator.calculate_compliance_percentage(0, 100), 100.0);

        // 10 violations out of 100
        assert_eq!(generator.calculate_compliance_percentage(10, 100), 90.0);

        // 50 violations out of 100
        assert_eq!(generator.calculate_compliance_percentage(50, 100), 50.0);

        // All violations
        assert_eq!(generator.calculate_compliance_percentage(100, 100), 0.0);

        // More violations than possible (clamped to 0)
        assert_eq!(generator.calculate_compliance_percentage(150, 100), 0.0);

        // Zero total possible
        assert_eq!(generator.calculate_compliance_percentage(10, 0), 100.0);
    }

    #[test]
    fn test_group_by_standard() {
        let generator = DefaultReportGenerator::new();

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
                standard_id: "std-001".to_string(),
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
            Violation {
                id: "v3".to_string(),
                standard_id: "std-002".to_string(),
                rule_id: "rule-003".to_string(),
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

        let grouped = generator.group_by_standard(&violations);

        assert_eq!(grouped.get("std-001"), Some(&2));
        assert_eq!(grouped.get("std-002"), Some(&1));
        assert_eq!(grouped.len(), 2);
    }

    #[test]
    fn test_group_by_severity() {
        let generator = DefaultReportGenerator::new();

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

        let grouped = generator.group_by_severity(&violations);

        assert_eq!(grouped.get("Critical"), Some(&2));
        assert_eq!(grouped.get("High"), Some(&1));
        assert_eq!(grouped.len(), 2);
    }

    #[test]
    fn test_aggregate_by_project() {
        let generator = DefaultReportGenerator::new();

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
                standard_id: "std-001".to_string(),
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

        let aggregated = generator.aggregate_by_project(violations);

        assert_eq!(aggregated.len(), 1);
        assert_eq!(aggregated.get("default-project").map(|v| v.len()), Some(2));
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

        assert!(DefaultReportGenerator::validate_filters(&filters).is_ok());
    }

    #[test]
    fn test_validate_filters_invalid_date_range() {
        let now = chrono::Utc::now();
        let filters = ReportFilters {
            projects: None,
            standards: None,
            date_range: Some(DateRange::new(now, now - chrono::Duration::days(7))),
        };

        assert!(DefaultReportGenerator::validate_filters(&filters).is_err());
    }

    #[test]
    fn test_calculate_overall_compliance() {
        let projects = vec![
            ProjectCompliance {
                project_id: "proj-1".to_string(),
                project_name: "Project 1".to_string(),
                compliance_percentage: 100.0,
                violation_count: 0,
                violations_by_severity: HashMap::new(),
                violations_by_standard: HashMap::new(),
                remediation_status: RemediationStatus::new(),
                last_updated: chrono::Utc::now(),
            },
            ProjectCompliance {
                project_id: "proj-2".to_string(),
                project_name: "Project 2".to_string(),
                compliance_percentage: 80.0,
                violation_count: 5,
                violations_by_severity: HashMap::new(),
                violations_by_standard: HashMap::new(),
                remediation_status: RemediationStatus::new(),
                last_updated: chrono::Utc::now(),
            },
        ];

        let overall = DefaultReportGenerator::calculate_overall_compliance(&projects);
        assert_eq!(overall, 90.0);
    }

    #[test]
    fn test_calculate_overall_compliance_empty() {
        let projects = vec![];
        let overall = DefaultReportGenerator::calculate_overall_compliance(&projects);
        assert_eq!(overall, 100.0);
    }

    #[test]
    fn test_build_remediation_summary() {
        let projects = vec![
            ProjectCompliance {
                project_id: "proj-1".to_string(),
                project_name: "Project 1".to_string(),
                compliance_percentage: 100.0,
                violation_count: 0,
                violations_by_severity: HashMap::new(),
                violations_by_standard: HashMap::new(),
                remediation_status: RemediationStatus {
                    resolved: 5,
                    pending: 3,
                    blocked: 1,
                },
                last_updated: chrono::Utc::now(),
            },
            ProjectCompliance {
                project_id: "proj-2".to_string(),
                project_name: "Project 2".to_string(),
                compliance_percentage: 80.0,
                violation_count: 5,
                violations_by_severity: HashMap::new(),
                violations_by_standard: HashMap::new(),
                remediation_status: RemediationStatus {
                    resolved: 2,
                    pending: 2,
                    blocked: 1,
                },
                last_updated: chrono::Utc::now(),
            },
        ];

        let summary = DefaultReportGenerator::build_remediation_summary(&projects);

        assert_eq!(summary.total_resolved, 7);
        assert_eq!(summary.total_pending, 5);
        assert_eq!(summary.total_blocked, 2);
    }

    #[tokio::test]
    async fn test_generate_report_empty_violations() {
        let generator = DefaultReportGenerator::new();
        let filters = ReportFilters::default();

        let report = generator
            .generate_report(vec![], filters)
            .await
            .expect("Should generate report");

        assert_eq!(report.projects.len(), 0);
        assert_eq!(report.total_violations(), 0);
        assert_eq!(report.overall_compliance, 100.0);
    }

    #[tokio::test]
    async fn test_generate_report_with_violations() {
        let generator = DefaultReportGenerator::new();
        let filters = ReportFilters::default();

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
        ];

        let report = generator
            .generate_report(violations, filters)
            .await
            .expect("Should generate report");

        assert_eq!(report.projects.len(), 1);
        assert_eq!(report.total_violations(), 1);
        assert!(report.overall_compliance < 100.0);
    }
}

