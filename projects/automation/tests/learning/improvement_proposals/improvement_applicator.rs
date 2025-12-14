#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_result_success() {
        let result = ValidationResult::success();
        assert!(result.is_valid);
        assert!(result.errors.is_empty());
    }

    #[test]
    fn test_validation_result_failure() {
        let errors = vec!["Error 1".to_string(), "Error 2".to_string()];
        let result = ValidationResult::failure(errors.clone());
        assert!(!result.is_valid);
        assert_eq!(result.errors, errors);
    }

    #[test]
    fn test_application_result_success() {
        let result = ApplicationResult::success("path/to/resource".to_string(), 1, "backup".to_string());
        assert!(result.success);
        assert_eq!(result.changes_applied, 1);
        assert!(result.backup.is_some());
    }

    #[test]
    fn test_application_result_failure() {
        let result = ApplicationResult::failure("path/to/resource".to_string(), "Error message".to_string());
        assert!(!result.success);
        assert_eq!(result.changes_applied, 0);
        assert!(result.error.is_some());
    }

    #[test]
    fn test_validate_rust_syntax_balanced() {
        let applicator = DefaultImprovementApplicator::new();
        let content = "fn main() { println!(\"Hello\"); }";
        let result = applicator.validate_syntax("rust", content);
        assert!(result.is_valid);
    }

    #[test]
    fn test_validate_rust_syntax_unbalanced_braces() {
        let applicator = DefaultImprovementApplicator::new();
        let content = "fn main() { println!(\"Hello\"); ";
        let result = applicator.validate_syntax("rust", content);
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_validate_json_syntax_valid() {
        let applicator = DefaultImprovementApplicator::new();
        let content = r#"{"key": "value"}"#;
        let result = applicator.validate_syntax("json", content);
        assert!(result.is_valid);
    }

    #[test]
    fn test_validate_json_syntax_invalid() {
        let applicator = DefaultImprovementApplicator::new();
        let content = r#"{"key": "value"#;
        let result = applicator.validate_syntax("json", content);
        assert!(!result.is_valid);
    }

    #[test]
    fn test_apply_improvement_success() {
        let applicator = DefaultImprovementApplicator::new();
        let result = applicator
            .apply_improvement("prop-1", "boilerplate/rust-axum", "fn new() {}")
            .unwrap();
        assert!(result.success);
        assert_eq!(result.changes_applied, 1);
    }

    #[test]
    fn test_apply_improvement_empty_proposal_id() {
        let applicator = DefaultImprovementApplicator::new();
        let result = applicator.apply_improvement("", "boilerplate/rust-axum", "fn new() {}");
        assert!(result.is_err());
    }

    #[test]
    fn test_apply_improvement_empty_resource() {
        let applicator = DefaultImprovementApplicator::new();
        let result = applicator.apply_improvement("prop-1", "", "fn new() {}");
        assert!(result.is_err());
    }

    #[test]
    fn test_apply_improvement_empty_changes() {
        let applicator = DefaultImprovementApplicator::new();
        let result = applicator.apply_improvement("prop-1", "boilerplate/rust-axum", "");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_changes_valid() {
        let applicator = DefaultImprovementApplicator::new();
        let result = applicator.validate_changes("rust", "fn main() {}").unwrap();
        assert!(result.is_valid);
    }

    #[test]
    fn test_validate_changes_invalid_syntax() {
        let applicator = DefaultImprovementApplicator::new();
        let result = applicator.validate_changes("rust", "fn main() {").unwrap();
        assert!(!result.is_valid);
    }

    #[test]
    fn test_rollback_improvement() {
        let applicator = DefaultImprovementApplicator::new();
        
        // First apply an improvement
        applicator
            .apply_improvement("prop-1", "boilerplate/rust-axum", "fn new() {}")
            .unwrap();

        // Verify it was applied
        let verified = applicator
            .verify_application("prop-1", "boilerplate/rust-axum")
            .unwrap();
        assert!(verified);

        // Rollback
        applicator
            .rollback_improvement("prop-1", "boilerplate/rust-axum", "backup")
            .unwrap();

        // Verify it was rolled back
        let verified = applicator
            .verify_application("prop-1", "boilerplate/rust-axum")
            .unwrap();
        assert!(!verified);
    }

    #[test]
    fn test_verify_application_not_applied() {
        let applicator = DefaultImprovementApplicator::new();
        let verified = applicator
            .verify_application("prop-1", "boilerplate/rust-axum")
            .unwrap();
        assert!(!verified);
    }

    #[test]
    fn test_verify_application_applied() {
        let applicator = DefaultImprovementApplicator::new();
        
        // Apply an improvement
        applicator
            .apply_improvement("prop-1", "boilerplate/rust-axum", "fn new() {}")
            .unwrap();

        // Verify it was applied
        let verified = applicator
            .verify_application("prop-1", "boilerplate/rust-axum")
            .unwrap();
        assert!(verified);
    }

    #[test]
    fn test_apply_improvement_validation_failure() {
        let applicator = DefaultImprovementApplicator::new();
        let result = applicator.apply_improvement(
            "prop-1",
            "boilerplate/rust-axum",
            "fn main() {", // Unbalanced braces
        );

        assert!(result.is_ok());
        let app_result = result.unwrap();
        assert!(!app_result.success);
        assert!(app_result.error.is_some());
    }

    #[test]
    fn test_apply_improvement_whitespace_only_changes() {
        let applicator = DefaultImprovementApplicator::new();
        let result = applicator.apply_improvement("prop-1", "boilerplate/rust-axum", "   \n\t  ");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("empty or whitespace-only"));
    }

    #[test]
    fn test_rollback_improvement_not_found() {
        let applicator = DefaultImprovementApplicator::new();
        let result = applicator.rollback_improvement("prop-1", "boilerplate/rust-axum", "backup");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("No improvement found"));
    }

    #[test]
    fn test_rollback_improvement_empty_proposal_id() {
        let applicator = DefaultImprovementApplicator::new();
        let result = applicator.rollback_improvement("", "boilerplate/rust-axum", "backup");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Proposal ID cannot be empty"));
    }

    #[test]
    fn test_verify_application_empty_proposal_id() {
        let applicator = DefaultImprovementApplicator::new();
        let result = applicator.verify_application("", "boilerplate/rust-axum");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Proposal ID cannot be empty"));
    }

    #[test]
    fn test_validate_changes_empty_input() {
        let applicator = DefaultImprovementApplicator::new();
        let result = applicator.validate_changes("rust", "");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Changes cannot be empty"));
    }
}


