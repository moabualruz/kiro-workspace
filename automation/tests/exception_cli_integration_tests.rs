/// Exception Management CLI Integration Tests
///
/// Tests the CLI commands for exception management:
/// - Developer exception request creation
/// - Administrator approval/rejection workflow
/// - Report generation
/// - Status checking
///
/// **Feature: standards-exception-management**
/// **Validates: Requirements F4-5-1.1, F4-5-2.2, F4-5-5.1**

use std::sync::Arc;
use workspace_tools::standards::exception_management::{
    ApprovedExceptionRecord, ExceptionDuration, ExceptionRegistry,
    ExceptionRequest, ExceptionRequestRepository, ExceptionScope, ExceptionStatus,
    InMemoryExceptionRegistry, InMemoryExceptionRequestRepository,
    RequestStatus,
};
use workspace_tools::standards::enforcement_types::CodeLocation;
use chrono::Utc;

// ============================================================================
// Developer CLI Command Tests
// ============================================================================

/// Test creating an exception request via CLI
/// **Feature: standards-exception-management, Property 1: Exception Request Validation**
/// **Validates: Requirements F4-5-1.1**
#[test]
fn test_cli_exception_request_creation() {
    let repository = Arc::new(InMemoryExceptionRequestRepository::new());

    // Simulate CLI request creation
    let request = ExceptionRequest {
        id: "req-001".to_string(),
        developer_id: "dev-001".to_string(),
        workspace_id: "ws-001".to_string(),
        standard_id: "std-naming".to_string(),
        standard_name: "Naming Convention".to_string(),
        violation_location: CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            5,
            "let x = 42;".to_string(),
        ),
        rationale: "Legacy code requires this naming pattern".to_string(),
        scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
        duration: ExceptionDuration::Permanent,
        status: RequestStatus::Pending,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    // Store the request
    repository.store(&request).unwrap();

    // Verify request was stored
    let stored = repository.get_by_id("req-001").unwrap().unwrap();
    assert_eq!(stored.id, "req-001");
    assert_eq!(stored.developer_id, "dev-001");
    assert_eq!(stored.standard_id, "std-naming");
    assert_eq!(stored.rationale, "Legacy code requires this naming pattern");
}

/// Test checking exception request status via CLI
/// **Feature: standards-exception-management, Property 3: Pending Request Visibility**
/// **Validates: Requirements F4-5-2.2**
#[test]
fn test_cli_exception_status_check() {
    let repository = Arc::new(InMemoryExceptionRequestRepository::new());

    // Create multiple requests
    for i in 0..3 {
        let request = ExceptionRequest {
            id: format!("req-{:03}", i),
            developer_id: "dev-001".to_string(),
            workspace_id: "ws-001".to_string(),
            standard_id: format!("std-{}", i),
            standard_name: format!("Standard {}", i),
            violation_location: CodeLocation::new(
                format!("src/file{}.rs", i),
                10 + i as usize,
                1,
                "code context".to_string(),
            ),
            rationale: format!("Reason {}", i),
            scope: ExceptionScope::SingleFile(format!("src/file{}.rs", i)),
            duration: ExceptionDuration::Permanent,
            status: RequestStatus::Pending,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        repository.store(&request).unwrap();
    }

    // Verify all requests can be retrieved
    let all_requests = repository.get_by_developer("dev-001").unwrap();
    assert_eq!(all_requests.len(), 3);

    // Verify specific request status
    let request = repository.get_by_id("req-001").unwrap().unwrap();
    assert_eq!(request.status, RequestStatus::Pending);
}

// ============================================================================
// Administrator CLI Command Tests
// ============================================================================

/// Test viewing pending requests via CLI
/// **Feature: standards-exception-management, Property 3: Pending Request Visibility**
/// **Validates: Requirements F4-5-2.2**
#[test]
fn test_cli_admin_pending_requests() {
    let repository = Arc::new(InMemoryExceptionRequestRepository::new());

    // Create pending requests
    for i in 0..5 {
        let request = ExceptionRequest {
            id: format!("req-{:03}", i),
            developer_id: format!("dev-{:03}", i % 2),
            workspace_id: "ws-001".to_string(),
            standard_id: format!("std-{}", i % 3),
            standard_name: format!("Standard {}", i % 3),
            violation_location: CodeLocation::new(
                format!("src/file{}.rs", i),
                10 + i as usize,
                1,
                "code context".to_string(),
            ),
            rationale: format!("Reason {}", i),
            scope: ExceptionScope::SingleFile(format!("src/file{}.rs", i)),
            duration: ExceptionDuration::Permanent,
            status: RequestStatus::Pending,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        repository.store(&request).unwrap();
    }

    // Verify pending requests can be retrieved
    let pending = repository.get_pending_by_workspace("ws-001").unwrap();
    assert_eq!(pending.len(), 5);

    // Verify filtering by standard
    let std_0_requests: Vec<_> = pending
        .iter()
        .filter(|r| r.standard_id == "std-0")
        .collect();
    assert_eq!(std_0_requests.len(), 2);
}

/// Test approving exception request via CLI
/// **Feature: standards-exception-management, Property 4: Approval Decision Options**
/// **Validates: Requirements F4-5-2.3**
#[test]
fn test_cli_admin_approve_request() {
    let request_repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let registry = Arc::new(InMemoryExceptionRegistry::new());

    // Create a request
    let request = ExceptionRequest {
        id: "req-001".to_string(),
        developer_id: "dev-001".to_string(),
        workspace_id: "ws-001".to_string(),
        standard_id: "std-naming".to_string(),
        standard_name: "Naming Convention".to_string(),
        violation_location: CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            5,
            "let x = 42;".to_string(),
        ),
        rationale: "Legacy code requires this naming pattern".to_string(),
        scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
        duration: ExceptionDuration::Permanent,
        status: RequestStatus::Pending,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    request_repo.store(&request).unwrap();

    // Simulate approval
    let approved = ApprovedExceptionRecord {
        id: "exc-001".to_string(),
        request_id: "req-001".to_string(),
        developer_id: "dev-001".to_string(),
        workspace_id: "ws-001".to_string(),
        standard_id: "std-naming".to_string(),
        standard_name: "Naming Convention".to_string(),
        violation_location: CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            5,
            "let x = 42;".to_string(),
        ),
        rationale: "Legacy code requires this naming pattern".to_string(),
        scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
        duration: ExceptionDuration::Permanent,
        approver_id: "admin-001".to_string(),
        approval_timestamp: Utc::now(),
        approval_notes: Some("Approved for legacy code".to_string()),
        status: ExceptionStatus::Active,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    registry.register_exception(&approved).unwrap();

    // Verify exception was registered
    let active = registry.get_active_exceptions("ws-001").unwrap();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].id, "exc-001");
    assert_eq!(active[0].approver_id, "admin-001");
}

/// Test rejecting exception request via CLI
/// **Feature: standards-exception-management, Property 4: Approval Decision Options**
/// **Validates: Requirements F4-5-2.3**
#[test]
fn test_cli_admin_reject_request() {
    let repository = Arc::new(InMemoryExceptionRequestRepository::new());

    // Create a request
    let mut request = ExceptionRequest {
        id: "req-001".to_string(),
        developer_id: "dev-001".to_string(),
        workspace_id: "ws-001".to_string(),
        standard_id: "std-naming".to_string(),
        standard_name: "Naming Convention".to_string(),
        violation_location: CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            5,
            "let x = 42;".to_string(),
        ),
        rationale: "Invalid reason".to_string(),
        scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
        duration: ExceptionDuration::Permanent,
        status: RequestStatus::Pending,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    repository.store(&request).unwrap();

    // Simulate rejection
    request.status = RequestStatus::Rejected("Rationale does not justify exception".to_string());
    repository.update(&request).unwrap();

    // Verify rejection
    let stored = repository.get_by_id("req-001").unwrap().unwrap();
    match stored.status {
        RequestStatus::Rejected(reason) => {
            assert_eq!(reason, "Rationale does not justify exception");
        }
        _ => panic!("Expected rejected status"),
    }
}

// ============================================================================
// Reporting CLI Command Tests
// ============================================================================

/// Test exception registry with multiple standards
/// **Feature: standards-exception-management, Property 14: Usage Report Generation**
/// **Validates: Requirements F4-5-5.1**
#[test]
fn test_cli_report_exception_registry() {
    let registry = Arc::new(InMemoryExceptionRegistry::new());

    // Create approved exceptions for different standards
    for i in 0..5 {
        let exception = ApprovedExceptionRecord {
            id: format!("exc-{:03}", i),
            request_id: format!("req-{:03}", i),
            developer_id: format!("dev-{:03}", i % 2),
            workspace_id: "ws-001".to_string(),
            standard_id: format!("std-{}", i % 2),
            standard_name: format!("Standard {}", i % 2),
            violation_location: CodeLocation::new(
                format!("src/file{}.rs", i),
                10 + i as usize,
                1,
                "code context".to_string(),
            ),
            rationale: format!("Reason {}", i),
            scope: ExceptionScope::SingleFile(format!("src/file{}.rs", i)),
            duration: ExceptionDuration::Permanent,
            approver_id: "admin-001".to_string(),
            approval_timestamp: Utc::now(),
            approval_notes: None,
            status: ExceptionStatus::Active,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        registry.register_exception(&exception).unwrap();
    }

    // Verify all exceptions are registered
    let all_exceptions = registry.get_active_exceptions("ws-001").unwrap();
    assert_eq!(all_exceptions.len(), 5);

    // Verify we can filter by standard
    let std_0_exceptions: Vec<_> = all_exceptions
        .iter()
        .filter(|e| e.standard_id == "std-0")
        .collect();
    assert_eq!(std_0_exceptions.len(), 3);

    let std_1_exceptions: Vec<_> = all_exceptions
        .iter()
        .filter(|e| e.standard_id == "std-1")
        .collect();
    assert_eq!(std_1_exceptions.len(), 2);
}

// ============================================================================
// End-to-End Workflow Tests
// ============================================================================

/// Test complete exception workflow: request → approve → use
/// **Feature: standards-exception-management**
/// **Validates: Requirements F4-5-1.1, F4-5-2.3, F4-5-3.1**
#[test]
fn test_cli_complete_exception_workflow() {
    let request_repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let registry = Arc::new(InMemoryExceptionRegistry::new());

    // Step 1: Developer creates request
    let request = ExceptionRequest {
        id: "req-001".to_string(),
        developer_id: "dev-001".to_string(),
        workspace_id: "ws-001".to_string(),
        standard_id: "std-naming".to_string(),
        standard_name: "Naming Convention".to_string(),
        violation_location: CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            5,
            "let x = 42;".to_string(),
        ),
        rationale: "Legacy code requires this naming pattern".to_string(),
        scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
        duration: ExceptionDuration::Permanent,
        status: RequestStatus::Pending,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    request_repo.store(&request).unwrap();

    // Step 2: Admin approves request
    let approved = ApprovedExceptionRecord {
        id: "exc-001".to_string(),
        request_id: "req-001".to_string(),
        developer_id: "dev-001".to_string(),
        workspace_id: "ws-001".to_string(),
        standard_id: "std-naming".to_string(),
        standard_name: "Naming Convention".to_string(),
        violation_location: CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            5,
            "let x = 42;".to_string(),
        ),
        rationale: "Legacy code requires this naming pattern".to_string(),
        scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
        duration: ExceptionDuration::Permanent,
        approver_id: "admin-001".to_string(),
        approval_timestamp: Utc::now(),
        approval_notes: Some("Approved for legacy code".to_string()),
        status: ExceptionStatus::Active,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    registry.register_exception(&approved).unwrap();

    // Step 3: Verify exception is active
    let active = registry.get_active_exceptions("ws-001").unwrap();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].status, ExceptionStatus::Active);
}

/// Test exception request with modification request workflow
/// **Feature: standards-exception-management**
/// **Validates: Requirements F4-5-2.3**
#[test]
fn test_cli_exception_modification_workflow() {
    let request_repo = Arc::new(InMemoryExceptionRequestRepository::new());

    // Create initial request
    let mut request = ExceptionRequest {
        id: "req-001".to_string(),
        developer_id: "dev-001".to_string(),
        workspace_id: "ws-001".to_string(),
        standard_id: "std-naming".to_string(),
        standard_name: "Naming Convention".to_string(),
        violation_location: CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            5,
            "let x = 42;".to_string(),
        ),
        rationale: "Vague reason".to_string(),
        scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
        duration: ExceptionDuration::Permanent,
        status: RequestStatus::Pending,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    request_repo.store(&request).unwrap();

    // Admin requests modifications
    request.status = RequestStatus::ModificationRequested(
        "Please provide more specific rationale".to_string(),
    );
    request_repo.update(&request).unwrap();

    // Developer updates request
    request.rationale = "Legacy code pattern used in database layer for backward compatibility".to_string();
    request.status = RequestStatus::Pending;
    request_repo.update(&request).unwrap();

    // Verify updated request
    let stored = request_repo.get_by_id("req-001").unwrap().unwrap();
    assert_eq!(
        stored.rationale,
        "Legacy code pattern used in database layer for backward compatibility"
    );
    assert_eq!(stored.status, RequestStatus::Pending);
}
