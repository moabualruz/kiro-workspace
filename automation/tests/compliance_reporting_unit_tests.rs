//! Unit Tests for Compliance Reporting Components
//!
//! These tests verify the core functionality of compliance reporting components
//! including metric calculation, grouping logic, and filtering functionality.
//!
//! **Feature: standards-compliance-reporting**

use workspace_tools::governance::compliance_reporting::*;
use workspace_tools::governance::report_generator::*;
use workspace_tools::governance::report_filter::*;
use workspace_tools::governance::remediation_tracker::*;
use workspace_tools::governance::report_metadata::*;

// ============================================================================
// Unit Tests: Report Generator - Metric Calculation
// ============================================================================

#[test]
fn test_report_generator_calculate_compliance_percentage_no_violations() {
    let generator = DefaultReportGenerator::new();
    let percentage = generator.calculate_compliance_percentage(0, 100);
    assert_eq!(percentage, 100.0);
}

#[test]
fn test_report_generator_calculate_compliance_percentage_half_violations() {
    let generator = DefaultReportGenerator::new();
    let percentage = generator.calculate_compliance_percentage(50, 100);
    assert_eq!(percentage, 50.0);
}

#[test]
fn test_report_generator_calculate_compliance_percentage_all_violations() {
    let generator = DefaultReportGenerator::new();
    let percentage = generator.calculate_compliance_percentage(100, 100);
    assert_eq!(percentage, 0.0);
}

#[test]
fn test_report_generator_calculate_compliance_percentage_zero_total() {
    let generator = DefaultReportGenerator::new();
    let percentage = generator.calculate_compliance_percentage(10, 0);
    assert_eq!(percentage, 100.0);
}

#[test]
fn test_report_generator_calculate_compliance_percentage_clamped() {
    let generator = DefaultReportGenerator::new();
    let percentage = generator.calculate_compliance_percentage(150, 100);
    assert_eq!(percentage, 0.0);
}

// ============================================================================
// Unit Tests: Report Generator - Grouping Logic
// ============================================================================

#[test]
fn test_report_generator_group_by_standard() {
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
fn test_report_generator_group_by_severity() {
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
fn test_report_generator_aggregate_by_project() {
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

// ============================================================================
// Unit Tests: Report Filter - Filtering Logic
// ============================================================================

#[test]
fn test_report_filter_validate_filters_valid() {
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
fn test_report_filter_validate_filters_invalid_date_range() {
    let now = chrono::Utc::now();
    let filters = ReportFilters {
        projects: None,
        standards: None,
        date_range: Some(DateRange::new(now, now - chrono::Duration::days(7))),
    };

    assert!(ReportFilter::validate_filters(&filters).is_err());
}

#[test]
fn test_report_filter_violations_by_standard() {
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
fn test_report_filter_violations_by_severity() {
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

// ============================================================================
// Unit Tests: Remediation Tracker
// ============================================================================

#[tokio::test]
async fn test_remediation_tracker_track_remediation() {
    let tracker = DefaultRemediationTracker::new();

    let record = tracker
        .track_remediation("viol-001".to_string())
        .await
        .unwrap();

    assert_eq!(record.violation_id, "viol-001");
    assert_eq!(record.status, RemediationStatusType::Pending);
}

#[tokio::test]
async fn test_remediation_tracker_update_status() {
    let tracker = DefaultRemediationTracker::new();

    tracker
        .track_remediation("viol-001".to_string())
        .await
        .unwrap();

    let result = tracker
        .update_status(
            "viol-001",
            RemediationStatusType::Resolved,
            "user1".to_string(),
            Some("Fixed".to_string()),
        )
        .await;

    assert!(result.is_ok());

    let record = tracker.get_status("viol-001").await.unwrap();
    assert!(record.is_some());
    assert_eq!(record.unwrap().status, RemediationStatusType::Resolved);
}

#[tokio::test]
async fn test_remediation_tracker_get_project_summary() {
    let tracker = DefaultRemediationTracker::new();

    tracker
        .track_remediation("viol-001".to_string())
        .await
        .unwrap();
    tracker
        .track_remediation("viol-002".to_string())
        .await
        .unwrap();

    tracker
        .update_status(
            "viol-001",
            RemediationStatusType::Resolved,
            "user1".to_string(),
            None,
        )
        .await
        .unwrap();

    let summary = tracker.get_project_summary("proj-001").await.unwrap();

    assert_eq!(summary.resolved, 1);
    assert_eq!(summary.pending, 1);
    assert_eq!(summary.blocked, 0);
    assert_eq!(summary.total(), 2);
}

#[tokio::test]
async fn test_remediation_tracker_get_statistics() {
    let tracker = DefaultRemediationTracker::new();

    tracker
        .track_remediation("viol-001".to_string())
        .await
        .unwrap();
    tracker
        .track_remediation("viol-002".to_string())
        .await
        .unwrap();
    tracker
        .track_remediation("viol-003".to_string())
        .await
        .unwrap();

    tracker
        .update_status(
            "viol-001",
            RemediationStatusType::Resolved,
            "user1".to_string(),
            None,
        )
        .await
        .unwrap();

    tracker
        .update_status(
            "viol-003",
            RemediationStatusType::Blocked,
            "user1".to_string(),
            None,
        )
        .await
        .unwrap();

    let stats = tracker.get_statistics().await.unwrap();

    assert_eq!(stats.total_violations, 3);
    assert_eq!(stats.total_resolved, 1);
    assert_eq!(stats.total_pending, 1);
    assert_eq!(stats.total_blocked, 1);
}

// ============================================================================
// Unit Tests: Report Metadata
// ============================================================================

#[test]
fn test_report_metadata_creation() {
    let metadata = ImmutableReportMetadata::new(
        "report-001".to_string(),
        "admin".to_string(),
        "1.0.0".to_string(),
    );

    assert_eq!(metadata.report_id, "report-001");
    assert_eq!(metadata.generated_by, "admin");
    assert_eq!(metadata.standards_version, "1.0.0");
    assert!(!metadata.is_locked);
}

#[test]
fn test_report_metadata_calculate_content_hash() {
    let mut metadata = ImmutableReportMetadata::new(
        "report-001".to_string(),
        "admin".to_string(),
        "1.0.0".to_string(),
    );

    let result = metadata.calculate_content_hash("test content");
    assert!(result.is_ok());
    assert!(!metadata.content_hash.is_empty());
    assert_eq!(metadata.content_hash.len(), 64);
}

#[test]
fn test_report_metadata_lock() {
    let mut metadata = ImmutableReportMetadata::new(
        "report-001".to_string(),
        "admin".to_string(),
        "1.0.0".to_string(),
    );

    metadata.calculate_content_hash("test").unwrap();
    metadata.calculate_metadata_hash().unwrap();
    assert!(metadata.lock().is_ok());
    assert!(metadata.is_locked);
}

#[test]
fn test_report_metadata_verify_integrity() {
    let mut metadata = ImmutableReportMetadata::new(
        "report-001".to_string(),
        "admin".to_string(),
        "1.0.0".to_string(),
    );

    metadata.calculate_content_hash("test").unwrap();
    metadata.calculate_metadata_hash().unwrap();
    metadata.lock().unwrap();

    let result = metadata.verify_integrity();
    assert!(result.is_ok());
    assert!(result.unwrap());
}

#[test]
fn test_report_metadata_manager_prepare() {
    let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());

    let result = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string());

    assert!(result.is_ok());
    let metadata = result.unwrap();
    assert!(metadata.is_locked);
    assert!(!metadata.content_hash.is_empty());
    assert!(!metadata.metadata_hash.is_empty());
}

#[test]
fn test_report_metadata_manager_verify() {
    let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());
    let metadata = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string())
        .unwrap();

    let result = ReportMetadataManager::verify_metadata(&metadata);
    assert!(result.is_ok());
    assert!(result.unwrap());
}

#[test]
fn test_report_metadata_manager_get_summary() {
    let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());
    let metadata = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string())
        .unwrap();

    let summary = ReportMetadataManager::get_summary(&metadata);

    assert_eq!(summary.report_id, "report-001");
    assert_eq!(summary.generated_by, "admin");
    assert!(summary.is_locked);
}
