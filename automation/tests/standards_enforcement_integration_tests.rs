use workspace_tools::standards::enforcement_config::EnforcementConfig;
use workspace_tools::standards::enforcement_types::{
    CodeLocation, EnforcementAction, StandardViolation, ValidationResult, ViolationSeverity,
};
use workspace_tools::standards::enforcer::{DefaultStandardsEnforcer, StandardsEnforcer};
use workspace_tools::standards::exception_management::{
    ApprovedExceptionRecord, DefaultExceptionMatcher, ExceptionDuration, ExceptionRegistry,
    ExceptionScope, InMemoryExceptionRegistry,
};
use std::sync::Arc;

fn create_test_violation(
    standard_id: &str,
    file_path: &str,
    severity: ViolationSeverity,
) -> StandardViolation {
    StandardViolation::new(
        standard_id.to_string(),
        "Test Standard".to_string(),
        "rule-1".to_string(),
        severity,
        CodeLocation::new(file_path.to_string(), 10, 5, "context".to_string()),
        "Test violation".to_string(),
        "code snippet".to_string(),
    )
}

fn create_test_exception(
    id: &str,
    standard_id: &str,
    scope: ExceptionScope,
) -> ApprovedExceptionRecord {
    ApprovedExceptionRecord::new(
        id.to_string(),
        format!("req-{}", id),
        "dev-1".to_string(),
        "ws-1".to_string(),
        standard_id.to_string(),
        "Standard 1".to_string(),
        CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
        "This is a valid rationale for the exception".to_string(),
        scope,
        ExceptionDuration::Permanent,
        "admin-1".to_string(),
        None,
    )
}

#[test]
fn test_code_validation_with_active_exception() {
    let config = EnforcementConfig::default();
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
    let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

    // Register an exception for the violation
    let exception = create_test_exception(
        "exc-1",
        "std-1",
        ExceptionScope::SingleFile("src/main.rs".to_string()),
    );
    registry.register_exception(&exception).unwrap();

    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "std-1",
        "src/main.rs",
        ViolationSeverity::Critical,
    ));

    let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

    // Should be allowed because the exception applies
    assert!(enforcement_result.allowed);
    assert_eq!(enforcement_result.action, EnforcementAction::Reported);
    assert!(!enforcement_result.exceptions_applied.is_empty());
    assert!(enforcement_result.message.contains("All 1 violations have active exceptions"));
}

#[test]
fn test_code_validation_without_exception() {
    let config = EnforcementConfig::default();
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let matcher = Arc::new(DefaultExceptionMatcher::new(registry));
    let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "std-1",
        "src/main.rs",
        ViolationSeverity::Critical,
    ));

    let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

    // Should be blocked because there's no exception
    assert!(!enforcement_result.allowed);
    assert_eq!(enforcement_result.action, EnforcementAction::Blocked);
    assert!(enforcement_result.exceptions_applied.is_empty());
}

#[test]
fn test_exception_expiration_during_validation() {
    let config = EnforcementConfig::default();
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
    let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

    // Register an expired exception
    let mut exception = create_test_exception(
        "exc-1",
        "std-1",
        ExceptionScope::SingleFile("src/main.rs".to_string()),
    );
    exception.duration = ExceptionDuration::TimeLimited {
        expires_at: chrono::Utc::now() - chrono::Duration::days(1),
    };
    registry.register_exception(&exception).unwrap();

    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "std-1",
        "src/main.rs",
        ViolationSeverity::Critical,
    ));

    let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

    // Should be blocked because the exception is expired
    assert!(!enforcement_result.allowed);
    assert_eq!(enforcement_result.action, EnforcementAction::Blocked);
}

#[test]
fn test_multiple_exceptions_for_same_violation() {
    let config = EnforcementConfig::default();
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
    let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

    // Register multiple exceptions for the same standard
    let exc1 = create_test_exception(
        "exc-1",
        "std-1",
        ExceptionScope::SingleFile("src/main.rs".to_string()),
    );
    let exc2 = create_test_exception(
        "exc-2",
        "std-1",
        ExceptionScope::Workspace,
    );
    registry.register_exception(&exc1).unwrap();
    registry.register_exception(&exc2).unwrap();

    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "std-1",
        "src/main.rs",
        ViolationSeverity::Critical,
    ));

    let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

    // Should be allowed because at least one exception applies
    assert!(enforcement_result.allowed);
    assert!(!enforcement_result.exceptions_applied.is_empty());
}

#[test]
fn test_mixed_violations_with_and_without_exceptions() {
    let config = EnforcementConfig::default();
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
    let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

    // Register exception for std-1 only
    let exception = create_test_exception(
        "exc-1",
        "std-1",
        ExceptionScope::Workspace,
    );
    registry.register_exception(&exception).unwrap();

    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "std-1",
        "src/main.rs",
        ViolationSeverity::Critical,
    ));
    result.add_violation(create_test_violation(
        "std-2",
        "src/other.rs",
        ViolationSeverity::Critical,
    ));

    let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

    // Should be blocked because std-2 violation has no exception
    assert!(!enforcement_result.allowed);
    assert_eq!(enforcement_result.action, EnforcementAction::Blocked);
    // But should show that one exception was applied
    assert!(!enforcement_result.exceptions_applied.is_empty());
    assert!(enforcement_result.message.contains("Violations with Active Exceptions"));
}

#[test]
fn test_exception_information_in_error_message() {
    let config = EnforcementConfig::default();
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
    let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

    // Register an exception with approval notes
    let mut exception = create_test_exception(
        "exc-1",
        "std-1",
        ExceptionScope::SingleFile("src/main.rs".to_string()),
    );
    exception.approval_notes = Some("Approved for legacy code compatibility".to_string());
    registry.register_exception(&exception).unwrap();

    // Add another violation without exception to trigger the detailed message
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "std-1",
        "src/main.rs",
        ViolationSeverity::Critical,
    ));
    result.add_violation(create_test_violation(
        "std-2",
        "src/other.rs",
        ViolationSeverity::Critical,
    ));

    let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

    // Should include exception details in the message
    assert!(enforcement_result.message.contains("Violations with Active Exceptions"));
    assert!(enforcement_result.message.contains("EXCEPTION APPLIED"));
    assert!(enforcement_result.message.contains("admin-1"));
    assert!(enforcement_result.message.contains("Approved for legacy code compatibility"));
}

#[test]
fn test_time_limited_exception_expiration_date_in_message() {
    let config = EnforcementConfig::default();
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
    let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

    // Register a time-limited exception
    let future_date = chrono::Utc::now() + chrono::Duration::days(30);
    let mut exception = create_test_exception(
        "exc-1",
        "std-1",
        ExceptionScope::SingleFile("src/main.rs".to_string()),
    );
    exception.duration = ExceptionDuration::TimeLimited {
        expires_at: future_date,
    };
    registry.register_exception(&exception).unwrap();

    // Add another violation without exception to trigger the detailed message
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "std-1",
        "src/main.rs",
        ViolationSeverity::Critical,
    ));
    result.add_violation(create_test_violation(
        "std-2",
        "src/other.rs",
        ViolationSeverity::Critical,
    ));

    let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

    // Should include expiration date in the message
    assert!(enforcement_result.message.contains("Time-limited (expires:"));
    assert!(enforcement_result.message.contains("UTC"));
}

#[test]
fn test_scope_matching_file_level() {
    let config = EnforcementConfig::default();
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
    let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

    // Register file-level exception
    let exception = create_test_exception(
        "exc-1",
        "std-1",
        ExceptionScope::SingleFile("src/main.rs".to_string()),
    );
    registry.register_exception(&exception).unwrap();

    // Violation in same file should be allowed
    let mut result1 = ValidationResult::new();
    result1.add_violation(create_test_violation(
        "std-1",
        "src/main.rs",
        ViolationSeverity::Critical,
    ));
    let enforcement_result1 = enforcer.enforce_with_exceptions(&result1, "ws-1").unwrap();
    assert!(enforcement_result1.allowed);

    // Violation in different file should be blocked
    let mut result2 = ValidationResult::new();
    result2.add_violation(create_test_violation(
        "std-1",
        "src/other.rs",
        ViolationSeverity::Critical,
    ));
    let enforcement_result2 = enforcer.enforce_with_exceptions(&result2, "ws-1").unwrap();
    assert!(!enforcement_result2.allowed);
}

#[test]
fn test_scope_matching_project_level() {
    let config = EnforcementConfig::default();
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
    let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

    // Register project-level exception
    let exception = create_test_exception(
        "exc-1",
        "std-1",
        ExceptionScope::Project("project-1".to_string()),
    );
    registry.register_exception(&exception).unwrap();

    // Violation in project should be allowed
    let mut result1 = ValidationResult::new();
    result1.add_violation(create_test_violation(
        "std-1",
        "project-1/src/main.rs",
        ViolationSeverity::Critical,
    ));
    let enforcement_result1 = enforcer.enforce_with_exceptions(&result1, "ws-1").unwrap();
    assert!(enforcement_result1.allowed);

    // Violation in different project should be blocked
    let mut result2 = ValidationResult::new();
    result2.add_violation(create_test_violation(
        "std-1",
        "project-2/src/main.rs",
        ViolationSeverity::Critical,
    ));
    let enforcement_result2 = enforcer.enforce_with_exceptions(&result2, "ws-1").unwrap();
    assert!(!enforcement_result2.allowed);
}

#[test]
fn test_scope_matching_workspace_level() {
    let config = EnforcementConfig::default();
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
    let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

    // Register workspace-level exception
    let exception = create_test_exception(
        "exc-1",
        "std-1",
        ExceptionScope::Workspace,
    );
    registry.register_exception(&exception).unwrap();

    // Any violation in workspace should be allowed
    let mut result1 = ValidationResult::new();
    result1.add_violation(create_test_violation(
        "std-1",
        "src/main.rs",
        ViolationSeverity::Critical,
    ));
    let enforcement_result1 = enforcer.enforce_with_exceptions(&result1, "ws-1").unwrap();
    assert!(enforcement_result1.allowed);

    let mut result2 = ValidationResult::new();
    result2.add_violation(create_test_violation(
        "std-1",
        "project-1/src/other.rs",
        ViolationSeverity::Critical,
    ));
    let enforcement_result2 = enforcer.enforce_with_exceptions(&result2, "ws-1").unwrap();
    assert!(enforcement_result2.allowed);
}

#[test]
fn test_enforcement_without_exception_matcher_falls_back() {
    let config = EnforcementConfig::default();
    let enforcer = DefaultStandardsEnforcer::new(config);

    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "std-1",
        "src/main.rs",
        ViolationSeverity::Critical,
    ));

    // Should fall back to regular enforcement
    let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();
    assert!(!enforcement_result.allowed);
    assert_eq!(enforcement_result.action, EnforcementAction::Blocked);
}

#[test]
fn test_all_violations_have_exceptions() {
    let config = EnforcementConfig::default();
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
    let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

    // Register exceptions for both standards
    let exc1 = create_test_exception(
        "exc-1",
        "std-1",
        ExceptionScope::Workspace,
    );
    let exc2 = create_test_exception(
        "exc-2",
        "std-2",
        ExceptionScope::Workspace,
    );
    registry.register_exception(&exc1).unwrap();
    registry.register_exception(&exc2).unwrap();

    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "std-1",
        "src/main.rs",
        ViolationSeverity::Critical,
    ));
    result.add_violation(create_test_violation(
        "std-2",
        "src/other.rs",
        ViolationSeverity::Critical,
    ));

    let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

    // Should be allowed because all violations have exceptions
    assert!(enforcement_result.allowed);
    assert_eq!(enforcement_result.exceptions_applied.len(), 2);
    assert!(enforcement_result.message.contains("All 2 violations have active exceptions"));
}
