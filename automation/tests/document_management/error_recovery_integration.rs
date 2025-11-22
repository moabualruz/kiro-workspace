#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_recovery_notification_creation() {
        let notification = ErrorRecoveryNotification::new(
            "Test Error",
            "Test user message",
            "Test technical details",
        );

        assert_eq!(notification.error_type, "Test Error");
        assert_eq!(notification.user_message, "Test user message");
        assert_eq!(notification.technical_details, "Test technical details");
        assert!(notification.proceed_with_fallback);
    }

    #[test]
    fn test_error_recovery_notification_with_suggestions() {
        let notification = ErrorRecoveryNotification::new(
            "Test Error",
            "Test message",
            "Test details",
        )
        .add_suggestion("Suggestion 1")
        .add_suggestion("Suggestion 2");

        assert_eq!(notification.suggestions.len(), 2);
        assert_eq!(notification.suggestions[0], "Suggestion 1");
        assert_eq!(notification.suggestions[1], "Suggestion 2");
    }

    #[test]
    fn test_error_recovery_notification_format() {
        let notification = ErrorRecoveryNotification::new(
            "Test Error",
            "Test message",
            "Test details",
        )
        .add_suggestion("Suggestion 1");

        let formatted = notification.format_message();

        assert!(formatted.contains("Test Error"));
        assert!(formatted.contains("Test message"));
        assert!(formatted.contains("Suggestion 1"));
        assert!(formatted.contains("fallback context"));
    }

    #[test]
    fn test_error_recovery_handler_creation() {
        let handler = GenerationErrorRecoveryHandler::new();
        assert!(handler.logger.is_none());
    }

    #[tokio::test]
    async fn test_handle_retrieval_error() {
        let handler = GenerationErrorRecoveryHandler::new();
        let error = DocumentError::not_found("doc-1");

        let notification = handler
            .handle_retrieval_error("proj-1", "doc-1", &error)
            .await;

        assert_eq!(notification.error_type, "Document Retrieval Error");
        assert!(!notification.suggestions.is_empty());
        assert!(notification.proceed_with_fallback);
    }

    #[tokio::test]
    async fn test_handle_processing_error() {
        let handler = GenerationErrorRecoveryHandler::new();

        let notification = handler
            .handle_processing_error("proj-1", "doc-1", "Invalid format")
            .await;

        assert_eq!(notification.error_type, "Document Processing Error");
        assert!(!notification.suggestions.is_empty());
        assert!(notification.proceed_with_fallback);
    }

    #[tokio::test]
    async fn test_handle_timeout_error() {
        let handler = GenerationErrorRecoveryHandler::new();

        let notification = handler.handle_timeout_error("proj-1").await;

        assert_eq!(notification.error_type, "Document Retrieval Timeout");
        assert!(!notification.suggestions.is_empty());
        assert!(notification.proceed_with_fallback);
    }

    #[tokio::test]
    async fn test_handle_partial_context() {
        let handler = GenerationErrorRecoveryHandler::new();

        let notification = handler
            .handle_partial_context("proj-1", 5, 2)
            .await;

        assert_eq!(notification.error_type, "Partial Document Context");
        assert!(notification.user_message.contains("3/5"));
        assert!(!notification.suggestions.is_empty());
    }
}

