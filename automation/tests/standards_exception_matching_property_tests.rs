use proptest::prelude::*;
use std::sync::Arc;
use workspace_tools::standards::enforcement_types::{
    CodeLocation, StandardViolation, ViolationSeverity,
};
use workspace_tools::standards::exception_management::{
    ApprovedExceptionRecord, DefaultExceptionMatcher, ExceptionDuration, ExceptionMatcher,
    ExceptionRegistry, ExceptionScope, InMemoryExceptionRegistry,
};

// Strategies for generating test data
fn arb_file_path() -> impl Strategy<Value = String> {
    r"[a-z0-9_/]+\.rs"
}

fn arb_standard_id() -> impl Strategy<Value = String> {
    r"[a-z0-9_-]+"
}

#[allow(dead_code)]
fn arb_workspace_id() -> impl Strategy<Value = String> {
    r"ws-[a-z0-9]+"
}

#[allow(dead_code)]
fn arb_developer_id() -> impl Strategy<Value = String> {
    r"dev-[a-z0-9]+"
}

#[allow(dead_code)]
fn arb_exception_scope(file_path: String) -> impl Strategy<Value = ExceptionScope> {
    prop_oneof![
        Just(ExceptionScope::SingleFile(file_path.clone())),
        Just(ExceptionScope::Project("project-1".to_string())),
        Just(ExceptionScope::Workspace),
    ]
}

fn create_test_violation(standard_id: String, file_path: String) -> StandardViolation {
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

// Property 10: Exception Matching
// For any violation and any active exception with matching scope and standard,
// the matcher should find the exception
proptest! {
    #[test]
    fn prop_exception_matching_finds_matching_exception(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create an exception with matching standard and file scope
        let exception = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::SingleFile(file_path.clone()),
        );
        registry.register_exception(&exception).unwrap();

        // Create a violation with matching standard and file
        let violation = create_test_violation(standard_id, file_path);

        // The matcher should find the exception
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_some());
        prop_assert_eq!(result.unwrap().id, "exc-1");
    }
}

// Property 10: Exception Matching - No match when standard differs
proptest! {
    #[test]
    fn prop_exception_matching_no_match_different_standard(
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
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 10: Exception Matching - No match when file differs
proptest! {
    #[test]
    fn prop_exception_matching_no_match_different_file(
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

        // The matcher should NOT find the exception
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 10: Exception Matching - Workspace scope matches any file
proptest! {
    #[test]
    fn prop_exception_matching_workspace_scope_matches_any_file(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create an exception with workspace scope
        let exception = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::Workspace,
        );
        registry.register_exception(&exception).unwrap();

        // Create a violation with any file
        let violation = create_test_violation(standard_id, file_path);

        // The matcher should find the exception
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_some());
    }
}

// Property 10: Exception Matching - Project scope matches files in project
proptest! {
    #[test]
    fn prop_exception_matching_project_scope_matches_project_files(
        standard_id in arb_standard_id(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create an exception with project scope
        let exception = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::Project("project-1".to_string()),
        );
        registry.register_exception(&exception).unwrap();

        // Create a violation in the project
        let violation = create_test_violation(
            standard_id,
            "project-1/src/main.rs".to_string(),
        );

        // The matcher should find the exception
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_some());
    }
}

// Property 10: Exception Matching - Project scope doesn't match other projects
proptest! {
    #[test]
    fn prop_exception_matching_project_scope_no_match_other_project(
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
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_none());
    }
}

// Property 10: Exception Matching - Expired exceptions don't match
proptest! {
    #[test]
    fn prop_exception_matching_expired_exception_no_match(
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

// Property 10: Exception Matching - Multiple exceptions, returns one match
proptest! {
    #[test]
    fn prop_exception_matching_multiple_exceptions_returns_match(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
    ) {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        // Create multiple exceptions
        let exc1 = create_test_exception(
            "exc-1".to_string(),
            standard_id.clone(),
            ExceptionScope::SingleFile(file_path.clone()),
        );
        let exc2 = create_test_exception(
            "exc-2".to_string(),
            standard_id.clone(),
            ExceptionScope::Workspace,
        );
        registry.register_exception(&exc1).unwrap();
        registry.register_exception(&exc2).unwrap();

        // Create a violation
        let violation = create_test_violation(standard_id, file_path);

        // The matcher should find one of the exceptions
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_some());
        let matched = result.unwrap();
        prop_assert!(matched.id == "exc-1" || matched.id == "exc-2");
    }
}

// Property 10: Exception Matching - Scope matching is consistent
proptest! {
    #[test]
    fn prop_exception_matching_scope_consistency(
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

        let violation = create_test_violation(standard_id, file_path.clone());

        // Check scope matching directly
        let scope_matches = matcher.matches_scope(&exception, &violation);
        prop_assert!(scope_matches);

        // Check that find_exception_for_violation also finds it
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_some());
    }
}

// Property 10: Exception Matching - Active status is checked
proptest! {
    #[test]
    fn prop_exception_matching_checks_active_status(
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

        // Check that is_active returns true for active exception
        prop_assert!(matcher.is_active(&exception));

        // Check that find_exception_for_violation finds it
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();
        prop_assert!(result.is_some());
    }
}
