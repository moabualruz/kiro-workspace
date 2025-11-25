//! Unit tests for audit logging system
//!
//! These tests verify the core functionality of the audit logging system:
//! - Event logging and retrieval
//! - Hash chain generation and verification
//! - Filtering logic
//! - Retention policy enforcement

use chrono::{Duration, Utc};
use workspace_tools::governance::compliance_reporting::*;

// ============================================================================
// Unit Tests: Audit Event Creation and Hashing
// ============================================================================

#[test]
fn test_audit_event_creation() {
    let details = serde_json::json!({
        "project": "test-project",
        "violations": 5
    });

    let event = AuditEvent::new(
        "user1".to_string(),
        "enforcement".to_string(),
        details.clone(),
    );

    assert_eq!(event.user, "user1");
    assert_eq!(event.action, "enforcement");
    assert_eq!(event.details, details);
    assert_eq!(event.previous_hash, None);
    assert!(event.hash.is_empty()); // Hash not calculated yet
}

#[test]
fn test_audit_event_hash_calculation() {
    let details = serde_json::json!({
        "project": "test-project"
    });

    let mut event = AuditEvent::new("user1".to_string(), "enforcement".to_string(), details);
    event.calculate_hash();

    assert!(!event.hash.is_empty());
    assert_eq!(event.hash.len(), 64); // SHA256 hex is 64 characters
}

#[test]
fn test_audit_event_hash_chain() {
    let details1 = serde_json::json!({ "project": "test1" });
    let mut event1 = AuditEvent::new("user1".to_string(), "enforcement".to_string(), details1);
    event1.calculate_hash();

    let details2 = serde_json::json!({ "project": "test2" });
    let mut event2 = AuditEvent::new("user1".to_string(), "enforcement".to_string(), details2);
    event2.previous_hash = Some(event1.hash.clone());
    event2.calculate_hash();

    // Verify the chain
    assert_eq!(event2.previous_hash, Some(event1.hash.clone()));
    assert_ne!(event1.hash, event2.hash);
}

#[test]
fn test_audit_event_hash_deterministic() {
    let details = serde_json::json!({ "data": "test" });

    let mut event1 = AuditEvent::new(
        "user1".to_string(),
        "enforcement".to_string(),
        details.clone(),
    );
    event1.calculate_hash();
    let hash1 = event1.hash.clone();

    // Calculate hash again with same event
    event1.calculate_hash();
    let hash2 = event1.hash.clone();

    // Same event should produce same hash when calculated multiple times
    assert_eq!(hash1, hash2);
}

#[test]
fn test_audit_event_hash_changes_with_modification() {
    let details = serde_json::json!({ "data": "test" });

    let mut event1 = AuditEvent::new("user1".to_string(), "enforcement".to_string(), details);
    event1.calculate_hash();
    let hash1 = event1.hash.clone();

    // Modify the event
    event1.details = serde_json::json!({ "data": "modified" });
    event1.calculate_hash();

    // Hash should be different
    assert_ne!(hash1, event1.hash);
}

// ============================================================================
// Unit Tests: Enforcement Audit Events
// ============================================================================

#[test]
fn test_enforcement_audit_event_creation() {
    let event = EnforcementAuditEvent {
        timestamp: Utc::now(),
        user: "admin".to_string(),
        project: "project-1".to_string(),
        standard_id: "standard-1".to_string(),
        violations: vec![],
        action_taken: EnforcementAction::Blocked,
        result: EnforcementResult::Success,
    };

    assert_eq!(event.user, "admin");
    assert_eq!(event.project, "project-1");
    assert_eq!(event.standard_id, "standard-1");
    assert_eq!(event.action_taken, EnforcementAction::Blocked);
    assert_eq!(event.result, EnforcementResult::Success);
}

#[test]
fn test_enforcement_audit_event_with_violations() {
    let violations = vec![Violation {
        id: "v1".to_string(),
        standard_id: "standard-1".to_string(),
        rule_id: "rule1".to_string(),
        severity: Severity::High,
        location: CodeLocation {
            file: "test.rs".to_string(),
            line: Some(10),
            column: Some(5),
        },
        message: "Test violation".to_string(),
        suggestion: Some("Fix this".to_string()),
    }];

    let event = EnforcementAuditEvent {
        timestamp: Utc::now(),
        user: "admin".to_string(),
        project: "project-1".to_string(),
        standard_id: "standard-1".to_string(),
        violations: violations.clone(),
        action_taken: EnforcementAction::Blocked,
        result: EnforcementResult::Success,
    };

    assert_eq!(event.violations.len(), 1);
    assert_eq!(event.violations[0].id, "v1");
    assert_eq!(event.violations[0].severity, Severity::High);
}

// ============================================================================
// Unit Tests: Report Generation Events
// ============================================================================

#[test]
fn test_report_generation_event_creation() {
    let event = ReportGenerationEvent {
        timestamp: Utc::now(),
        user: "admin".to_string(),
        report_id: "report-1".to_string(),
        filters: "{}".to_string(),
        projects_included: 5,
        violations_found: 10,
    };

    assert_eq!(event.user, "admin");
    assert_eq!(event.report_id, "report-1");
    assert_eq!(event.projects_included, 5);
    assert_eq!(event.violations_found, 10);
}

// ============================================================================
// Unit Tests: Audit Filters
// ============================================================================

#[test]
fn test_audit_filters_default() {
    let filters = AuditFilters::default();

    assert!(filters.date_range.is_none());
    assert!(filters.users.is_none());
    assert!(filters.projects.is_none());
    assert!(filters.standards.is_none());
    assert!(filters.action_types.is_none());
}

#[test]
fn test_audit_filters_with_users() {
    let filters = AuditFilters {
        users: Some(vec!["user1".to_string(), "user2".to_string()]),
        ..Default::default()
    };

    assert!(filters.users.is_some());
    assert_eq!(filters.users.as_ref().unwrap().len(), 2);
}

#[test]
fn test_audit_filters_with_date_range() {
    let now = Utc::now();
    let start = now - Duration::days(7);
    let end = now;

    let filters = AuditFilters {
        date_range: Some(DateRange::new(start, end)),
        ..Default::default()
    };

    assert!(filters.date_range.is_some());
    let range = filters.date_range.unwrap();
    assert_eq!(range.start, start);
    assert_eq!(range.end, end);
}

// ============================================================================
// Unit Tests: Retention Policy
// ============================================================================

#[test]
fn test_retention_policy_creation() {
    let policy = RetentionPolicy::new(90);

    assert_eq!(policy.retention_days, 90);
    assert!(!policy.archive_enabled);
    assert!(policy.archive_location.is_none());
}

#[test]
fn test_retention_policy_with_archive() {
    let mut policy = RetentionPolicy::new(90);
    policy.archive_enabled = true;
    policy.archive_location = Some("/archive".to_string());

    assert!(policy.archive_enabled);
    assert_eq!(policy.archive_location, Some("/archive".to_string()));
}

#[test]
fn test_retention_policy_should_delete_old_events() {
    let policy = RetentionPolicy::new(30);
    let now = Utc::now();
    let old_timestamp = now - Duration::days(60);

    assert!(policy.should_delete(old_timestamp));
}

#[test]
fn test_retention_policy_should_not_delete_recent_events() {
    let policy = RetentionPolicy::new(30);
    let now = Utc::now();
    let recent_timestamp = now - Duration::days(10);

    assert!(!policy.should_delete(recent_timestamp));
}

#[test]
fn test_retention_policy_should_archive_old_events() {
    let mut policy = RetentionPolicy::new(30);
    policy.archive_enabled = true;

    let now = Utc::now();
    let old_timestamp = now - Duration::days(60);

    assert!(policy.should_archive(old_timestamp));
}

#[test]
fn test_retention_policy_should_not_archive_when_disabled() {
    let policy = RetentionPolicy::new(30);
    // archive_enabled is false by default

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
    let start = now - Duration::days(1);
    let end = now + Duration::days(1);
    let range = DateRange::new(start, end);

    assert!(range.contains(now));
    assert!(range.contains(start));
    assert!(range.contains(end));
}

#[test]
fn test_date_range_excludes_outside_range() {
    let now = Utc::now();
    let start = now - Duration::days(1);
    let end = now + Duration::days(1);
    let range = DateRange::new(start, end);

    assert!(!range.contains(start - Duration::days(1)));
    assert!(!range.contains(end + Duration::days(1)));
}

// ============================================================================
// Unit Tests: Severity Ordering
// ============================================================================

#[test]
fn test_severity_ordering() {
    assert!(Severity::Critical > Severity::High);
    assert!(Severity::High > Severity::Medium);
    assert!(Severity::Medium > Severity::Low);
    assert!(Severity::Low > Severity::Info);
}

#[test]
fn test_severity_level() {
    assert_eq!(Severity::Critical.level(), 5);
    assert_eq!(Severity::High.level(), 4);
    assert_eq!(Severity::Medium.level(), 3);
    assert_eq!(Severity::Low.level(), 2);
    assert_eq!(Severity::Info.level(), 1);
}

// ============================================================================
// Unit Tests: Remediation Status
// ============================================================================

#[test]
fn test_remediation_status_creation() {
    let status = RemediationStatus::new();

    assert_eq!(status.resolved, 0);
    assert_eq!(status.pending, 0);
    assert_eq!(status.blocked, 0);
    assert_eq!(status.total(), 0);
}

#[test]
fn test_remediation_status_total() {
    let status = RemediationStatus {
        resolved: 5,
        pending: 3,
        blocked: 2,
    };

    assert_eq!(status.total(), 10);
}

// ============================================================================
// Unit Tests: Violation
// ============================================================================

#[test]
fn test_violation_creation() {
    let violation = Violation {
        id: "v1".to_string(),
        standard_id: "standard-1".to_string(),
        rule_id: "rule1".to_string(),
        severity: Severity::High,
        location: CodeLocation {
            file: "test.rs".to_string(),
            line: Some(10),
            column: Some(5),
        },
        message: "Test violation".to_string(),
        suggestion: Some("Fix this".to_string()),
    };

    assert_eq!(violation.id, "v1");
    assert_eq!(violation.standard_id, "standard-1");
    assert_eq!(violation.severity, Severity::High);
    assert_eq!(violation.location.file, "test.rs");
    assert_eq!(violation.location.line, Some(10));
}

#[test]
fn test_violation_without_suggestion() {
    let violation = Violation {
        id: "v1".to_string(),
        standard_id: "standard-1".to_string(),
        rule_id: "rule1".to_string(),
        severity: Severity::Low,
        location: CodeLocation {
            file: "test.rs".to_string(),
            line: None,
            column: None,
        },
        message: "Test violation".to_string(),
        suggestion: None,
    };

    assert!(violation.suggestion.is_none());
}
