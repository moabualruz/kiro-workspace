#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_error_handler_creation() {
        let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
        assert_eq!(handler.get_error_count().await, 0);
    }

    #[tokio::test]
    async fn test_error_logging() {
        let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
        handler.error("Test error", Some("test context"), Some("error details")).await;

        let logs = handler.get_logs().await;
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].level, LogLevel::Error);
    }

    #[tokio::test]
    async fn test_parsing_error_logging() {
        let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
        handler.log_parsing_error("test.rs", "rust", "syntax error").await;

        let logs = handler.get_logs().await;
        assert_eq!(logs.len(), 1);
        assert!(logs[0].message.contains("Parsing error"));
    }

    #[tokio::test]
    async fn test_log_filtering() {
        let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
        handler.info("Info message", None).await;
        handler.warn("Warning message", None).await;
        handler.error("Error message", None, None).await;

        let errors = handler.get_logs_by_level(LogLevel::Error).await;
        assert_eq!(errors.len(), 1);
    }

    #[tokio::test]
    async fn test_log_clearing() {
        let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
        handler.info("Test message", None).await;
        assert_eq!(handler.get_logs().await.len(), 1);

        handler.clear_logs().await;
        assert_eq!(handler.get_logs().await.len(), 0);
    }

    #[tokio::test]
    async fn test_recovery_strategy() {
        let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
        assert!(handler.should_continue_on_error());

        let handler = ErrorHandler::new(RecoveryStrategy::LogAndFail, true);
        assert!(!handler.should_continue_on_error());
    }

    #[test]
    fn test_error_display() {
        let error = PatternExtractionError::ParsingError {
            file: "test.rs".to_string(),
            language: "rust".to_string(),
            message: "syntax error".to_string(),
        };

        let display = format!("{}", error);
        assert!(display.contains("Parsing error"));
        assert!(display.contains("test.rs"));
    }
}

