//! Unit tests for StandardsAuditor
//!
//! These tests verify the core functionality of the audit logging system:
//! - Audit log creation and storage
//! - Querying by standard, severity, project, and date range
//! - Compliance metrics calculation
//! - Retention policy enforcement

use chrono::{Duration, Utc};
use std::path::PathBuf;
use tempfile::TempDir;
use workspace_tools::standards::{
    AuditLogEntry, CodeLocation, ComplianceMetrics, DateRange, EnforcementAction, FileBasedAuditor,
    InMemoryAuditor, RetentionPolicy, StandardViolation, StandardsAuditor, ViolationSeverity,
};

// ============================================================================
// Helper Functions
// ============================================================================

fn create_test_entry(
    standard_id: &str,
    workspace_id: &str,
    file: &str,
    correlation_id: &str,
) -> AuditLogEntry {
    AuditLogEntry::new(
        standard_id.to_string(),
        format!("Standard {}", standard_id),
        workspace_id.to_string(),
        file.to_string(),
        correlation_id.to_string(),
    )
}

fn create_test_violation(standard_id: &str, severity: ViolationSeverity) -> StandardViolation {
    StandardViolation::new(
        standard_id.to_string(),
        format!("Standard {}", standard_id),
        "rule-1".to_string(),
        severity,
        CodeLocation::new("src/main.rs".to_string(), 42, 10, "let x = 5;".to_string()),
        "Test violation".to_string(),
        "let myVar = 5;".to_string(),
    )
}

// ============================================================================
// Unit Tests: In-Memory Auditor
// ============================================================================

#[test]
fn test_in_memory_auditor_log_enforcement() {
    let mut auditor = InMemoryAuditor::new();
    let entry = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-123");

    let result = auditor.log_enforcement(entry);
    assert!(result.is_ok());
}

#[test]
fn test_in_memory_auditor_query_by_standard() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    let entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
    let entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");

    auditor.log_enforcement(entry1).unwrap();
    auditor.log_enforcement(entry2).unwrap();

    let results = auditor.query_by_standard("naming", &range).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].standard_id, "naming");
}

#[test]
fn test_in_memory_auditor_query_by_severity() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    let mut entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
    let violation1 = create_test_violation("naming", ViolationSeverity::Critical);
    entry1 = entry1.with_violations(vec![violation1]);

    let mut entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");
    let violation2 = create_test_violation("formatting", ViolationSeverity::Warning);
    entry2 = entry2.with_violations(vec![violation2]);

    auditor.log_enforcement(entry1).unwrap();
    auditor.log_enforcement(entry2).unwrap();

    let critical_results = auditor
        .query_by_severity(ViolationSeverity::Critical, &range)
        .unwrap();
    assert_eq!(critical_results.len(), 1);

    let warning_results = auditor
        .query_by_severity(ViolationSeverity::Warning, &range)
        .unwrap();
    assert_eq!(warning_results.len(), 1);
}

#[test]
fn test_in_memory_auditor_query_by_project() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    let mut entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
    entry1 = entry1.with_project("project-1".to_string());

    let mut entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");
    entry2 = entry2.with_project("project-2".to_string());

    auditor.log_enforcement(entry1).unwrap();
    auditor.log_enforcement(entry2).unwrap();

    let results = auditor.query_by_project("project-1", &range).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].project_id, Some("project-1".to_string()));
}

#[test]
fn test_in_memory_auditor_query_by_date_range() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();

    let mut entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
    entry1.timestamp = now - Duration::days(5);

    let mut entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");
    entry2.timestamp = now;

    auditor.log_enforcement(entry1).unwrap();
    auditor.log_enforcement(entry2).unwrap();

    // Query for last 2 days
    let range = DateRange::new(now - Duration::days(2), now);
    let results = auditor.query_by_date_range(&range).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].correlation_id, "corr-2");
}

#[test]
fn test_in_memory_auditor_compliance_metrics() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    let mut entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
    let violation1 = create_test_violation("naming", ViolationSeverity::Critical);
    entry1 = entry1.with_violations(vec![violation1]);
    entry1 = entry1.with_action(EnforcementAction::Blocked);

    let mut entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");
    let violation2 = create_test_violation("formatting", ViolationSeverity::Warning);
    entry2 = entry2.with_violations(vec![violation2]);
    entry2 = entry2.with_action(EnforcementAction::Warned);

    auditor.log_enforcement(entry1).unwrap();
    auditor.log_enforcement(entry2).unwrap();

    let metrics = auditor.get_compliance_metrics(&range).unwrap();
    assert_eq!(metrics.total_enforcements, 2);
    assert_eq!(metrics.total_violations, 2);
    assert_eq!(metrics.critical_violations, 1);
    assert_eq!(metrics.warning_violations, 1);
    assert_eq!(metrics.blocked_generations, 1);
    assert_eq!(metrics.approved_generations, 1);
    assert_eq!(metrics.compliance_percentage, 50.0);
}

#[test]
fn test_in_memory_auditor_get_all_entries() {
    let mut auditor = InMemoryAuditor::new();

    let entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
    let entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");

    auditor.log_enforcement(entry1).unwrap();
    auditor.log_enforcement(entry2).unwrap();

    let all_entries = auditor.get_all_entries().unwrap();
    assert_eq!(all_entries.len(), 2);
}

#[test]
fn test_in_memory_auditor_clear() {
    let mut auditor = InMemoryAuditor::new();

    let entry = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
    auditor.log_enforcement(entry).unwrap();

    let all_entries = auditor.get_all_entries().unwrap();
    assert_eq!(all_entries.len(), 1);

    auditor.clear().unwrap();

    let all_entries = auditor.get_all_entries().unwrap();
    assert_eq!(all_entries.len(), 0);
}

// ============================================================================
// Unit Tests: File-Based Auditor
// ============================================================================

#[test]
fn test_file_based_auditor_creation() {
    let temp_dir = TempDir::new().unwrap();
    let result = FileBasedAuditor::new(temp_dir.path().to_path_buf(), 90);
    assert!(result.is_ok());
}

#[test]
fn test_file_based_auditor_log_enforcement() {
    let temp_dir = TempDir::new().unwrap();
    let mut auditor = FileBasedAuditor::new(temp_dir.path().to_path_buf(), 90).unwrap();

    let entry = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-123");
    let result = auditor.log_enforcement(entry);
    assert!(result.is_ok());

    // Verify file was created
    let entries = auditor.get_all_entries().unwrap();
    assert_eq!(entries.len(), 1);
}

#[test]
fn test_file_based_auditor_persistence() {
    let temp_dir = TempDir::new().unwrap();
    let temp_path = temp_dir.path().to_path_buf();

    // Create and log entry
    {
        let mut auditor = FileBasedAuditor::new(temp_path.clone(), 90).unwrap();
        let entry = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-123");
        auditor.log_enforcement(entry).unwrap();
    }

    // Create new auditor and verify entry is loaded
    {
        let auditor = FileBasedAuditor::new(temp_path, 90).unwrap();
        let entries = auditor.get_all_entries().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].standard_id, "naming");
    }
}

#[test]
fn test_file_based_auditor_query_by_standard() {
    let temp_dir = TempDir::new().unwrap();
    let mut auditor = FileBasedAuditor::new(temp_dir.path().to_path_buf(), 90).unwrap();

    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    let entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
    let entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");

    auditor.log_enforcement(entry1).unwrap();
    auditor.log_enforcement(entry2).unwrap();

    let results = auditor.query_by_standard("naming", &range).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].standard_id, "naming");
}

#[test]
fn test_file_based_auditor_compliance_metrics() {
    let temp_dir = TempDir::new().unwrap();
    let mut auditor = FileBasedAuditor::new(temp_dir.path().to_path_buf(), 90).unwrap();

    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    let mut entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
    let violation1 = create_test_violation("naming", ViolationSeverity::Critical);
    entry1 = entry1.with_violations(vec![violation1]);
    entry1 = entry1.with_action(EnforcementAction::Blocked);

    let mut entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");
    let violation2 = create_test_violation("formatting", ViolationSeverity::Warning);
    entry2 = entry2.with_violations(vec![violation2]);
    entry2 = entry2.with_action(EnforcementAction::Warned);

    auditor.log_enforcement(entry1).unwrap();
    auditor.log_enforcement(entry2).unwrap();

    let metrics = auditor.get_compliance_metrics(&range).unwrap();
    assert_eq!(metrics.total_enforcements, 2);
    assert_eq!(metrics.total_violations, 2);
    assert_eq!(metrics.critical_violations, 1);
    assert_eq!(metrics.warning_violations, 1);
}

// ============================================================================
// Unit Tests: Retention Policy
// ============================================================================

#[test]
fn test_retention_policy_creation() {
    let policy = RetentionPolicy::new(90);
    assert_eq!(policy.retention_days, 90);
    assert!(!policy.archive_enabled);
}

#[test]
fn test_retention_policy_should_delete() {
    let policy = RetentionPolicy::new(30);
    let now = Utc::now();

    let old_timestamp = now - Duration::days(60);
    assert!(policy.should_delete(old_timestamp));

    let recent_timestamp = now - Duration::days(10);
    assert!(!policy.should_delete(recent_timestamp));
}

#[test]
fn test_retention_policy_should_archive() {
    let mut policy = RetentionPolicy::new(30);
    policy.archive_enabled = true;
    policy.archive_location = Some(PathBuf::from("/archive"));

    let now = Utc::now();
    let old_timestamp = now - Duration::days(60);

    assert!(policy.should_archive(old_timestamp));
}

#[test]
fn test_retention_policy_archive_disabled() {
    let policy = RetentionPolicy::new(30);

    let now = Utc::now();
    let old_timestamp = now - Duration::days(60);

    assert!(!policy.should_archive(old_timestamp));
}

// ============================================================================
// Unit Tests: Date Range
// ============================================================================

#[test]
fn test_date_range_contains() {
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    assert!(range.contains(now));
    assert!(range.contains(now - Duration::hours(12)));
    assert!(!range.contains(now - Duration::days(2)));
}

#[test]
fn test_date_range_boundary() {
    let now = Utc::now();
    let start = now - Duration::days(1);
    let end = now + Duration::days(1);
    let range = DateRange::new(start, end);

    assert!(range.contains(start));
    assert!(range.contains(end));
}

// ============================================================================
// Unit Tests: Compliance Metrics
// ============================================================================

#[test]
fn test_compliance_metrics_creation() {
    let metrics = ComplianceMetrics::new();
    assert_eq!(metrics.total_enforcements, 0);
    assert_eq!(metrics.total_violations, 0);
    assert_eq!(metrics.compliance_percentage, 100.0);
}

#[test]
fn test_compliance_metrics_violations_by_standard() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    let mut entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
    let violation1 = create_test_violation("naming", ViolationSeverity::Critical);
    entry1 = entry1.with_violations(vec![violation1]);

    let mut entry2 = create_test_entry("naming", "workspace-1", "src/lib.rs", "corr-2");
    let violation2 = create_test_violation("naming", ViolationSeverity::Warning);
    entry2 = entry2.with_violations(vec![violation2]);

    auditor.log_enforcement(entry1).unwrap();
    auditor.log_enforcement(entry2).unwrap();

    let metrics = auditor.get_compliance_metrics(&range).unwrap();
    assert_eq!(metrics.violations_by_standard.get("naming"), Some(&2));
}

#[test]
fn test_compliance_metrics_violations_by_severity() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    let mut entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
    let violation1 = create_test_violation("naming", ViolationSeverity::Critical);
    entry1 = entry1.with_violations(vec![violation1]);

    let mut entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");
    let violation2 = create_test_violation("formatting", ViolationSeverity::Warning);
    entry2 = entry2.with_violations(vec![violation2]);

    auditor.log_enforcement(entry1).unwrap();
    auditor.log_enforcement(entry2).unwrap();

    let metrics = auditor.get_compliance_metrics(&range).unwrap();
    assert_eq!(metrics.violations_by_severity.get("critical"), Some(&1));
    assert_eq!(metrics.violations_by_severity.get("warning"), Some(&1));
}

#[test]
fn test_compliance_metrics_percentage_calculation() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    // 3 blocked, 2 approved = 40% compliance
    for i in 0..3 {
        let mut entry = create_test_entry(
            "naming",
            "workspace-1",
            "src/main.rs",
            &format!("corr-{}", i),
        );
        entry = entry.with_action(EnforcementAction::Blocked);
        auditor.log_enforcement(entry).unwrap();
    }

    for i in 3..5 {
        let mut entry = create_test_entry(
            "naming",
            "workspace-1",
            "src/main.rs",
            &format!("corr-{}", i),
        );
        entry = entry.with_action(EnforcementAction::Warned);
        auditor.log_enforcement(entry).unwrap();
    }

    let metrics = auditor.get_compliance_metrics(&range).unwrap();
    assert_eq!(metrics.total_enforcements, 5);
    assert_eq!(metrics.blocked_generations, 3);
    assert_eq!(metrics.approved_generations, 2);
    assert_eq!(metrics.compliance_percentage, 40.0);
}
