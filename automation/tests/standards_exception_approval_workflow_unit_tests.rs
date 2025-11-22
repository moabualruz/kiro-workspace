use std::sync::Arc;
use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::exception_management::{
    ApprovalDecision, CreateExceptionRequest, DefaultExceptionApprovalWorkflow,
    DefaultExceptionRequestHandler, DefaultNotificationService, ExceptionApprovalWorkflow,
    ExceptionDuration, ExceptionRequestHandler, ExceptionRequestRepository, ExceptionScope,
    ExceptionStatus, InMemoryExceptionRequestRepository, RequestStatus,
};

fn create_valid_request(
    _id: &str,
    developer_id: &str,
    workspace_id: &str,
    standard_id: &str,
) -> CreateExceptionRequest {
    CreateExceptionRequest {
        developer_id: developer_id.to_string(),
        workspace_id: workspace_id.to_string(),
        standard_id: standard_id.to_string(),
        standard_name: format!("Standard {}", standard_id),
        violation_location: CodeLocation::new(
            "src/main.rs".to_string(),
            10,
            5,
            "context".to_string(),
        ),
        rationale: "This is a valid rationale for the exception".to_string(),
        scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
        duration: ExceptionDuration::Permanent,
    }
}

/// Test routing to administrator
#[test]
fn test_routing_to_administrator() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();

    let result = workflow.route_to_admin(&request);
    assert!(result.is_ok());
}

/// Test pending request retrieval
#[test]
fn test_pending_request_retrieval() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();
    let request_id = request.id.clone();

    repo.store(&request).unwrap();

    let pending = workflow.get_pending_requests("ws-1").unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].id, request_id);
}

/// Test approval decision
#[test]
fn test_approval_decision() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();
    let request_id = request.id.clone();

    repo.store(&request).unwrap();

    let result = workflow.approve_exception(&request_id, "admin-1", None);
    assert!(result.is_ok());

    let approved = result.unwrap();
    assert_eq!(approved.request_id, request_id);
    assert_eq!(approved.approver_id, "admin-1");
    assert_eq!(approved.developer_id, "dev-1");
    assert_eq!(approved.status, ExceptionStatus::Active);
}

/// Test approval decision with notes
#[test]
fn test_approval_decision_with_notes() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();
    let request_id = request.id.clone();

    repo.store(&request).unwrap();

    let result = workflow.approve_exception(
        &request_id,
        "admin-1",
        Some("Approved for this use case".to_string()),
    );
    assert!(result.is_ok());

    let approved = result.unwrap();
    assert_eq!(
        approved.approval_notes,
        Some("Approved for this use case".to_string())
    );
}

/// Test rejection decision
#[test]
fn test_rejection_decision() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();
    let request_id = request.id.clone();

    repo.store(&request).unwrap();

    let result = workflow.reject_exception(&request_id, "admin-1", "Not justified".to_string());
    assert!(result.is_ok());

    let updated = repo.get_by_id(&request_id).unwrap().unwrap();
    assert!(matches!(updated.status, RequestStatus::Rejected(_)));
}

/// Test modification request
#[test]
fn test_modification_request() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();
    let request_id = request.id.clone();

    repo.store(&request).unwrap();

    let result = workflow.request_modifications(
        &request_id,
        "admin-1",
        "Please provide more details".to_string(),
    );
    assert!(result.is_ok());

    let updated = repo.get_by_id(&request_id).unwrap().unwrap();
    assert!(matches!(
        updated.status,
        RequestStatus::ModificationRequested(_)
    ));
}

/// Test developer notification
#[test]
fn test_developer_notification() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();
    let request_id = request.id.clone();

    repo.store(&request).unwrap();

    let result = workflow.notify_developer(&request_id, ApprovalDecision::Approved);
    assert!(result.is_ok());
}

/// Test approval with invalid request ID
#[test]
fn test_approval_with_invalid_request_id() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let result = workflow.approve_exception("nonexistent", "admin-1", None);
    assert!(result.is_err());
}

/// Test rejection with invalid request ID
#[test]
fn test_rejection_with_invalid_request_id() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let result = workflow.reject_exception("nonexistent", "admin-1", "Not justified".to_string());
    assert!(result.is_err());
}

/// Test modification request with invalid request ID
#[test]
fn test_modification_request_with_invalid_request_id() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let result = workflow.request_modifications(
        "nonexistent",
        "admin-1",
        "Please provide more details".to_string(),
    );
    assert!(result.is_err());
}

/// Test approval with empty approver ID
#[test]
fn test_approval_with_empty_approver_id() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();

    repo.store(&request).unwrap();

    let result = workflow.approve_exception("req-1", "", None);
    assert!(result.is_err());
}

/// Test rejection with empty reason
#[test]
fn test_rejection_with_empty_reason() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();

    repo.store(&request).unwrap();

    let result = workflow.reject_exception("req-1", "admin-1", String::new());
    assert!(result.is_err());
}

/// Test modification request with empty feedback
#[test]
fn test_modification_request_with_empty_feedback() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();

    repo.store(&request).unwrap();

    let result = workflow.request_modifications("req-1", "admin-1", String::new());
    assert!(result.is_err());
}

/// Test approval of already approved request
#[test]
fn test_approval_of_already_approved_request() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();
    let request_id = request.id.clone();

    repo.store(&request).unwrap();

    // First approval
    let result1 = workflow.approve_exception(&request_id, "admin-1", None);
    assert!(result1.is_ok());

    // Second approval should fail
    let result2 = workflow.approve_exception(&request_id, "admin-1", None);
    assert!(result2.is_err());
}

/// Test rejection of already rejected request
#[test]
fn test_rejection_of_already_rejected_request() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();
    let request_id = request.id.clone();

    repo.store(&request).unwrap();

    // First rejection
    let result1 = workflow.reject_exception(&request_id, "admin-1", "Not justified".to_string());
    assert!(result1.is_ok());

    // Second rejection should fail
    let result2 =
        workflow.reject_exception(&request_id, "admin-1", "Still not justified".to_string());
    assert!(result2.is_err());
}

/// Test approval preserves request data
#[test]
fn test_approval_preserves_request_data() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();
    let request_id = request.id.clone();

    repo.store(&request).unwrap();

    let approved = workflow
        .approve_exception(&request_id, "admin-1", None)
        .unwrap();

    assert_eq!(approved.developer_id, "dev-1");
    assert_eq!(approved.workspace_id, "ws-1");
    assert_eq!(approved.standard_id, "std-1");
    assert_eq!(approved.rationale, request.rationale);
    assert_eq!(approved.scope, request.scope);
    assert_eq!(approved.duration, request.duration);
}

/// Test multiple pending requests retrieval
#[test]
fn test_multiple_pending_requests_retrieval() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;

    // Create multiple requests
    for i in 1..=5 {
        let create_request = create_valid_request(
            &format!("req-{}", i),
            &format!("dev-{}", i),
            "ws-1",
            &format!("std-{}", i),
        );
        let request = handler.create_request(create_request).unwrap();
        repo.store(&request).unwrap();
    }

    let pending = workflow.get_pending_requests("ws-1").unwrap();
    assert_eq!(pending.len(), 5);
}

/// Test pending requests from different workspaces
#[test]
fn test_pending_requests_from_different_workspaces() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;

    // Create requests in different workspaces
    for ws_id in 1..=3 {
        for req_id in 1..=2 {
            let create_request = create_valid_request(
                &format!("req-ws{}-{}", ws_id, req_id),
                "dev-1",
                &format!("ws-{}", ws_id),
                "std-1",
            );
            let request = handler.create_request(create_request).unwrap();
            repo.store(&request).unwrap();
        }
    }

    // Query workspace 1
    let pending_ws1 = workflow.get_pending_requests("ws-1").unwrap();
    assert_eq!(pending_ws1.len(), 2);

    // Query workspace 2
    let pending_ws2 = workflow.get_pending_requests("ws-2").unwrap();
    assert_eq!(pending_ws2.len(), 2);

    // Query workspace 3
    let pending_ws3 = workflow.get_pending_requests("ws-3").unwrap();
    assert_eq!(pending_ws3.len(), 2);
}

/// Test approval updates request status
#[test]
fn test_approval_updates_request_status() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();
    let request_id = request.id.clone();

    repo.store(&request).unwrap();

    // Verify initial status is pending
    let initial = repo.get_by_id(&request_id).unwrap().unwrap();
    assert_eq!(initial.status, RequestStatus::Pending);

    // Approve the request
    workflow
        .approve_exception(&request_id, "admin-1", None)
        .unwrap();

    // Verify status is now approved
    let updated = repo.get_by_id(&request_id).unwrap().unwrap();
    assert_eq!(updated.status, RequestStatus::Approved);
}

/// Test rejection updates request status
#[test]
fn test_rejection_updates_request_status() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();
    let request_id = request.id.clone();

    repo.store(&request).unwrap();

    // Verify initial status is pending
    let initial = repo.get_by_id(&request_id).unwrap().unwrap();
    assert_eq!(initial.status, RequestStatus::Pending);

    // Reject the request
    workflow
        .reject_exception(&request_id, "admin-1", "Not justified".to_string())
        .unwrap();

    // Verify status is now rejected
    let updated = repo.get_by_id(&request_id).unwrap().unwrap();
    assert!(matches!(updated.status, RequestStatus::Rejected(_)));
}

/// Test modification request updates request status
#[test]
fn test_modification_request_updates_request_status() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo.clone(), notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();
    let request_id = request.id.clone();

    repo.store(&request).unwrap();

    // Verify initial status is pending
    let initial = repo.get_by_id(&request_id).unwrap().unwrap();
    assert_eq!(initial.status, RequestStatus::Pending);

    // Request modifications
    workflow
        .request_modifications(
            &request_id,
            "admin-1",
            "Please provide more details".to_string(),
        )
        .unwrap();

    // Verify status is now modification requested
    let updated = repo.get_by_id(&request_id).unwrap().unwrap();
    assert!(matches!(
        updated.status,
        RequestStatus::ModificationRequested(_)
    ));
}
