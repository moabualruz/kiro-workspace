#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_llm_error_display() {
        let err = LLMError::Unavailable("service not running".to_string());
        assert_eq!(err.to_string(), "LLM unavailable: service not running");

        let err = LLMError::Timeout("30 seconds".to_string());
        assert_eq!(err.to_string(), "LLM timeout: 30 seconds");

        let err = LLMError::InvalidOutput("syntax error".to_string());
        assert_eq!(err.to_string(), "Invalid LLM output: syntax error");
    }

    #[test]
    fn test_validation_error_creation() {
        let err = ValidationError::new("syntax error".to_string());
        assert_eq!(err.description, "syntax error");
        assert!(err.location.is_none());
        assert!(err.suggestion.is_none());
    }

    #[test]
    fn test_validation_error_with_location() {
        let err = ValidationError::new("syntax error".to_string())
            .with_location("line 42".to_string());
        assert_eq!(err.location, Some("line 42".to_string()));
    }

    #[test]
    fn test_validation_error_with_suggestion() {
        let err = ValidationError::new("syntax error".to_string())
            .with_suggestion("add semicolon".to_string());
        assert_eq!(err.suggestion, Some("add semicolon".to_string()));
    }

    #[test]
    fn test_validation_error_display() {
        let err = ValidationError::new("syntax error".to_string())
            .with_location("line 42".to_string())
            .with_suggestion("add semicolon".to_string());
        assert_eq!(
            err.to_string(),
            "syntax error at line 42 (suggestion: add semicolon)"
        );
    }

    #[test]
    fn test_validation_error_to_llm_error() {
        let val_err = ValidationError::new("syntax error".to_string());
        let llm_err: LLMError = val_err.into();
        match llm_err {
            LLMError::ValidationFailed(_) => (),
            _ => panic!("Expected ValidationFailed"),
        }
    }
}

