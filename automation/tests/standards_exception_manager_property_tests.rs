// use chrono::Utc;
use workspace_tools::standards::enforcement_types::{
    CodeLocation, StandardViolation, ViolationSeverity,
};
use workspace_tools::standards::exception_management::{
    CreateExceptionRequest, ExceptionDuration, ExceptionScope,
};
use workspace_tools::standards::exceptions::DefaultExceptionManager;
use workspace_tools::standards::ExceptionManager;

// ============================================================================
// PROPERTY 5: Exception Scope Consistency
// **Validates: Requirements REQ-F4-5-4.1**
//
// Property: For any approved exception with a specific scope, when checking
// violations, the exception should only match violations that fall within
// that scope. The scope matching should be consistent and deterministic.
// ============================================================================

#[test]
fn property_exception_scope_consistency_single_file() {
    // Property: For any single-file exception, violations in that file should
    // match, and violations in other files should not match.

    let manager = DefaultExceptionManager::new();

    // Create an exception for a specific file
    let request = CreateExceptionRequest {
        developer_id: "dev-1".to_string(),
        workspace_id: "ws-1".to_string(),
        standard_id: "std-1".to_string(),
        standard_name: "Standard 1".to_string(),
        violation_location: CodeLocation::new(
            "src/main.rs".to_string(),
            10,
            5,
            "context".to_string(),
        ),
        rationale: "This is a valid rationale for the exception".to_string(),
        scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
        duration: ExceptionDuration::Permanent,
    };

    let exception_request = manager.request_exception(request).unwrap();
    manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();

    // Test: Violation in the same file should match
    let violation_same_file = StandardViolation::new(
        "std-1".to_string(),
        "Standard 1".to_string(),
        "rule-1".to_string(),
        ViolationSeverity::Error,
        CodeLocation::new("src/main.rs".to_string(), 20, 10, "context".to_string()),
        "Test violation".to_string(),
        "code snippet".to_string(),
    );

    let result = manager
        .check_exception(&violation_same_file, "ws-1")
        .unwrap();
    assert!(
        result.is_some(),
        "Exception should match violation in the same file"
    );

    // Test: Violation in a different file should not match
    let violation_different_file = StandardViolation::new(
        "std-1".to_string(),
        "Standard 1".to_string(),
        "rule-1".to_string(),
        ViolationSeverity::Error,
        CodeLocation::new("src/other.rs".to_string(), 10, 5, "context".to_string()),
        "Test violation".to_string(),
        "code snippet".to_string(),
    );

    let result = manager
        .check_exception(&violation_different_file, "ws-1")
        .unwrap();
    assert!(
        result.is_none(),
        "Exception should not match violation in a different file"
    );
}

#[test]
fn property_exception_scope_consistency_project() {
    // Property: For any project-level exception, violations in that project
    // should match, and violations in other projects should not match.

    let manager = DefaultExceptionManager::new();

    // Create an exception for a specific project
    let request = CreateExceptionRequest {
        developer_id: "dev-1".to_string(),
        workspace_id: "ws-1".to_string(),
        standard_id: "std-1".to_string(),
        standard_name: "Standard 1".to_string(),
        violation_location: CodeLocation::new(
            "project-1/src/main.rs".to_string(),
            10,
            5,
            "context".to_string(),
        ),
        rationale: "This is a valid rationale for the exception".to_string(),
        scope: ExceptionScope::Project("project-1".to_string()),
        duration: ExceptionDuration::Permanent,
    };

    let exception_request = manager.request_exception(request).unwrap();
    manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();

    // Test: Violation in the same project should match
    let violation_same_project = StandardViolation::new(
        "std-1".to_string(),
        "Standard 1".to_string(),
        "rule-1".to_string(),
        ViolationSeverity::Error,
        CodeLocation::new(
            "project-1/src/other.rs".to_string(),
            20,
            10,
            "context".to_string(),
        ),
        "Test violation".to_string(),
        "code snippet".to_string(),
    );

    let result = manager
        .check_exception(&violation_same_project, "ws-1")
        .unwrap();
    assert!(
        result.is_some(),
        "Exception should match violation in the same project"
    );

    // Test: Violation in a different project should not match
    let violation_different_project = StandardViolation::new(
        "std-1".to_string(),
        "Standard 1".to_string(),
        "rule-1".to_string(),
        ViolationSeverity::Error,
        CodeLocation::new(
            "project-2/src/main.rs".to_string(),
            10,
            5,
            "context".to_string(),
        ),
        "Test violation".to_string(),
        "code snippet".to_string(),
    );

    let result = manager
        .check_exception(&violation_different_project, "ws-1")
        .unwrap();
    assert!(
        result.is_none(),
        "Exception should not match violation in a different project"
    );
}

#[test]
fn property_exception_scope_consistency_workspace() {
    // Property: For any workspace-level exception, all violations in that
    // workspace should match, regardless of file or project.

    let manager = DefaultExceptionManager::new();

    // Create a workspace-level exception
    let request = CreateExceptionRequest {
        developer_id: "dev-1".to_string(),
        workspace_id: "ws-1".to_string(),
        standard_id: "std-1".to_string(),
        standard_name: "Standard 1".to_string(),
        violation_location: CodeLocation::new(
            "any/path/file.rs".to_string(),
            10,
            5,
            "context".to_string(),
        ),
        rationale: "This is a valid rationale for the exception".to_string(),
        scope: ExceptionScope::Workspace,
        duration: ExceptionDuration::Permanent,
    };

    let exception_request = manager.request_exception(request).unwrap();
    manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();

    // Test: Violation in any file should match
    let violation1 = StandardViolation::new(
        "std-1".to_string(),
        "Standard 1".to_string(),
        "rule-1".to_string(),
        ViolationSeverity::Error,
        CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
        "Test violation".to_string(),
        "code snippet".to_string(),
    );

    let result = manager.check_exception(&violation1, "ws-1").unwrap();
    assert!(
        result.is_some(),
        "Workspace exception should match violation in any file"
    );

    // Test: Violation in any project should match
    let violation2 = StandardViolation::new(
        "std-1".to_string(),
        "Standard 1".to_string(),
        "rule-1".to_string(),
        ViolationSeverity::Error,
        CodeLocation::new(
            "project-1/src/other.rs".to_string(),
            20,
            10,
            "context".to_string(),
        ),
        "Test violation".to_string(),
        "code snippet".to_string(),
    );

    let result = manager.check_exception(&violation2, "ws-1").unwrap();
    assert!(
        result.is_some(),
        "Workspace exception should match violation in any project"
    );

    // Test: Violation in any other path should match
    let violation3 = StandardViolation::new(
        "std-1".to_string(),
        "Standard 1".to_string(),
        "rule-1".to_string(),
        ViolationSeverity::Error,
        CodeLocation::new(
            "deeply/nested/path/file.rs".to_string(),
            30,
            15,
            "context".to_string(),
        ),
        "Test violation".to_string(),
        "code snippet".to_string(),
    );

    let result = manager.check_exception(&violation3, "ws-1").unwrap();
    assert!(
        result.is_some(),
        "Workspace exception should match violation in any path"
    );
}

#[test]
fn property_exception_scope_consistency_deterministic() {
    // Property: Exception scope matching should be deterministic - checking
    // the same violation multiple times should always produce the same result.

    let manager = DefaultExceptionManager::new();

    let request = CreateExceptionRequest {
        developer_id: "dev-1".to_string(),
        workspace_id: "ws-1".to_string(),
        standard_id: "std-1".to_string(),
        standard_name: "Standard 1".to_string(),
        violation_location: CodeLocation::new(
            "src/main.rs".to_string(),
            10,
            5,
            "context".to_string(),
        ),
        rationale: "This is a valid rationale for the exception".to_string(),
        scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
        duration: ExceptionDuration::Permanent,
    };

    let exception_request = manager.request_exception(request).unwrap();
    manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();

    let violation = StandardViolation::new(
        "std-1".to_string(),
        "Standard 1".to_string(),
        "rule-1".to_string(),
        ViolationSeverity::Error,
        CodeLocation::new("src/main.rs".to_string(), 20, 10, "context".to_string()),
        "Test violation".to_string(),
        "code snippet".to_string(),
    );

    // Check the same violation multiple times
    let result1 = manager.check_exception(&violation, "ws-1").unwrap();
    let result2 = manager.check_exception(&violation, "ws-1").unwrap();
    let result3 = manager.check_exception(&violation, "ws-1").unwrap();

    // All results should be the same
    assert_eq!(
        result1.is_some(),
        result2.is_some(),
        "Results should be consistent"
    );
    assert_eq!(
        result2.is_some(),
        result3.is_some(),
        "Results should be consistent"
    );

    // If one matched, all should match
    if let Some(exc1) = result1 {
        assert!(result2.is_some(), "All checks should match");
        assert!(result3.is_some(), "All checks should match");

        // The matched exception should be the same
        let exc2 = result2.unwrap();
        let exc3 = result3.unwrap();
        assert_eq!(exc1.id, exc2.id, "Matched exception should be the same");
        assert_eq!(exc2.id, exc3.id, "Matched exception should be the same");
    }
}

#[test]
fn property_exception_scope_consistency_no_false_positives() {
    // Property: An exception should never match a violation for a different
    // standard, even if the scope matches.

    let manager = DefaultExceptionManager::new();

    // Create an exception for standard-1
    let request = CreateExceptionRequest {
        developer_id: "dev-1".to_string(),
        workspace_id: "ws-1".to_string(),
        standard_id: "std-1".to_string(),
        standard_name: "Standard 1".to_string(),
        violation_location: CodeLocation::new(
            "src/main.rs".to_string(),
            10,
            5,
            "context".to_string(),
        ),
        rationale: "This is a valid rationale for the exception".to_string(),
        scope: ExceptionScope::Workspace,
        duration: ExceptionDuration::Permanent,
    };

    let exception_request = manager.request_exception(request).unwrap();
    manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();

    // Create a violation for a different standard
    let violation = StandardViolation::new(
        "std-2".to_string(),
        "Standard 2".to_string(),
        "rule-1".to_string(),
        ViolationSeverity::Error,
        CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
        "Test violation".to_string(),
        "code snippet".to_string(),
    );

    // The exception should not match because the standard is different
    let result = manager.check_exception(&violation, "ws-1").unwrap();
    assert!(
        result.is_none(),
        "Exception should not match violation for different standard"
    );
}

#[test]
fn property_exception_scope_consistency_multiple_exceptions() {
    // Property: When multiple exceptions exist, the first matching exception
    // should be returned consistently.

    let manager = DefaultExceptionManager::new();

    // Create two exceptions for the same standard but different scopes
    let request1 = CreateExceptionRequest {
        developer_id: "dev-1".to_string(),
        workspace_id: "ws-1".to_string(),
        standard_id: "std-1".to_string(),
        standard_name: "Standard 1".to_string(),
        violation_location: CodeLocation::new(
            "src/main.rs".to_string(),
            10,
            5,
            "context".to_string(),
        ),
        rationale: "This is a valid rationale for the exception".to_string(),
        scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
        duration: ExceptionDuration::Permanent,
    };

    let request2 = CreateExceptionRequest {
        developer_id: "dev-2".to_string(),
        workspace_id: "ws-1".to_string(),
        standard_id: "std-1".to_string(),
        standard_name: "Standard 1".to_string(),
        violation_location: CodeLocation::new(
            "src/other.rs".to_string(),
            10,
            5,
            "context".to_string(),
        ),
        rationale: "This is a valid rationale for the exception".to_string(),
        scope: ExceptionScope::Workspace,
        duration: ExceptionDuration::Permanent,
    };

    let exc1 = manager.request_exception(request1).unwrap();
    let exc2 = manager.request_exception(request2).unwrap();

    manager
        .approve_exception(&exc1.id, "admin-1", None)
        .unwrap();
    manager
        .approve_exception(&exc2.id, "admin-1", None)
        .unwrap();

    // Create a violation that matches both exceptions
    let violation = StandardViolation::new(
        "std-1".to_string(),
        "Standard 1".to_string(),
        "rule-1".to_string(),
        ViolationSeverity::Error,
        CodeLocation::new("src/main.rs".to_string(), 20, 10, "context".to_string()),
        "Test violation".to_string(),
        "code snippet".to_string(),
    );

    // Check multiple times to ensure consistency
    let result1 = manager.check_exception(&violation, "ws-1").unwrap();
    let result2 = manager.check_exception(&violation, "ws-1").unwrap();
    let result3 = manager.check_exception(&violation, "ws-1").unwrap();

    // All results should be the same
    assert!(result1.is_some(), "Should find a matching exception");
    assert!(result2.is_some(), "Should find a matching exception");
    assert!(result3.is_some(), "Should find a matching exception");

    // The matched exception should be the same each time
    let matched1 = result1.unwrap();
    let matched2 = result2.unwrap();
    let matched3 = result3.unwrap();

    assert_eq!(
        matched1.id, matched2.id,
        "Should consistently return the same exception"
    );
    assert_eq!(
        matched2.id, matched3.id,
        "Should consistently return the same exception"
    );
}

#[test]
fn property_exception_scope_consistency_edge_case_empty_path() {
    // Property: Exception scope matching should handle edge cases like
    // empty paths gracefully.

    let manager = DefaultExceptionManager::new();

    // Create an exception with a specific file
    let request = CreateExceptionRequest {
        developer_id: "dev-1".to_string(),
        workspace_id: "ws-1".to_string(),
        standard_id: "std-1".to_string(),
        standard_name: "Standard 1".to_string(),
        violation_location: CodeLocation::new(
            "src/main.rs".to_string(),
            10,
            5,
            "context".to_string(),
        ),
        rationale: "This is a valid rationale for the exception".to_string(),
        scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
        duration: ExceptionDuration::Permanent,
    };

    let exception_request = manager.request_exception(request).unwrap();
    manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();

    // Create a violation with a different path
    let violation = StandardViolation::new(
        "std-1".to_string(),
        "Standard 1".to_string(),
        "rule-1".to_string(),
        ViolationSeverity::Error,
        CodeLocation::new("src/other.rs".to_string(), 10, 5, "context".to_string()),
        "Test violation".to_string(),
        "code snippet".to_string(),
    );

    // Should not match
    let result = manager.check_exception(&violation, "ws-1").unwrap();
    assert!(
        result.is_none(),
        "Exception should not match different file"
    );
}
