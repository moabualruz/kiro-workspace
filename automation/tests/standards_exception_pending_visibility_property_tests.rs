use workspace_tools::standards::exception_management::{
    CreateExceptionRequest, DashboardQuery, DefaultExceptionDashboard, DefaultExceptionRequestHandler,
    ExceptionDashboard, ExceptionDuration, ExceptionRequestHandler, ExceptionRequestRepository,
    ExceptionScope, InMemoryExceptionRequestRepository, RequestStatus,
};
use workspace_tools::standards::enforcement_types::CodeLocation;
use std::sync::Arc;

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

/// Property 3: Pending Request Visibility
/// For any pending exception request, it should appear in the administrator's dashboard with all required
/// information (developer, standard, rationale, scope).
/// **Feature: standards-exception-management, Property 3: Pending Request Visibility**
/// **Validates: Requirements F4-5-2.2**
#[test]
fn test_pending_request_visibility_single_request() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let dashboard = DefaultExceptionDashboard::new(repo.clone());

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();
    let request_id = request.id.clone();

    repo.store(&request).unwrap();

    let query = DashboardQuery {
        workspace_id: "ws-1".to_string(),
        developer_id: None,
        standard_id: None,
        limit: None,
        offset: None,
    };

    let items = dashboard.get_pending_requests(&query).unwrap();
    assert_eq!(items.len(), 1);

    let item = &items[0];
    assert_eq!(item.request_id, request_id);
    assert_eq!(item.developer_id, "dev-1");
    assert_eq!(item.standard_id, "std-1");
    assert_eq!(item.standard_name, "Standard std-1");
    assert!(!item.rationale.is_empty());
    assert!(!item.scope.is_empty());
}

/// Property 3: Pending Request Visibility - All Required Fields
/// For any pending exception request, the dashboard should include all required fields:
/// developer_id, standard_id, standard_name, rationale, scope, file_path, line_number.
/// **Feature: standards-exception-management, Property 3: Pending Request Visibility**
/// **Validates: Requirements F4-5-2.2**
#[test]
fn test_pending_request_visibility_all_required_fields() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let dashboard = DefaultExceptionDashboard::new(repo.clone());

    let handler = DefaultExceptionRequestHandler;
    let create_request = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request = handler.create_request(create_request).unwrap();

    repo.store(&request).unwrap();

    let query = DashboardQuery {
        workspace_id: "ws-1".to_string(),
        developer_id: None,
        standard_id: None,
        limit: None,
        offset: None,
    };

    let items = dashboard.get_pending_requests(&query).unwrap();
    assert_eq!(items.len(), 1);

    let item = &items[0];
    assert!(!item.request_id.is_empty());
    assert!(!item.developer_id.is_empty());
    assert!(!item.standard_id.is_empty());
    assert!(!item.standard_name.is_empty());
    assert!(!item.rationale.is_empty());
    assert!(!item.scope.is_empty());
    assert!(!item.file_path.is_empty());
    assert!(item.line_number > 0);
    assert!(!item.created_at.is_empty());
}

/// Property 3: Pending Request Visibility - Multiple Requests
/// For any set of pending exception requests, all should appear in the dashboard.
/// **Feature: standards-exception-management, Property 3: Pending Request Visibility**
/// **Validates: Requirements F4-5-2.2**
#[test]
fn test_pending_request_visibility_multiple_requests() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let dashboard = DefaultExceptionDashboard::new(repo.clone());

    let handler = DefaultExceptionRequestHandler;

    // Create and store multiple requests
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

    let query = DashboardQuery {
        workspace_id: "ws-1".to_string(),
        developer_id: None,
        standard_id: None,
        limit: None,
        offset: None,
    };

    let items = dashboard.get_pending_requests(&query).unwrap();
    assert_eq!(items.len(), 5);
}

/// Property 3: Pending Request Visibility - Excludes Non-Pending
/// For any workspace with both pending and non-pending requests, only pending requests should appear.
/// **Feature: standards-exception-management, Property 3: Pending Request Visibility**
/// **Validates: Requirements F4-5-2.2**
#[test]
fn test_pending_request_visibility_excludes_non_pending() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let dashboard = DefaultExceptionDashboard::new(repo.clone());

    let handler = DefaultExceptionRequestHandler;

    // Create pending request
    let create_request1 = create_valid_request("req-1", "dev-1", "ws-1", "std-1");
    let request1 = handler.create_request(create_request1).unwrap();
    let request1_id = request1.id.clone();
    repo.store(&request1).unwrap();

    // Create approved request
    let create_request2 = create_valid_request("req-2", "dev-2", "ws-1", "std-2");
    let mut request2 = handler.create_request(create_request2).unwrap();
    request2.status = RequestStatus::Approved;
    repo.store(&request2).unwrap();

    // Create rejected request
    let create_request3 = create_valid_request("req-3", "dev-3", "ws-1", "std-3");
    let mut request3 = handler.create_request(create_request3).unwrap();
    request3.status = RequestStatus::Rejected("Not justified".to_string());
    repo.store(&request3).unwrap();

    let query = DashboardQuery {
        workspace_id: "ws-1".to_string(),
        developer_id: None,
        standard_id: None,
        limit: None,
        offset: None,
    };

    let items = dashboard.get_pending_requests(&query).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].request_id, request1_id);
}

/// Property 3: Pending Request Visibility - Workspace Isolation
/// For any pending requests in different workspaces, only requests from the queried workspace should appear.
/// **Feature: standards-exception-management, Property 3: Pending Request Visibility**
/// **Validates: Requirements F4-5-2.2**
#[test]
fn test_pending_request_visibility_workspace_isolation() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let dashboard = DefaultExceptionDashboard::new(repo.clone());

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
    let query = DashboardQuery {
        workspace_id: "ws-1".to_string(),
        developer_id: None,
        standard_id: None,
        limit: None,
        offset: None,
    };

    let items = dashboard.get_pending_requests(&query).unwrap();
    assert_eq!(items.len(), 2);

    // All items should be from ws-1
    for item in items {
        assert_eq!(item.developer_id, "dev-1");
    }
}

/// Property 3: Pending Request Visibility - Developer Filter
/// For any pending requests filtered by developer, only requests from that developer should appear.
/// **Feature: standards-exception-management, Property 3: Pending Request Visibility**
/// **Validates: Requirements F4-5-2.2**
#[test]
fn test_pending_request_visibility_developer_filter() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let dashboard = DefaultExceptionDashboard::new(repo.clone());

    let handler = DefaultExceptionRequestHandler;

    // Create requests from different developers
    for dev_id in 1..=3 {
        for req_id in 1..=2 {
            let create_request = create_valid_request(
                &format!("req-dev{}-{}", dev_id, req_id),
                &format!("dev-{}", dev_id),
                "ws-1",
                "std-1",
            );
            let request = handler.create_request(create_request).unwrap();
            repo.store(&request).unwrap();
        }
    }

    // Query for dev-1
    let query = DashboardQuery {
        workspace_id: "ws-1".to_string(),
        developer_id: Some("dev-1".to_string()),
        standard_id: None,
        limit: None,
        offset: None,
    };

    let items = dashboard.get_pending_requests(&query).unwrap();
    assert_eq!(items.len(), 2);

    // All items should be from dev-1
    for item in items {
        assert_eq!(item.developer_id, "dev-1");
    }
}

/// Property 3: Pending Request Visibility - Standard Filter
/// For any pending requests filtered by standard, only requests for that standard should appear.
/// **Feature: standards-exception-management, Property 3: Pending Request Visibility**
/// **Validates: Requirements F4-5-2.2**
#[test]
fn test_pending_request_visibility_standard_filter() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let dashboard = DefaultExceptionDashboard::new(repo.clone());

    let handler = DefaultExceptionRequestHandler;

    // Create requests for different standards
    for std_id in 1..=3 {
        for req_id in 1..=2 {
            let create_request = create_valid_request(
                &format!("req-std{}-{}", std_id, req_id),
                "dev-1",
                "ws-1",
                &format!("std-{}", std_id),
            );
            let request = handler.create_request(create_request).unwrap();
            repo.store(&request).unwrap();
        }
    }

    // Query for std-1
    let query = DashboardQuery {
        workspace_id: "ws-1".to_string(),
        developer_id: None,
        standard_id: Some("std-1".to_string()),
        limit: None,
        offset: None,
    };

    let items = dashboard.get_pending_requests(&query).unwrap();
    assert_eq!(items.len(), 2);

    // All items should be for std-1
    for item in items {
        assert_eq!(item.standard_id, "std-1");
    }
}

/// Property 3: Pending Request Visibility - Pagination
/// For any pending requests with pagination, the correct subset should appear.
/// **Feature: standards-exception-management, Property 3: Pending Request Visibility**
/// **Validates: Requirements F4-5-2.2**
#[test]
fn test_pending_request_visibility_pagination() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let dashboard = DefaultExceptionDashboard::new(repo.clone());

    let handler = DefaultExceptionRequestHandler;

    // Create 10 requests
    for i in 1..=10 {
        let create_request = create_valid_request(
            &format!("req-{}", i),
            "dev-1",
            "ws-1",
            "std-1",
        );
        let request = handler.create_request(create_request).unwrap();
        repo.store(&request).unwrap();
    }

    // Query with limit
    let query = DashboardQuery {
        workspace_id: "ws-1".to_string(),
        developer_id: None,
        standard_id: None,
        limit: Some(5),
        offset: None,
    };

    let items = dashboard.get_pending_requests(&query).unwrap();
    assert_eq!(items.len(), 5);

    // Query with offset
    let query = DashboardQuery {
        workspace_id: "ws-1".to_string(),
        developer_id: None,
        standard_id: None,
        limit: Some(5),
        offset: Some(5),
    };

    let items = dashboard.get_pending_requests(&query).unwrap();
    assert_eq!(items.len(), 5);
}

/// Property 3: Pending Request Visibility - Empty Workspace
/// For any workspace with no pending requests, the dashboard should return an empty list.
/// **Feature: standards-exception-management, Property 3: Pending Request Visibility**
/// **Validates: Requirements F4-5-2.2**
#[test]
fn test_pending_request_visibility_empty_workspace() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let dashboard = DefaultExceptionDashboard::new(repo);

    let query = DashboardQuery {
        workspace_id: "ws-1".to_string(),
        developer_id: None,
        standard_id: None,
        limit: None,
        offset: None,
    };

    let items = dashboard.get_pending_requests(&query).unwrap();
    assert_eq!(items.len(), 0);
}

/// Property 3: Pending Request Visibility - Deterministic Ordering
/// For any set of pending requests, the dashboard should return them in consistent order.
/// **Feature: standards-exception-management, Property 3: Pending Request Visibility**
/// **Validates: Requirements F4-5-2.2**
#[test]
fn test_pending_request_visibility_deterministic_ordering() {
    let repo = Arc::new(InMemoryExceptionRequestRepository::new());
    let dashboard = DefaultExceptionDashboard::new(repo.clone());

    let handler = DefaultExceptionRequestHandler;

    // Create requests
    for i in 1..=5 {
        let create_request = create_valid_request(
            &format!("req-{}", i),
            "dev-1",
            "ws-1",
            "std-1",
        );
        let request = handler.create_request(create_request).unwrap();
        repo.store(&request).unwrap();
    }

    let query = DashboardQuery {
        workspace_id: "ws-1".to_string(),
        developer_id: None,
        standard_id: None,
        limit: None,
        offset: None,
    };

    // Query multiple times
    let items1 = dashboard.get_pending_requests(&query).unwrap();
    let items2 = dashboard.get_pending_requests(&query).unwrap();

    // Should have same order
    assert_eq!(items1.len(), items2.len());
    for (item1, item2) in items1.iter().zip(items2.iter()) {
        assert_eq!(item1.request_id, item2.request_id);
    }
}
