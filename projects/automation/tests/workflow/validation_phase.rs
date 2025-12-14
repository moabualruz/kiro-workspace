#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_phase_result_creation() {
        let code = "fn main() { println!(\"Hello\"); }".to_string();
        let result = ValidationPhaseResult::new(code.clone());

        assert_eq!(result.generated_code, code);
        assert!(result.validation_errors.is_empty());
        assert!(result.is_valid());
    }

    #[test]
    fn test_validation_issue_creation() {
        let issue = ValidationIssue::new(
            ValidationCategory::Syntax,
            Severity::Error,
            "Syntax error".to_string(),
            Location::new("test.rs".to_string()),
            "syntax_rule".to_string(),
        )
        .with_suggested_fix("Fix the syntax".to_string());

        assert_eq!(issue.category, ValidationCategory::Syntax);
        assert_eq!(issue.severity, Severity::Error);
        assert_eq!(issue.suggested_fix, Some("Fix the syntax".to_string()));
    }

    #[test]
    fn test_validation_metrics() {
        let mut metrics = ValidationMetrics::new();
        metrics.add_error(ValidationCategory::Syntax);
        metrics.add_error(ValidationCategory::Syntax);
        metrics.add_warning(ValidationCategory::Quality);

        assert_eq!(metrics.errors_by_category.get("Syntax"), Some(&2));
        assert_eq!(metrics.warnings_by_category.get("Quality"), Some(&1));
    }

    #[test]
    fn test_validation_phase_handler() {
        let handler = ValidationPhaseHandler::new()
            .add_workspace_rule(
                "naming_convention".to_string(),
                "Use camelCase for functions".to_string(),
            )
            .add_compliance_requirement(
                "documentation".to_string(),
                "All functions must be documented".to_string(),
            )
            .add_security_constraint(
                "no_hardcoded_secrets".to_string(),
                "No hardcoded secrets allowed".to_string(),
            );

        assert_eq!(handler.phase(), WorkflowPhase::Validation);
        assert_eq!(handler.workspace_rules.len(), 1);
        assert_eq!(handler.compliance_requirements.len(), 1);
        assert_eq!(handler.security_constraints.len(), 1);
    }

    #[test]
    fn test_validation_with_errors() {
        let code = "fn main() { password = \"secret123\"; }".to_string();
        let mut result = ValidationPhaseResult::new(code);

        let error = ValidationIssue::new(
            ValidationCategory::Security,
            Severity::Error,
            "Hardcoded secret detected".to_string(),
            Location::new("test.rs".to_string()),
            "no_hardcoded_secrets".to_string(),
        );

        result = result.add_error(error);

        assert!(!result.is_valid());
        assert_eq!(result.validation_errors.len(), 1);
        assert_eq!(result.validation_status, "Error");
    }

    #[test]
    fn test_validation_with_warnings() {
        let code = "fn main() { println!(\"Hello\"); }".to_string();
        let mut result = ValidationPhaseResult::new(code);

        let warning = ValidationIssue::new(
            ValidationCategory::Quality,
            Severity::Warning,
            "Missing documentation".to_string(),
            Location::new("test.rs".to_string()),
            "documentation".to_string(),
        );

        result = result.add_warning(warning);

        assert!(result.is_valid());
        assert_eq!(result.validation_warnings.len(), 1);
    }

    #[test]
    fn test_validation_summary() {
        let code = "fn main() {}".to_string();
        let mut result = ValidationPhaseResult::new(code);

        let error = ValidationIssue::new(
            ValidationCategory::Syntax,
            Severity::Error,
            "Error".to_string(),
            Location::new("test.rs".to_string()),
            "rule".to_string(),
        );
        result = result.add_error(error);

        let summary = result.summary();
        assert!(summary.contains("1 errors"));
    }
}

