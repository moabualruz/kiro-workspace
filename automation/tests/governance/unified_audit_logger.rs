#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unified_audit_event_creation() {
        let event = UnifiedAuditEvent::new(
            UnifiedAuditEventType::DocumentUpload,
            "proj-1".to_string(),
            "user-1".to_string(),
        );

        assert_eq!(event.event_type, UnifiedAuditEventType::DocumentUpload);
        assert_eq!(event.project_id, "proj-1");
        assert_eq!(event.user_id, "user-1");
        assert_eq!(event.result, AuditResult::Success);
    }

    #[test]
    fn test_unified_audit_event_builder() {
        let event = UnifiedAuditEvent::new(
            UnifiedAuditEventType::ProjectGeneration,
            "proj-1".to_string(),
            "user-1".to_string(),
        )
        .with_resource("boilerplate-1".to_string(), "boilerplate".to_string())
        .with_result(AuditResult::SuccessWithWarnings)
        .add_detail("files_generated".to_string(), "42".to_string())
        .with_severity(AuditSeverity::Warning);

        assert_eq!(event.resource_id, Some("boilerplate-1".to_string()));
        assert_eq!(event.resource_type, Some("boilerplate".to_string()));
        assert_eq!(event.result, AuditResult::SuccessWithWarnings);
        assert_eq!(event.severity, AuditSeverity::Warning);
        assert_eq!(event.details.get("files_generated"), Some(&"42".to_string()));
    }

    #[test]
    fn test_audit_event_type_category() {
        assert_eq!(
            UnifiedAuditEventType::DocumentUpload.category(),
            "document_management"
        );
        assert_eq!(
            UnifiedAuditEventType::ProjectGeneration.category(),
            "boilerplate_generation"
        );
        assert_eq!(
            UnifiedAuditEventType::StandardsApplication.category(),
            "governance"
        );
    }

    #[test]
    fn test_audit_result_description() {
        assert_eq!(AuditResult::Success.description(), "Success");
        assert_eq!(AuditResult::Failed.description(), "Failed");
    }

    #[test]
    fn test_audit_severity_ordering() {
        assert!(AuditSeverity::Info < AuditSeverity::Warning);
        assert!(AuditSeverity::Warning < AuditSeverity::Error);
        assert!(AuditSeverity::Error < AuditSeverity::Critical);
    }

    #[test]
    fn test_audit_statistics_success_rate() {
        let mut stats = AuditStatistics::new();
        stats.total_events = 10;
        stats.failed_events = 2;

        assert_eq!(stats.success_rate(), 80.0);
    }

    #[test]
    fn test_audit_statistics_success_rate_all_success() {
        let mut stats = AuditStatistics::new();
        stats.total_events = 10;
        stats.failed_events = 0;

        assert_eq!(stats.success_rate(), 100.0);
    }

    #[test]
    fn test_audit_statistics_success_rate_empty() {
        let stats = AuditStatistics::new();

        assert_eq!(stats.success_rate(), 100.0);
    }

    #[tokio::test]
    async fn test_in_memory_logger_log_event() {
        let logger = InMemoryUnifiedAuditLogger::new();

        let event = UnifiedAuditEvent::new(
            UnifiedAuditEventType::DocumentUpload,
            "proj-1".to_string(),
            "user-1".to_string(),
        );

        let event_id = logger.log_event(event).await.unwrap();

        assert!(!event_id.is_empty());
        assert_eq!(logger.get_all_events().len(), 1);
    }

    #[tokio::test]
    async fn test_in_memory_logger_query_trail() {
        let logger = InMemoryUnifiedAuditLogger::new();

        let event1 = UnifiedAuditEvent::new(
            UnifiedAuditEventType::DocumentUpload,
            "proj-1".to_string(),
            "user-1".to_string(),
        );

        let event2 = UnifiedAuditEvent::new(
            UnifiedAuditEventType::ProjectGeneration,
            "proj-1".to_string(),
            "user-2".to_string(),
        );

        logger.log_event(event1).await.unwrap();
        logger.log_event(event2).await.unwrap();

        let filters = AuditTrailFilters {
            project_id: Some("proj-1".to_string()),
            ..Default::default()
        };

        let results = logger.query_trail(&filters).await.unwrap();

        assert_eq!(results.len(), 2);
    }

    #[tokio::test]
    async fn test_in_memory_logger_get_project_trail() {
        let logger = InMemoryUnifiedAuditLogger::new();

        let event = UnifiedAuditEvent::new(
            UnifiedAuditEventType::DocumentUpload,
            "proj-1".to_string(),
            "user-1".to_string(),
        );

        logger.log_event(event).await.unwrap();

        let trail = logger.get_project_trail("proj-1").await.unwrap();

        assert_eq!(trail.len(), 1);
    }

    #[tokio::test]
    async fn test_in_memory_logger_get_statistics() {
        let logger = InMemoryUnifiedAuditLogger::new();

        let event = UnifiedAuditEvent::new(
            UnifiedAuditEventType::DocumentUpload,
            "proj-1".to_string(),
            "user-1".to_string(),
        );

        logger.log_event(event).await.unwrap();

        let stats = logger.get_statistics("proj-1").await.unwrap();

        assert_eq!(stats.total_events, 1);
        assert_eq!(stats.success_rate(), 100.0);
    }

    #[tokio::test]
    async fn test_in_memory_logger_verify_integrity() {
        let logger = InMemoryUnifiedAuditLogger::new();

        let result = logger.verify_integrity().await.unwrap();

        assert!(result);
    }
}

