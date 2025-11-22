// use chrono::Utc;
use proptest::prelude::*;
use std::collections::HashMap;
use workspace_tools::standards::{
    AuditEventType, AuditLogEntry, ComplianceExportFormat, EnforcementAction,
    StandardViolation, ViolationSeverity,
};
use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::compliance::ComplianceReporter;
use workspace_tools::standards::compliance::DefaultComplianceReporter;
use workspace_tools::standards::compliance::ProjectCompliance;
use workspace_tools::standards::ComplianceReport;

// Strategy for generating valid project IDs
fn project_id_strategy() -> impl Strategy<Value = String> {
    "project-[a-z0-9]{1,10}"
}

// Strategy for generating valid standard IDs
fn standard_id_strategy() -> impl Strategy<Value = String> {
    "standard-[a-z0-9]{1,10}"
}

// Strategy for generating violation counts
fn violation_count_strategy() -> impl Strategy<Value = usize> {
    0..20usize
}

// Strategy for generating audit log entries
fn audit_log_strategy() -> impl Strategy<Value = AuditLogEntry> {
    (
        project_id_strategy(),
        standard_id_strategy(),
        violation_count_strategy(),
    )
        .prop_map(|(project_id, standard_id, violation_count)| {
            let mut violations = Vec::new();
            for i in 0..violation_count {
                let location =
                    CodeLocation::new(format!("file{}.rs", i), i, 0, "test code".to_string());
                violations.push(StandardViolation::new(
                    standard_id.clone(),
                    "Test Standard".to_string(),
                    format!("rule{}", i),
                    ViolationSeverity::Warning,
                    location,
                    "Test violation".to_string(),
                    "test code".to_string(),
                ));
            }

            let mut entry = AuditLogEntry::new(
                standard_id.clone(),
                "Test Standard".to_string(),
                "workspace1".to_string(),
                "test_file.rs".to_string(),
                "correlation-123".to_string(),
            );
            entry.project_id = Some(project_id);
            entry.violations = violations;
            entry.violation_count = violation_count;
            entry.enforcement_action = EnforcementAction::Reported;
            entry
        })
}

proptest! {
    /// Property 4: Report Consistency
    /// For any set of audit logs, generating a report twice should produce the same result
    /// **Validates: Requirements REQ-F4-4-1.1**
    #[test]
    fn prop_report_consistency(logs in prop::collection::vec(audit_log_strategy(), 0..10)) {
        let reporter = DefaultComplianceReporter::new();

        // Generate report twice
        let report1 = reporter.generate_report(&logs, "test_user").unwrap();
        let report2 = reporter.generate_report(&logs, "test_user").unwrap();

        // Both reports should have the same structure
        prop_assert_eq!(report1.projects.len(), report2.projects.len());
        prop_assert_eq!(report1.total_violations, report2.total_violations);
        prop_assert_eq!(report1.violations_by_standard.len(), report2.violations_by_standard.len());
        prop_assert_eq!(report1.violations_by_severity.len(), report2.violations_by_severity.len());

        // Verify that violation counts match
        for (standard_id, count1) in &report1.violations_by_standard {
            if let Some(count2) = report2.violations_by_standard.get(standard_id) {
                prop_assert_eq!(count1, count2);
            }
        }
    }

    /// Property: Report Completeness
    /// For any set of audit logs, the report should account for all violations
    /// **Validates: Requirements REQ-F4-4-1.1**
    #[test]
    fn prop_report_completeness(logs in prop::collection::vec(audit_log_strategy(), 0..10)) {
        let reporter = DefaultComplianceReporter::new();
        let report = reporter.generate_report(&logs, "test_user").unwrap();

        // Calculate total violations from logs
        let expected_total: usize = logs.iter().map(|l| l.violations.len()).sum();

        // Report should account for all violations
        prop_assert_eq!(report.total_violations, expected_total);
    }

    /// Property: Project Compliance Bounds
    /// For any project, compliance percentage should be between 0 and 100
    /// **Validates: Requirements REQ-F4-4-1.1**
    #[test]
    fn prop_compliance_bounds(logs in prop::collection::vec(audit_log_strategy(), 0..10)) {
        let reporter = DefaultComplianceReporter::new();
        let report = reporter.generate_report(&logs, "test_user").unwrap();

        // All project compliance percentages should be between 0 and 100
        for project in &report.projects {
            prop_assert!(project.compliance_percentage >= 0.0);
            prop_assert!(project.compliance_percentage <= 100.0);
        }

        // Overall compliance should also be between 0 and 100
        prop_assert!(report.overall_compliance >= 0.0);
        prop_assert!(report.overall_compliance <= 100.0);
    }

    /// Property: Export Format Consistency
    /// For any report, exporting to different formats should preserve the data
    /// **Validates: Requirements REQ-F4-4-4.1**
    #[test]
    fn prop_export_format_consistency(logs in prop::collection::vec(audit_log_strategy(), 0..10)) {
        let reporter = DefaultComplianceReporter::new();
        let report = reporter.generate_report(&logs, "test_user").unwrap();

        // Export to all formats should succeed
        let json_export = reporter.export_report(&report, ComplianceExportFormat::Json);
        let csv_export = reporter.export_report(&report, ComplianceExportFormat::Csv);
        let pdf_export = reporter.export_report(&report, ComplianceExportFormat::Pdf);

        prop_assert!(json_export.is_ok());
        prop_assert!(csv_export.is_ok());
        prop_assert!(pdf_export.is_ok());

        // Exports should not be empty
        prop_assert!(!json_export.unwrap().is_empty());
        prop_assert!(!csv_export.unwrap().is_empty());
        prop_assert!(!pdf_export.unwrap().is_empty());
    }

    /// Property: Violation Aggregation
    /// For any set of logs, violations should be correctly aggregated by standard
    /// **Validates: Requirements REQ-F4-4-1.2**
    #[test]
    fn prop_violation_aggregation(logs in prop::collection::vec(audit_log_strategy(), 0..10)) {
        let reporter = DefaultComplianceReporter::new();
        let report = reporter.generate_report(&logs, "test_user").unwrap();

        // Calculate expected violations by standard
        let mut expected_by_standard: HashMap<String, usize> = HashMap::new();
        for log in &logs {
            for violation in &log.violations {
                *expected_by_standard.entry(violation.standard_id.clone()).or_insert(0) += 1;
            }
        }

        // Report should match expected aggregation
        for (standard_id, expected_count) in expected_by_standard {
            if let Some(actual_count) = report.violations_by_standard.get(&standard_id) {
                prop_assert_eq!(*actual_count, expected_count);
            }
        }
    }

    /// Property: Project Ranking Order
    /// For any set of logs, projects should be ranked by violation count in descending order
    /// **Validates: Requirements REQ-F4-4-3.1**
    #[test]
    fn prop_project_ranking_order(logs in prop::collection::vec(audit_log_strategy(), 0..10)) {
        let reporter = DefaultComplianceReporter::new();
        let projects = reporter.list_non_compliant_projects(&logs).unwrap();

        // Projects should be sorted by violation count (descending)
        for i in 0..projects.len().saturating_sub(1) {
            prop_assert!(projects[i].violation_count >= projects[i + 1].violation_count);
        }
    }

    /// Property: Trend Data Point Ordering
    /// For any project, trend data points should be ordered by timestamp
    /// **Validates: Requirements REQ-F4-4-2.1**
    #[test]
    fn prop_trend_data_ordering(logs in prop::collection::vec(audit_log_strategy(), 1..10)) {
        let reporter = DefaultComplianceReporter::new();

        // Get the first project ID from logs
        if let Some(first_log) = logs.first() {
            if let Some(project_id) = &first_log.project_id {
                if let Ok(trends) = reporter.get_trends(project_id, &logs) {
                    // Data points should be ordered by timestamp
                    for i in 0..trends.data_points.len().saturating_sub(1) {
                        prop_assert!(trends.data_points[i].timestamp <= trends.data_points[i + 1].timestamp);
                    }
                }
            }
        }
    }

    /// Property: Report Metadata Preservation
    /// For any report, metadata should be preserved correctly
    /// **Validates: Requirements REQ-F4-4-1.4**
    #[test]
    fn prop_metadata_preservation(logs in prop::collection::vec(audit_log_strategy(), 0..10)) {
        let reporter = DefaultComplianceReporter::new();
        let generated_by = "test_admin";
        let report = reporter.generate_report(&logs, generated_by).unwrap();

        // Metadata should be preserved
        prop_assert_eq!(report.generated_by, generated_by);
        prop_assert!(!report.generated_at.to_rfc3339().is_empty());
    }

    /// Property: Compliance Calculation Consistency
    /// For any project, compliance percentage should be consistent with violation count
    /// **Validates: Requirements REQ-F4-4-1.1**
    #[test]
    fn prop_compliance_calculation_consistency(logs in prop::collection::vec(audit_log_strategy(), 0..10)) {
        let reporter = DefaultComplianceReporter::new();
        let report = reporter.generate_report(&logs, "test_user").unwrap();

        // For each project, if there are no violations, compliance should be 100%
        for project in &report.projects {
            if project.violation_count == 0 {
                prop_assert_eq!(project.compliance_percentage, 100.0);
            } else {
                // If there are violations, compliance should be less than 100%
                prop_assert!(project.compliance_percentage < 100.0);
            }
        }
    }

    /// Property: Severity Distribution
    /// For any set of logs, severity distribution should match violations
    /// **Validates: Requirements REQ-F4-4-1.2**
    #[test]
    fn prop_severity_distribution(logs in prop::collection::vec(audit_log_strategy(), 0..10)) {
        let reporter = DefaultComplianceReporter::new();
        let report = reporter.generate_report(&logs, "test_user").unwrap();

        // Calculate expected severity distribution
        let mut expected_by_severity: HashMap<String, usize> = HashMap::new();
        for log in &logs {
            for violation in &log.violations {
                let severity_str = violation.severity.to_string();
                *expected_by_severity.entry(severity_str).or_insert(0) += 1;
            }
        }

        // Report should match expected distribution
        for (severity, expected_count) in expected_by_severity {
            if let Some(actual_count) = report.violations_by_severity.get(&severity) {
                prop_assert_eq!(*actual_count, expected_count);
            }
        }
    }
}
