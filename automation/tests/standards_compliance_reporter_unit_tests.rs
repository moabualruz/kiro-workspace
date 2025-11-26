use chrono::Utc;
use std::collections::HashMap;
use workspace_tools::standards::compliance::{
    ComplianceReporter, DefaultComplianceReporter, ProjectCompliance, TrendDirection,
};
use workspace_tools::standards::{AuditLogEntry, CodeLocation, ViolationSeverity};
use workspace_tools::standards::{
    ComplianceExportFormat, ComplianceReport, EnforcementAction, StandardViolation,
};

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
    entry.violations = violations;
    entry.violation_count = violation_count;
    entry.enforcement_action = EnforcementAction::Reported;
    entry
}

#[test]
fn test_generate_report_empty_logs() {
    let reporter = DefaultComplianceReporter::new();
    let report = reporter.generate_report(&[], "test_user").unwrap();

    assert_eq!(report.generated_by, "test_user");
    assert_eq!(report.projects.len(), 0);
    assert_eq!(report.overall_compliance, 100.0);
    assert_eq!(report.total_violations, 0);
}

#[test]
fn test_generate_report_single_project_single_violation() {
    let reporter = DefaultComplianceReporter::new();
    let logs = vec![create_test_audit_log("project1", "standard1", 1)];

    let report = reporter.generate_report(&logs, "test_user").unwrap();

    assert_eq!(report.projects.len(), 1);
    assert_eq!(report.projects[0].project_id, "project1");
    assert_eq!(report.projects[0].violation_count, 1);
    assert_eq!(report.total_violations, 1);
}

#[test]
fn test_generate_report_single_project_multiple_violations() {
    let reporter = DefaultComplianceReporter::new();
    let logs = vec![create_test_audit_log("project1", "standard1", 5)];

    let report = reporter.generate_report(&logs, "test_user").unwrap();

    assert_eq!(report.projects.len(), 1);
    assert_eq!(report.projects[0].violation_count, 5);
    assert_eq!(report.total_violations, 5);
}

#[test]
fn test_generate_report_multiple_projects() {
    let reporter = DefaultComplianceReporter::new();
    let logs = vec![
        create_test_audit_log("project1", "standard1", 5),
        create_test_audit_log("project2", "standard1", 3),
        create_test_audit_log("project3", "standard1", 2),
    ];

    let report = reporter.generate_report(&logs, "test_user").unwrap();

    assert_eq!(report.projects.len(), 3);
    assert_eq!(report.total_violations, 10);
}

#[test]
fn test_generate_report_violations_by_standard() {
    let reporter = DefaultComplianceReporter::new();
    let logs = vec![
        create_test_audit_log("project1", "standard1", 5),
        create_test_audit_log("project1", "standard2", 3),
    ];

    let report = reporter.generate_report(&logs, "test_user").unwrap();

    assert_eq!(report.violations_by_standard.len(), 2);
    assert_eq!(report.violations_by_standard["standard1"], 5);
    assert_eq!(report.violations_by_standard["standard2"], 3);
}

#[test]
fn test_generate_report_violations_by_severity() {
    let reporter = DefaultComplianceReporter::new();
    let logs = vec![create_test_audit_log("project1", "standard1", 5)];

    let report = reporter.generate_report(&logs, "test_user").unwrap();

    assert!(report.violations_by_severity.contains_key("warning"));
    assert_eq!(report.violations_by_severity["warning"], 5);
}

#[test]
fn test_generate_report_overall_compliance() {
    let reporter = DefaultComplianceReporter::new();
    let logs = vec![
        create_test_audit_log("project1", "standard1", 0),
        create_test_audit_log("project2", "standard1", 0),
    ];

    let report = reporter.generate_report(&logs, "test_user").unwrap();

    assert_eq!(report.overall_compliance, 100.0);
}

#[test]
fn test_generate_report_project_compliance_percentage() {
    let reporter = DefaultComplianceReporter::new();
    let logs = vec![create_test_audit_log("project1", "standard1", 1)];

    let report = reporter.generate_report(&logs, "test_user").unwrap();

    // 1 log entry with 1 violation = 0% compliance
    assert!(report.projects[0].compliance_percentage < 100.0);
}

#[test]
fn test_get_trends_single_project() {
    let reporter = DefaultComplianceReporter::new();
    let logs = vec![create_test_audit_log("project1", "standard1", 5)];

    let trends = reporter.get_trends("project1", &logs).unwrap();

    assert_eq!(trends.project_id, "project1");
    assert!(!trends.data_points.is_empty());
}

#[test]
fn test_get_trends_no_data_for_project() {
    let reporter = DefaultComplianceReporter::new();
    let logs = vec![create_test_audit_log("project1", "standard1", 5)];

    let result = reporter.get_trends("project2", &logs);

    assert!(result.is_err());
}

#[test]
fn test_get_trends_improving() {
    let reporter = DefaultComplianceReporter::new();
    let mut logs = vec![create_test_audit_log("project1", "standard1", 10)];

    // Add another log with fewer violations
    let mut log2 = create_test_audit_log("project1", "standard1", 2);
    log2.timestamp = Utc::now();
    logs.push(log2);

    let trends = reporter.get_trends("project1", &logs).unwrap();

    // Should have at least one data point
    assert!(!trends.data_points.is_empty());
}

#[test]
fn test_list_non_compliant_projects_empty() {
    let reporter = DefaultComplianceReporter::new();
    let projects = reporter.list_non_compliant_projects(&[]).unwrap();

    assert_eq!(projects.len(), 0);
}

#[test]
fn test_list_non_compliant_projects_single() {
    let reporter = DefaultComplianceReporter::new();
    let logs = vec![create_test_audit_log("project1", "standard1", 5)];

    let projects = reporter.list_non_compliant_projects(&logs).unwrap();

    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].project_id, "project1");
}

#[test]
fn test_list_non_compliant_projects_sorted_by_violations() {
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
fn test_export_report_json() {
    let reporter = DefaultComplianceReporter::new();
    let report = ComplianceReport::new("test_user".to_string());

    let json = reporter
        .export_report(&report, ComplianceExportFormat::Json)
        .unwrap();

    assert!(json.contains("\"generated_by\""));
    assert!(json.contains("\"projects\""));
    assert!(json.contains("test_user"));
}

#[test]
fn test_export_report_csv() {
    let reporter = DefaultComplianceReporter::new();
    let mut report = ComplianceReport::new("test_user".to_string());
    report
        .projects
        .push(ProjectCompliance::new("project1".to_string()));

    let csv = reporter
        .export_report(&report, ComplianceExportFormat::Csv)
        .unwrap();

    assert!(csv.contains("Project ID"));
    assert!(csv.contains("Compliance"));
    assert!(csv.contains("project1"));
}

#[test]
fn test_export_report_pdf() {
    let reporter = DefaultComplianceReporter::new();
    let report = ComplianceReport::new("test_user".to_string());

    let pdf = reporter
        .export_report(&report, ComplianceExportFormat::Pdf)
        .unwrap();

    assert!(pdf.contains("COMPLIANCE REPORT"));
    assert!(pdf.contains("Generated By"));
}

#[test]
fn test_project_compliance_calculation() {
    let compliance = ProjectCompliance::calculate_compliance(100, 10);
    assert_eq!(compliance, 90.0);
}

#[test]
fn test_project_compliance_calculation_zero_checks() {
    let compliance = ProjectCompliance::calculate_compliance(0, 0);
    assert_eq!(compliance, 100.0);
}

#[test]
fn test_project_compliance_calculation_all_violations() {
    let compliance = ProjectCompliance::calculate_compliance(100, 100);
    assert_eq!(compliance, 0.0);
}

#[test]
fn test_trend_direction_stable() {
    use workspace_tools::standards::compliance::{ComplianceDataPoint, ComplianceTrends};
    let mut trends = ComplianceTrends::new("project1".to_string());
    trends.data_points.push(ComplianceDataPoint {
        timestamp: Utc::now(),
        compliance_percentage: 85.0,
        violation_count: 15,
        violations_by_severity: HashMap::new(),
    });
    trends.data_points.push(ComplianceDataPoint {
        timestamp: Utc::now(),
        compliance_percentage: 85.2,
        violation_count: 15,
        violations_by_severity: HashMap::new(),
    });

    trends.calculate_trend();
    assert_eq!(trends.trend_direction, TrendDirection::Stable);
}

#[test]
fn test_trend_direction_improving() {
    use workspace_tools::standards::compliance::{ComplianceDataPoint, ComplianceTrends};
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
fn test_trend_direction_declining() {
    use workspace_tools::standards::compliance::{ComplianceDataPoint, ComplianceTrends};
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
fn test_report_generation_with_multiple_standards() {
    let reporter = DefaultComplianceReporter::new();
    let logs = vec![
        create_test_audit_log("project1", "standard1", 5),
        create_test_audit_log("project1", "standard2", 3),
        create_test_audit_log("project1", "standard3", 2),
    ];

    let report = reporter.generate_report(&logs, "test_user").unwrap();

    assert_eq!(report.violations_by_standard.len(), 3);
    assert_eq!(report.total_violations, 10);
}

#[test]
fn test_report_generation_preserves_metadata() {
    let reporter = DefaultComplianceReporter::new();
    let logs = vec![create_test_audit_log("project1", "standard1", 5)];

    let report = reporter.generate_report(&logs, "admin_user").unwrap();

    assert_eq!(report.generated_by, "admin_user");
    assert!(!report.generated_at.to_rfc3339().is_empty());
}

#[test]
fn test_csv_export_format() {
    let reporter = DefaultComplianceReporter::new();
    let mut report = ComplianceReport::new("test_user".to_string());

    let mut project = ProjectCompliance::new("project1".to_string());
    project.compliance_percentage = 85.5;
    project.violation_count = 15;
    report.projects.push(project);

    let csv = reporter
        .export_report(&report, ComplianceExportFormat::Csv)
        .unwrap();

    assert!(csv.contains("project1"));
    assert!(csv.contains("85.5"));
    assert!(csv.contains("15"));
}

#[test]
fn test_json_export_format() {
    let reporter = DefaultComplianceReporter::new();
    let mut report = ComplianceReport::new("test_user".to_string());
    report.total_violations = 10;

    let json = reporter
        .export_report(&report, ComplianceExportFormat::Json)
        .unwrap();

    assert!(json.contains("\"total_violations\": 10") || json.contains("\"total_violations\":10"));
}

#[test]
fn test_pdf_export_format() {
    let reporter = DefaultComplianceReporter::new();
    let mut report = ComplianceReport::new("test_user".to_string());
    report.overall_compliance = 85.0;

    let pdf = reporter
        .export_report(&report, ComplianceExportFormat::Pdf)
        .unwrap();

    assert!(pdf.contains("COMPLIANCE REPORT"));
    assert!(pdf.contains("Overall Compliance"));
}
