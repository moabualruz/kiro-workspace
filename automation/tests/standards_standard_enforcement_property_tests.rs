use proptest::prelude::*;
use workspace_tools::standards::exception_management::{
    ApprovedExceptionRecord, DefaultExceptionMatcher, ExceptionDuration, ExceptionMatcher,
    ExceptionRegistry, ExceptionScope, InMemoryExceptionRegistry,
};
use workspace_tools::standards::enforcement_types::{CodeLocation, StandardViolation, ViolationSeverity};
use std::sync::Arc;

// Strategies for generating test data
fn arb_file_path() -> impl Strategy<Value = String> {
    r"[a-z0-9_/]+\.rs"
}

fn arb_standard_id() -> impl Strategy<Value = String> {
    r"[a-z0-9_-]+"
}

fn create_test_violation(
    standard_id: String,
    file_path: String,
) -> StandardViolation {
    StandardViolation::new(
        standard_id,
        "Test Standard".to_string(),
        "rule-1".to_string(),
        ViolationSeverity::Error,
        CodeLocation::new(file_path, 10, 5, "context".to_string()),
        "Test violation".to_string(),
        "code snippet".to_string(),
    )
}

fn create_test_exception(
    id: String,
    standard_id: String,
    scope: ExceptionScope,
) -> ApprovedExceptionRecord {
    ApprovedExceptionRecord::new(
        id,
        "req-1".to_string(),
        "dev-1".to_string(),
        "ws-1".to_string(),
        standard_id,
        "Standard 1".to_string(),
        CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
        "This is a valid rationale for the exception".to_string(),
        scope,
        ExceptionDuration::Permanent,
        "admin-1".to_string(),
        None,
    )
}

// Property 12: Standard Enforcement
// For any violation without an active exception, the standard should be enforced
proptest! {
    #[test]
    fn prop_standard_enforcement_enforces_without_exception(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create a violation with no exception
        let violation = create_test_violation(standard_id, file_path);

        // The matcher should NOT find an exception
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 12: Standard Enforcement - Different standard not excepted
proptest! {
    #[test]
    fn prop_standard_enforcement_different_standard_enforced(
        standard_id_1 in arb_standard_id(),
        standard_id_2 in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        prop_assume!(standard_id_1 != standard_id_2);

        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create an exception for standard_id_1
        let exception = create_test_exception(
            "exc-1".to_string(),
            standard_id_1,
            ExceptionScope::SingleFile(file_path.clone()),
        );
        registry.register_exception(&exception).unwrap();

        // Create a violation for standard_id_2
        let violation = create_test_violation(standard_id_2, file_path);

        // The matcher should NOT find an exception for standard_id_2
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 12: Standard Enforcement - Different file not excepted
proptest! {
    #[test]
    fn prop_standard_enforcement_different_file_enforced(
        standard_id in arb_standard_id(),
        file_path_1 in arb_file_path(),
        file_path_2 in arb_file_path(),
    ) {
        prop_assume!(file_path_1 != file_path_2);

        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create an exception for file_path_1
        let exception = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::SingleFile(file_path_1),
        );
        registry.register_exception(&exception).unwrap();

        // Create a violation for file_path_2
        let violation = create_test_violation(standard_id, file_path_2);

        // The matcher should NOT find an exception for file_path_2
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 12: Standard Enforcement - Expired exception enforces standard
proptest! {
    #[test]
    fn prop_standard_enforcement_expired_exception_enforces(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create an expired exception
        let mut exception = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::SingleFile(file_path.clone()),
        );
        exception.duration = ExceptionDuration::TimeLimited {
            expires_at: chrono::Utc::now() - chrono::Duration::days(1),
        };
        registry.register_exception(&exception).unwrap();

        // Create a violation
        let violation = create_test_violation(standard_id, file_path);

        // The matcher should NOT find the exception (it's expired)
        // So the standard should be enforced
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 12: Standard Enforcement - Project scope doesn't apply to other projects
proptest! {
    #[test]
    fn prop_standard_enforcement_project_scope_other_project_enforced(
        standard_id in arb_standard_id(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create an exception for project-1
        let exception = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::Project("project-1".to_string()),
        );
        registry.register_exception(&exception).unwrap();

        // Create a violation in project-2
        let violation = create_test_violation(
            standard_id,
            "project-2/src/main.rs".to_string(),
        );

        // The matcher should NOT find the exception
        // So the standard should be enforced for project-2
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 12: Standard Enforcement - No exceptions means all standards enforced
proptest! {
    #[test]
    fn prop_standard_enforcement_no_exceptions_all_enforced(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create a violation with no exceptions registered
        let violation = create_test_violation(standard_id, file_path);

        // The matcher should NOT find any exception
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 12: Standard Enforcement - Consistency of enforcement
proptest! {
    #[test]
    fn prop_standard_enforcement_consistent(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        let violation = create_test_violation(standard_id, file_path);

        // Multiple checks should return the same result
        let result1 = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        let result2 = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();

        prop_assert_eq!(result1.is_none(), result2.is_none());
    }
}

// Property 12: Standard Enforcement - Revoked exception enforces standard
proptest! {
    #[test]
    fn prop_standard_enforcement_revoked_exception_enforces(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create an exception
        let exception = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::SingleFile(file_path.clone()),
        );
        registry.register_exception(&exception).unwrap();

        // Revoke the exception
        registry.revoke_exception("exc-1", "No longer needed".to_string()).unwrap();

        // Create a violation
        let violation = create_test_violation(standard_id, file_path);

        // The matcher should NOT find the exception (it's revoked)
        // So the standard should be enforced
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 12: Standard Enforcement - Only matching exceptions prevent enforcement
proptest! {
    #[test]
    fn prop_standard_enforcement_only_matching_exceptions_prevent(
        standard_id_1 in arb_standard_id(),
        standard_id_2 in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        prop_assume!(standard_id_1 != standard_id_2);

        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create an exception for standard_id_1
        let exception = create_test_exception(
            "exc-1".to_string(),
            standard_id_1,
            ExceptionScope::SingleFile(file_path.clone()),
        );
        registry.register_exception(&exception).unwrap();

        // Create a violation for standard_id_2
        let violation = create_test_violation(standard_id_2, file_path);

        // The matcher should NOT find the exception
        // So the standard should be enforced
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 12: Standard Enforcement - Inactive exceptions don't prevent enforcement
proptest! {
    #[test]
    fn prop_standard_enforcement_inactive_exceptions_dont_prevent(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create an exception and then expire it
        let mut exception = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::SingleFile(file_path.clone()),
        );
        exception.duration = ExceptionDuration::TimeLimited {
            expires_at: chrono::Utc::now() - chrono::Duration::days(1),
        };
        registry.register_exception(&exception).unwrap();

        // Create a violation
        let violation = create_test_violation(standard_id, file_path);

        // The matcher should NOT find the exception (it's inactive)
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());

        // Verify the exception is indeed inactive
        let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
        prop_assert!(!matcher.is_active(&retrieved));
    }
}
