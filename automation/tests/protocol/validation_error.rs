#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_error_creation() {
        let error = ValidationError::new("msg-1".to_string(), "corr-1".to_string());
        assert_eq!(error.message_id, "msg-1");
        assert_eq!(error.correlation_id, "corr-1");
        assert!(error.errors.is_empty());
    }

    #[test]
    fn test_validation_error_add_failure() {
        let error = ValidationError::new("msg-1".to_string(), "corr-1".to_string())
            .add_failure(
                "confidence".to_string(),
                "Out of range".to_string(),
                "0.0-1.0".to_string(),
                "1.5".to_string(),
            );

        assert_eq!(error.errors.len(), 1);
        assert_eq!(error.errors[0].field, "confidence");
    }

    #[test]
    fn test_validation_error_with_guidance() {
        let error = ValidationError::new("msg-1".to_string(), "corr-1".to_string())
            .with_guidance("Ensure confidence is between 0.0 and 1.0".to_string());

        assert_eq!(
            error.guidance,
            "Ensure confidence is between 0.0 and 1.0"
        );
    }

    #[test]
    fn test_validation_error_to_protocol_error() {
        let error = ValidationError::new("msg-1".to_string(), "corr-1".to_string())
            .add_failure(
                "confidence".to_string(),
                "Out of range".to_string(),
                "0.0-1.0".to_string(),
                "1.5".to_string(),
            );

        let protocol_error = error.to_protocol_error();
        match protocol_error {
            ProtocolError::ValidationError(msg) => {
                assert!(msg.contains("msg-1"));
                assert!(msg.contains("confidence"));
            }
            _ => panic!("Expected ValidationError"),
        }
    }

    #[test]
    fn test_validation_error_user_message() {
        let error = ValidationError::new("msg-1".to_string(), "corr-1".to_string())
            .add_failure(
                "confidence".to_string(),
                "Out of range".to_string(),
                "0.0-1.0".to_string(),
                "1.5".to_string(),
            )
            .with_guidance("Ensure confidence is between 0.0 and 1.0".to_string());

        let message = error.user_message();
        assert!(message.contains("msg-1"));
        assert!(message.contains("confidence"));
        assert!(message.contains("Out of range"));
        assert!(message.contains("Ensure confidence is between 0.0 and 1.0"));
    }

    #[test]
    fn test_validation_error_handler_creation() {
        let handler = ValidationErrorHandler::new();
        assert!(handler.logger.is_none());
    }

    #[test]
    fn test_validation_error_handler_missing_required_field() {
        let error = ValidationErrorHandler::missing_required_field(
            "msg-1".to_string(),
            "corr-1".to_string(),
            "confidence".to_string(),
        );

        assert_eq!(error.errors.len(), 1);
        assert_eq!(error.errors[0].field, "confidence");
        assert!(error.guidance.contains("confidence"));
    }

    #[test]
    fn test_validation_error_handler_invalid_field_type() {
        let error = ValidationErrorHandler::invalid_field_type(
            "msg-1".to_string(),
            "corr-1".to_string(),
            "confidence".to_string(),
            "number".to_string(),
            "\"high\"".to_string(),
        );

        assert_eq!(error.errors.len(), 1);
        assert_eq!(error.errors[0].field, "confidence");
        assert!(error.guidance.contains("number"));
    }

    #[test]
    fn test_validation_error_handler_value_out_of_range() {
        let error = ValidationErrorHandler::value_out_of_range(
            "msg-1".to_string(),
            "corr-1".to_string(),
            "confidence".to_string(),
            "0.0".to_string(),
            "1.0".to_string(),
            "1.5".to_string(),
        );

        assert_eq!(error.errors.len(), 1);
        assert_eq!(error.errors[0].field, "confidence");
        assert!(error.guidance.contains("0.0"));
        assert!(error.guidance.contains("1.0"));
    }

    #[test]
    fn test_validation_error_handler_invalid_phase_type_combination() {
        let error = ValidationErrorHandler::invalid_phase_type_combination(
            "msg-1".to_string(),
            "corr-1".to_string(),
            "Analysis".to_string(),
            "RefinementResponse".to_string(),
        );

        assert_eq!(error.errors.len(), 1);
        assert_eq!(error.errors[0].field, "phase/message_type");
        assert!(error.guidance.contains("RefinementResponse"));
        assert!(error.guidance.contains("Analysis"));
    }

    #[test]
    fn test_validation_error_handler_invalid_confidence_score() {
        let error = ValidationErrorHandler::invalid_confidence_score(
            "msg-1".to_string(),
            "corr-1".to_string(),
            "1.5".to_string(),
        );

        assert_eq!(error.errors.len(), 1);
        assert_eq!(error.errors[0].field, "confidence");
        assert!(error.guidance.contains("0.0"));
        assert!(error.guidance.contains("1.0"));
    }

    #[test]
    fn test_validation_error_display() {
        let error = ValidationError::new("msg-1".to_string(), "corr-1".to_string())
            .add_failure(
                "confidence".to_string(),
                "Out of range".to_string(),
                "0.0-1.0".to_string(),
                "1.5".to_string(),
            );

        let display_string = format!("{}", error);
        assert!(display_string.contains("msg-1"));
        assert!(display_string.contains("confidence"));
    }

    #[test]
    fn test_validation_failure_creation() {
        let failure = ValidationFailure {
            field: "confidence".to_string(),
            reason: "Out of range".to_string(),
            expected: "0.0-1.0".to_string(),
            actual: "1.5".to_string(),
        };

        assert_eq!(failure.field, "confidence");
        assert_eq!(failure.reason, "Out of range");
        assert_eq!(failure.expected, "0.0-1.0");
        assert_eq!(failure.actual, "1.5");
    }
}

