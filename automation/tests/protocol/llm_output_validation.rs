#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_issue_severity_display() {
        assert_eq!(ValidationIssueSeverity::Error.to_string(), "Error");
        assert_eq!(ValidationIssueSeverity::Warning.to_string(), "Warning");
        assert_eq!(ValidationIssueSeverity::Info.to_string(), "Info");
    }

    #[test]
    fn test_validation_issue_creation() {
        let issue = ValidationIssue::new(
            ValidationIssueSeverity::Error,
            "Syntax error".to_string(),
            Some("line 42".to_string()),
        );

        assert_eq!(issue.severity, ValidationIssueSeverity::Error);
        assert_eq!(issue.description, "Syntax error");
        assert_eq!(issue.location, Some("line 42".to_string()));
        assert!(issue.suggestion.is_none());
    }

    #[test]
    fn test_validation_issue_with_suggestion() {
        let issue = ValidationIssue::new(
            ValidationIssueSeverity::Error,
            "Syntax error".to_string(),
            Some("line 42".to_string()),
        )
        .with_suggestion("Fix the syntax".to_string());

        assert_eq!(issue.suggestion, Some("Fix the syntax".to_string()));
    }

    #[test]
    fn test_validation_result_creation() {
        let result = LLMOutputValidationResult::new(true, 0.95);
        assert!(result.is_valid);
        assert_eq!(result.confidence, 0.95);
        assert!(result.issues.is_empty());
        assert!(result.breaking_changes.is_empty());
    }

    #[test]
    fn test_validation_result_add_issue() {
        let issue = ValidationIssue::new(
            ValidationIssueSeverity::Error,
            "Syntax error".to_string(),
            None,
        );
        let result = LLMOutputValidationResult::new(false, 0.0).add_issue(issue);

        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].severity, ValidationIssueSeverity::Error);
    }

    #[test]
    fn test_validation_result_add_breaking_change() {
        let result = LLMOutputValidationResult::new(false, 0.5)
            .add_breaking_change("Function signature changed".to_string());

        assert_eq!(result.breaking_changes.len(), 1);
        assert_eq!(result.breaking_changes[0], "Function signature changed");
    }

    #[test]
    fn test_validation_result_error_count() {
        let result = LLMOutputValidationResult::new(false, 0.0)
            .add_issue(ValidationIssue::new(
                ValidationIssueSeverity::Error,
                "Error 1".to_string(),
                None,
            ))
            .add_issue(ValidationIssue::new(
                ValidationIssueSeverity::Error,
                "Error 2".to_string(),
                None,
            ))
            .add_issue(ValidationIssue::new(
                ValidationIssueSeverity::Warning,
                "Warning 1".to_string(),
                None,
            ));

        assert_eq!(result.error_count(), 2);
        assert_eq!(result.warning_count(), 1);
    }

    #[test]
    fn test_validation_result_error_message() {
        let result = LLMOutputValidationResult::new(false, 0.0)
            .add_issue(
                ValidationIssue::new(
                    ValidationIssueSeverity::Error,
                    "Syntax error".to_string(),
                    Some("line 42".to_string()),
                )
                .with_suggestion("Fix the syntax".to_string()),
            )
            .add_breaking_change("Function signature changed".to_string());

        let message = result.error_message();
        assert!(message.contains("validation failed"));
        assert!(message.contains("Syntax error"));
        assert!(message.contains("line 42"));
        assert!(message.contains("Fix the syntax"));
        assert!(message.contains("Function signature changed"));
    }

    #[test]
    fn test_validation_error_handler_creation() {
        let handler = LLMOutputValidationErrorHandler::new();
        assert!(handler.logger.is_none());
    }

    #[test]
    fn test_validation_error_handler_syntax_error() {
        let result = LLMOutputValidationErrorHandler::syntax_error(
            "Missing semicolon".to_string(),
            Some("line 10".to_string()),
        );

        assert!(!result.is_valid);
        assert_eq!(result.error_count(), 1);
        assert_eq!(result.issues[0].severity, ValidationIssueSeverity::Error);
    }

    #[test]
    fn test_validation_error_handler_breaking_change() {
        let result = LLMOutputValidationErrorHandler::breaking_change(
            "Function signature changed".to_string(),
            "Update callers to use new signature".to_string(),
        );

        assert!(!result.is_valid);
        assert_eq!(result.breaking_changes.len(), 1);
        assert_eq!(result.error_count(), 1);
    }

    #[test]
    fn test_validation_error_handler_requirement_violation() {
        let result = LLMOutputValidationErrorHandler::requirement_violation(
            "Performance requirement".to_string(),
            "Code must run in < 100ms".to_string(),
        );

        assert!(!result.is_valid);
        assert_eq!(result.error_count(), 1);
        assert!(result.issues[0].description.contains("Requirement violation"));
    }

    #[test]
    fn test_validation_error_handler_with_warnings() {
        let result = LLMOutputValidationResult::new(true, 0.85);
        let result_with_warnings = LLMOutputValidationErrorHandler::with_warnings(
            result,
            vec!["Warning 1".to_string(), "Warning 2".to_string()],
        );

        assert_eq!(result_with_warnings.warning_count(), 2);
    }

    #[test]
    fn test_validation_issue_severity_comparison() {
        let error = ValidationIssueSeverity::Error;
        let warning = ValidationIssueSeverity::Warning;
        let info = ValidationIssueSeverity::Info;

        assert_eq!(error, ValidationIssueSeverity::Error);
        assert_ne!(error, warning);
        assert_ne!(warning, info);
    }

    #[test]
    fn test_validation_result_multiple_issues() {
        let result = LLMOutputValidationResult::new(false, 0.0)
            .add_issue(ValidationIssue::new(
                ValidationIssueSeverity::Error,
                "Error 1".to_string(),
                None,
            ))
            .add_issue(ValidationIssue::new(
                ValidationIssueSeverity::Warning,
                "Warning 1".to_string(),
                None,
            ))
            .add_issue(ValidationIssue::new(
                ValidationIssueSeverity::Info,
                "Info 1".to_string(),
                None,
            ));

        assert_eq!(result.issues.len(), 3);
        assert_eq!(result.error_count(), 1);
        assert_eq!(result.warning_count(), 1);
    }
}

