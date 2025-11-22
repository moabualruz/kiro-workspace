#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_log_document_upload() {
        let logger = DefaultAuditLogger::new();
        assert!(logger
            .log_document_upload("doc-1", "project-1", "user-1")
            .await
            .is_ok());

        let trail = logger
            .get_audit_trail("project-1", "2024-01-01", "2024-12-31")
            .await
            .unwrap();
        assert_eq!(trail.len(), 1);
        assert_eq!(trail[0].event_type, AuditEventType::DocumentUpload);
    }

    #[tokio::test]
    async fn test_log_project_generation() {
        let logger = DefaultAuditLogger::new();
        assert!(logger
            .log_project_generation("project-1", "boilerplate-1", "user-1")
            .await
            .is_ok());

        let trail = logger
            .get_audit_trail("project-1", "2024-01-01", "2024-12-31")
            .await
            .unwrap();
        assert_eq!(trail.len(), 1);
        assert_eq!(trail[0].event_type, AuditEventType::ProjectGeneration);
    }

    #[tokio::test]
    async fn test_get_audit_trail() {
        let logger = DefaultAuditLogger::new();
        logger
            .log_document_upload("doc-1", "project-1", "user-1")
            .await
            .unwrap();
        logger
            .log_project_generation("project-1", "boilerplate-1", "user-1")
            .await
            .unwrap();

        let trail = logger
            .get_audit_trail("project-1", "2024-01-01", "2024-12-31")
            .await
            .unwrap();
        assert_eq!(trail.len(), 2);
    }
}

