#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generation_audit_event_creation() {
        let event = GenerationAuditEvent::new(
            "test-correlation-id".to_string(),
            GenerationEventType::GenerationStarted,
            "test-project".to_string(),
            "test.rs".to_string(),
            "rust".to_string(),
        );

        assert_eq!(event.correlation_id, "test-correlation-id");
        assert_eq!(event.project_id, "test-project");
        assert_eq!(event.file_path, "test.rs");
        assert_eq!(event.language, "rust");
        assert!(event.allowed);
    }

    #[test]
    fn test_generation_audit_event_with_violations() {
        let event = GenerationAuditEvent::new(
            "test-correlation-id".to_string(),
            GenerationEventType::ViolationsDetected,
            "test-project".to_string(),
            "test.rs".to_string(),
            "rust".to_string(),
        )
        .with_allowed(false);

        assert!(!event.allowed);
    }

    #[test]
    fn test_in_memory_logger_creation() {
        let logger = InMemoryGenerationAuditLogger::new();
        let events = logger.get_all_events();
        assert!(events.is_empty());
    }

    #[test]
    fn test_in_memory_logger_log_event() {
        let logger = InMemoryGenerationAuditLogger::new();
        let event = GenerationAuditEvent::new(
            "test-correlation-id".to_string(),
            GenerationEventType::GenerationStarted,
            "test-project".to_string(),
            "test.rs".to_string(),
            "rust".to_string(),
        );

        let result = logger.log_event(event);
        assert!(result.is_ok());

        let events = logger.get_all_events();
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn test_in_memory_logger_query_by_correlation_id() {
        let logger = InMemoryGenerationAuditLogger::new();
        let event = GenerationAuditEvent::new(
            "test-correlation-id".to_string(),
            GenerationEventType::GenerationStarted,
            "test-project".to_string(),
            "test.rs".to_string(),
            "rust".to_string(),
        );

        logger.log_event(event).unwrap();

        let events = logger.query_by_correlation_id("test-correlation-id").unwrap();
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn test_generation_attempt_creation() {
        let attempt = GenerationAttempt::new(
            "test-correlation-id".to_string(),
            "test-project".to_string(),
            "test.rs".to_string(),
            "rust".to_string(),
        );

        assert_eq!(attempt.correlation_id, "test-correlation-id");
        assert_eq!(attempt.project_id, "test-project");
        assert!(attempt.events.is_empty());
    }
}

