use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::exception_management::auditor::{
    AuditLogQuery, ExceptionAuditEventType, ExceptionAuditor, InMemoryExceptionAuditor,
};

#[tokio::test]
async fn test_log_exception_applied_creates_entry() {
    let auditor = InMemoryExceptionAuditor::new();
    let location = CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string());

    auditor
        .log_exception_applied("exc-1", "dev-1", "ws-1", "std-1", &location, "corr-1")
        .await
        .unwrap();

    let logs = auditor.get_all_logs().await;
    assert_eq!(logs.len(), 1);
    assert_eq!(
        logs[0].event_type,
        ExceptionAuditEventType::ExceptionApplied
    );
    assert_eq!(logs[0].exception_id, Some("exc-1".to_string()));
    assert_eq!(logs[0].actor_id, "dev-1");
    assert_eq!(logs[0].workspace_id, "ws-1");
}

#[tokio::test]
async fn test_log_request_created_creates_entry() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
        .await
        .unwrap();

    let logs = auditor.get_all_logs().await;
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].event_type, ExceptionAuditEventType::RequestCreated);
    assert_eq!(logs[0].request_id, Some("req-1".to_string()));
    assert_eq!(logs[0].actor_id, "dev-1");
    assert_eq!(logs[0].actor_role, "developer");
}

#[tokio::test]
async fn test_log_request_approved_creates_entry() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_request_approved("req-1", "exc-1", "admin-1", "ws-1", "corr-1")
        .await
        .unwrap();

    let logs = auditor.get_all_logs().await;
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].event_type, ExceptionAuditEventType::RequestApproved);
    assert_eq!(logs[0].request_id, Some("req-1".to_string()));
    assert_eq!(logs[0].exception_id, Some("exc-1".to_string()));
    assert_eq!(logs[0].actor_id, "admin-1");
    assert_eq!(logs[0].actor_role, "administrator");
}

#[tokio::test]
async fn test_log_request_rejected_creates_entry() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_request_rejected("req-1", "admin-1", "ws-1", "Not appropriate", "corr-1")
        .await
        .unwrap();

    let logs = auditor.get_all_logs().await;
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].event_type, ExceptionAuditEventType::RequestRejected);
    assert_eq!(logs[0].request_id, Some("req-1".to_string()));
    assert_eq!(logs[0].actor_id, "admin-1");
    assert_eq!(logs[0].details["reason"], "Not appropriate");
}

#[tokio::test]
async fn test_log_exception_expired_creates_entry() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_exception_expired("exc-1", "ws-1", "corr-1")
        .await
        .unwrap();

    let logs = auditor.get_all_logs().await;
    assert_eq!(logs.len(), 1);
    assert_eq!(
        logs[0].event_type,
        ExceptionAuditEventType::ExceptionExpired
    );
    assert_eq!(logs[0].exception_id, Some("exc-1".to_string()));
    assert_eq!(logs[0].actor_id, "system");
}

#[tokio::test]
async fn test_query_audit_log_by_event_type() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
        .await
        .unwrap();

    auditor
        .log_request_approved("req-1", "exc-1", "admin-1", "ws-1", "corr-1")
        .await
        .unwrap();

    let query = AuditLogQuery::new().with_event_type(ExceptionAuditEventType::RequestCreated);
    let results = auditor.query_audit_log(query).await.unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(
        results[0].event_type,
        ExceptionAuditEventType::RequestCreated
    );
}

#[tokio::test]
async fn test_query_audit_log_by_actor_id() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
        .await
        .unwrap();

    auditor
        .log_request_created("req-2", "dev-2", "ws-1", "std-1", "corr-1")
        .await
        .unwrap();

    let query = AuditLogQuery::new().with_actor_id("dev-1".to_string());
    let results = auditor.query_audit_log(query).await.unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].actor_id, "dev-1");
}

#[tokio::test]
async fn test_query_audit_log_by_workspace_id() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
        .await
        .unwrap();

    auditor
        .log_request_created("req-2", "dev-1", "ws-2", "std-1", "corr-1")
        .await
        .unwrap();

    let query = AuditLogQuery::new().with_workspace_id("ws-1".to_string());
    let results = auditor.query_audit_log(query).await.unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].workspace_id, "ws-1");
}

#[tokio::test]
async fn test_query_audit_log_by_exception_id() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_exception_expired("exc-1", "ws-1", "corr-1")
        .await
        .unwrap();

    auditor
        .log_exception_expired("exc-2", "ws-1", "corr-1")
        .await
        .unwrap();

    let query = AuditLogQuery::new().with_exception_id("exc-1".to_string());
    let results = auditor.query_audit_log(query).await.unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].exception_id, Some("exc-1".to_string()));
}

#[tokio::test]
async fn test_query_audit_log_by_request_id() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
        .await
        .unwrap();

    auditor
        .log_request_created("req-2", "dev-1", "ws-1", "std-1", "corr-1")
        .await
        .unwrap();

    let query = AuditLogQuery::new().with_request_id("req-1".to_string());
    let results = auditor.query_audit_log(query).await.unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].request_id, Some("req-1".to_string()));
}

#[tokio::test]
async fn test_query_audit_log_with_multiple_filters() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
        .await
        .unwrap();

    auditor
        .log_request_approved("req-1", "exc-1", "admin-1", "ws-1", "corr-1")
        .await
        .unwrap();

    let query = AuditLogQuery::new()
        .with_event_type(ExceptionAuditEventType::RequestCreated)
        .with_actor_id("dev-1".to_string())
        .with_workspace_id("ws-1".to_string());
    let results = auditor.query_audit_log(query).await.unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(
        results[0].event_type,
        ExceptionAuditEventType::RequestCreated
    );
    assert_eq!(results[0].actor_id, "dev-1");
    assert_eq!(results[0].workspace_id, "ws-1");
}

#[tokio::test]
async fn test_query_audit_log_returns_empty_when_no_match() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
        .await
        .unwrap();

    let query = AuditLogQuery::new().with_actor_id("dev-2".to_string());
    let results = auditor.query_audit_log(query).await.unwrap();

    assert_eq!(results.len(), 0);
}

#[tokio::test]
async fn test_correlation_id_tracking() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-123")
        .await
        .unwrap();

    let logs = auditor.get_all_logs().await;
    assert_eq!(logs[0].correlation_id, "corr-123");
}

#[tokio::test]
async fn test_audit_log_timestamp_is_set() {
    let auditor = InMemoryExceptionAuditor::new();
    let before = chrono::Utc::now();

    auditor
        .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
        .await
        .unwrap();

    let after = chrono::Utc::now();
    let logs = auditor.get_all_logs().await;

    assert!(logs[0].timestamp >= before);
    assert!(logs[0].timestamp <= after);
}

#[tokio::test]
async fn test_multiple_audit_entries_are_stored() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
        .await
        .unwrap();

    auditor
        .log_request_approved("req-1", "exc-1", "admin-1", "ws-1", "corr-1")
        .await
        .unwrap();

    auditor
        .log_exception_applied(
            "exc-1",
            "dev-1",
            "ws-1",
            "std-1",
            &CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
            "corr-1",
        )
        .await
        .unwrap();

    let logs = auditor.get_all_logs().await;
    assert_eq!(logs.len(), 3);
}

#[tokio::test]
async fn test_clear_logs() {
    let auditor = InMemoryExceptionAuditor::new();

    auditor
        .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
        .await
        .unwrap();

    let logs = auditor.get_all_logs().await;
    assert_eq!(logs.len(), 1);

    auditor.clear_logs().await;

    let logs = auditor.get_all_logs().await;
    assert_eq!(logs.len(), 0);
}
