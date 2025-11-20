//! Unit Tests for Export Engine Components
//!
//! These tests verify the core functionality of export engine components
//! including CSV generation, JSON generation, PDF generation, and filtering.
//!
//! **Feature: standards-compliance-reporting**

use workspace_tools::governance::compliance_reporting::*;
use workspace_tools::governance::export_engine::*;

// ============================================================================
// Unit Tests: CSV Export
// ============================================================================

#[tokio::test]
async fn test_export_csv_empty_report() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::CSV, filters)
        .await;

    assert!(result.is_ok());
    let csv = result.unwrap();
    assert!(csv.contains("Project ID,Project Name"));
    assert!(csv.contains("Compliance Report Export"));
}

#[tokio::test]
async fn test_export_csv_with_projects() {
    let engine = DefaultExportEngine::new();
    let mut report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

    let project = ProjectCompliance {
        project_id: "proj-1".to_string(),
        project_name: "Test Project".to_string(),
        compliance_percentage: 75.5,
        violation_count: 5,
        violations_by_severity: std::collections::HashMap::new(),
        violations_by_standard: std::collections::HashMap::new(),
        remediation_status: RemediationStatus {
            resolved: 2,
            pending: 2,
            blocked: 1,
        },
        last_updated: chrono::Utc::now(),
    };

    report.projects.push(project);

    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::CSV, filters)
        .await;

    assert!(result.is_ok());
    let csv = result.unwrap();
    assert!(csv.contains("proj-1"));
    assert!(csv.contains("Test Project"));
    assert!(csv.contains("75.50"));
}

#[tokio::test]
async fn test_export_csv_escaping() {
    let engine = DefaultExportEngine::new();
    let mut report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

    let project = ProjectCompliance {
        project_id: "proj-1".to_string(),
        project_name: "Project, with, commas".to_string(),
        compliance_percentage: 50.0,
        violation_count: 0,
        violations_by_severity: std::collections::HashMap::new(),
        violations_by_standard: std::collections::HashMap::new(),
        remediation_status: RemediationStatus::new(),
        last_updated: chrono::Utc::now(),
    };

    report.projects.push(project);

    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::CSV, filters)
        .await;

    assert!(result.is_ok());
    let csv = result.unwrap();
    // CSV should escape the project name with quotes
    assert!(csv.contains("\"Project, with, commas\""));
}

// ============================================================================
// Unit Tests: JSON Export
// ============================================================================

#[tokio::test]
async fn test_export_json_empty_report() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::JSON, filters)
        .await;

    assert!(result.is_ok());
    let json_str = result.unwrap();

    let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();
    assert!(json_obj.get("metadata").is_some());
    assert!(json_obj.get("projects").is_some());
    assert!(json_obj.get("violations_by_standard").is_some());
    assert!(json_obj.get("violations_by_severity").is_some());
}

#[tokio::test]
async fn test_export_json_with_projects() {
    let engine = DefaultExportEngine::new();
    let mut report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

    let project = ProjectCompliance {
        project_id: "proj-1".to_string(),
        project_name: "Test Project".to_string(),
        compliance_percentage: 75.5,
        violation_count: 5,
        violations_by_severity: std::collections::HashMap::new(),
        violations_by_standard: std::collections::HashMap::new(),
        remediation_status: RemediationStatus {
            resolved: 2,
            pending: 2,
            blocked: 1,
        },
        last_updated: chrono::Utc::now(),
    };

    report.projects.push(project);

    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::JSON, filters)
        .await;

    assert!(result.is_ok());
    let json_str = result.unwrap();

    let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();
    let projects = json_obj.get("projects").unwrap().as_array().unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].get("project_id").unwrap().as_str().unwrap(), "proj-1");
}

#[tokio::test]
async fn test_export_json_metadata() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin@example.com".to_string());
    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::JSON, filters)
        .await;

    assert!(result.is_ok());
    let json_str = result.unwrap();

    let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();
    let metadata = json_obj.get("metadata").unwrap();

    assert!(metadata.get("timestamp").is_some());
    assert_eq!(
        metadata.get("generated_by").unwrap().as_str().unwrap(),
        "admin@example.com"
    );
    assert!(metadata.get("overall_compliance").is_some());
}

// ============================================================================
// Unit Tests: PDF Export
// ============================================================================

#[tokio::test]
async fn test_export_pdf_empty_report() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::PDF, filters)
        .await;

    assert!(result.is_ok());
    let pdf = result.unwrap();
    assert!(pdf.contains("COMPLIANCE REPORT"));
    assert!(pdf.contains("REPORT METADATA"));
    assert!(pdf.contains("COMPLIANCE SUMMARY"));
}

#[tokio::test]
async fn test_export_pdf_with_projects() {
    let engine = DefaultExportEngine::new();
    let mut report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

    let project = ProjectCompliance {
        project_id: "proj-1".to_string(),
        project_name: "Test Project".to_string(),
        compliance_percentage: 75.5,
        violation_count: 5,
        violations_by_severity: std::collections::HashMap::new(),
        violations_by_standard: std::collections::HashMap::new(),
        remediation_status: RemediationStatus {
            resolved: 2,
            pending: 2,
            blocked: 1,
        },
        last_updated: chrono::Utc::now(),
    };

    report.projects.push(project);

    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::PDF, filters)
        .await;

    assert!(result.is_ok());
    let pdf = result.unwrap();
    assert!(pdf.contains("Test Project"));
    assert!(pdf.contains("75.50"));
    assert!(pdf.contains("PROJECT COMPLIANCE DETAILS"));
}

#[tokio::test]
async fn test_export_pdf_structure() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::PDF, filters)
        .await;

    assert!(result.is_ok());
    let pdf = result.unwrap();

    // Check for all expected sections
    assert!(pdf.contains("REPORT METADATA"));
    assert!(pdf.contains("COMPLIANCE SUMMARY"));
    assert!(pdf.contains("PROJECT COMPLIANCE DETAILS"));
    assert!(pdf.contains("VIOLATIONS BY STANDARD"));
    assert!(pdf.contains("VIOLATIONS BY SEVERITY"));
    assert!(pdf.contains("End of Report"));
}

// ============================================================================
// Unit Tests: Filtering
// ============================================================================

#[tokio::test]
async fn test_export_filtering_by_project_csv() {
    let engine = DefaultExportEngine::new();
    let mut report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

    // Add multiple projects
    for i in 1..=3 {
        let project = ProjectCompliance {
            project_id: format!("proj-{}", i),
            project_name: format!("Project {}", i),
            compliance_percentage: 50.0,
            violation_count: 0,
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
        .export_report(&report, ExportFormat::CSV, filters)
        .await;

    assert!(result.is_ok());
    let csv = result.unwrap();

    // Should include proj-1
    assert!(csv.contains("proj-1"));

    // Should not include other projects
    assert!(!csv.contains("proj-2"));
    assert!(!csv.contains("proj-3"));
}

#[tokio::test]
async fn test_export_filtering_by_project_json() {
    let engine = DefaultExportEngine::new();
    let mut report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

    // Add multiple projects
    for i in 1..=3 {
        let project = ProjectCompliance {
            project_id: format!("proj-{}", i),
            project_name: format!("Project {}", i),
            compliance_percentage: 50.0,
            violation_count: 0,
            violations_by_severity: std::collections::HashMap::new(),
            violations_by_standard: std::collections::HashMap::new(),
            remediation_status: RemediationStatus::new(),
            last_updated: chrono::Utc::now(),
        };
        report.projects.push(project);
    }

    // Filter to only include proj-2
    let filters = ExportFilters {
        projects: Some(vec!["proj-2".to_string()]),
        standards: None,
        date_range: None,
    };

    let result = engine
        .export_report(&report, ExportFormat::JSON, filters)
        .await;

    assert!(result.is_ok());
    let json_str = result.unwrap();
    let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();

    let projects = json_obj.get("projects").unwrap().as_array().unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].get("project_id").unwrap().as_str().unwrap(), "proj-2");
}

// ============================================================================
// Unit Tests: Audit Trail Inclusion
// ============================================================================

#[tokio::test]
async fn test_export_with_audit_trail_csv() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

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
    ];

    let filters = ExportFilters::default();

    let result = engine
        .export_report_with_audit(&report, ExportFormat::CSV, filters, audit_events)
        .await;

    assert!(result.is_ok());
    let csv = result.unwrap();

    // Should include audit trail section
    assert!(csv.contains("# Audit Trail"));
    assert!(csv.contains("event-1"));
    assert!(csv.contains("user1"));
}

#[tokio::test]
async fn test_export_with_audit_trail_json() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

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
    ];

    let filters = ExportFilters::default();

    let result = engine
        .export_report_with_audit(&report, ExportFormat::JSON, filters, audit_events)
        .await;

    assert!(result.is_ok());
    let json_str = result.unwrap();
    let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();

    // Should include audit_trail field
    assert!(json_obj.get("audit_trail").is_some());
    let audit_trail = json_obj.get("audit_trail").unwrap().as_array().unwrap();
    assert_eq!(audit_trail.len(), 1);
}

#[tokio::test]
async fn test_export_with_audit_trail_pdf() {
    let engine = DefaultExportEngine::new();
    let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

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
    ];

    let filters = ExportFilters::default();

    let result = engine
        .export_report_with_audit(&report, ExportFormat::PDF, filters, audit_events)
        .await;

    assert!(result.is_ok());
    let pdf = result.unwrap();

    // Should include audit trail section
    assert!(pdf.contains("AUDIT TRAIL"));
    assert!(pdf.contains("event-1"));
    assert!(pdf.contains("user1"));
}

// ============================================================================
// Unit Tests: Parsing and Round-Trip
// ============================================================================

#[tokio::test]
async fn test_export_json_parsing() {
    let engine = DefaultExportEngine::new();
    let mut report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

    let project = ProjectCompliance {
        project_id: "proj-1".to_string(),
        project_name: "Test Project".to_string(),
        compliance_percentage: 75.5,
        violation_count: 5,
        violations_by_severity: std::collections::HashMap::new(),
        violations_by_standard: std::collections::HashMap::new(),
        remediation_status: RemediationStatus {
            resolved: 2,
            pending: 2,
            blocked: 1,
        },
        last_updated: chrono::Utc::now(),
    };

    report.projects.push(project);

    let filters = ExportFilters::default();

    let result = engine
        .export_report(&report, ExportFormat::JSON, filters)
        .await;

    assert!(result.is_ok());
    let json_str = result.unwrap();

    // Should be valid JSON
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&json_str);
    assert!(parsed.is_ok());
}
