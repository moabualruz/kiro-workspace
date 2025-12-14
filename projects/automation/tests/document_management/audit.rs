#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_log_upload() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();

        let events = logger.get_all_events().await;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event_type, "upload");
    }

    #[tokio::test]
    async fn test_get_audit_trail() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_access("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_upload("doc-2", "proj-2", "user-1")
            .await
            .unwrap();

        let trail = logger.get_audit_trail("proj-1", None, None).await.unwrap();
        assert_eq!(trail.len(), 2);
        assert!(trail.iter().all(|e| e.project_id == "proj-1"));
    }

    #[tokio::test]
    async fn test_get_document_audit_trail() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_access("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_upload("doc-2", "proj-1", "user-1")
            .await
            .unwrap();

        let trail = logger.get_document_audit_trail("doc-1").await.unwrap();
        assert_eq!(trail.len(), 2);
        assert!(trail.iter().all(|e| e.document_id == "doc-1"));
    }

    #[tokio::test]
    async fn test_log_usage() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_usage("doc-1", "proj-1", "user-1", "gen-1")
            .await
            .unwrap();

        let events = logger.get_all_events().await;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event_type, "usage");
        assert_eq!(events[0].generation_id, Some("gen-1".to_string()));
    }

    #[tokio::test]
    async fn test_get_audit_trail_by_type() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_access("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_upload("doc-2", "proj-1", "user-1")
            .await
            .unwrap();

        let uploads = logger
            .get_audit_trail_by_type("proj-1", "upload", None, None)
            .await
            .unwrap();
        assert_eq!(uploads.len(), 2);
        assert!(uploads.iter().all(|e| e.event_type == "upload"));

        let accesses = logger
            .get_audit_trail_by_type("proj-1", "access", None, None)
            .await
            .unwrap();
        assert_eq!(accesses.len(), 1);
    }

    #[tokio::test]
    async fn test_get_audit_trail_paginated() {
        let logger = InMemoryAuditLogger::new();
        for i in 0..25 {
            logger
                .log_upload(&format!("doc-{}", i), "proj-1", "user-1")
                .await
                .unwrap();
        }

        let page1 = logger
            .get_audit_trail_paginated("proj-1", None, None, 1, 10)
            .await
            .unwrap();
        assert_eq!(page1.events.len(), 10);
        assert_eq!(page1.page, 1);
        assert_eq!(page1.total, 25);
        assert_eq!(page1.total_pages, 3);

        let page2 = logger
            .get_audit_trail_paginated("proj-1", None, None, 2, 10)
            .await
            .unwrap();
        assert_eq!(page2.events.len(), 10);
        assert_eq!(page2.page, 2);

        let page3 = logger
            .get_audit_trail_paginated("proj-1", None, None, 3, 10)
            .await
            .unwrap();
        assert_eq!(page3.events.len(), 5);
        assert_eq!(page3.page, 3);
    }

    #[tokio::test]
    async fn test_export_audit_trail() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_access("doc-1", "proj-1", "user-1")
            .await
            .unwrap();

        let csv = logger
            .export_audit_trail("proj-1", None, None)
            .await
            .unwrap();
        assert!(csv.contains("id,timestamp,event_type"));
        assert!(csv.contains("upload"));
        assert!(csv.contains("access"));
    }

    #[tokio::test]
    async fn test_check_audit_access() {
        let logger = InMemoryAuditLogger::new();

        // Non-admin should be denied
        let result = logger.check_audit_access("user-1", false).await;
        assert!(result.is_err());

        // Admin should be allowed
        let result = logger.check_audit_access("user-1", true).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_cleanup_expired_logs() {
        let logger = InMemoryAuditLogger::with_retention(90);
        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_access("doc-1", "proj-1", "user-1")
            .await
            .unwrap();

        let all_events = logger.get_all_events().await;
        assert_eq!(all_events.len(), 2);

        // Cleanup with 0 days retention should remove all
        let removed = logger.cleanup_expired_logs(0).await.unwrap();
        assert_eq!(removed, 2);

        let remaining = logger.get_all_events().await;
        assert_eq!(remaining.len(), 0);
    }

    #[tokio::test]
    async fn test_log_deletion() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_deletion("doc-1", "proj-1", "user-1")
            .await
            .unwrap();

        let events = logger.get_all_events().await;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event_type, "deletion");
    }

    #[tokio::test]
    async fn test_audit_trail_with_date_range() {
        let logger = InMemoryAuditLogger::new();
        let now = Utc::now();
        let yesterday = now - Duration::days(1);
        let tomorrow = now + Duration::days(1);

        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();

        // Query with date range that includes now
        let trail = logger
            .get_audit_trail("proj-1", Some(yesterday), Some(tomorrow))
            .await
            .unwrap();
        assert_eq!(trail.len(), 1);

        // Query with date range that excludes now
        let trail = logger
            .get_audit_trail("proj-1", Some(tomorrow), None)
            .await
            .unwrap();
        assert_eq!(trail.len(), 0);
    }
}

