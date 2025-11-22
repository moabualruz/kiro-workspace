//! Unit tests for Standards Audit Logger
//!
//! These tests verify the core functionality of the audit logger:
//! - Event logging (validation and enforcement)
//! - Event querying with filters
//! - Correlation ID tracking
//! - Statistics calculation

use chrono::{Duration, Utc};
use workspace_tools::standards::audit::{
    AuditFilters, AuditLogger, AuditStatistics, EnforcementAuditEvent,
    InMemoryAuditLogger, ValidationAuditEvent,
};
use workspace_tools::standards::enforcement_types::{CodeLocation, StandardViolation, ViolationSeverity};

// ============================================================================
// Helper Functions
// ============================================================================

fn create_test_violation(severity: ViolationSeverity) -> StandardViolation {
    StandardViolation::new(
        "test-standard".to_string(),
        "Test Standard".to_string(),
        "test-rule".to_string(),
        severity,
        CodeLocation::new("src/main.rs".to_string(), 42, 10, "let x = 5;".to_string()),
        "Test violation".to_string(),
        "let myVar = 5;".to_string(),
    )
}

// ============================================================================
// Unit Tests: Validation Event Logging
// ============================================================================

#[test]
fn test_validation_event_creation() {
    let event = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-123".to_string(),
    );

    assert_eq!(event.project, "project-1");
    assert_eq!(event.file, "src/main.rs");
    assert_eq!(event.language, "rust");
    assert_eq!(event.correlation_id, "corr-123");
    assert_eq!(event.violations_found, 0);
    assert_eq!(event.critical_violations, 0);
    assert_eq!(event.warning_violations, 0);
}

#[test]
fn test_validation_event_with_violations() {
    let violations = vec![
        create_test_violation(ViolationSeverity::Critical),
        create_test_violation(ViolationSeverity::Warning),
        create_test_violation(ViolationSeverity::Info),
    ];

    let event = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-123".to_string(),
    )
    .with_violations(&violations);

    assert_eq!(event.violations_found, 3);
    assert_eq!(event.critical_violations, 1);
    assert_eq!(event.warning_violations, 1);
}

#[test]
fn test_log_validation_event() {
    let logger = InMemoryAuditLogger::new();
    let event = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-123".to_string(),
    );

    let result = logger.log_validation(event);
    assert!(result.is_ok());

    let events = logger.get_all_validation_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].project, "project-1");
}

#[test]
fn test_log_multiple_validation_events() {
    let logger = InMemoryAuditLogger::new();

    for i in 0..5 {
        let event = ValidationAuditEvent::new(
            format!("project-{}", i),
            format!("src/file{}.rs", i),
            "rust".to_string(),
            format!("corr-{}", i),
        );
        let result = logger.log_validation(event);
        assert!(result.is_ok());
    }

    let events = logger.get_all_validation_events();
    assert_eq!(events.len(), 5);
}

// ============================================================================
// Unit Tests: Enforcement Event Logging
// ============================================================================

#[test]
fn test_enforcement_event_creation() {
    let event = EnforcementAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    );

    assert_eq!(event.project, "project-1");
    assert_eq!(event.file, "src/main.rs");
    assert_eq!(event.correlation_id, "corr-123");
    assert!(event.allowed);
    assert!(event.violations.is_empty());
}

#[test]
fn test_enforcement_event_with_violations() {
    let violations = vec![
        create_test_violation(ViolationSeverity::Critical),
        create_test_violation(ViolationSeverity::Error),
    ];

    let event = EnforcementAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    )
    .with_violations(violations);

    assert_eq!(event.violations.len(), 2);
}

#[test]
fn test_enforcement_event_with_decision_allowed() {
    let event = EnforcementAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    )
    .with_decision(true, "No critical violations".to_string());

    assert!(event.allowed);
    assert_eq!(event.reason, "No critical violations");
}

#[test]
fn test_enforcement_event_with_decision_blocked() {
    let event = EnforcementAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    )
    .with_decision(false, "Critical violations found".to_string());

    assert!(!event.allowed);
    assert_eq!(event.reason, "Critical violations found");
}

#[test]
fn test_log_enforcement_event() {
    let logger = InMemoryAuditLogger::new();
    let event = EnforcementAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    );

    let result = logger.log_enforcement(event);
    assert!(result.is_ok());

    let events = logger.get_all_enforcement_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].project, "project-1");
}

#[test]
fn test_log_multiple_enforcement_events() {
    let logger = InMemoryAuditLogger::new();

    for i in 0..5 {
        let event = EnforcementAuditEvent::new(
            format!("project-{}", i),
            format!("src/file{}.rs", i),
            format!("corr-{}", i),
        );
        let result = logger.log_enforcement(event);
        assert!(result.is_ok());
    }

    let events = logger.get_all_enforcement_events();
    assert_eq!(events.len(), 5);
}

// ============================================================================
// Unit Tests: Audit Filters
// ============================================================================

#[test]
fn test_audit_filters_default() {
    let filters = AuditFilters::new();

    assert!(filters.project.is_none());
    assert!(filters.file.is_none());
    assert!(filters.start_time.is_none());
    assert!(filters.end_time.is_none());
    assert!(filters.min_violations.is_none());
    assert!(filters.correlation_id.is_none());
}

#[test]
fn test_audit_filters_with_project() {
    let filters = AuditFilters::new().with_project("project-1".to_string());

    assert_eq!(filters.project, Some("project-1".to_string()));
}

#[test]
fn test_audit_filters_with_file() {
    let filters = AuditFilters::new().with_file("src/main.rs".to_string());

    assert_eq!(filters.file, Some("src/main.rs".to_string()));
}

#[test]
fn test_audit_filters_with_time_range() {
    let now = Utc::now();
    let start = now - Duration::days(1);
    let end = now;

    let filters = AuditFilters::new().with_time_range(start, end);

    assert_eq!(filters.start_time, Some(start));
    assert_eq!(filters.end_time, Some(end));
}

#[test]
fn test_audit_filters_with_min_violations() {
    let filters = AuditFilters::new().with_min_violations(5);

    assert_eq!(filters.min_violations, Some(5));
}

#[test]
fn test_audit_filters_with_correlation_id() {
    let filters = AuditFilters::new().with_correlation_id("corr-123".to_string());

    assert_eq!(filters.correlation_id, Some("corr-123".to_string()));
}

#[test]
fn test_audit_filters_chaining() {
    let now = Utc::now();
    let start = now - Duration::days(1);
    let end = now;

    let filters = AuditFilters::new()
        .with_project("project-1".to_string())
        .with_file("src/main.rs".to_string())
        .with_time_range(start, end)
        .with_min_violations(3)
        .with_correlation_id("corr-123".to_string());

    assert_eq!(filters.project, Some("project-1".to_string()));
    assert_eq!(filters.file, Some("src/main.rs".to_string()));
    assert_eq!(filters.start_time, Some(start));
    assert_eq!(filters.end_time, Some(end));
    assert_eq!(filters.min_violations, Some(3));
    assert_eq!(filters.correlation_id, Some("corr-123".to_string()));
}

// ============================================================================
// Unit Tests: Querying Validation Events
// ============================================================================

#[test]
fn test_query_validation_events_by_project() {
    let logger = InMemoryAuditLogger::new();

    let event1 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-1".to_string(),
    );
    let event2 = ValidationAuditEvent::new(
        "project-2".to_string(),
        "src/lib.rs".to_string(),
        "rust".to_string(),
        "corr-2".to_string(),
    );

    logger.log_validation(event1).unwrap();
    logger.log_validation(event2).unwrap();

    let filters = AuditFilters::new().with_project("project-1".to_string());
    let results = logger.query_validation_events(&filters).unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].project, "project-1");
}

#[test]
fn test_query_validation_events_by_file() {
    let logger = InMemoryAuditLogger::new();

    let event1 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-1".to_string(),
    );
    let event2 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/lib.rs".to_string(),
        "rust".to_string(),
        "corr-2".to_string(),
    );

    logger.log_validation(event1).unwrap();
    logger.log_validation(event2).unwrap();

    let filters = AuditFilters::new().with_file("src/main.rs".to_string());
    let results = logger.query_validation_events(&filters).unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].file, "src/main.rs");
}

#[test]
fn test_query_validation_events_by_time_range() {
    let logger = InMemoryAuditLogger::new();
    let now = Utc::now();

    let mut event1 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-1".to_string(),
    );
    event1.timestamp = now - Duration::days(5);

    let mut event2 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/lib.rs".to_string(),
        "rust".to_string(),
        "corr-2".to_string(),
    );
    event2.timestamp = now;

    logger.log_validation(event1).unwrap();
    logger.log_validation(event2).unwrap();

    let start = now - Duration::days(2);
    let end = now;
    let filters = AuditFilters::new().with_time_range(start, end);
    let results = logger.query_validation_events(&filters).unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].correlation_id, "corr-2");
}

#[test]
fn test_query_validation_events_by_min_violations() {
    let logger = InMemoryAuditLogger::new();

    let violations1 = vec![
        create_test_violation(ViolationSeverity::Critical),
        create_test_violation(ViolationSeverity::Warning),
    ];
    let event1 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-1".to_string(),
    )
    .with_violations(&violations1);

    let violations2 = vec![create_test_violation(ViolationSeverity::Info)];
    let event2 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/lib.rs".to_string(),
        "rust".to_string(),
        "corr-2".to_string(),
    )
    .with_violations(&violations2);

    logger.log_validation(event1).unwrap();
    logger.log_validation(event2).unwrap();

    let filters = AuditFilters::new().with_min_violations(2);
    let results = logger.query_validation_events(&filters).unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].violations_found, 2);
}

#[test]
fn test_query_validation_events_by_correlation_id() {
    let logger = InMemoryAuditLogger::new();

    let event1 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-123".to_string(),
    );
    let event2 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/lib.rs".to_string(),
        "rust".to_string(),
        "corr-456".to_string(),
    );

    logger.log_validation(event1).unwrap();
    logger.log_validation(event2).unwrap();

    let filters = AuditFilters::new().with_correlation_id("corr-123".to_string());
    let results = logger.query_validation_events(&filters).unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].correlation_id, "corr-123");
}

// ============================================================================
// Unit Tests: Querying Enforcement Events
// ============================================================================

#[test]
fn test_query_enforcement_events_by_project() {
    let logger = InMemoryAuditLogger::new();

    let event1 = EnforcementAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "corr-1".to_string(),
    );
    let event2 = EnforcementAuditEvent::new(
        "project-2".to_string(),
        "src/lib.rs".to_string(),
        "corr-2".to_string(),
    );

    logger.log_enforcement(event1).unwrap();
    logger.log_enforcement(event2).unwrap();

    let filters = AuditFilters::new().with_project("project-1".to_string());
    let results = logger.query_enforcement_events(&filters).unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].project, "project-1");
}

#[test]
fn test_query_enforcement_events_by_file() {
    let logger = InMemoryAuditLogger::new();

    let event1 = EnforcementAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "corr-1".to_string(),
    );
    let event2 = EnforcementAuditEvent::new(
        "project-1".to_string(),
        "src/lib.rs".to_string(),
        "corr-2".to_string(),
    );

    logger.log_enforcement(event1).unwrap();
    logger.log_enforcement(event2).unwrap();

    let filters = AuditFilters::new().with_file("src/main.rs".to_string());
    let results = logger.query_enforcement_events(&filters).unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].file, "src/main.rs");
}

#[test]
fn test_query_enforcement_events_by_min_violations() {
    let logger = InMemoryAuditLogger::new();

    let violations1 = vec![
        create_test_violation(ViolationSeverity::Critical),
        create_test_violation(ViolationSeverity::Error),
    ];
    let event1 = EnforcementAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "corr-1".to_string(),
    )
    .with_violations(violations1);

    let event2 = EnforcementAuditEvent::new(
        "project-1".to_string(),
        "src/lib.rs".to_string(),
        "corr-2".to_string(),
    );

    logger.log_enforcement(event1).unwrap();
    logger.log_enforcement(event2).unwrap();

    let filters = AuditFilters::new().with_min_violations(2);
    let results = logger.query_enforcement_events(&filters).unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].violations.len(), 2);
}

// ============================================================================
// Unit Tests: Correlation Events
// ============================================================================

#[test]
fn test_get_correlation_events() {
    let logger = InMemoryAuditLogger::new();

    let val_event = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-123".to_string(),
    );
    let enf_event = EnforcementAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    );

    logger.log_validation(val_event).unwrap();
    logger.log_enforcement(enf_event).unwrap();

    let result = logger.get_correlation_events("corr-123").unwrap();

    assert_eq!(result.correlation_id, "corr-123");
    assert_eq!(result.validation_events.len(), 1);
    assert_eq!(result.enforcement_events.len(), 1);
}

#[test]
fn test_get_correlation_events_no_matches() {
    let logger = InMemoryAuditLogger::new();

    let val_event = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-123".to_string(),
    );

    logger.log_validation(val_event).unwrap();

    let result = logger.get_correlation_events("corr-999").unwrap();

    assert_eq!(result.correlation_id, "corr-999");
    assert_eq!(result.validation_events.len(), 0);
    assert_eq!(result.enforcement_events.len(), 0);
}

// ============================================================================
// Unit Tests: Statistics
// ============================================================================

#[test]
fn test_get_statistics_empty() {
    let logger = InMemoryAuditLogger::new();
    let filters = AuditFilters::new();

    let stats = logger.get_statistics(&filters).unwrap();

    assert_eq!(stats.total_validations, 0);
    assert_eq!(stats.total_enforcements, 0);
    assert_eq!(stats.total_violations, 0);
}

#[test]
fn test_get_statistics_with_validation_events() {
    let logger = InMemoryAuditLogger::new();

    let violations = vec![
        create_test_violation(ViolationSeverity::Critical),
        create_test_violation(ViolationSeverity::Warning),
    ];

    let event = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-1".to_string(),
    )
    .with_violations(&violations);

    logger.log_validation(event).unwrap();

    let filters = AuditFilters::new();
    let stats = logger.get_statistics(&filters).unwrap();

    assert_eq!(stats.total_validations, 1);
    assert_eq!(stats.total_violations, 2);
    assert_eq!(stats.critical_violations, 1);
    assert_eq!(stats.warning_violations, 1);
}

#[test]
fn test_get_statistics_with_enforcement_events() {
    let logger = InMemoryAuditLogger::new();

    let violations = vec![
        create_test_violation(ViolationSeverity::Critical),
        create_test_violation(ViolationSeverity::Error),
    ];

    let event = EnforcementAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "corr-1".to_string(),
    )
    .with_violations(violations)
    .with_decision(false, "Blocked".to_string());

    logger.log_enforcement(event).unwrap();

    let filters = AuditFilters::new();
    let stats = logger.get_statistics(&filters).unwrap();

    assert_eq!(stats.total_enforcements, 1);
    assert_eq!(stats.blocked_enforcements, 1);
    assert_eq!(stats.allowed_enforcements, 0);
    assert_eq!(stats.total_violations, 2);
}

#[test]
fn test_get_statistics_violations_by_project() {
    let logger = InMemoryAuditLogger::new();

    let violations1 = vec![create_test_violation(ViolationSeverity::Critical)];
    let event1 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-1".to_string(),
    )
    .with_violations(&violations1);

    let violations2 = vec![
        create_test_violation(ViolationSeverity::Warning),
        create_test_violation(ViolationSeverity::Info),
    ];
    let event2 = ValidationAuditEvent::new(
        "project-2".to_string(),
        "src/lib.rs".to_string(),
        "rust".to_string(),
        "corr-2".to_string(),
    )
    .with_violations(&violations2);

    logger.log_validation(event1).unwrap();
    logger.log_validation(event2).unwrap();

    let filters = AuditFilters::new();
    let stats = logger.get_statistics(&filters).unwrap();

    assert_eq!(stats.violations_by_project.get("project-1"), Some(&1));
    assert_eq!(stats.violations_by_project.get("project-2"), Some(&2));
}

#[test]
fn test_get_statistics_violations_by_file() {
    let logger = InMemoryAuditLogger::new();

    let violations1 = vec![create_test_violation(ViolationSeverity::Critical)];
    let event1 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-1".to_string(),
    )
    .with_violations(&violations1);

    let violations2 = vec![
        create_test_violation(ViolationSeverity::Warning),
        create_test_violation(ViolationSeverity::Info),
    ];
    let event2 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/lib.rs".to_string(),
        "rust".to_string(),
        "corr-2".to_string(),
    )
    .with_violations(&violations2);

    logger.log_validation(event1).unwrap();
    logger.log_validation(event2).unwrap();

    let filters = AuditFilters::new();
    let stats = logger.get_statistics(&filters).unwrap();

    assert_eq!(stats.violations_by_file.get("src/main.rs"), Some(&1));
    assert_eq!(stats.violations_by_file.get("src/lib.rs"), Some(&2));
}

// ============================================================================
// Unit Tests: Filtering
// ============================================================================

#[test]
fn test_query_validation_events_combined_filters() {
    let logger = InMemoryAuditLogger::new();
    let now = Utc::now();

    let violations = vec![
        create_test_violation(ViolationSeverity::Critical),
        create_test_violation(ViolationSeverity::Warning),
    ];

    let mut event1 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-1".to_string(),
    )
    .with_violations(&violations);
    event1.timestamp = now;

    let mut event2 = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/lib.rs".to_string(),
        "rust".to_string(),
        "corr-2".to_string(),
    );
    event2.timestamp = now - Duration::days(5);

    logger.log_validation(event1).unwrap();
    logger.log_validation(event2).unwrap();

    let start = now - Duration::days(2);
    let end = now;
    let filters = AuditFilters::new()
        .with_project("project-1".to_string())
        .with_file("src/main.rs".to_string())
        .with_time_range(start, end)
        .with_min_violations(2);

    let results = logger.query_validation_events(&filters).unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].correlation_id, "corr-1");
}

// ============================================================================
// Unit Tests: Clear Events
// ============================================================================

#[test]
fn test_clear_all_events() {
    let logger = InMemoryAuditLogger::new();

    let val_event = ValidationAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
        "corr-1".to_string(),
    );
    let enf_event = EnforcementAuditEvent::new(
        "project-1".to_string(),
        "src/main.rs".to_string(),
        "corr-2".to_string(),
    );

    logger.log_validation(val_event).unwrap();
    logger.log_enforcement(enf_event).unwrap();

    assert_eq!(logger.get_all_validation_events().len(), 1);
    assert_eq!(logger.get_all_enforcement_events().len(), 1);

    logger.clear();

    assert_eq!(logger.get_all_validation_events().len(), 0);
    assert_eq!(logger.get_all_enforcement_events().len(), 0);
}
