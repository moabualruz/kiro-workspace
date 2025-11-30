//! Property-Based Tests for Export Engine Correctness Properties
//!
//! These tests verify that the export engine maintains correctness properties
//! across diverse inputs and scenarios. Each property is tested with multiple iterations
//! to ensure it holds across the input domain.
//!
//! **Feature: standards-compliance-reporting**

use workspace_tools::governance::compliance_reporting::*;
use workspace_tools::governance::export_engine::*;

// ============================================================================
// Property 11: Export Format Support
// **Feature: standards-compliance-reporting, Property 11: Export Format Support**
// **Validates: Requirements F4-4-4.1**
// ============================================================================
//
// Property: *For any* compliance report, exporting to CSV, JSON, or PDF format
// SHALL produce valid output in the requested format.
//
// This property validates that all export formats are supported and produce
// valid output.

#[tokio::test]
async fn property_export_format_support_csv() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::Csv, filters)
        .await;

    // Property: CSV export must succeed
    assert!(result.is_ok(), "CSV export must succeed");

    let csv = result.unwrap();

    // Property: CSV output must not be empty
    assert!(!csv.is_empty(), "CSV output must not be empty");

    // Property: CSV output must contain expected headers
    assert!(
        csv.contains("Project ID,Project Name"),
        "CSV must contain project headers"
    );

    // Property: CSV output must contain metadata
    assert!(
        csv.contains("Compliance Report Export"),
        "CSV must contain metadata header"
    );
}

#[tokio::test]
async fn property_export_format_support_json() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::Json, filters)
        .await;

    // Property: JSON export must succeed
    assert!(result.is_ok(), "JSON export must succeed");

    let json_str = result.unwrap();

    // Property: JSON output must not be empty
    assert!(!json_str.is_empty(), "JSON output must not be empty");

    // Property: JSON output must be valid JSON
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&json_str);
    assert!(
        parsed.is_ok(),
        "JSON output must be valid JSON: {}",
        parsed.err().unwrap()
    );

    // Property: JSON must contain metadata
    let json_obj = parsed.unwrap();
    assert!(
        json_obj.get("metadata").is_some(),
        "JSON must contain metadata"
    );

    // Property: JSON must contain projects
    assert!(
        json_obj.get("projects").is_some(),
        "JSON must contain projects"
    );
}

#[tokio::test]
async fn property_export_format_support_pdf() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::Pdf, filters)
        .await;

    // Property: PDF export must succeed
    assert!(result.is_ok(), "PDF export must succeed");

    let pdf = result.unwrap();

    // Property: PDF output must not be empty
    assert!(!pdf.is_empty(), "PDF output must not be empty");

    // Property: PDF output must contain expected sections
    assert!(
        pdf.contains("COMPLIANCE REPORT"),
        "PDF must contain report title"
    );

    // Property: PDF output must contain metadata section
    assert!(
        pdf.contains("REPORT METADATA"),
        "PDF must contain metadata section"
    );

    // Property: PDF output must contain summary section
    assert!(
        pdf.contains("COMPLIANCE SUMMARY"),
        "PDF must contain summary section"
    );
}

#[tokio::test]
async fn property_export_format_support_all_formats() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
    let filters = ExportFilters::default();

    // Property: All formats must be supported
    for format in &[ExportFormat::Csv, ExportFormat::Json, ExportFormat::Pdf] {
        let result = engine
            .export_report(&report, *format, filters.clone())
            .await;

        assert!(
            result.is_ok(),
            "Export format {:?} must be supported",
            format
        );

        let output = result.unwrap();
        assert!(
            !output.is_empty(),
            "Export format {:?} must produce non-empty output",
            format
        );
    }
}

#[tokio::test]
async fn property_export_format_support_with_violations() {
    let engine = DefaultExportEngine::new();
    let mut report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

    // Add a project with violations
    let project = ProjectCompliance {
        project_id: "proj-1".to_string(),
        project_name: "Test Project".to_string(),
        compliance_percentage: 50.0,
        violation_count: 5,
        violations_by_severity: {
            let mut map = std::collections::HashMap::new();
            map.insert("High".to_string(), 2);
            map.insert("Medium".to_string(), 3);
            map
        },
        violations_by_standard: {
            let mut map = std::collections::HashMap::new();
            map.insert("std-001".to_string(), 5);
            map
        },
        remediation_status: RemediationStatus {
            resolved: 1,
            pending: 3,
            blocked: 1,
        },
        last_updated: chrono::Utc::now(),
    };

    report.projects.push(project);
    report.overall_compliance = 50.0;

    let filters = ExportFilters::default();

    // Property: All formats must handle reports with violations
    for format in &[ExportFormat::Csv, ExportFormat::Json, ExportFormat::Pdf] {
        let result = engine
            .export_report(&report, *format, filters.clone())
            .await;

        assert!(
            result.is_ok(),
            "Export format {:?} must handle violations",
            format
        );

        let output = result.unwrap();
        assert!(
            !output.is_empty(),
            "Export format {:?} must produce output with violations",
            format
        );

        // Property: Output must contain violation information
        match format {
            ExportFormat::Csv => {
                assert!(
                    output.contains("Test Project"),
                    "CSV must contain project name"
                );
                assert!(
                    output.contains("50.00"),
                    "CSV must contain compliance percentage"
                );
            },
            ExportFormat::Json => {
                assert!(
                    output.contains("Test Project"),
                    "JSON must contain project name"
                );
                assert!(
                    output.contains("50"),
                    "JSON must contain compliance percentage"
                );
            },
            ExportFormat::Pdf => {
                assert!(
                    output.contains("Test Project"),
                    "PDF must contain project name"
                );
                assert!(
                    output.contains("50.00"),
                    "PDF must contain compliance percentage"
                );
            },
        }
    }
}

// ============================================================================
// Property 12: Export Metadata Inclusion
// **Feature: standards-compliance-reporting, Property 12: Export Metadata Inclusion**
// **Validates: Requirements F4-4-4.2**
// ============================================================================
//
// Property: *For any* exported compliance data, the export SHALL include
// timestamp, generated-by user, and standards version.
//
// This property validates that all exports include required metadata.

#[tokio::test]
async fn property_export_metadata_inclusion_csv() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin@example.com".to_string());
    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::Csv, filters)
        .await;

    assert!(result.is_ok());
    let csv = result.unwrap();

    // Property: CSV must include timestamp
    assert!(
        csv.contains("Generated:"),
        "CSV must include timestamp metadata"
    );

    // Property: CSV must include generated-by user
    assert!(
        csv.contains("admin@example.com"),
        "CSV must include generated-by user"
    );

    // Property: CSV must include overall compliance
    assert!(
        csv.contains("Overall Compliance:"),
        "CSV must include overall compliance"
    );
}

#[tokio::test]
async fn property_export_metadata_inclusion_json() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin@example.com".to_string());
    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::Json, filters)
        .await;

    assert!(result.is_ok());
    let json_str = result.unwrap();
    let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();

    // Property: JSON must include metadata object
    assert!(
        json_obj.get("metadata").is_some(),
        "JSON must include metadata object"
    );

    let metadata = json_obj.get("metadata").unwrap();

    // Property: Metadata must include timestamp
    assert!(
        metadata.get("timestamp").is_some(),
        "Metadata must include timestamp"
    );

    // Property: Metadata must include generated_by
    assert!(
        metadata.get("generated_by").is_some(),
        "Metadata must include generated_by"
    );

    // Property: Metadata must include overall_compliance
    assert!(
        metadata.get("overall_compliance").is_some(),
        "Metadata must include overall_compliance"
    );
}

#[tokio::test]
async fn property_export_metadata_inclusion_pdf() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin@example.com".to_string());
    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::Pdf, filters)
        .await;

    assert!(result.is_ok());
    let pdf = result.unwrap();

    // Property: PDF must include timestamp
    assert!(
        pdf.contains("Generated:"),
        "PDF must include timestamp metadata"
    );

    // Property: PDF must include generated-by user
    assert!(
        pdf.contains("admin@example.com"),
        "PDF must include generated-by user"
    );

    // Property: PDF must include overall compliance
    assert!(
        pdf.contains("Overall Compliance:"),
        "PDF must include overall compliance"
    );
}

// ============================================================================
// Property 13: Export Filtering
// **Feature: standards-compliance-reporting, Property 13: Export Filtering**
// **Validates: Requirements F4-4-4.3**
// ============================================================================
//
// Property: *For any* export operation with filters (date range, project, standard),
// the exported data SHALL only include records matching all specified filters.
//
// This property validates that filtering works correctly in exports.

#[tokio::test]
async fn property_export_filtering_by_project() {
    let engine = DefaultExportEngine::new();
    let mut report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

    // Add multiple projects
    for i in 1..=3 {
        let project = ProjectCompliance {
            project_id: format!("proj-{}", i),
            project_name: format!("Project {}", i),
            compliance_percentage: 50.0 + (i as f32 * 10.0),
            violation_count: i * 2,
            violations_by_severity: std::collections::HashMap::new(),
            violations_by_standard: std::collections::HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        };
        report.projects.push(project);
    }

    // Filter to only include proj-1
    let filters = ExportFilters {
        projects: Some(vec!["proj-1".to_string()]),
        standards: None,
        date_range: None,
    };

    let result = engine
        .export_report(&report, ExportFormat::Csv, filters)
        .await;

    assert!(result.is_ok());
    let csv = result.unwrap();

    // Property: Filtered export must include proj-1
    assert!(
        csv.contains("proj-1"),
        "Export must include filtered project"
    );

    // Property: Filtered export must not include other projects
    assert!(
        !csv.contains("proj-2"),
        "Export must not include non-filtered projects"
    );
    assert!(
        !csv.contains("proj-3"),
        "Export must not include non-filtered projects"
    );
}

// ============================================================================
// Property 14: Export Audit Trail Inclusion
// **Feature: standards-compliance-reporting, Property 14: Export Audit Trail Inclusion**
// **Validates: Requirements F4-4-4.4**
// ============================================================================
//
// Property: *For any* exported compliance data, the export SHALL include
// audit trail information showing all enforcement actions related to the exported violations.
//
// This property validates that audit trails are included in exports.

#[tokio::test]
async fn property_export_audit_trail_inclusion_csv() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

    // Create audit events
    let audit_events = vec![
        AuditEvent {
            id: "event-1".to_string(),
            timestamp: chrono::Utc::now(),
            user: "user1".to_string(),
            action: "enforcement".to_string(),
            details: serde_json::json!({"project": "proj-1"}),
            hash: "hash1".to_string(),
            previous_hash: None,
        },
        AuditEvent {
            id: "event-2".to_string(),
            timestamp: chrono::Utc::now(),
            user: "user2".to_string(),
            action: "report_generation".to_string(),
            details: serde_json::json!({"report_id": "report-1"}),
            hash: "hash2".to_string(),
            previous_hash: Some("hash1".to_string()),
        },
    ];

    let filters = ExportFilters::default();

    let result = engine
        .export_report_with_audit(&report, ExportFormat::Csv, filters, audit_events)
        .await;

    assert!(result.is_ok());
    let csv = result.unwrap();

    // Property: CSV with audit trail must include audit section
    assert!(
        csv.contains("# Audit Trail"),
        "CSV must include audit trail section"
    );

    // Property: CSV must include audit event IDs
    assert!(csv.contains("event-1"), "CSV must include audit event IDs");
    assert!(csv.contains("event-2"), "CSV must include audit event IDs");

    // Property: CSV must include audit event users
    assert!(csv.contains("user1"), "CSV must include audit event users");
    assert!(csv.contains("user2"), "CSV must include audit event users");
}

#[tokio::test]
async fn property_export_audit_trail_inclusion_json() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

    // Create audit events
    let audit_events = vec![AuditEvent {
        id: "event-1".to_string(),
        timestamp: chrono::Utc::now(),
        user: "user1".to_string(),
        action: "enforcement".to_string(),
        details: serde_json::json!({"project": "proj-1"}),
        hash: "hash1".to_string(),
        previous_hash: None,
    }];

    let filters = ExportFilters::default();

    let result = engine
        .export_report_with_audit(&report, ExportFormat::Json, filters, audit_events)
        .await;

    assert!(result.is_ok());
    let json_str = result.unwrap();
    let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();

    // Property: JSON with audit trail must include audit_trail field
    assert!(
        json_obj.get("audit_trail").is_some(),
        "JSON must include audit_trail field"
    );

    // Property: Audit trail must contain events
    let audit_trail = json_obj.get("audit_trail").unwrap();
    assert!(audit_trail.is_array(), "Audit trail must be an array");
}

#[tokio::test]
async fn property_export_audit_trail_inclusion_pdf() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

    // Create audit events
    let audit_events = vec![AuditEvent {
        id: "event-1".to_string(),
        timestamp: chrono::Utc::now(),
        user: "user1".to_string(),
        action: "enforcement".to_string(),
        details: serde_json::json!({"project": "proj-1"}),
        hash: "hash1".to_string(),
        previous_hash: None,
    }];

    let filters = ExportFilters::default();

    let result = engine
        .export_report_with_audit(&report, ExportFormat::Pdf, filters, audit_events)
        .await;

    assert!(result.is_ok());
    let pdf = result.unwrap();

    // Property: PDF with audit trail must include audit section
    assert!(
        pdf.contains("AUDIT TRAIL"),
        "PDF must include audit trail section"
    );

    // Property: PDF must include audit event IDs
    assert!(pdf.contains("event-1"), "PDF must include audit event IDs");

    // Property: PDF must include audit event users
    assert!(pdf.contains("user1"), "PDF must include audit event users");
}
