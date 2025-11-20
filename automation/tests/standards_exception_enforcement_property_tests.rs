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

// Property 11: Exception Enforcement
// For any violation with an active exception, the matcher should find it
proptest! {
    #[test]
    fn prop_exception_enforcement_allows_violation_with_exception(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create an exception for the violation
        let exception = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::SingleFile(file_path.clone()),
        );
        registry.register_exception(&exception).unwrap();

        // Create a violation
        let violation = create_test_violation(standard_id, file_path);

        // The matcher should find the exception
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_some());

        // The exception should be active
        let found_exception = result.unwrap();
        prop_assert!(matcher.is_active(&found_exception));
    }
}

// Property 11: Exception Enforcement - Workspace scope allows all violations
proptest! {
    #[test]
    fn prop_exception_enforcement_workspace_scope_allows_all(
        standard_id in arb_standard_id(),
        file_path_1 in arb_file_path(),
        file_path_2 in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create a workspace-level exception
        let exception = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::Workspace,
        );
        registry.register_exception(&exception).unwrap();

        // Create violations in different files
        let violation1 = create_test_violation(standard_id.clone(), file_path_1);
        let violation2 = create_test_violation(standard_id, file_path_2);

        // Both violations should find the exception
        let result1 = matcher.find_exception_for_violation(&violation1, "ws-1").unwrap();
        let result2 = matcher.find_exception_for_violation(&violation2, "ws-1").unwrap();

        prop_assert!(result1.is_some());
        prop_assert!(result2.is_some());
    }
}

// Property 11: Exception Enforcement - Project scope allows project violations
proptest! {
    #[test]
    fn prop_exception_enforcement_project_scope_allows_project_violations(
        standard_id in arb_standard_id(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create a project-level exception
        let exception = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::Project("project-1".to_string()),
        );
        registry.register_exception(&exception).unwrap();

        // Create violations in the project
        let violation1 = create_test_violation(
            standard_id.clone(),
            "project-1/src/main.rs".to_string(),
        );
        let violation2 = create_test_violation(
            standard_id,
            "project-1/src/other.rs".to_string(),
        );

        // Both violations should find the exception
        let result1 = matcher.find_exception_for_violation(&violation1, "ws-1").unwrap();
        let result2 = matcher.find_exception_for_violation(&violation2, "ws-1").unwrap();

        prop_assert!(result1.is_some());
        prop_assert!(result2.is_some());
    }
}

// Property 11: Exception Enforcement - Expired exceptions don't allow violations
proptest! {
    #[test]
    fn prop_exception_enforcement_expired_exception_blocks_violation(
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
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 11: Exception Enforcement - Multiple exceptions, first match applies
proptest! {
    #[test]
    fn prop_exception_enforcement_multiple_exceptions_first_match_applies(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create multiple exceptions with different scopes
        let exc_file = create_test_exception(
            "exc-file".to_string(),
            standard_id.clone(),
            ExceptionScope::SingleFile(file_path.clone()),
        );
        let exc_workspace = create_test_exception(
            "exc-workspace".to_string(),
            standard_id.clone(),
            ExceptionScope::Workspace,
        );

        registry.register_exception(&exc_file).unwrap();
        registry.register_exception(&exc_workspace).unwrap();

        // Create a violation
        let violation = create_test_violation(standard_id, file_path);

        // The matcher should find one of the exceptions
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_some());

        let found = result.unwrap();
        // Should be one of the registered exceptions
        prop_assert!(found.id == "exc-file" || found.id == "exc-workspace");
    }
}

// Property 11: Exception Enforcement - Scope matching is enforced
proptest! {
    #[test]
    fn prop_exception_enforcement_scope_matching_enforced(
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

        // The matcher should NOT find the exception (different file)
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 11: Exception Enforcement - Standard matching is enforced
proptest! {
    #[test]
    fn prop_exception_enforcement_standard_matching_enforced(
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

        // The matcher should NOT find the exception (different standard)
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 11: Exception Enforcement - Active status is checked
proptest! {
    #[test]
    fn prop_exception_enforcement_active_status_checked(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        let exception = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::SingleFile(file_path.clone()),
        );
        registry.register_exception(&exception).unwrap();

        let violation = create_test_violation(standard_id, file_path);

        // Check that the exception is active
        let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
        prop_assert!(matcher.is_active(&retrieved));

        // The matcher should find it
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_some());
    }
}

// Property 11: Exception Enforcement - Consistency across multiple lookups
proptest! {
    #[test]
    fn prop_exception_enforcement_consistent_across_lookups(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        let exception = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::SingleFile(file_path.clone()),
        );
        registry.register_exception(&exception).unwrap();

        let violation = create_test_violation(standard_id, file_path);

        // Multiple lookups should return the same result
        let result1 = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        let result2 = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();

        prop_assert_eq!(result1.is_some(), result2.is_some());
        if let (Some(r1), Some(r2)) = (result1, result2) {
            prop_assert_eq!(r1.id, r2.id);
        }
    }
}
