//! Property-based tests for StandardsAuditor
//!
//! **Feature: standards-enforcement, Property 3: Audit Log Accuracy**
//!
//! These tests verify the correctness properties of the audit logging system:
//! - Property 3: Audit Log Accuracy - For any enforcement action, the audit log
//!   SHALL record timestamp, standard name, violation details, and resolution status.
//!
//! **Validates: Requirements F4-2-3.1, F4-2-3.2**

use workspace_tools::standards::{
    AuditLogEntry, CodeLocation, DateRange, EnforcementAction, InMemoryAuditor, StandardViolation,
    StandardsAuditor, ViolationSeverity,
};
use chrono::{Duration, Utc};

// ============================================================================
// Property 3: Audit Log Accuracy
// ============================================================================
//
// **Property**: *For any* enforcement action, the audit log SHALL record
// timestamp, standard name, violation details, and resolution status.
//
// **Validates: Requirements F4-2-3.1, F4-2-3.2**
//
// Test Strategy: Generate various enforcement actions with different
// combinations of standards, violations, and actions, then verify that
// all required fields are accurately recorded in the audit log.

#[test]
fn property_audit_log_accuracy_records_timestamp() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();

    // Generate multiple entries with different timestamps
    for i in 0..10 {
        let mut entry = AuditLogEntry::new(
            format!("standard-{}", i % 3),
            format!("Standard {}", i % 3),
            "workspace-1".to_string(),
            format!("src/file-{}.rs", i),
            format!("corr-{}", i),
        );

        // Set timestamp to different times
        entry.timestamp = now - Duration::hours(i as i64);

        auditor.log_enforcement(entry).unwrap();
    }

    // Verify all entries have timestamps
    let all_entries = auditor.get_all_entries().unwrap();
    assert_eq!(all_entries.len(), 10);

    for entry in &all_entries {
        // Timestamp should be set and not in the future
        assert!(entry.timestamp <= now);
        // Timestamp should be recent (within last 10 hours)
        assert!(entry.timestamp >= now - Duration::hours(10));
    }
}

#[test]
fn property_audit_log_accuracy_records_standard_name() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    // Generate entries with different standards
    let standards = vec!["naming", "formatting", "documentation"];

    for (i, standard) in standards.iter().enumerate() {
        let entry = AuditLogEntry::new(
            standard.to_string(),
            format!("Standard: {}", standard),
            "workspace-1".to_string(),
            format!("src/file-{}.rs", i),
            format!("corr-{}", i),
        );

        auditor.log_enforcement(entry).unwrap();
    }

    // Verify all entries have standard names
    let all_entries = auditor.get_all_entries().unwrap();
    assert_eq!(all_entries.len(), 3);

    for (i, entry) in all_entries.iter().enumerate() {
        assert_eq!(entry.standard_id, standards[i]);
        assert!(!entry.standard_name.is_empty());
        assert!(entry.standard_name.contains(standards[i]));
    }
}

#[test]
fn property_audit_log_accuracy_records_violation_details() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    // Generate entries with violations
    for i in 0..5 {
        let mut entry = AuditLogEntry::new(
            "naming".to_string(),
            "Naming Standard".to_string(),
            "workspace-1".to_string(),
            format!("src/file-{}.rs", i),
            format!("corr-{}", i),
        );

        // Create violations with different severities
        let severity = match i % 3 {
            0 => ViolationSeverity::Critical,
            1 => ViolationSeverity::Warning,
            _ => ViolationSeverity::Info,
        };

        let violation = StandardViolation::new(
            "naming".to_string(),
            "Naming Standard".to_string(),
            format!("rule-{}", i),
            severity,
            CodeLocation::new(
                format!("src/file-{}.rs", i),
                10 + i as usize,
                5,
                "let x = 5;".to_string(),
            ),
            format!("Violation {}", i),
            "let myVar = 5;".to_string(),
        );

        entry = entry.with_violations(vec![violation]);
        auditor.log_enforcement(entry).unwrap();
    }

    // Verify all entries have violation details
    let all_entries = auditor.get_all_entries().unwrap();
    assert_eq!(all_entries.len(), 5);

    for (i, entry) in all_entries.iter().enumerate() {
        assert_eq!(entry.violation_count, 1);
        assert!(!entry.violations.is_empty());

        let violation = &entry.violations[0];
        assert_eq!(violation.standard_id, "naming");
        assert_eq!(violation.rule_id, format!("rule-{}", i));
        assert!(!violation.message.is_empty());
        assert!(!violation.code_snippet.is_empty());
        assert_eq!(violation.location.file, format!("src/file-{}.rs", i));
    }
}

#[test]
fn property_audit_log_accuracy_records_resolution_status() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    // Generate entries with different enforcement actions
    let actions = vec![
        EnforcementAction::Blocked,
        EnforcementAction::Warned,
        EnforcementAction::Reported,
        EnforcementAction::AutoFixed,
    ];

    for (i, action) in actions.iter().enumerate() {
        let mut entry = AuditLogEntry::new(
            "naming".to_string(),
            "Naming Standard".to_string(),
            "workspace-1".to_string(),
            format!("src/file-{}.rs", i),
            format!("corr-{}", i),
        );

        entry = entry.with_action(*action);
        auditor.log_enforcement(entry).unwrap();
    }

    // Verify all entries have resolution status
    let all_entries = auditor.get_all_entries().unwrap();
    assert_eq!(all_entries.len(), 4);

    for (i, entry) in all_entries.iter().enumerate() {
        assert_eq!(entry.enforcement_action, actions[i]);
    }
}

#[test]
fn property_audit_log_accuracy_multiple_violations() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    // Generate entries with multiple violations
    for i in 0..3 {
        let mut entry = AuditLogEntry::new(
            "naming".to_string(),
            "Naming Standard".to_string(),
            "workspace-1".to_string(),
            format!("src/file-{}.rs", i),
            format!("corr-{}", i),
        );

        // Create multiple violations
        let mut violations = Vec::new();
        for j in 0..3 {
            let violation = StandardViolation::new(
                "naming".to_string(),
                "Naming Standard".to_string(),
                format!("rule-{}", j),
                ViolationSeverity::Warning,
                CodeLocation::new(
                    format!("src/file-{}.rs", i),
                    10 + j as usize,
                    5,
                    "let x = 5;".to_string(),
                ),
                format!("Violation {}", j),
                "let myVar = 5;".to_string(),
            );
            violations.push(violation);
        }

        entry = entry.with_violations(violations);
        auditor.log_enforcement(entry).unwrap();
    }

    // Verify all entries have all violations recorded
    let all_entries = auditor.get_all_entries().unwrap();
    assert_eq!(all_entries.len(), 3);

    for entry in &all_entries {
        assert_eq!(entry.violation_count, 3);
        assert_eq!(entry.violations.len(), 3);

        for (j, violation) in entry.violations.iter().enumerate() {
            assert_eq!(violation.rule_id, format!("rule-{}", j));
        }
    }
}

#[test]
fn property_audit_log_accuracy_preserves_all_fields() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();

    // Create a comprehensive entry with all fields
    let mut entry = AuditLogEntry::new(
        "naming".to_string(),
        "Naming Standard".to_string(),
        "workspace-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    );

    entry = entry.with_user("user@example.com".to_string());
    entry = entry.with_project("project-1".to_string());
    entry = entry.with_action(EnforcementAction::Blocked);

    let violation = StandardViolation::new(
        "naming".to_string(),
        "Naming Standard".to_string(),
        "rule-1".to_string(),
        ViolationSeverity::Critical,
        CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let x = 5;".to_string(),
        ),
        "Variable names must use camelCase".to_string(),
        "let myVar = 5;".to_string(),
    )
    .with_remediation("Rename to myVar".to_string());

    entry = entry.with_violations(vec![violation]);

    auditor.log_enforcement(entry.clone()).unwrap();

    // Retrieve and verify all fields are preserved
    let all_entries = auditor.get_all_entries().unwrap();
    assert_eq!(all_entries.len(), 1);

    let retrieved = &all_entries[0];
    assert_eq!(retrieved.standard_id, "naming");
    assert_eq!(retrieved.standard_name, "Naming Standard");
    assert_eq!(retrieved.workspace_id, "workspace-1");
    assert_eq!(retrieved.generated_file, "src/main.rs");
    assert_eq!(retrieved.correlation_id, "corr-123");
    assert_eq!(retrieved.user_id, Some("user@example.com".to_string()));
    assert_eq!(retrieved.project_id, Some("project-1".to_string()));
    assert_eq!(retrieved.enforcement_action, EnforcementAction::Blocked);
    assert_eq!(retrieved.violation_count, 1);
    assert_eq!(retrieved.critical_count, 1);

    let violation = &retrieved.violations[0];
    assert_eq!(violation.standard_id, "naming");
    assert_eq!(violation.rule_id, "rule-1");
    assert_eq!(violation.severity, ViolationSeverity::Critical);
    assert_eq!(violation.location.file, "src/main.rs");
    assert_eq!(violation.location.line, 42);
    assert_eq!(violation.location.column, 10);
    assert_eq!(violation.message, "Variable names must use camelCase");
    assert_eq!(
        violation.remediation_suggestion,
        Some("Rename to myVar".to_string())
    );
}

#[test]
fn property_audit_log_accuracy_query_returns_accurate_results() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    // Create entries with different standards
    for i in 0..10 {
        let standard = match i % 3 {
            0 => "naming",
            1 => "formatting",
            _ => "documentation",
        };

        let entry = AuditLogEntry::new(
            standard.to_string(),
            format!("Standard: {}", standard),
            "workspace-1".to_string(),
            format!("src/file-{}.rs", i),
            format!("corr-{}", i),
        );

        auditor.log_enforcement(entry).unwrap();
    }

    // Query by standard and verify accuracy
    let naming_results = auditor.query_by_standard("naming", &range).unwrap();
    assert_eq!(naming_results.len(), 4); // indices 0, 3, 6, 9

    for entry in &naming_results {
        assert_eq!(entry.standard_id, "naming");
    }

    let formatting_results = auditor.query_by_standard("formatting", &range).unwrap();
    assert_eq!(formatting_results.len(), 3); // indices 1, 4, 7

    for entry in &formatting_results {
        assert_eq!(entry.standard_id, "formatting");
    }

    let documentation_results = auditor.query_by_standard("documentation", &range).unwrap();
    assert_eq!(documentation_results.len(), 3); // indices 2, 5, 8

    for entry in &documentation_results {
        assert_eq!(entry.standard_id, "documentation");
    }
}

#[test]
fn property_audit_log_accuracy_compliance_metrics_accuracy() {
    let mut auditor = InMemoryAuditor::new();
    let now = Utc::now();
    let range = DateRange::new(now - Duration::days(1), now + Duration::days(1));

    // Create entries with known violation counts
    for i in 0..5 {
        let mut entry = AuditLogEntry::new(
            "naming".to_string(),
            "Naming Standard".to_string(),
            "workspace-1".to_string(),
            format!("src/file-{}.rs", i),
            format!("corr-{}", i),
        );

        // Create violations based on index
        let violation_count = (i + 1) as usize;
        let mut violations = Vec::new();

        for j in 0..violation_count {
            let severity = if j == 0 {
                ViolationSeverity::Critical
            } else {
                ViolationSeverity::Warning
            };

            let violation = StandardViolation::new(
                "naming".to_string(),
                "Naming Standard".to_string(),
                format!("rule-{}", j),
                severity,
                CodeLocation::new(
                    format!("src/file-{}.rs", i),
                    10 + j as usize,
                    5,
                    "let x = 5;".to_string(),
                ),
                format!("Violation {}", j),
                "let myVar = 5;".to_string(),
            );
            violations.push(violation);
        }

        entry = entry.with_violations(violations);

        // Alternate between blocked and approved
        if i % 2 == 0 {
            entry = entry.with_action(EnforcementAction::Blocked);
        } else {
            entry = entry.with_action(EnforcementAction::Warned);
        }

        auditor.log_enforcement(entry).unwrap();
    }

    // Verify metrics accuracy
    let metrics = auditor.get_compliance_metrics(&range).unwrap();

    // Total enforcements: 5
    assert_eq!(metrics.total_enforcements, 5);

    // Total violations: 1+2+3+4+5 = 15
    assert_eq!(metrics.total_violations, 15);

    // Critical violations: 5 (one per entry)
    assert_eq!(metrics.critical_violations, 5);

    // Warning violations: 10 (4+3+2+1+0 = 10)
    assert_eq!(metrics.warning_violations, 10);

    // Blocked: 3 (indices 0, 2, 4)
    assert_eq!(metrics.blocked_generations, 3);

    // Approved: 2 (indices 1, 3)
    assert_eq!(metrics.approved_generations, 2);

    // Compliance: 2/5 = 40%
    assert_eq!(metrics.compliance_percentage, 40.0);
}
