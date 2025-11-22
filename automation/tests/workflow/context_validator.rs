#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::context::{ContextMetadata, ContextType};
    use std::path::PathBuf;

    fn create_test_item(content: &str, file_name: &str) -> ContextItem {
        ContextItem {
            metadata: ContextMetadata {
                context_type: ContextType::Business,
                file_path: PathBuf::from(file_name),
                created_at: Utc::now(),
                last_modified: Utc::now(),
                source: "test".to_string(),
                version: "1.0.0".to_string(),
            },
            content: content.to_string(),
            parsed: None,
        }
    }

    #[test]
    fn test_validator_creation() {
        let validator = DefaultContextValidator::new(30, 1);
        assert_eq!(validator.max_age_days, 30);
        assert_eq!(validator.min_items, 1);
    }

    #[test]
    fn test_validate_empty_context() {
        let validator = DefaultContextValidator::default();
        let result = validator.validate(&[]);
        assert!(result.is_valid);
        assert!(!result.warnings.is_empty());
    }

    #[test]
    fn test_validate_with_content() {
        let validator = DefaultContextValidator::default();
        let item = create_test_item("Business requirements", "requirements.md");
        let result = validator.validate(&[item]);
        assert!(result.is_valid);
    }

    #[test]
    fn test_validate_empty_content() {
        let validator = DefaultContextValidator::default();
        let item = create_test_item("", "empty.md");
        let result = validator.validate(&[item]);
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_completeness_score() {
        let validator = DefaultContextValidator::default();

        let empty_result = validator.validate_completeness(&[]);
        assert_eq!(empty_result, 0.0);

        let item = create_test_item("content", "business/requirements.md");
        let partial_result = validator.validate_completeness(&[item]);
        assert!(partial_result > 0.0);
    }

    #[test]
    fn test_validate_compliance_sensitive_data() {
        let validator = DefaultContextValidator::default();
        let item = create_test_item("Database password: secret123", "config.md");
        let errors = validator.validate_compliance(&[item]);
        assert!(!errors.is_empty());
    }

    #[test]
    fn test_validate_compliance_pii() {
        let validator = DefaultContextValidator::default();
        let item = create_test_item("User SSN: 123-45-6789", "user.md");
        let errors = validator.validate_compliance(&[item]);
        assert!(!errors.is_empty());
    }
}

