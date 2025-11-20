//! Integration tests for standards enforcement in code generation pipeline
//!
//! Tests the complete flow of code generation with standards enforcement,
//! including validation, blocking, and audit logging.

use workspace_tools::generation::GeneratedFile;
use workspace_tools::standards::{
    BasicStandardsValidator, CodeLocation, DefaultStandardsEnforcer, DefaultViolationFormatter,
    EnforcementConfig, EnforcementPolicy, GenerationAuditEvent, GenerationAuditLogger,
    GenerationBlocker, GenerationBlockerConfig, GenerationEventType, InMemoryAuditor,
    InMemoryGenerationAuditLogger, InMemoryStandardsRegistry, StandardViolation,
    StandardsEnforcementMiddleware, ViolationSeverity,
};
use std::path::PathBuf;
use std::sync::Arc;

/// Helper to create a test generated file
fn create_test_file(path: &str, content: &str) -> GeneratedFile {
    GeneratedFile {
        path: PathBuf::from(path),
        content: content.to_string(),
        source_template: "test-template".to_string(),
        source_boilerplate: None,
        generated_at: chrono::Utc::now().to_rfc3339(),
        was_modified: false,
    }
}

/// Helper to create a test violation
fn create_test_violation(
    standard_id: &str,
    severity: ViolationSeverity,
    message: &str,
) -> StandardViolation {
    let location = CodeLocation::new(
        "test.rs".to_string(),
        1,
        1,
        "test code".to_string(),
    );
    StandardViolation::new(
        standard_id.to_string(),
        "Test Standard".to_string(),
        "test-rule".to_string(),
        severity,
        location,
        message.to_string(),
        "test snippet".to_string(),
    )
}

#[test]
fn test_generation_with_standards_enforcement_allowed() {
    // Setup
    let validator = Arc::new(BasicStandardsValidator::new());
    let formatter = Arc::new(DefaultViolationFormatter::new());
    let enforcer = Arc::new(DefaultStandardsEnforcer::new(EnforcementConfig::default()));
    let auditor = Arc::new(InMemoryAuditor::new());

    let middleware = StandardsEnforcementMiddleware::new(validator, enforcer, auditor);

    // Create test files
    let files = vec![create_test_file("src/main.rs", "fn main() {}")];

    // Execute post-generation hook
    let correlation_id = "test-correlation-123".to_string();
    let result = middleware
        .post_generation_hook(&files, "test-project", "rust", &correlation_id);

    // Verify
    assert!(result.is_ok());
    let post_result = result.unwrap();
    assert!(post_result.allowed);
}

#[test]
fn test_generation_blocking_on_critical_violations() {
    // Setup
    
    let validator = Arc::new(BasicStandardsValidator::new());
    let formatter = Arc::new(DefaultViolationFormatter::new());
    let config = EnforcementConfig::default()
        .with_critical_policy(EnforcementPolicy::Block);
    let enforcer = Arc::new(DefaultStandardsEnforcer::new(config));
    let auditor = Arc::new(InMemoryAuditor::new());

    let middleware = StandardsEnforcementMiddleware::new(validator, enforcer, auditor);

    // Create test files
    let files = vec![create_test_file("src/main.rs", "fn main() {}")];

    // Execute post-generation hook
    let correlation_id = "test-correlation-456".to_string();
    let result = middleware
        .post_generation_hook(&files, "test-project", "rust", &correlation_id);

    // Verify
    assert!(result.is_ok());
}

#[test]
fn test_generation_blocker_blocks_on_critical() {
    // Setup
    let config = GenerationBlockerConfig {
        block_on_critical: true,
        block_on_error: true,
        block_on_warning: false,
        allow_override: true,
        max_violations: None,
    };
    let blocker = GenerationBlocker::new(config);

    // Create violations
    let violations = vec![create_test_violation(
        "naming",
        ViolationSeverity::Critical,
        "Critical naming violation",
    )];

    // Verify blocking
    assert!(blocker.should_block(&violations));
    assert!(blocker.get_blocking_reason(&violations).is_some());
}

#[test]
fn test_generation_blocker_allows_warnings() {
    // Setup
    let config = GenerationBlockerConfig {
        block_on_critical: true,
        block_on_error: true,
        block_on_warning: false,
        allow_override: true,
        max_violations: None,
    };
    let blocker = GenerationBlocker::new(config);

    // Create violations
    let violations = vec![create_test_violation(
        "formatting",
        ViolationSeverity::Warning,
        "Formatting warning",
    )];

    // Verify not blocking
    assert!(!blocker.should_block(&violations));
    assert!(blocker.get_blocking_reason(&violations).is_none());
}

#[test]
fn test_generation_blocker_respects_max_violations() {
    // Setup
    let config = GenerationBlockerConfig {
        block_on_critical: true,
        block_on_error: true,
        block_on_warning: false,
        allow_override: true,
        max_violations: Some(2),
    };
    let blocker = GenerationBlocker::new(config);

    // Create violations
    let violations = vec![
        create_test_violation("rule1", ViolationSeverity::Warning, "Warning 1"),
        create_test_violation("rule2", ViolationSeverity::Warning, "Warning 2"),
        create_test_violation("rule3", ViolationSeverity::Warning, "Warning 3"),
    ];

    // Verify blocking due to max violations
    assert!(blocker.should_block(&violations));
}

#[test]
fn test_generation_audit_logger_logs_events() {
    // Setup
    let logger = InMemoryGenerationAuditLogger::new();

    // Create and log event
    let event = GenerationAuditEvent::new(
        "test-correlation-789".to_string(),
        GenerationEventType::GenerationStarted,
        "test-project".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
    );

    let result = logger.log_event(event);
    assert!(result.is_ok());

    // Verify event was logged
    let events = logger.get_all_events();
    assert_eq!(events.len(), 1);
}

#[test]
fn test_generation_audit_logger_query_by_correlation_id() {
    // Setup
    let logger = InMemoryGenerationAuditLogger::new();
    let correlation_id = "test-correlation-101".to_string();

    // Log multiple events with same correlation ID
    for i in 0..3 {
        let event = GenerationAuditEvent::new(
            correlation_id.clone(),
            GenerationEventType::GenerationStarted,
            "test-project".to_string(),
            format!("src/file{}.rs", i),
            "rust".to_string(),
        );
        logger.log_event(event).unwrap();
    }

    // Query by correlation ID
    let events = logger.query_by_correlation_id(&correlation_id).unwrap();
    assert_eq!(events.len(), 3);
}

#[test]
fn test_generation_audit_logger_query_by_project() {
    // Setup
    let logger = InMemoryGenerationAuditLogger::new();

    // Log events for different projects
    for project_num in 0..2 {
        for file_num in 0..2 {
            let event = GenerationAuditEvent::new(
                format!("correlation-{}-{}", project_num, file_num),
                GenerationEventType::GenerationStarted,
                format!("project-{}", project_num),
                format!("src/file{}.rs", file_num),
                "rust".to_string(),
            );
            logger.log_event(event).unwrap();
        }
    }

    // Query by project
    let events = logger.query_by_project("project-0").unwrap();
    assert_eq!(events.len(), 2);
}

#[test]
fn test_generation_audit_logger_query_by_event_type() {
    // Setup
    let logger = InMemoryGenerationAuditLogger::new();

    // Log events of different types
    let event1 = GenerationAuditEvent::new(
        "correlation-1".to_string(),
        GenerationEventType::GenerationStarted,
        "test-project".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
    );
    let event2 = GenerationAuditEvent::new(
        "correlation-2".to_string(),
        GenerationEventType::GenerationBlocked,
        "test-project".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
    );

    logger.log_event(event1).unwrap();
    logger.log_event(event2).unwrap();

    // Query by event type
    let events = logger.query_by_event_type(GenerationEventType::GenerationStarted).unwrap();
    assert_eq!(events.len(), 1);
}

#[test]
fn test_generation_audit_logger_get_generation_attempt() {
    // Setup
    let logger = InMemoryGenerationAuditLogger::new();
    let correlation_id = "test-attempt-123".to_string();

    // Log multiple events for a generation attempt
    let event1 = GenerationAuditEvent::new(
        correlation_id.clone(),
        GenerationEventType::GenerationStarted,
        "test-project".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
    );
    let event2 = GenerationAuditEvent::new(
        correlation_id.clone(),
        GenerationEventType::PostGenerationValidation,
        "test-project".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
    )
    .with_allowed(true);

    logger.log_event(event1).unwrap();
    logger.log_event(event2).unwrap();

    // Get generation attempt
    let attempt = logger.get_generation_attempt(&correlation_id).unwrap();
    assert_eq!(attempt.correlation_id, correlation_id);
    assert_eq!(attempt.events.len(), 2);
    assert!(attempt.allowed);
}

#[test]
fn test_generation_audit_event_with_violations() {
    // Create event with violations
    let violations = vec![
        create_test_violation("rule1", ViolationSeverity::Critical, "Critical issue"),
        create_test_violation("rule2", ViolationSeverity::Warning, "Warning issue"),
    ];

    let event = GenerationAuditEvent::new(
        "test-correlation".to_string(),
        GenerationEventType::ViolationsDetected,
        "test-project".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
    )
    .with_violations(violations)
    .with_allowed(false);

    // Verify violation summary
    let summary = event.get_violation_summary();
    assert_eq!(summary.total, 2);
    assert_eq!(summary.critical, 1);
    assert_eq!(summary.warnings, 1);
    assert!(!event.allowed);
}

#[test]
fn test_generation_blocker_violation_summary() {
    // Setup
    let blocker = GenerationBlocker::default();

    // Create violations
    let violations = vec![
        create_test_violation("rule1", ViolationSeverity::Critical, "Critical"),
        create_test_violation("rule2", ViolationSeverity::Error, "Error"),
        create_test_violation("rule3", ViolationSeverity::Warning, "Warning"),
        create_test_violation("rule4", ViolationSeverity::Info, "Info"),
    ];

    // Get summary
    let summary = blocker.get_violation_summary(&violations);
    assert_eq!(summary.total, 4);
    assert_eq!(summary.critical, 1);
    assert_eq!(summary.errors, 1);
    assert_eq!(summary.warnings, 1);
    assert_eq!(summary.info, 1);
    assert!(summary.should_block);
}

#[test]
fn test_middleware_pre_generation_hook() {
    // Setup
    
    let validator = Arc::new(BasicStandardsValidator::new());
    let formatter = Arc::new(DefaultViolationFormatter::new());
    let enforcer = Arc::new(DefaultStandardsEnforcer::new(EnforcementConfig::default()));
    let auditor = Arc::new(InMemoryAuditor::new());

    let middleware = StandardsEnforcementMiddleware::new(validator, enforcer, auditor);

    // Execute pre-generation hook
    let result = middleware
        .pre_generation_hook("test-project", "rust");

    // Verify
    assert!(result.is_ok());
    let correlation_id = result.unwrap();
    assert!(!correlation_id.is_empty());
}

#[test]
fn test_middleware_get_correlation_id() {
    // Setup
    
    let validator = Arc::new(BasicStandardsValidator::new());
    let formatter = Arc::new(DefaultViolationFormatter::new());
    let enforcer = Arc::new(DefaultStandardsEnforcer::new(EnforcementConfig::default()));
    let auditor = Arc::new(InMemoryAuditor::new());

    let middleware = StandardsEnforcementMiddleware::new(validator, enforcer, auditor);

    // Get multiple correlation IDs
    let id1 = middleware.get_correlation_id();
    let id2 = middleware.get_correlation_id();

    // Verify they are unique
    assert_ne!(id1, id2);
}

#[test]
fn test_generation_blocker_can_override() {
    // Setup with override allowed
    let config = GenerationBlockerConfig {
        allow_override: true,
        ..Default::default()
    };
    let blocker = GenerationBlocker::new(config);
    assert!(blocker.can_override());

    // Setup with override not allowed
    let config = GenerationBlockerConfig {
        allow_override: false,
        ..Default::default()
    };
    let blocker = GenerationBlocker::new(config);
    assert!(!blocker.can_override());
}

#[test]
fn test_generation_audit_attempt_duration() {
    // Create attempt
    let mut attempt = workspace_tools::standards::GenerationAttempt::new(
        "test-correlation".to_string(),
        "test-project".to_string(),
        "src/main.rs".to_string(),
        "rust".to_string(),
    );

    // Simulate some work
    std::thread::sleep(std::time::Duration::from_millis(10));

    // Complete attempt
    attempt.complete();

    // Verify duration was calculated
    assert!(attempt.duration_ms.is_some());
    assert!(attempt.duration_ms.unwrap() >= 10);
}
