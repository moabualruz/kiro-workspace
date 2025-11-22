#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_syntax_error_display() {
        let error = ParsingError::SyntaxError {
            language: "typescript".to_string(),
            line: 5,
            column: 10,
            message: "Unexpected token".to_string(),
        };

        let display = format!("{}", error);
        assert!(display.contains("typescript"));
        assert!(display.contains("5"));
        assert!(display.contains("10"));
    }

    #[test]
    fn test_validate_syntax_valid() {
        let handler = ParsingErrorHandler::default();
        let code = "{ let x = [1, 2, 3]; }";

        let result = handler.validate_syntax(code, "typescript");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_syntax_unbalanced_braces() {
        let handler = ParsingErrorHandler::default();
        let code = "{ let x = [1, 2, 3]; ";

        let result = handler.validate_syntax(code, "typescript");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_syntax_unbalanced_brackets() {
        let handler = ParsingErrorHandler::default();
        let code = "{ let x = [1, 2, 3; }";

        let result = handler.validate_syntax(code, "typescript");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_language_supported() {
        let handler = ParsingErrorHandler::default();

        let result = handler.validate_language("typescript");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_language_unsupported() {
        let handler = ParsingErrorHandler::default();

        let result = handler.validate_language("cobol");
        assert!(result.is_err());
    }

    #[test]
    fn test_recovery_strategy_skip() {
        let handler = ParsingErrorHandler::new(RecoveryStrategy::Skip, false);
        let error = ParsingError::SyntaxError {
            language: "typescript".to_string(),
            line: 1,
            column: 1,
            message: "Test error".to_string(),
        };

        let result = handler.handle_error(error);
        assert!(result.is_ok());
    }

    #[test]
    fn test_recovery_strategy_fail() {
        let handler = ParsingErrorHandler::new(RecoveryStrategy::Fail, false);
        let error = ParsingError::SyntaxError {
            language: "typescript".to_string(),
            line: 1,
            column: 1,
            message: "Test error".to_string(),
        };

        let result = handler.handle_error(error);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_continue_on_error() {
        let handler_skip = ParsingErrorHandler::new(RecoveryStrategy::Skip, false);
        assert!(handler_skip.should_continue_on_error());

        let handler_fail = ParsingErrorHandler::new(RecoveryStrategy::Fail, false);
        assert!(!handler_fail.should_continue_on_error());
    }
}


