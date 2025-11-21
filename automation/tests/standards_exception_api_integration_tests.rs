use workspace_tools::standards::exception_management::{
    api::{
        create_request_router,
        ExceptionManagementState,
    },
    admin_api::create_admin_router,
    reporting_api::create_reporting_router,
    DefaultExceptionApprovalWorkflow, DefaultExceptionMatcher,
    DefaultExceptionReporter, DefaultExceptionRequestHandler, DefaultNotificationService,
    InMemoryExceptionRegistry, InMemoryExceptionRequestRepository,
};
use axum::{
    body::{self, Body},
    http::{Request, StatusCode},
};
use chrono::Utc;
use serde_json::json;
use std::sync::Arc;
use tower::util::ServiceExt;

/// Helper function to create test state
fn create_test_state() -> Arc<ExceptionManagementState> {
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    Arc::new(ExceptionManagementState {
        request_handler: Arc::new(DefaultExceptionRequestHandler),
        request_repository: Arc::new(InMemoryExceptionRequestRepository::new()),
        approval_workflow: Arc::new(DefaultExceptionApprovalWorkflow::new(
            Arc::new(InMemoryExceptionRequestRepository::new()),
            Arc::new(DefaultNotificationService),
        )),
        registry: registry.clone(),
        matcher: Arc::new(DefaultExceptionMatcher::new(registry.clone())),
        reporter: Arc::new(DefaultExceptionReporter::new(registry)),
    })
}

#[tokio::test]
async fn test_create_exception_request_via_api() {
    let state = create_test_state();
    let app = create_request_router().with_state(state.clone());

    let future_date = (Utc::now() + chrono::Duration::days(30)).to_rfc3339();

    let request_body = json!({
        "developer_id": "dev-1",
        "workspace_id": "ws-1",
        "standard_id": "std-1",
        "standard_name": "Standard 1",
        "violation_file": "src/main.rs",
        "violation_line": 10,
        "violation_column": 5,
        "violation_context": "context",
        "rationale": "This is a valid rationale for the exception request",
        "scope": {
            "type": "single_file",
            "file": "src/main.rs"
        },
        "duration": {
            "type": "time_limited",
            "expires_at": future_date
        }
    });

    let request = Request::builder()
        .method("POST")
        .uri("/")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&request_body).unwrap()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);

    let body_bytes = body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let response_json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(response_json["developer_id"], "dev-1");
    assert_eq!(response_json["workspace_id"], "ws-1");
    assert_eq!(response_json["standard_id"], "std-1");
    assert!(response_json["id"].is_string());
}

#[tokio::test]
async fn test_create_exception_request_with_invalid_rationale() {
    let state = create_test_state();
    let app = create_request_router().with_state(state.clone());

    let future_date = (Utc::now() + chrono::Duration::days(30)).to_rfc3339();

    let request_body = json!({
        "developer_id": "dev-1",
        "workspace_id": "ws-1",
        "standard_id": "std-1",
        "standard_name": "Standard 1",
        "violation_file": "src/main.rs",
        "violation_line": 10,
        "violation_column": 5,
        "violation_context": "context",
        "rationale": "short",
        "scope": {
            "type": "single_file",
            "file": "src/main.rs"
        },
        "duration": {
            "type": "time_limited",
            "expires_at": future_date
        }
    });

    let request = Request::builder()
        .method("POST")
        .uri("/")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&request_body).unwrap()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_get_exception_request_details() {
    let state = create_test_state();
    let app = create_request_router().with_state(state.clone());

    let future_date = (Utc::now() + chrono::Duration::days(30)).to_rfc3339();

    // First, create a request
    let request_body = json!({
        "developer_id": "dev-1",
        "workspace_id": "ws-1",
        "standard_id": "std-1",
        "standard_name": "Standard 1",
        "violation_file": "src/main.rs",
        "violation_line": 10,
        "violation_column": 5,
        "violation_context": "context",
        "rationale": "This is a valid rationale for the exception request",
        "scope": {
            "type": "single_file",
            "file": "src/main.rs"
        },
        "duration": {
            "type": "time_limited",
            "expires_at": future_date
        }
    });

    let request = Request::builder()
        .method("POST")
        .uri("/")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&request_body).unwrap()))
        .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();
    let body_bytes = body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let response_json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let request_id = response_json["id"].as_str().unwrap();

    // Now get the request details
    let get_request = Request::builder()
        .method("GET")
        .uri(&format!("/{}", request_id))
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(get_request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let response_json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(response_json["id"], request_id);
    assert_eq!(response_json["developer_id"], "dev-1");
}

#[tokio::test]
async fn test_get_nonexistent_exception_request() {
    let state = create_test_state();
    let app = create_request_router().with_state(state.clone());

    let request = Request::builder()
        .method("GET")
        .uri("/nonexistent-id")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
#[ignore]
async fn test_approve_exception_via_admin_api() {
    let state = create_test_state();
    let request_app = create_request_router().with_state(state.clone());
    let admin_app = create_admin_router().with_state(state.clone());

    let future_date = (Utc::now() + chrono::Duration::days(30)).to_rfc3339();

    // First, create a request
    let request_body = json!({
        "developer_id": "dev-1",
        "workspace_id": "ws-1",
        "standard_id": "std-1",
        "standard_name": "Standard 1",
        "violation_file": "src/main.rs",
        "violation_line": 10,
        "violation_column": 5,
        "violation_context": "context",
        "rationale": "This is a valid rationale for the exception request",
        "scope": {
            "type": "single_file",
            "file": "src/main.rs"
        },
        "duration": {
            "type": "time_limited",
            "expires_at": future_date
        }
    });

    let request = Request::builder()
        .method("POST")
        .uri("/")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&request_body).unwrap()))
        .unwrap();

    let response = request_app.clone().oneshot(request).await.unwrap();
    let body_bytes = body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let response_json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let request_id = response_json["id"].as_str().unwrap().to_string();

    // Now approve the request
    let approve_body = json!({
        "approver_id": "admin-1",
        "notes": "Approved for testing"
    });

    let approve_request = Request::builder()
        .method("POST")
        .uri(&format!("/approve/{}", request_id))
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&approve_body).unwrap()))
        .unwrap();

    let response = admin_app.clone().oneshot(approve_request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let response_json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(response_json["approver_id"], "admin-1");
    assert_eq!(response_json["status"], "Active");
}

#[tokio::test]
#[ignore]
async fn test_reject_exception_via_admin_api() {
    let state = create_test_state();
    let request_app = create_request_router().with_state(state.clone());
    let admin_app = create_admin_router().with_state(state.clone());

    let future_date = (Utc::now() + chrono::Duration::days(30)).to_rfc3339();

    // First, create a request
    let request_body = json!({
        "developer_id": "dev-1",
        "workspace_id": "ws-1",
        "standard_id": "std-1",
        "standard_name": "Standard 1",
        "violation_file": "src/main.rs",
        "violation_line": 10,
        "violation_column": 5,
        "violation_context": "context",
        "rationale": "This is a valid rationale for the exception request",
        "scope": {
            "type": "single_file",
            "file": "src/main.rs"
        },
        "duration": {
            "type": "time_limited",
            "expires_at": future_date
        }
    });

    let request = Request::builder()
        .method("POST")
        .uri("/")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&request_body).unwrap()))
        .unwrap();

    let response = request_app.clone().oneshot(request).await.unwrap();
    let body_bytes = body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let response_json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let request_id = response_json["id"].as_str().unwrap().to_string();

    // Now reject the request
    let reject_body = json!({
        "approver_id": "admin-1",
        "reason": "Does not meet criteria"
    });

    let reject_request = Request::builder()
        .method("POST")
        .uri(&format!("/reject/{}", request_id))
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&reject_body).unwrap()))
        .unwrap();

    let response = admin_app.clone().oneshot(reject_request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let response_json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(response_json["status"], "rejected");
}

#[tokio::test]
async fn test_get_pending_requests_via_admin_api() {
    let state = create_test_state();
    let request_app = create_request_router().with_state(state.clone());
    let admin_app = create_admin_router().with_state(state.clone());

    let future_date = (Utc::now() + chrono::Duration::days(30)).to_rfc3339();

    // Create a request
    let request_body = json!({
        "developer_id": "dev-1",
        "workspace_id": "ws-1",
        "standard_id": "std-1",
        "standard_name": "Standard 1",
        "violation_file": "src/main.rs",
        "violation_line": 10,
        "violation_column": 5,
        "violation_context": "context",
        "rationale": "This is a valid rationale for the exception request",
        "scope": {
            "type": "single_file",
            "file": "src/main.rs"
        },
        "duration": {
            "type": "time_limited",
            "expires_at": future_date
        }
    });

    let request = Request::builder()
        .method("POST")
        .uri("/")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&request_body).unwrap()))
        .unwrap();

    let _ = request_app.oneshot(request).await.unwrap();

    // Get pending requests
    let get_request = Request::builder()
        .method("GET")
        .uri("/pending/admin-1")
        .body(Body::empty())
        .unwrap();

    let response = admin_app.oneshot(get_request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let response_json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(response_json.is_array());
}

#[tokio::test]
async fn test_get_usage_report_via_reporting_api() {
    let state = create_test_state();
    let reporting_app = create_reporting_router().with_state(state.clone());

    let request = Request::builder()
        .method("GET")
        .uri("/usage?workspace_id=ws-1")
        .body(Body::empty())
        .unwrap();

    let response = reporting_app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let response_json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(response_json["total_requests"].is_number());
    assert!(response_json["approved_count"].is_number());
    assert!(response_json["rejected_count"].is_number());
}

#[tokio::test]
async fn test_get_frequently_excepted_standards_via_reporting_api() {
    let state = create_test_state();
    let reporting_app = create_reporting_router().with_state(state.clone());

    let request = Request::builder()
        .method("GET")
        .uri("/frequently-excepted?workspace_id=ws-1&limit=10")
        .body(Body::empty())
        .unwrap();

    let response = reporting_app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let response_json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(response_json["standards"].is_array());
}

#[tokio::test]
async fn test_get_approval_metrics_via_reporting_api() {
    let state = create_test_state();
    let reporting_app = create_reporting_router().with_state(state.clone());

    let request = Request::builder()
        .method("GET")
        .uri("/metrics?workspace_id=ws-1")
        .body(Body::empty())
        .unwrap();

    let response = reporting_app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let response_json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(response_json["total_requests"].is_number());
    assert!(response_json["approved"].is_number());
    assert!(response_json["rejected"].is_number());
    assert!(response_json["approval_rate"].is_number());
}
