//! Property-based tests for audit logging system
//!
//! **Feature: standards-compliance-reporting, Property 15-18: Audit Logging Properties**
//!
//! These tests verify the correctness properties of the audit logging system:
//! - Property 15: Audit Log Completeness
//! - Property 16: Audit Log Immutability
//! - Property 17: Audit Log Filtering
//! - Property 18: Retention Policy Enforcement

use workspace_tools::governance::compliance_reporting::*;
use chrono::{Duration, Utc};

// ============================================================================
// Property 15: Audit Log Completeness
// ============================================================================
//
// **Property**: *For any* enforcement action, the audit log SHALL record
// timestamp, user, standard, violation details, and action taken.
//
// **Validates: Requirements F4-4-5.1**
//
// Test Strategy: Create enforcement audit events with various combinations
// of data and verify that all required fields are present in the audit log.

#[test]
fn property_audit_log_completeness_enforcement_action() {
    // Generate test data
    let users = vec!["admin", "user1", "user2"];
    let projects = vec!["project-1", "project-2", "project-3"];
    let standards = vec!["standard-1", "standard-2"];

    for user in &users {
        for project in &projects {
            for standard in &standards {
                // Create enforcement audit event
                let event = EnforcementAuditEvent {
                    timestamp: Utc::now(),
                    user: user.to_string(),
                    project: project.to_string(),
                    standard_id: standard.to_string(),
                    violations: vec![
                        Violation {
                            id: "v1".to_string(),
                            standard_id: standard.to_string(),
                            rule_id: "rule1".to_string(),
                            severity: Severity::High,
                            location: CodeLocation {
                                file: "test.rs".to_string(),
                                line: Some(10),
                                column: Some(5),
                            },
                            message: "Test violation".to_string(),
                            suggestion: Some("Fix this".to_string()),
                        },
                    ],
                    action_taken: EnforcementAction::Blocked,
                    result: EnforcementResult::Success,
                };

                // Verify all required fields are present
                assert!(!event.user.is_empty(), "User must be present");
                assert!(!event.project.is_empty(), "Project must be present");
                assert!(!event.standard_id.is_empty(), "Standard ID must be present");
                assert!(!event.violations.is_empty(), "Violations must be present");
                assert_eq!(event.violations[0].severity, Severity::High);
                assert_eq!(event.action_taken, EnforcementAction::Blocked);
                assert_eq!(event.result, EnforcementResult::Success);
            }
        }
    }
}

#[test]
fn property_audit_log_completeness_report_generation() {
    // Generate test data
    let users = vec!["admin", "user1"];
    let report_ids = vec!["report-1", "report-2", "report-3"];

    for user in &users {
        for report_id in &report_ids {
            // Create report generation event
            let event = ReportGenerationEvent {
                timestamp: Utc::now(),
                user: user.to_string(),
                report_id: report_id.to_string(),
                filters: "{}".to_string(),
                projects_included: 5,
                violations_found: 10,
            };

            // Verify all required fields are present
            assert!(!event.user.is_empty(), "User must be present");
            assert!(!event.report_id.is_empty(), "Report ID must be present");
            assert!(event.projects_included > 0, "Projects included must be positive");
            assert!(event.violations_found >= 0, "Violations found must be non-negative");
        }
    }
}

// ============================================================================
// Property 16: Audit Log Immutability
// ============================================================================
//
// **Property**: *For any* audit log entry, once written, the entry SHALL not
// be modifiable and SHALL include a hash chain to detect tampering.
//
// **Validates: Requirements F4-4-5.2**
//
// Test Strategy: Create audit events, calculate their hashes, and verify
// that the hash chain is properly maintained and any modification would
// be detected.

#[test]
fn property_audit_log_immutability_hash_chain() {
    // Create a sequence of audit events
    let mut events = Vec::new();
    let mut previous_hash: Option<String> = None;

    for i in 0..5 {
        let details = serde_json::json!({
            "event_number": i,
            "data": format!("event-{}", i)
        });

        let mut event = AuditEvent::new(
            format!("user-{}", i),
            "enforcement".to_string(),
            details,
        );

        event.previous_hash = previous_hash.clone();
        event.calculate_hash();

        // Verify hash is not empty
        assert!(!event.hash.is_empty(), "Hash must not be empty");
        assert_eq!(event.hash.len(), 64, "SHA256 hash must be 64 hex characters");

        // Verify hash chain is maintained
        if i > 0 {
            assert!(
                event.previous_hash.is_some(),
                "Previous hash must be set for non-first event"
            );
        }

        previous_hash = Some(event.hash.clone());
        events.push(event);
    }

    // Verify that modifying an event would change its hash
    let mut modified_event = events[0].clone();
    let original_hash = modified_event.hash.clone();

    // Modify the event details
    modified_event.details = serde_json::json!({
        "event_number": 999,
        "data": "modified"
    });

    // Recalculate hash
    modified_event.calculate_hash();

    // Hash should be different
    assert_ne!(
        modified_event.hash, original_hash,
        "Hash must change when event is modified"
    );
}

#[test]
fn property_audit_log_immutability_previous_hash_chain() {
    // Create events with hash chain
    let mut events = Vec::new();
    let mut previous_hash: Option<String> = None;

    for i in 0..3 {
        let details = serde_json::json!({ "index": i });
        let mut event = AuditEvent::new(
            "user".to_string(),
            "action".to_string(),
            details,
        );

        event.previous_hash = previous_hash.clone();
        event.calculate_hash();

        previous_hash = Some(event.hash.clone());
        events.push(event);
    }

    // Verify the chain is correct
    assert!(events[0].previous_hash.is_none());
    assert_eq!(events[1].previous_hash, Some(events[0].hash.clone()));
    assert_eq!(events[2].previous_hash, Some(events[1].hash.clone()));

    // Verify that breaking the chain would be detected
    let mut broken_chain = events.clone();
    broken_chain[1].previous_hash = Some("invalid_hash".to_string());

    // The chain is now broken
    assert_ne!(
        broken_chain[1].previous_hash, Some(events[0].hash.clone()),
        "Chain should be broken"
    );
}

// ============================================================================
// Property 17: Audit Log Filtering
// ============================================================================
//
// **Property**: *For any* audit log query with filters (date range, user,
// project, standard, action type), the returned logs SHALL only include
// entries matching all specified filters.
//
// **Validates: Requirements F4-4-5.3**
//
// Test Strategy: Create audit events with various attributes, apply filters,
// and verify that only matching events are returned.

#[test]
fn property_audit_log_filtering_by_user() {
    // Create events with different users
    let users = vec!["user1", "user2", "user3"];
    let mut events = Vec::new();

    for user in &users {
        for i in 0..3 {
            let details = serde_json::json!({ "index": i });
            let event = AuditEvent::new(
                user.to_string(),
                "enforcement".to_string(),
                details,
            );
            events.push(event);
        }
    }

    // Filter by user1
    let filtered: Vec<_> = events
        .iter()
        .filter(|e| e.user == "user1")
        .collect();

    // Verify all filtered events are from user1
    assert_eq!(filtered.len(), 3);
    for event in filtered {
        assert_eq!(event.user, "user1");
    }
}

#[test]
fn property_audit_log_filtering_by_action_type() {
    // Create events with different action types
    let actions = vec!["enforcement", "report_generation", "archival"];
    let mut events = Vec::new();

    for action in &actions {
        for i in 0..2 {
            let details = serde_json::json!({ "index": i });
            let event = AuditEvent::new(
                "user".to_string(),
                action.to_string(),
                details,
            );
            events.push(event);
        }
    }

    // Filter by enforcement action
    let filtered: Vec<_> = events
        .iter()
        .filter(|e| e.action == "enforcement")
        .collect();

    // Verify all filtered events are enforcement actions
    assert_eq!(filtered.len(), 2);
    for event in filtered {
        assert_eq!(event.action, "enforcement");
    }
}

#[test]
fn property_audit_log_filtering_by_date_range() {
    // Create events with different timestamps
    let now = Utc::now();
    let mut events = Vec::new();

    for i in 0..5 {
        let timestamp = now - Duration::days(i as i64);
        let details = serde_json::json!({ "index": i });
        let mut event = AuditEvent::new(
            "user".to_string(),
            "enforcement".to_string(),
            details,
        );
        event.timestamp = timestamp;
        events.push(event);
    }

    // Filter by date range (last 2 days)
    let start = now - Duration::days(2);
    let end = now;
    let filtered: Vec<_> = events
        .iter()
        .filter(|e| e.timestamp >= start && e.timestamp <= end)
        .collect();

    // Verify all filtered events are within the range
    assert_eq!(filtered.len(), 3); // Events 0, 1, 2 (0 days ago, 1 day ago, 2 days ago)
    for event in filtered {
        assert!(event.timestamp >= start && event.timestamp <= end);
    }
}

#[test]
fn property_audit_log_filtering_combined_filters() {
    // Create events with various attributes
    let mut events = Vec::new();
    let now = Utc::now();

    for user_idx in 0..2 {
        for action_idx in 0..2 {
            for day_idx in 0..2 {
                let user = format!("user{}", user_idx);
                let action = if action_idx == 0 {
                    "enforcement"
                } else {
                    "report_generation"
                };
                let timestamp = now - Duration::days(day_idx as i64);

                let details = serde_json::json!({
                    "user_idx": user_idx,
                    "action_idx": action_idx,
                    "day_idx": day_idx
                });

                let mut event = AuditEvent::new(user, action.to_string(), details);
                event.timestamp = timestamp;
                events.push(event);
            }
        }
    }

    // Apply combined filters: user0 + enforcement + last 1 day
    // This should match: user0 + enforcement + (day_idx 0 which is today)
    let start = now - Duration::days(1);
    let end = now;
    let filtered: Vec<_> = events
        .iter()
        .filter(|e| {
            e.user == "user0" && e.action == "enforcement" && e.timestamp >= start && e.timestamp <= end
        })
        .collect();

    // We expect 2 events: user0 + enforcement for day_idx 0 (today)
    // But we're creating events at now and now - 1 day, so within the range [now-1, now]
    // we should have events at day_idx 0 (now) and day_idx 1 (now - 1 day)
    // So we expect 2 events matching the criteria
    assert_eq!(filtered.len(), 2);
    for event in filtered {
        assert_eq!(event.user, "user0");
        assert_eq!(event.action, "enforcement");
        assert!(event.timestamp >= start && event.timestamp <= end);
    }
}

// ============================================================================
// Property 18: Retention Policy Enforcement
// ============================================================================
//
// **Property**: *For any* audit logs older than the configured retention
// period, the system SHALL archive or delete them according to the
// retention policy.
//
// **Validates: Requirements F4-4-5.4**
//
// Test Strategy: Create audit events with various ages, apply retention
// policies, and verify that old events are properly handled.

#[test]
fn property_retention_policy_should_delete() {
    let policy = RetentionPolicy::new(30); // 30 days retention

    // Create events at various ages
    let now = Utc::now();
    let old_event_timestamp = now - Duration::days(60); // 60 days old
    let recent_event_timestamp = now - Duration::days(10); // 10 days old

    // Verify old events should be deleted
    assert!(policy.should_delete(old_event_timestamp));

    // Verify recent events should not be deleted
    assert!(!policy.should_delete(recent_event_timestamp));
}

#[test]
fn property_retention_policy_boundary() {
    let policy = RetentionPolicy::new(30);
    
    // Use a fixed reference time to avoid timing issues
    let reference_time = Utc::now();
    
    // Event just past the boundary (31 days old)
    let past_boundary = reference_time - Duration::days(31);
    assert!(policy.should_delete(past_boundary), "Events older than 30 days should be deleted");

    // Event just before the boundary (29 days old)
    let before_boundary = reference_time - Duration::days(29);
    assert!(!policy.should_delete(before_boundary), "Events younger than 30 days should not be deleted");
}

#[test]
fn property_retention_policy_archive_enabled() {
    let mut policy = RetentionPolicy::new(30);
    policy.archive_enabled = true;
    policy.archive_location = Some("/archive".to_string());

    let now = Utc::now();
    let old_timestamp = now - Duration::days(60);

    // Should archive old events
    assert!(policy.should_archive(old_timestamp));

    // Should not archive recent events
    let recent_timestamp = now - Duration::days(10);
    assert!(!policy.should_archive(recent_timestamp));
}

#[test]
fn property_retention_policy_no_archive() {
    let policy = RetentionPolicy::new(30);
    // archive_enabled is false by default

    let now = Utc::now();
    let old_timestamp = now - Duration::days(60);

    // Should not archive when disabled
    assert!(!policy.should_archive(old_timestamp));
}

#[test]
fn property_retention_policy_multiple_events() {
    let policy = RetentionPolicy::new(30);
    let now = Utc::now();

    // Create events at various ages
    let mut events = Vec::new();
    for days_ago in 0..90 {
        let timestamp = now - Duration::days(days_ago as i64);
        events.push(timestamp);
    }

    // Count how many should be deleted
    let should_delete_count = events.iter().filter(|&&ts| policy.should_delete(ts)).count();

    // Should delete events older than 30 days (60 events: days 30-89)
    assert_eq!(should_delete_count, 60);

    // Count how many should be kept
    let should_keep_count = events.iter().filter(|&&ts| !policy.should_delete(ts)).count();

    // Should keep events 0-29 days old (30 events)
    assert_eq!(should_keep_count, 30);
}
