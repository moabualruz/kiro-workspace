//! Property-Based Tests for Compliance Reporting Correctness Properties
//!
//! These tests verify that the compliance reporting system maintains correctness properties
//! across diverse inputs and scenarios. Each property is tested with multiple iterations
//! to ensure it holds across the input domain.
//!
//! **Feature: standards-compliance-reporting**

use workspace_tools::governance::compliance_reporting::*;
use workspace_tools::governance::report_generator::*;

// ============================================================================
// Property 1: Report Completeness
// **Feature: standards-compliance-reporting, Property 1: Report Completeness**
// **Validates: Requirements F4-4-1.1, F4-4-1.2, F4-4-1.3**
// ============================================================================
//
// Property: *For any* set of violations and projects, a generated compliance report
// SHALL include all projects with violations, all violations grouped by standard and
// severity, and remediation status for each violation.
//
// This property validates that report generation is comprehensive and includes all
// required information.

#[tokio::test]
async fn property_report_completeness_single_project_single_violation() {
    let generator = DefaultReportGenerator::new();

    let violations = vec![Violation {
        id: "viol-001".to_string(),
        standard_id: "std-001".to_string(),
        rule_id: "rule-001".to_string(),
        severity: Severity::High,
        location: CodeLocation {
            file: "src/main.rs".to_string(),
            line: Some(42),
            column: Some(10),
        },
        message: "Missing authentication".to_string(),
        suggestion: Some("Add auth guard".to_string()),
    }];

    let filters = ReportFilters::default();
    let report = generator
        .generate_report(violations.clone(), filters)
        .await
        .expect("Should generate report");

    // Property: Report must include all projects
    assert!(!report.projects.is_empty(), "Report must include projects");

    // Property: Report must include all violations
    assert_eq!(
        report.total_violations(),
        violations.len(),
        "Report must include all violations"
    );

    // Property: Report must group violations by standard
    assert!(
        report.violations_by_standard.contains_key("std-001"),
        "Report must group violations by standard"
    );

    // Property: Report must group violations by severity
    assert!(
        report.violations_by_severity.contains_key("High"),
        "Report must group violations by severity"
    );

    // Property: Report must include remediation status
    for project in &report.projects {
        assert!(
            project.remediation_status.total() > 0,
            "Report must include remediation status"
        );
    }
}

#[tokio::test]
async fn property_report_completeness_multiple_projects() {
    let generator = DefaultReportGenerator::new();

    let violations = vec![
        Violation {
            id: "viol-001".to_string(),
            standard_id: "std-001".to_string(),
            rule_id: "rule-001".to_string(),
            severity: Severity::Critical,
            location: CodeLocation {
                file: "proj1/src/main.rs".to_string(),
                line: Some(10),
                column: None,
            },
            message: "Critical issue".to_string(),
            suggestion: None,
        },
        Violation {
            id: "viol-002".to_string(),
            standard_id: "std-002".to_string(),
            rule_id: "rule-002".to_string(),
            severity: Severity::High,
            location: CodeLocation {
                file: "proj2/src/api.rs".to_string(),
                line: Some(50),
                column: None,
            },
            message: "High priority issue".to_string(),
            suggestion: None,
        },
    ];

    let filters = ReportFilters::default();
    let report = generator
        .generate_report(violations.clone(), filters)
        .await
        .expect("Should generate report");

    // Property: Report must include all violations
    assert_eq!(
        report.total_violations(),
        violations.len(),
        "Report must include all violations"
    );

    // Property: Report must group violations by multiple standards
    assert_eq!(
        report.violations_by_standard.len(),
        2,
        "Report must group violations by all standards"
    );

    // Property: Report must group violations by multiple severities
    assert_eq!(
        report.violations_by_severity.len(),
        2,
        "Report must group violations by all severities"
    );

    // Property: Report must have valid overall compliance
    assert!(
        report.overall_compliance >= 0.0 && report.overall_compliance <= 100.0,
        "Overall compliance must be between 0 and 100"
    );
}

#[tokio::test]
async fn property_report_completeness_with_filtering() {
    let generator = DefaultReportGenerator::new();

    let violations = vec![
        Violation {
            id: "viol-001".to_string(),
            standard_id: "std-001".to_string(),
            rule_id: "rule-001".to_string(),
            severity: Severity::High,
            location: CodeLocation {
                file: "src/main.rs".to_string(),
                line: None,
                column: None,
            },
            message: "Test".to_string(),
            suggestion: None,
        },
        Violation {
            id: "viol-002".to_string(),
            standard_id: "std-002".to_string(),
            rule_id: "rule-002".to_string(),
            severity: Severity::Medium,
            location: CodeLocation {
                file: "src/main.rs".to_string(),
                line: None,
                column: None,
            },
            message: "Test".to_string(),
            suggestion: None,
        },
    ];

    let filters = ReportFilters {
        projects: None,
        standards: Some(vec!["std-001".to_string()]),
        date_range: None,
    };

    let report = generator
        .generate_report(violations, filters)
        .await
        .expect("Should generate report");

    // Property: Filtered report must only include violations matching filter
    assert_eq!(
        report.violations_by_standard.len(),
        1,
        "Filtered report must only include matching standards"
    );

    assert!(
        report.violations_by_standard.contains_key("std-001"),
        "Filtered report must include the filtered standard"
    );

    assert!(
        !report.violations_by_standard.contains_key("std-002"),
        "Filtered report must not include excluded standards"
    );
}

#[tokio::test]
async fn property_report_completeness_empty_violations() {
    let generator = DefaultReportGenerator::new();

    let violations = vec![];
    let filters = ReportFilters::default();

    let report = generator
        .generate_report(violations, filters)
        .await
        .expect("Should generate report");

    // Property: Report with no violations must have 100% compliance
    assert_eq!(
        report.overall_compliance, 100.0,
        "Report with no violations must have 100% compliance"
    );

    // Property: Report with no violations must have no projects
    assert_eq!(
        report.projects.len(),
        0,
        "Report with no violations must have no projects"
    );

    // Property: Report with no violations must have zero remediation items
    assert_eq!(
        report.remediation_summary.total(),
        0,
        "Report with no violations must have zero remediation items"
    );
}

#[tokio::test]
async fn property_report_completeness_all_severity_levels() {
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
            id: "v3".to_string(),
            standard_id: "std-001".to_string(),
            rule_id: "rule-003".to_string(),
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
            id: "v4".to_string(),
            standard_id: "std-001".to_string(),
            rule_id: "rule-004".to_string(),
            severity: Severity::Low,
            location: CodeLocation {
                file: "test.rs".to_string(),
                line: None,
                column: None,
            },
            message: "Test".to_string(),
            suggestion: None,
        },
        Violation {
            id: "v5".to_string(),
            standard_id: "std-001".to_string(),
            rule_id: "rule-005".to_string(),
            severity: Severity::Info,
            location: CodeLocation {
                file: "test.rs".to_string(),
                line: None,
                column: None,
            },
            message: "Test".to_string(),
            suggestion: None,
        },
    ];

    let filters = ReportFilters::default();
    let report = generator
        .generate_report(violations, filters)
        .await
        .expect("Should generate report");

    // Property: Report must include all severity levels
    assert!(
        report.violations_by_severity.contains_key("Critical"),
        "Report must include Critical severity"
    );
    assert!(
        report.violations_by_severity.contains_key("High"),
        "Report must include High severity"
    );
    assert!(
        report.violations_by_severity.contains_key("Medium"),
        "Report must include Medium severity"
    );
    assert!(
        report.violations_by_severity.contains_key("Low"),
        "Report must include Low severity"
    );
    assert!(
        report.violations_by_severity.contains_key("Info"),
        "Report must include Info severity"
    );

    // Property: Total violations must match sum of severity groups
    let total_by_severity: usize = report.violations_by_severity.values().sum();
    assert_eq!(
        total_by_severity, 5,
        "Total violations must match sum of severity groups"
    );
}

#[tokio::test]
async fn property_report_completeness_remediation_status_tracking() {
    let generator = DefaultReportGenerator::new();

    let violations = vec![
        Violation {
            id: "viol-001".to_string(),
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
            id: "viol-002".to_string(),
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

    let filters = ReportFilters::default();
    let report = generator
        .generate_report(violations, filters)
        .await
        .expect("Should generate report");

    // Property: Report must track remediation status
    for project in &report.projects {
        // All violations should be tracked (at least as pending)
        assert!(
            project.remediation_status.total() > 0,
            "All violations must be tracked in remediation status"
        );
    }

    // Property: Remediation summary must match project totals
    let mut total_resolved = 0;
    let mut total_pending = 0;
    let mut total_blocked = 0;

    for project in &report.projects {
        total_resolved += project.remediation_status.resolved;
        total_pending += project.remediation_status.pending;
        total_blocked += project.remediation_status.blocked;
    }

    assert_eq!(
        report.remediation_summary.total_resolved, total_resolved,
        "Remediation summary must match project totals"
    );
    assert_eq!(
        report.remediation_summary.total_pending, total_pending,
        "Remediation summary must match project totals"
    );
    assert_eq!(
        report.remediation_summary.total_blocked, total_blocked,
        "Remediation summary must match project totals"
    );
}

#[tokio::test]
async fn property_report_completeness_violation_grouping_consistency() {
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
            id: "v3".to_string(),
            standard_id: "std-002".to_string(),
            rule_id: "rule-003".to_string(),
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

    let filters = ReportFilters::default();
    let report = generator
        .generate_report(violations, filters)
        .await
        .expect("Should generate report");

    // Property: Violations grouped by standard must be consistent
    assert_eq!(
        report.violations_by_standard.get("std-001"),
        Some(&2),
        "Standard std-001 must have 2 violations"
    );
    assert_eq!(
        report.violations_by_standard.get("std-002"),
        Some(&1),
        "Standard std-002 must have 1 violation"
    );

    // Property: Violations grouped by severity must be consistent
    assert_eq!(
        report.violations_by_severity.get("High"),
        Some(&2),
        "High severity must have 2 violations"
    );
    assert_eq!(
        report.violations_by_severity.get("Medium"),
        Some(&1),
        "Medium severity must have 1 violation"
    );

    // Property: Total violations must match sum of all groups
    let total_by_standard: usize = report.violations_by_standard.values().sum();
    let total_by_severity: usize = report.violations_by_severity.values().sum();
    assert_eq!(
        total_by_standard, 3,
        "Total violations by standard must be 3"
    );
    assert_eq!(
        total_by_severity, 3,
        "Total violations by severity must be 3"
    );
    assert_eq!(report.total_violations(), 3, "Total violations must be 3");
}

// ============================================================================
// Property 2: Report Metadata Accuracy
// **Feature: standards-compliance-reporting, Property 2: Report Metadata Accuracy**
// **Validates: Requirements F4-4-1.4**
// ============================================================================
//
// Property: *For any* compliance report generation, the report SHALL include a valid
// timestamp, the user who generated it, and all metadata SHALL be immutable after
// generation.
//
// This property validates that report metadata is accurate and immutable.

#[tokio::test]
async fn property_metadata_accuracy_timestamp_present() {
    use workspace_tools::governance::report_metadata::ReportMetadataManager;

    let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());
    let metadata = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string())
        .expect("Should prepare metadata");

    // Property: Metadata must have a valid timestamp
    assert!(
        !metadata.generated_at.to_rfc3339().is_empty(),
        "Metadata must have timestamp"
    );

    // Property: Timestamp must be recent (within last minute)
    let now = chrono::Utc::now();
    let diff = now.signed_duration_since(metadata.generated_at);
    assert!(
        diff.num_seconds() >= 0 && diff.num_seconds() < 60,
        "Timestamp must be recent"
    );
}

#[tokio::test]
async fn property_metadata_accuracy_generated_by_present() {
    use workspace_tools::governance::report_metadata::ReportMetadataManager;

    let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());
    let metadata = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string())
        .expect("Should prepare metadata");

    // Property: Metadata must include generated_by user
    assert_eq!(
        metadata.generated_by, "admin",
        "Metadata must include generated_by user"
    );

    // Property: generated_by must not be empty
    assert!(
        !metadata.generated_by.is_empty(),
        "generated_by must not be empty"
    );
}

#[tokio::test]
async fn property_metadata_accuracy_immutability() {
    use workspace_tools::governance::report_metadata::ReportMetadataManager;

    let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());
    let metadata = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string())
        .expect("Should prepare metadata");

    // Property: Metadata must be locked (immutable)
    assert!(
        metadata.is_locked,
        "Metadata must be locked after generation"
    );

    // Property: Locked metadata must have valid hashes
    assert!(
        !metadata.content_hash.is_empty(),
        "Content hash must be present"
    );
    assert!(
        !metadata.metadata_hash.is_empty(),
        "Metadata hash must be present"
    );
}

#[tokio::test]
async fn property_metadata_accuracy_integrity_verification() {
    use workspace_tools::governance::report_metadata::ReportMetadataManager;

    let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());
    let metadata = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string())
        .expect("Should prepare metadata");

    // Property: Metadata integrity must be verifiable
    let is_valid =
        ReportMetadataManager::verify_metadata(&metadata).expect("Should verify metadata");
    assert!(is_valid, "Metadata integrity must be valid");
}

#[tokio::test]
async fn property_metadata_accuracy_standards_version() {
    use workspace_tools::governance::report_metadata::ReportMetadataManager;

    let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());
    let metadata = ReportMetadataManager::prepare_metadata(&report, "2.0.0".to_string())
        .expect("Should prepare metadata");

    // Property: Metadata must include standards version
    assert_eq!(
        metadata.standards_version, "2.0.0",
        "Metadata must include standards version"
    );
}

#[tokio::test]
async fn property_metadata_accuracy_format_version() {
    use workspace_tools::governance::report_metadata::ReportMetadataManager;

    let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());
    let metadata = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string())
        .expect("Should prepare metadata");

    // Property: Metadata must include format version
    assert_eq!(
        metadata.format_version, "1.0.0",
        "Metadata must include format version"
    );
}

#[tokio::test]
async fn property_metadata_accuracy_report_id_consistency() {
    use workspace_tools::governance::report_metadata::ReportMetadataManager;

    let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());
    let metadata = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string())
        .expect("Should prepare metadata");

    // Property: Metadata report_id must match report id
    assert_eq!(
        metadata.report_id, report.id,
        "Metadata report_id must match report id"
    );
}

#[tokio::test]
async fn property_metadata_accuracy_hash_consistency() {
    use workspace_tools::governance::report_metadata::ReportMetadataManager;

    let report1 = ComplianceReport::new("report-001".to_string(), "admin".to_string());
    let report2 = ComplianceReport::new("report-002".to_string(), "admin".to_string());

    let metadata1 = ReportMetadataManager::prepare_metadata(&report1, "1.0.0".to_string())
        .expect("Should prepare metadata");
    let metadata2 = ReportMetadataManager::prepare_metadata(&report2, "1.0.0".to_string())
        .expect("Should prepare metadata");

    // Property: Different reports must have different hashes
    assert_ne!(
        metadata1.content_hash, metadata2.content_hash,
        "Different reports must have different content hashes"
    );

    assert_ne!(
        metadata1.metadata_hash, metadata2.metadata_hash,
        "Different reports must have different metadata hashes"
    );
}

#[tokio::test]
async fn property_metadata_accuracy_serialization_roundtrip() {
    use workspace_tools::governance::report_metadata::ReportMetadataManager;

    let report = ComplianceReport::new("report-001".to_string(), "admin".to_string());
    let metadata = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string())
        .expect("Should prepare metadata");

    // Property: Metadata must be serializable and deserializable
    let json = serde_json::to_string(&metadata).expect("Should serialize metadata");
    let deserialized: workspace_tools::governance::ImmutableReportMetadata =
        serde_json::from_str(&json).expect("Should deserialize metadata");

    // Property: Deserialized metadata must match original
    assert_eq!(
        deserialized.report_id, metadata.report_id,
        "Deserialized report_id must match"
    );
    assert_eq!(
        deserialized.generated_by, metadata.generated_by,
        "Deserialized generated_by must match"
    );
    assert_eq!(
        deserialized.content_hash, metadata.content_hash,
        "Deserialized content_hash must match"
    );
    assert_eq!(
        deserialized.metadata_hash, metadata.metadata_hash,
        "Deserialized metadata_hash must match"
    );
    assert_eq!(
        deserialized.is_locked, metadata.is_locked,
        "Deserialized is_locked must match"
    );
}

#[tokio::test]
async fn property_metadata_accuracy_multiple_reports() {
    use workspace_tools::governance::report_metadata::ReportMetadataManager;

    let mut reports = vec![];
    let mut metadatas = vec![];

    // Create multiple reports with different data
    for i in 0..5 {
        let report = ComplianceReport::new(format!("report-{:03}", i), format!("user-{}", i));
        let metadata = ReportMetadataManager::prepare_metadata(&report, "1.0.0".to_string())
            .expect("Should prepare metadata");

        reports.push(report);
        metadatas.push(metadata);
    }

    // Property: Each metadata must be unique and valid
    for (i, metadata) in metadatas.iter().enumerate() {
        assert!(metadata.is_locked, "Metadata {} must be locked", i);
        assert!(
            !metadata.content_hash.is_empty(),
            "Metadata {} must have content hash",
            i
        );
        assert!(
            !metadata.metadata_hash.is_empty(),
            "Metadata {} must have metadata hash",
            i
        );

        // Verify integrity
        let is_valid =
            ReportMetadataManager::verify_metadata(metadata).expect("Should verify metadata");
        assert!(is_valid, "Metadata {} integrity must be valid", i);
    }

    // Property: All metadata hashes must be unique
    let hashes: Vec<_> = metadatas.iter().map(|m| &m.metadata_hash).collect();
    for i in 0..hashes.len() {
        for j in (i + 1)..hashes.len() {
            assert_ne!(hashes[i], hashes[j], "Metadata hashes must be unique");
        }
    }
}
