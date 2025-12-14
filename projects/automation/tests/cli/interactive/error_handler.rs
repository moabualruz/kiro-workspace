#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_handling_config_default() {
        let config = ErrorHandlingConfig::default();
        assert_eq!(config.max_retries, 3);
        assert_eq!(config.validation_error_strategy, RecoveryStrategy::PromptUser);
        assert_eq!(config.step_failure_strategy, RecoveryStrategy::PromptUser);
        assert_eq!(config.timeout_strategy, RecoveryStrategy::Retry);
    }

    #[test]
    fn test_error_handling_config_builder() {
        let config = ErrorHandlingConfig::new()
            .with_max_retries(5)
            .with_retry_delay(Duration::from_secs(1))
            .with_validation_error_strategy(RecoveryStrategy::Abort)
            .with_logging(false);

        assert_eq!(config.max_retries, 5);
        assert_eq!(config.retry_delay, Duration::from_secs(1));
        assert_eq!(config.validation_error_strategy, RecoveryStrategy::Abort);
        assert!(!config.log_errors);
    }

    #[test]
    fn test_error_handler_creation() {
        let handler = ErrorHandler::new();
        assert_eq!(handler.config().max_retries, 3);
    }

    #[test]
    fn test_error_handler_with_config() {
        let config = ErrorHandlingConfig::new().with_max_retries(5);
        let handler = ErrorHandler::with_config(config);
        assert_eq!(handler.config().max_retries, 5);
    }

    #[test]
    fn test_handle_validation_error() {
        let handler = ErrorHandler::new();
        let error = ValidationError::InvalidType {
            field: "age".to_string(),
            expected: "number".to_string(),
            received: "text".to_string(),
        };

        let strategy = handler.handle_validation_error(&error);
        assert_eq!(strategy, RecoveryStrategy::PromptUser);
    }

    #[test]
    fn test_handle_step_failure() {
        let handler = ErrorHandler::new();
        let strategy = handler.handle_step_failure("step1", "Connection failed");
        assert_eq!(strategy, RecoveryStrategy::PromptUser);
    }

    #[test]
    fn test_handle_timeout() {
        let handler = ErrorHandler::new();
        let strategy = handler.handle_timeout("step1", Duration::from_secs(30));
        assert_eq!(strategy, RecoveryStrategy::Retry);
    }

    #[test]
    fn test_get_error_message() {
        let handler = ErrorHandler::new();
        let message = handler.get_error_message("Something went wrong");
        assert_eq!(message, "Error: Something went wrong");
    }

    #[test]
    fn test_get_validation_recovery_suggestions_invalid_type() {
        let error = ValidationError::InvalidType {
            field: "age".to_string(),
            expected: "number".to_string(),
            received: "text".to_string(),
        };

        let suggestions = ErrorHandler::get_validation_recovery_suggestions(&error);
        assert!(!suggestions.is_empty());
        assert!(suggestions[0].contains("number"));
    }

    #[test]
    fn test_get_validation_recovery_suggestions_length() {
        let error = ValidationError::LengthConstraintViolation {
            field: "name".to_string(),
            min: Some(3),
            max: Some(50),
            actual: 2,
        };

        let suggestions = ErrorHandler::get_validation_recovery_suggestions(&error);
        assert!(!suggestions.is_empty());
        assert!(suggestions[0].contains("3"));
    }

    #[test]
    fn test_get_validation_recovery_suggestions_pattern() {
        let error = ValidationError::PatternMismatch {
            field: "email".to_string(),
            pattern: "^[a-z]+@[a-z]+\\.[a-z]+$".to_string(),
            value: "invalid".to_string(),
        };

        let suggestions = ErrorHandler::get_validation_recovery_suggestions(&error);
        assert!(!suggestions.is_empty());
        assert!(suggestions[0].contains("pattern"));
    }

    #[test]
    fn test_get_validation_recovery_suggestions_allowed_values() {
        let error = ValidationError::NotInAllowedValues {
            field: "color".to_string(),
            allowed: vec!["red".to_string(), "green".to_string(), "blue".to_string()],
            value: "yellow".to_string(),
        };

        let suggestions = ErrorHandler::get_validation_recovery_suggestions(&error);
        assert!(!suggestions.is_empty());
        assert!(suggestions[0].contains("red"));
    }

    #[test]
    fn test_get_step_failure_recovery_suggestions() {
        let suggestions = ErrorHandler::get_step_failure_recovery_suggestions("Connection timeout");
        assert!(!suggestions.is_empty());
        assert!(suggestions.iter().any(|s| s.contains("timeout")));
    }

    #[test]
    fn test_get_step_failure_recovery_suggestions_connection() {
        let suggestions = ErrorHandler::get_step_failure_recovery_suggestions("Connection refused");
        assert!(!suggestions.is_empty());
        assert!(suggestions.iter().any(|s| s.contains("network")));
    }

    #[test]
    fn test_get_step_failure_recovery_suggestions_permission() {
        let suggestions = ErrorHandler::get_step_failure_recovery_suggestions("Permission denied");
        assert!(!suggestions.is_empty());
        assert!(suggestions.iter().any(|s| s.contains("permission")));
    }

    #[test]
    fn test_get_step_failure_recovery_suggestions_not_found() {
        let suggestions = ErrorHandler::get_step_failure_recovery_suggestions("File not found");
        assert!(!suggestions.is_empty());
        assert!(suggestions.iter().any(|s| s.contains("resource")));
    }

    #[test]
    fn test_recovery_strategy_retry() {
        assert_eq!(RecoveryStrategy::Retry, RecoveryStrategy::Retry);
    }

    #[test]
    fn test_recovery_strategy_skip() {
        assert_eq!(RecoveryStrategy::Skip, RecoveryStrategy::Skip);
    }

    #[test]
    fn test_recovery_strategy_abort() {
        assert_eq!(RecoveryStrategy::Abort, RecoveryStrategy::Abort);
    }

    #[test]
    fn test_recovery_strategy_prompt_user() {
        assert_eq!(RecoveryStrategy::PromptUser, RecoveryStrategy::PromptUser);
    }
}

