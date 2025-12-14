#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::types::MessageMetadata;

    use tempfile::TempDir;

    #[test]
    fn test_interaction_creation() {
        let interaction = Interaction::new(
            "request".to_string(),
            "req-1".to_string(),
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "{}".to_string(),
            "success".to_string(),
        );

        assert_eq!(interaction.event_type, "request");
        assert_eq!(interaction.request_id, "req-1");
        assert_eq!(interaction.message_type, "AnalysisRequest");
        assert_eq!(interaction.phase, "analysis");
        assert_eq!(interaction.outcome, "success");
        assert!(!interaction.id.is_empty());
    }

    #[test]
    fn test_interaction_with_error() {
        let interaction = Interaction::new(
            "error".to_string(),
            "req-1".to_string(),
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "{}".to_string(),
            "error".to_string(),
        )
        .with_error("Test error".to_string());

        assert_eq!(interaction.error_message, Some("Test error".to_string()));
    }

    #[test]
    fn test_interaction_with_processing_time() {
        let interaction = Interaction::new(
            "response".to_string(),
            "req-1".to_string(),
            "AnalysisResponse".to_string(),
            "analysis".to_string(),
            "{}".to_string(),
            "success".to_string(),
        )
        .with_processing_time(150);

        assert_eq!(interaction.processing_time, Some(150));
    }

    #[test]
    fn test_interaction_filter_creation() {
        let filter = InteractionFilter::new();
        assert!(filter.request_id.is_none());
        assert!(filter.message_type.is_none());
    }

    #[test]
    fn test_interaction_filter_builder() {
        let filter = InteractionFilter::new()
            .with_request_id("req-1".to_string())
            .with_message_type("AnalysisRequest".to_string())
            .with_phase("analysis".to_string());

        assert_eq!(filter.request_id, Some("req-1".to_string()));
        assert_eq!(filter.message_type, Some("AnalysisRequest".to_string()));
        assert_eq!(filter.phase, Some("analysis".to_string()));
    }

    #[test]
    fn test_interaction_matches_filter() {
        let interaction = Interaction::new(
            "request".to_string(),
            "req-1".to_string(),
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "{}".to_string(),
            "success".to_string(),
        );

        let matching_filter = InteractionFilter::new().with_request_id("req-1".to_string());
        assert!(interaction.matches_filter(&matching_filter));

        let non_matching_filter = InteractionFilter::new().with_request_id("req-2".to_string());
        assert!(!interaction.matches_filter(&non_matching_filter));
    }

    #[test]
    fn test_audit_trail_logger_creation() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let _logger = AuditTrailLogger::new(&log_path).unwrap();
    }

    #[test]
    fn test_log_request() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        let result = logger.log_request(&message);
        assert!(result.is_ok());

        // Verify file was created
        assert!(log_path.exists());
    }

    #[test]
    fn test_log_response() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisResponse".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        let result = logger.log_response(&message);
        assert!(result.is_ok());
    }

    #[test]
    fn test_log_error() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let result = logger.log_error("req-1", "Test error");
        assert!(result.is_ok());
    }

    #[test]
    fn test_log_timeout() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let result = logger.log_timeout("req-1");
        assert!(result.is_ok());
    }

    #[test]
    fn test_log_fallback() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let result = logger.log_fallback("req-1", "AI unavailable");
        assert!(result.is_ok());
    }

    #[test]
    fn test_query_interactions_empty() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let filter = InteractionFilter::new();
        let result = logger.query_interactions(&filter);
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn test_query_interactions_with_filter() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        logger.log_request(&message).unwrap();

        let filter = InteractionFilter::new().with_request_id("req-1".to_string());
        let result = logger.query_interactions(&filter);
        assert!(result.is_ok());
        let interactions = result.unwrap();
        assert!(!interactions.is_empty());
        assert_eq!(interactions[0].request_id, "req-1");
    }

    #[test]
    fn test_query_interactions_by_message_type() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        logger.log_request(&message).unwrap();

        let filter = InteractionFilter::new().with_message_type("AnalysisRequest".to_string());
        let result = logger.query_interactions(&filter);
        assert!(result.is_ok());
        let interactions = result.unwrap();
        assert!(!interactions.is_empty());
        assert_eq!(interactions[0].message_type, "AnalysisRequest");
    }

    #[test]
    fn test_query_interactions_by_phase() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        logger.log_request(&message).unwrap();

        let filter = InteractionFilter::new().with_phase("analysis".to_string());
        let result = logger.query_interactions(&filter);
        assert!(result.is_ok());
        let interactions = result.unwrap();
        assert!(!interactions.is_empty());
        assert_eq!(interactions[0].phase, "analysis");
    }

    #[test]
    fn test_query_interactions_by_event_type() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        logger.log_request(&message).unwrap();

        let filter = InteractionFilter::new().with_event_type("request".to_string());
        let result = logger.query_interactions(&filter);
        assert!(result.is_ok());
        let interactions = result.unwrap();
        assert!(!interactions.is_empty());
        assert_eq!(interactions[0].event_type, "request");
    }
}

