use chrono::Utc;
use workspace_tools::standards::enforcement_types::{
    CodeLocation, StandardViolation, ViolationSeverity,
};
use workspace_tools::standards::exception_management::{
    CreateExceptionRequest, ExceptionDuration, ExceptionScope, RequestStatus,
};
use workspace_tools::standards::exceptions::DefaultExceptionManager;
use workspace_tools::standards::ExceptionManager;

fn create_test_request(
    developer_id: &str,
    workspace_id: &str,
    standard_id: &str,
    file_path: &str,
) -> CreateExceptionRequest {
    CreateExceptionRequest {
        developer_id: developer_id.to_string(),
        workspace_id: workspace_id.to_string(),
        standard_id: standard_id.to_string(),
        standard_name: format!("Standard {}", standard_id),
        violation_location: CodeLocation::new(file_path.to_string(), 10, 5, "context".to_string()),
        rationale: "This is a valid rationale for the exception".to_string(),
        scope: ExceptionScope::SingleFile(file_path.to_string()),
        duration: ExceptionDuration::Permanent,
    }
}

fn create_test_violation(standard_id: &str, file_path: &str) -> StandardViolation {
    StandardViolation::new(
        standard_id.to_string(),
        format!("Standard {}", standard_id),
        "rule-1".to_string(),
        ViolationSeverity::Error,
        CodeLocation::new(file_path.to_string(), 10, 5, "context".to_string()),
        "Test violation".to_string(),
        "code snippet".to_string(),
    )
}

// ============================================================================
// REQUEST HANDLING TESTS
// ============================================================================

#[test]
fn test_request_exception_creates_pending_request() {
    let manager = DefaultExceptionManager::new();
    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");

    let result = manager.request_exception(request);
    assert!(result.is_ok());

    let exception_request = result.unwrap();
    assert_eq!(exception_request.developer_id, "dev-1");
    assert_eq!(exception_request.workspace_id, "ws-1");
    assert_eq!(exception_request.standard_id, "std-1");
    assert_eq!(exception_request.status, RequestStatus::Pending);
}

#[test]
fn test_request_exception_with_invalid_developer_id() {
    let manager = DefaultExceptionManager::new();
    let mut request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    request.developer_id = String::new();

    let result = manager.request_exception(request);
    assert!(result.is_err());
}

#[test]
fn test_request_exception_with_invalid_workspace_id() {
    let manager = DefaultExceptionManager::new();
    let mut request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    request.workspace_id = String::new();

    let result = manager.request_exception(request);
    assert!(result.is_err());
}

#[test]
fn test_request_exception_with_invalid_standard_id() {
    let manager = DefaultExceptionManager::new();
    let mut request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    request.standard_id = String::new();

    let result = manager.request_exception(request);
    assert!(result.is_err());
}

#[test]
fn test_request_exception_with_short_rationale() {
    let manager = DefaultExceptionManager::new();
    let mut request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    request.rationale = "short".to_string();

    let result = manager.request_exception(request);
    assert!(result.is_err());
}

#[test]
fn test_request_exception_with_long_rationale() {
    let manager = DefaultExceptionManager::new();
    let mut request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    request.rationale = "a".repeat(1001);

    let result = manager.request_exception(request);
    assert!(result.is_err());
}

#[test]
fn test_request_exception_with_invalid_scope() {
    let manager = DefaultExceptionManager::new();
    let mut request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    request.scope = ExceptionScope::SingleFile(String::new());

    let result = manager.request_exception(request);
    assert!(result.is_err());
}

#[test]
fn test_request_exception_with_past_expiration() {
    let manager = DefaultExceptionManager::new();
    let mut request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    request.duration = ExceptionDuration::TimeLimited {
        expires_at: Utc::now() - chrono::Duration::days(1),
    };

    let result = manager.request_exception(request);
    assert!(result.is_err());
}

#[test]
fn test_request_exception_with_future_expiration() {
    let manager = DefaultExceptionManager::new();
    let mut request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    request.duration = ExceptionDuration::TimeLimited {
        expires_at: Utc::now() + chrono::Duration::days(1),
    };

    let result = manager.request_exception(request);
    assert!(result.is_ok());
}

#[test]
fn test_get_request_returns_stored_request() {
    let manager = DefaultExceptionManager::new();
    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");

    let exception_request = manager.request_exception(request).unwrap();
    let retrieved = manager.get_request(&exception_request.id).unwrap();

    assert!(retrieved.is_some());
    assert_eq!(retrieved.unwrap().id, exception_request.id);
}

#[test]
fn test_get_request_returns_none_for_nonexistent() {
    let manager = DefaultExceptionManager::new();
    let result = manager.get_request("nonexistent").unwrap();
    assert!(result.is_none());
}

// ============================================================================
// APPROVAL WORKFLOW TESTS
// ============================================================================

#[test]
fn test_list_pending_exceptions_returns_pending_requests() {
    let manager = DefaultExceptionManager::new();
    let request1 = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    let request2 = create_test_request("dev-2", "ws-1", "std-2", "src/other.rs");

    manager.request_exception(request1).unwrap();
    manager.request_exception(request2).unwrap();

    let pending = manager.list_pending_exceptions("ws-1").unwrap();
    assert_eq!(pending.len(), 2);
}

#[test]
fn test_list_pending_exceptions_excludes_approved() {
    let manager = DefaultExceptionManager::new();
    let request1 = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    let request2 = create_test_request("dev-2", "ws-1", "std-2", "src/other.rs");

    let exc1 = manager.request_exception(request1).unwrap();
    manager.request_exception(request2).unwrap();

    manager
        .approve_exception(&exc1.id, "admin-1", None)
        .unwrap();

    let pending = manager.list_pending_exceptions("ws-1").unwrap();
    assert_eq!(pending.len(), 1);
}

#[test]
fn test_approve_exception_creates_approved_record() {
    let manager = DefaultExceptionManager::new();
    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");

    let exception_request = manager.request_exception(request).unwrap();
    let result = manager.approve_exception(&exception_request.id, "admin-1", None);

    assert!(result.is_ok());

    let approved = result.unwrap();
    assert_eq!(approved.approver_id, "admin-1");
    assert_eq!(approved.developer_id, "dev-1");
    assert_eq!(approved.request_id, exception_request.id);
}

#[test]
fn test_approve_exception_with_notes() {
    let manager = DefaultExceptionManager::new();
    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");

    let exception_request = manager.request_exception(request).unwrap();
    let result = manager.approve_exception(
        &exception_request.id,
        "admin-1",
        Some("Approved for legacy code".to_string()),
    );

    assert!(result.is_ok());

    let approved = result.unwrap();
    assert_eq!(
        approved.approval_notes,
        Some("Approved for legacy code".to_string())
    );
}

#[test]
fn test_approve_exception_nonexistent_request() {
    let manager = DefaultExceptionManager::new();
    let result = manager.approve_exception("nonexistent", "admin-1", None);
    assert!(result.is_err());
}

#[test]
fn test_reject_exception_updates_status() {
    let manager = DefaultExceptionManager::new();
    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");

    let exception_request = manager.request_exception(request).unwrap();
    let result = manager.reject_exception(
        &exception_request.id,
        "admin-1",
        "Not justified".to_string(),
    );

    assert!(result.is_ok());

    let updated = manager.get_request(&exception_request.id).unwrap().unwrap();
    assert!(matches!(updated.status, RequestStatus::Rejected(_)));
}

#[test]
fn test_reject_exception_nonexistent_request() {
    let manager = DefaultExceptionManager::new();
    let result = manager.reject_exception("nonexistent", "admin-1", "Not justified".to_string());
    assert!(result.is_err());
}

#[test]
fn test_request_modifications_updates_status() {
    let manager = DefaultExceptionManager::new();
    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");

    let exception_request = manager.request_exception(request).unwrap();
    let result = manager.request_modifications(
        &exception_request.id,
        "admin-1",
        "Please provide more details".to_string(),
    );

    assert!(result.is_ok());

    let updated = manager.get_request(&exception_request.id).unwrap().unwrap();
    assert!(matches!(
        updated.status,
        RequestStatus::ModificationRequested(_)
    ));
}

#[test]
fn test_request_modifications_nonexistent_request() {
    let manager = DefaultExceptionManager::new();
    let result = manager.request_modifications(
        "nonexistent",
        "admin-1",
        "Please provide more details".to_string(),
    );
    assert!(result.is_err());
}

// ============================================================================
// SCOPE ENFORCEMENT TESTS
// ============================================================================

#[test]
fn test_check_exception_finds_matching_single_file_exception() {
    let manager = DefaultExceptionManager::new();
    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");

    let exception_request = manager.request_exception(request).unwrap();
    manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();

    let violation = create_test_violation("std-1", "src/main.rs");
    let result = manager.check_exception(&violation, "ws-1").unwrap();

    assert!(result.is_some());
    assert_eq!(result.unwrap().standard_id, "std-1");
}

#[test]
fn test_check_exception_does_not_match_different_file() {
    let manager = DefaultExceptionManager::new();
    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");

    let exception_request = manager.request_exception(request).unwrap();
    manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();

    let violation = create_test_violation("std-1", "src/other.rs");
    let result = manager.check_exception(&violation, "ws-1").unwrap();

    assert!(result.is_none());
}

#[test]
fn test_check_exception_does_not_match_different_standard() {
    let manager = DefaultExceptionManager::new();
    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");

    let exception_request = manager.request_exception(request).unwrap();
    manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();

    let violation = create_test_violation("std-2", "src/main.rs");
    let result = manager.check_exception(&violation, "ws-1").unwrap();

    assert!(result.is_none());
}

#[test]
fn test_check_exception_with_project_scope() {
    let manager = DefaultExceptionManager::new();
    let mut request = create_test_request("dev-1", "ws-1", "std-1", "project-1/src/main.rs");
    request.scope = ExceptionScope::Project("project-1".to_string());

    let exception_request = manager.request_exception(request).unwrap();
    manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();

    let violation = create_test_violation("std-1", "project-1/src/other.rs");
    let result = manager.check_exception(&violation, "ws-1").unwrap();

    assert!(result.is_some());
}

#[test]
fn test_check_exception_with_workspace_scope() {
    let manager = DefaultExceptionManager::new();
    let mut request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    request.scope = ExceptionScope::Workspace;

    let exception_request = manager.request_exception(request).unwrap();
    manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();

    let violation = create_test_violation("std-1", "any/path/file.rs");
    let result = manager.check_exception(&violation, "ws-1").unwrap();

    assert!(result.is_some());
}

#[test]
fn test_check_exception_ignores_expired_exceptions() {
    let manager = DefaultExceptionManager::new();
    let mut request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    request.duration = ExceptionDuration::TimeLimited {
        expires_at: Utc::now() - chrono::Duration::days(1),
    };

    // This should fail because the expiration is in the past
    let result = manager.request_exception(request);
    assert!(result.is_err());
}

// ============================================================================
// EXCEPTION TRACKING TESTS
// ============================================================================

#[test]
fn test_list_active_exceptions_returns_approved_exceptions() {
    let manager = DefaultExceptionManager::new();
    let request1 = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    let request2 = create_test_request("dev-2", "ws-1", "std-2", "src/other.rs");

    let exc1 = manager.request_exception(request1).unwrap();
    let exc2 = manager.request_exception(request2).unwrap();

    manager
        .approve_exception(&exc1.id, "admin-1", None)
        .unwrap();
    manager
        .approve_exception(&exc2.id, "admin-1", None)
        .unwrap();

    let active = manager.list_active_exceptions("ws-1").unwrap();
    assert_eq!(active.len(), 2);
}

#[test]
fn test_list_active_exceptions_excludes_pending() {
    let manager = DefaultExceptionManager::new();
    let request1 = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    let request2 = create_test_request("dev-2", "ws-1", "std-2", "src/other.rs");

    let exc1 = manager.request_exception(request1).unwrap();
    manager.request_exception(request2).unwrap();

    manager
        .approve_exception(&exc1.id, "admin-1", None)
        .unwrap();

    let active = manager.list_active_exceptions("ws-1").unwrap();
    assert_eq!(active.len(), 1);
}

#[test]
fn test_get_exception_returns_approved_exception() {
    let manager = DefaultExceptionManager::new();
    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");

    let exception_request = manager.request_exception(request).unwrap();
    let approved = manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();

    let result = manager.get_exception(&approved.id).unwrap();
    assert!(result.is_some());
    assert_eq!(result.unwrap().id, approved.id);
}

#[test]
fn test_get_exception_returns_none_for_nonexistent() {
    let manager = DefaultExceptionManager::new();
    let result = manager.get_exception("nonexistent").unwrap();
    assert!(result.is_none());
}

#[test]
fn test_revoke_exception_updates_status() {
    let manager = DefaultExceptionManager::new();
    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");

    let exception_request = manager.request_exception(request).unwrap();
    let approved = manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();

    let result = manager.revoke_exception(&approved.id, "No longer needed".to_string());
    assert!(result.is_ok());

    let revoked = manager.get_exception(&approved.id).unwrap().unwrap();
    assert!(matches!(
        revoked.status,
        workspace_tools::standards::exception_management::ExceptionStatus::Revoked(_)
    ));
}

#[test]
fn test_revoke_exception_nonexistent() {
    let manager = DefaultExceptionManager::new();
    let result = manager.revoke_exception("nonexistent", "No longer needed".to_string());
    assert!(result.is_err());
}

// ============================================================================
// INTEGRATION TESTS
// ============================================================================

#[test]
fn test_full_exception_workflow() {
    let manager = DefaultExceptionManager::new();

    // Step 1: Developer requests exception
    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    let exception_request = manager.request_exception(request).unwrap();
    assert_eq!(exception_request.status, RequestStatus::Pending);

    // Step 2: Admin lists pending requests
    let pending = manager.list_pending_exceptions("ws-1").unwrap();
    assert_eq!(pending.len(), 1);

    // Step 3: Admin approves exception
    let approved = manager
        .approve_exception(&exception_request.id, "admin-1", None)
        .unwrap();
    assert_eq!(approved.approver_id, "admin-1");

    // Step 4: Exception is now active
    let active = manager.list_active_exceptions("ws-1").unwrap();
    assert_eq!(active.len(), 1);

    // Step 5: Violation check finds the exception
    let violation = create_test_violation("std-1", "src/main.rs");
    let found = manager.check_exception(&violation, "ws-1").unwrap();
    assert!(found.is_some());

    // Step 6: Admin can revoke the exception
    manager
        .revoke_exception(&approved.id, "No longer needed".to_string())
        .unwrap();
    let revoked = manager.get_exception(&approved.id).unwrap().unwrap();
    assert!(matches!(
        revoked.status,
        workspace_tools::standards::exception_management::ExceptionStatus::Revoked(_)
    ));
}

#[test]
fn test_multiple_exceptions_for_same_standard() {
    let manager = DefaultExceptionManager::new();

    // Create two exceptions for the same standard but different files
    let request1 = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    let request2 = create_test_request("dev-2", "ws-1", "std-1", "src/other.rs");

    let exc1 = manager.request_exception(request1).unwrap();
    let exc2 = manager.request_exception(request2).unwrap();

    manager
        .approve_exception(&exc1.id, "admin-1", None)
        .unwrap();
    manager
        .approve_exception(&exc2.id, "admin-1", None)
        .unwrap();

    // Check that violations in different files find their respective exceptions
    let violation1 = create_test_violation("std-1", "src/main.rs");
    let found1 = manager.check_exception(&violation1, "ws-1").unwrap();
    assert!(found1.is_some());

    let violation2 = create_test_violation("std-1", "src/other.rs");
    let found2 = manager.check_exception(&violation2, "ws-1").unwrap();
    assert!(found2.is_some());

    // Violations in other files should not find exceptions
    let violation3 = create_test_violation("std-1", "src/third.rs");
    let found3 = manager.check_exception(&violation3, "ws-1").unwrap();
    assert!(found3.is_none());
}

#[test]
fn test_exception_request_rejection_workflow() {
    let manager = DefaultExceptionManager::new();

    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    let exception_request = manager.request_exception(request).unwrap();

    // Admin rejects the request
    manager
        .reject_exception(
            &exception_request.id,
            "admin-1",
            "Not justified".to_string(),
        )
        .unwrap();

    // Request should be rejected
    let updated = manager.get_request(&exception_request.id).unwrap().unwrap();
    assert!(matches!(updated.status, RequestStatus::Rejected(_)));

    // No active exceptions should exist
    let active = manager.list_active_exceptions("ws-1").unwrap();
    assert_eq!(active.len(), 0);
}

#[test]
fn test_exception_request_modification_workflow() {
    let manager = DefaultExceptionManager::new();

    let request = create_test_request("dev-1", "ws-1", "std-1", "src/main.rs");
    let exception_request = manager.request_exception(request).unwrap();

    // Admin requests modifications
    manager
        .request_modifications(
            &exception_request.id,
            "admin-1",
            "Please provide more details about the business case".to_string(),
        )
        .unwrap();

    // Request should be in modification requested state
    let updated = manager.get_request(&exception_request.id).unwrap().unwrap();
    assert!(matches!(
        updated.status,
        RequestStatus::ModificationRequested(_)
    ));

    // No active exceptions should exist
    let active = manager.list_active_exceptions("ws-1").unwrap();
    assert_eq!(active.len(), 0);
}
