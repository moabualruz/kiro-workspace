#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_log_entry_creation() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestCreated,
            "dev-1".to_string(),
            "developer".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        );

        assert_eq!(entry.event_type, ExceptionAuditEventType::RequestCreated);
        assert_eq!(entry.actor_id, "dev-1");
        assert_eq!(entry.actor_role, "developer");
        assert_eq!(entry.workspace_id, "ws-1");
        assert_eq!(entry.correlation_id, "corr-1");
    }

    #[test]
    fn test_audit_log_entry_with_exception_id() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestApproved,
            "admin-1".to_string(),
            "administrator".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        )
        .with_exception_id("exc-1".to_string());

        assert_eq!(entry.exception_id, Some("exc-1".to_string()));
    }

    #[test]
    fn test_audit_log_entry_with_request_id() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestCreated,
            "dev-1".to_string(),
            "developer".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        )
        .with_request_id("req-1".to_string());

        assert_eq!(entry.request_id, Some("req-1".to_string()));
    }

    #[test]
    fn test_audit_log_query_matches_event_type() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestCreated,
            "dev-1".to_string(),
            "developer".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        );

        let query = AuditLogQuery::new()
            .with_event_type(ExceptionAuditEventType::RequestCreated);
        assert!(query.matches(&entry));

        let query = AuditLogQuery::new()
            .with_event_type(ExceptionAuditEventType::RequestApproved);
        assert!(!query.matches(&entry));
    }

    #[test]
    fn test_audit_log_query_matches_actor_id() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestCreated,
            "dev-1".to_string(),
            "developer".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        );

        let query = AuditLogQuery::new().with_actor_id("dev-1".to_string());
        assert!(query.matches(&entry));

        let query = AuditLogQuery::new().with_actor_id("dev-2".to_string());
        assert!(!query.matches(&entry));
    }

    #[test]
    fn test_audit_log_query_matches_workspace_id() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestCreated,
            "dev-1".to_string(),
            "developer".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        );

        let query = AuditLogQuery::new().with_workspace_id("ws-1".to_string());
        assert!(query.matches(&entry));

        let query = AuditLogQuery::new().with_workspace_id("ws-2".to_string());
        assert!(!query.matches(&entry));
    }

    #[test]
    fn test_audit_log_query_matches_date_range() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestCreated,
            "dev-1".to_string(),
            "developer".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        );

        let start = entry.timestamp - chrono::Duration::hours(1);
        let end = entry.timestamp + chrono::Duration::hours(1);
        let query = AuditLogQuery::new().with_date_range(start, end);
        assert!(query.matches(&entry));

        let start = entry.timestamp + chrono::Duration::hours(1);
        let end = entry.timestamp + chrono::Duration::hours(2);
        let query = AuditLogQuery::new().with_date_range(start, end);
        assert!(!query.matches(&entry));
    }

    #[tokio::test]
    async fn test_in_memory_auditor_log_request_created() {
        let auditor = InMemoryExceptionAuditor::new();
        auditor
            .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
            .await
            .unwrap();

        let logs = auditor.get_all_logs().await;
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].event_type, ExceptionAuditEventType::RequestCreated);
        assert_eq!(logs[0].request_id, Some("req-1".to_string()));
    }

    #[tokio::test]
    async fn test_in_memory_auditor_log_request_approved() {
        let auditor = InMemoryExceptionAuditor::new();
        auditor
            .log_request_approved("req-1", "exc-1", "admin-1", "ws-1", "corr-1")
            .await
            .unwrap();

        let logs = auditor.get_all_logs().await;
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].event_type, ExceptionAuditEventType::RequestApproved);
        assert_eq!(logs[0].exception_id, Some("exc-1".to_string()));
    }

    #[tokio::test]
    async fn test_in_memory_auditor_query_by_event_type() {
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
            .with_event_type(ExceptionAuditEventType::RequestCreated);
        let results = auditor.query_audit_log(query).await.unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].event_type, ExceptionAuditEventType::RequestCreated);
    }

    #[tokio::test]
    async fn test_in_memory_auditor_query_by_actor_id() {
        let auditor = InMemoryExceptionAuditor::new();
        auditor
            .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
            .await
            .unwrap();
        auditor
            .log_request_approved("req-1", "exc-1", "admin-1", "ws-1", "corr-1")
            .await
            .unwrap();

        let query = AuditLogQuery::new().with_actor_id("dev-1".to_string());
        let results = auditor.query_audit_log(query).await.unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].actor_id, "dev-1");
    }

    #[tokio::test]
    async fn test_in_memory_auditor_clear_logs() {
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
}

