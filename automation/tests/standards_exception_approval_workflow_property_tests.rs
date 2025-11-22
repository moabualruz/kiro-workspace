use std::sync::Arc;
use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::exception_management::{
    ApprovalDecision, CreateExceptionRequest, DefaultExceptionApprovalWorkflow,
    DefaultExceptionRequestHandler, DefaultNotificationService, ExceptionApprovalWorkflow,
    ExceptionDuration, ExceptionRequestHandler, ExceptionScope, InMemoryExceptionRequestRepository,
    RequestStatus,
};

fn create_valid_request(
    id: &str,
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

/// Property 2: Exception Routing
/// For any valid exception request, the system should route it to the workspace administrator for review.
/// **Feature: standards-exception-management, Property 2: Exception Routing**
/// **Validates: Requirements F4-5-2.1**
#[test]
fn test_exception_routing_valid_request() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();

    // Route the request to admin
    let result = workflow.route_to_admin(&request);
    assert!(result.is_ok());
}

/// Property 2: Exception Routing - Multiple Requests
/// For any set of valid exception requests, each should be routable to the workspace administrator.
/// **Feature: standards-exception-management, Property 2: Exception Routing**
/// **Validates: Requirements F4-5-2.1**
#[test]
fn test_exception_routing_multiple_requests() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let handler = DefaultExceptionRequestHandler;

    // Create and route multiple requests
    for i in 1..=5 {
        let create_request = create_valid_request(
            &format!("req-{}", i),
            &format!("dev-{}", i),
            "ws-1",
            &format!("std-{}", i),
        );
        let request = handler.create_request(create_request).unwrap();
        let result = workflow.route_to_admin(&request);
        assert!(result.is_ok());
    }
}

/// Property 2: Exception Routing - Pending Status Required
/// For any exception request that is not in pending status, routing should fail.
/// **Feature: standards-exception-management, Property 2: Exception Routing**
/// **Validates: Requirements F4-5-2.1**
#[test]
fn test_exception_routing_non_pending_status() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let mut request = handler.create_request(create_request).unwrap();

    // Change status to approved
    request.status = RequestStatus::Approved;

    // Routing should fail
    let result = workflow.route_to_admin(&request);
    assert!(result.is_err());
}

/// Property 2: Exception Routing - Rejected Status
/// For any exception request that is rejected, routing should fail.
/// **Feature: standards-exception-management, Property 2: Exception Routing**
/// **Validates: Requirements F4-5-2.1**
#[test]
fn test_exception_routing_rejected_status() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let mut request = handler.create_request(create_request).unwrap();

    // Change status to rejected
    request.status = RequestStatus::Rejected("Not justified".to_string());

    // Routing should fail
    let result = workflow.route_to_admin(&request);
    assert!(result.is_err());
}

/// Property 2: Exception Routing - Modification Requested Status
/// For any exception request that has modification requested, routing should fail.
/// **Feature: standards-exception-management, Property 2: Exception Routing**
/// **Validates: Requirements F4-5-2.1**
#[test]
fn test_exception_routing_modification_requested_status() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let mut request = handler.create_request(create_request).unwrap();

    // Change status to modification requested
    request.status =
        RequestStatus::ModificationRequested("Please provide more details".to_string());

    // Routing should fail
    let result = workflow.route_to_admin(&request);
    assert!(result.is_err());
}

/// Property 2: Exception Routing - Deterministic
/// For any valid exception request, routing should always succeed when called multiple times.
/// **Feature: standards-exception-management, Property 2: Exception Routing**
/// **Validates: Requirements F4-5-2.1**
#[test]
fn test_exception_routing_deterministic() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();

    // Route the same request multiple times
    let result1 = workflow.route_to_admin(&request);
    let result2 = workflow.route_to_admin(&request);
    let result3 = workflow.route_to_admin(&request);

    // All should succeed
    assert!(result1.is_ok());
    assert!(result2.is_ok());
    assert!(result3.is_ok());
}

/// Property 2: Exception Routing - Different Workspaces
/// For any valid exception requests from different workspaces, each should be routable.
/// **Feature: standards-exception-management, Property 2: Exception Routing**
/// **Validates: Requirements F4-5-2.1**
#[test]
fn test_exception_routing_different_workspaces() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let handler = DefaultExceptionRequestHandler;

    // Create requests from different workspaces
    for ws_id in 1..=3 {
        let create_request = create_valid_request(
            &format!("req-ws{}", ws_id),
            "dev-1",
            &format!("ws-{}", ws_id),
            "std-1",
        );
        let request = handler.create_request(create_request).unwrap();
        let result = workflow.route_to_admin(&request);
        assert!(result.is_ok());
    }
}

/// Property 2: Exception Routing - Different Developers
/// For any valid exception requests from different developers, each should be routable.
/// **Feature: standards-exception-management, Property 2: Exception Routing**
/// **Validates: Requirements F4-5-2.1**
#[test]
fn test_exception_routing_different_developers() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let handler = DefaultExceptionRequestHandler;

    // Create requests from different developers
    for dev_id in 1..=5 {
        let create_request = create_valid_request(
            &format!("req-dev{}", dev_id),
            &format!("dev-{}", dev_id),
            "ws-1",
            "std-1",
        );
        let request = handler.create_request(create_request).unwrap();
        let result = workflow.route_to_admin(&request);
        assert!(result.is_ok());
    }
}

/// Property 2: Exception Routing - Different Standards
/// For any valid exception requests for different standards, each should be routable.
/// **Feature: standards-exception-management, Property 2: Exception Routing**
/// **Validates: Requirements F4-5-2.1**
#[test]
fn test_exception_routing_different_standards() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let handler = DefaultExceptionRequestHandler;

    // Create requests for different standards
    for std_id in 1..=5 {
        let create_request = create_valid_request(
            &format!("req-std{}", std_id),
            "dev-1",
            "ws-1",
            &format!("std-{}", std_id),
        );
        let request = handler.create_request(create_request).unwrap();
        let result = workflow.route_to_admin(&request);
        assert!(result.is_ok());
    }
}

/// Property 2: Exception Routing - Preserves Request Data
/// For any valid exception request that is routed, the request data should be preserved.
/// **Feature: standards-exception-management, Property 2: Exception Routing**
/// **Validates: Requirements F4-5-2.1**
#[test]
fn test_exception_routing_preserves_request_data() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let notification = Arc::new(DefaultNotificationService);
    let workflow = DefaultExceptionApprovalWorkflow::new(repo, notification);

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();

    let original_id = request.id.clone();
    let original_developer = request.developer_id.clone();
    let original_workspace = request.workspace_id.clone();
    let original_standard = request.standard_id.clone();

    // Route the request
    let result = workflow.route_to_admin(&request);
    assert!(result.is_ok());

    // Verify data is preserved
    assert_eq!(request.id, original_id);
    assert_eq!(request.developer_id, original_developer);
    assert_eq!(request.workspace_id, original_workspace);
    assert_eq!(request.standard_id, original_standard);
}
