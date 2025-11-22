#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::{CodeLocation, EnforcementAction, StandardViolation, ViolationSeverity};

    fn create_test_audit_log(
        project_id: &str,
        standard_id: &str,
        violation_count: usize,
    ) -> AuditLogEntry {
        let mut violations = Vec::new();
        for i in 0..violation_count {
            let location = CodeLocation::new(
                format!("file{}.rs", i),
                i as usize,
                0,
                "test code".to_string(),
            );
            violations.push(StandardViolation::new(
                standard_id.to_string(),
                "Test Standard".to_string(),
                format!("rule{}", i),
                ViolationSeverity::Warning,
                location,
                "Test violation".to_string(),
                "test code".to_string(),
            ));
        }

        let mut entry = AuditLogEntry::new(
            standard_id.to_string(),
            "Test Standard".to_string(),
            "workspace1".to_string(),
            "test_file.rs".to_string(),
            "correlation-123".to_string(),
        );
        entry.project_id = Some(project_id.to_string());
        entry.violation_count = violations.len();
        entry.violations = violations;
        entry.enforcement_action = EnforcementAction::Reported;
        entry
    }

    #[test]
    fn test_project_compliance_creation() {
        let compliance = ProjectCompliance::new("project1".to_string());
        assert_eq!(compliance.project_id, "project1");
        assert_eq!(compliance.compliance_percentage, 100.0);
        assert_eq!(compliance.violation_count, 0);
    }

    #[test]
    fn test_project_compliance_calculation() {
        let compliance = ProjectCompliance::calculate_compliance(100, 10);
        assert_eq!(compliance, 90.0);
    }

    #[test]
    fn test_compliance_report_creation() {
        let report = ComplianceReport::new("test_user".to_string());
        assert_eq!(report.generated_by, "test_user");
        assert_eq!(report.projects.len(), 0);
        assert_eq!(report.overall_compliance, 100.0);
    }

    #[test]
    fn test_compliance_trends_creation() {
        let trends = ComplianceTrends::new("project1".to_string());
        assert_eq!(trends.project_id, "project1");
        assert_eq!(trends.data_points.len(), 0);
        assert_eq!(trends.trend_direction, TrendDirection::Stable);
    }

    #[test]
    fn test_compliance_trends_improving() {
        let mut trends = ComplianceTrends::new("project1".to_string());
        trends.data_points.push(ComplianceDataPoint {
            timestamp: Utc::now(),
            compliance_percentage: 80.0,
            violation_count: 20,
            violations_by_severity: HashMap::new(),
        });
        trends.data_points.push(ComplianceDataPoint {
            timestamp: Utc::now(),
            compliance_percentage: 90.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        });

        trends.calculate_trend();
        assert_eq!(trends.trend_direction, TrendDirection::Improving);
        assert!(trends.improvement_rate > 0.0);
    }

    #[test]
    fn test_compliance_trends_declining() {
        let mut trends = ComplianceTrends::new("project1".to_string());
        trends.data_points.push(ComplianceDataPoint {
            timestamp: Utc::now(),
            compliance_percentage: 90.0,
            violation_count: 10,
            violations_by_severity: HashMap::new(),
        });
        trends.data_points.push(ComplianceDataPoint {
            timestamp: Utc::now(),
            compliance_percentage: 80.0,
            violation_count: 20,
            violations_by_severity: HashMap::new(),
        });

        trends.calculate_trend();
        assert_eq!(trends.trend_direction, TrendDirection::Declining);
        assert!(trends.improvement_rate < 0.0);
    }

    #[test]
    fn test_generate_report_empty() {
        let reporter = DefaultComplianceReporter::new();
        let report = reporter.generate_report(&[], "test_user").unwrap();
        assert_eq!(report.projects.len(), 0);
        assert_eq!(report.overall_compliance, 100.0);
    }

    #[test]
    fn test_generate_report_single_project() {
        let reporter = DefaultComplianceReporter::new();
        let logs = vec![create_test_audit_log("project1", "standard1", 5)];

        let report = reporter.generate_report(&logs, "test_user").unwrap();
        assert_eq!(report.projects.len(), 1);
        assert_eq!(report.projects[0].project_id, "project1");
        assert_eq!(report.projects[0].violation_count, 5);
        assert_eq!(report.total_violations, 5);
    }

    #[test]
    fn test_generate_report_multiple_projects() {
        let reporter = DefaultComplianceReporter::new();
        let logs = vec![
            create_test_audit_log("project1", "standard1", 5),
            create_test_audit_log("project2", "standard1", 3),
        ];

        let report = reporter.generate_report(&logs, "test_user").unwrap();
        assert_eq!(report.projects.len(), 2);
        assert_eq!(report.total_violations, 8);
    }

    #[test]
    fn test_get_trends() {
        let reporter = DefaultComplianceReporter::new();
        let logs = vec![create_test_audit_log("project1", "standard1", 5)];

        let trends = reporter.get_trends("project1", &logs).unwrap();
        assert_eq!(trends.project_id, "project1");
        assert!(!trends.data_points.is_empty());
    }

    #[test]
    fn test_get_trends_no_data() {
        let reporter = DefaultComplianceReporter::new();
        let logs = vec![create_test_audit_log("project1", "standard1", 5)];

        let result = reporter.get_trends("project2", &logs);
        assert!(result.is_err());
    }

    #[test]
    fn test_list_non_compliant_projects() {
        let reporter = DefaultComplianceReporter::new();
        let logs = vec![
            create_test_audit_log("project1", "standard1", 5),
            create_test_audit_log("project2", "standard1", 3),
            create_test_audit_log("project3", "standard1", 10),
        ];

        let projects = reporter.list_non_compliant_projects(&logs).unwrap();
        assert_eq!(projects.len(), 3);
        // Should be sorted by violation count (descending)
        assert_eq!(projects[0].violation_count, 10);
        assert_eq!(projects[1].violation_count, 5);
        assert_eq!(projects[2].violation_count, 3);
    }

    #[test]
    fn test_export_json() {
        let reporter = DefaultComplianceReporter::new();
        let report = ComplianceReport::new("test_user".to_string());

        let json = reporter
            .export_report(&report, ComplianceExportFormat::Json)
            .unwrap();
        assert!(json.contains("\"generated_by\""));
        assert!(json.contains("\"projects\""));
    }

    #[test]
    fn test_export_csv() {
        let reporter = DefaultComplianceReporter::new();
        let mut report = ComplianceReport::new("test_user".to_string());
        report.projects.push(ProjectCompliance::new("project1".to_string()));

        let csv = reporter
            .export_report(&report, ComplianceExportFormat::Csv)
            .unwrap();
        assert!(csv.contains("Project ID"));
        assert!(csv.contains("project1"));
    }

    #[test]
    fn test_export_pdf() {
        let reporter = DefaultComplianceReporter::new();
        let report = ComplianceReport::new("test_user".to_string());

        let pdf = reporter
            .export_report(&report, ComplianceExportFormat::Pdf)
            .unwrap();
        assert!(pdf.contains("COMPLIANCE REPORT"));
        assert!(pdf.contains("Generated By"));
    }

    #[test]
    fn test_count_violations_by_severity() {
        let logs = vec![create_test_audit_log("project1", "standard1", 5)];
        let counts = DefaultComplianceReporter::count_violations_by_severity(&logs);
        assert!(counts.contains_key("warning"));
        assert_eq!(counts["warning"], 5);
    }

    #[test]
    fn test_group_by_project() {
        let logs = vec![
            create_test_audit_log("project1", "standard1", 5),
            create_test_audit_log("project1", "standard1", 3),
            create_test_audit_log("project2", "standard1", 2),
        ];

        let groups = DefaultComplianceReporter::group_by_project(&logs);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups["project1"].len(), 2);
        assert_eq!(groups["project2"].len(), 1);
    }

    #[test]
    fn test_group_by_standard() {
        let logs = vec![
            create_test_audit_log("project1", "standard1", 5),
            create_test_audit_log("project1", "standard2", 3),
            create_test_audit_log("project2", "standard1", 2),
        ];

        let groups = DefaultComplianceReporter::group_by_standard(&logs);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups["standard1"].len(), 2);
        assert_eq!(groups["standard2"].len(), 1);
    }
}

