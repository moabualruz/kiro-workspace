#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::validation_config_manager::SeverityLevel;
    use std::collections::HashMap;

    fn create_test_rule() -> StandardRule {
        StandardRule {
            id: "test-rule".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: r"let\s+([A-Z][a-zA-Z0-9]*)\s*=".to_string(),
            severity: SeverityLevel::Warning,
            enabled: true,
            parameters: HashMap::new(),
        }
    }

    #[test]
    fn test_validator_factory_creation() {
        let factory = ValidatorFactory::new();
        assert_eq!(factory.get_supported_languages().len(), 0);
    }

    #[test]
    fn test_validator_factory_register() {
        let factory = ValidatorFactory::new();
        let validator = Arc::new(SyntaxValidator::new("typescript".to_string()));
        assert!(factory.register_validator("typescript", validator).is_ok());
        assert!(factory.supports_language("typescript"));
    }

    #[test]
    fn test_validator_factory_get_validators() {
        let factory = ValidatorFactory::new();
        let validator = Arc::new(SyntaxValidator::new("typescript".to_string()));
        factory.register_validator("typescript", validator).unwrap();

        let validators = factory.get_validators("typescript");
        assert!(validators.is_ok());
        assert_eq!(validators.unwrap().len(), 1);
    }

    #[test]
    fn test_base_validator_validate_with_pattern() {
        let validator = BaseValidator::new("test".to_string(), "typescript".to_string());
        let rule = create_test_rule();
        let code = "let MyVariable = 5;";

        let violations = validator.validate(code, &rule, "test.ts").unwrap();
        assert_eq!(violations.len(), 1);
    }

    #[test]
    fn test_base_validator_supports_language() {
        let validator = BaseValidator::new("test".to_string(), "typescript".to_string());
        assert!(validator.supports_language("typescript"));
        assert!(validator.supports_language("TypeScript"));
        assert!(!validator.supports_language("python"));
    }

    #[test]
    fn test_syntax_validator_creation() {
        let validator = SyntaxValidator::new("typescript".to_string());
        assert!(validator.supports_language("typescript"));
    }

    #[test]
    fn test_style_validator_creation() {
        let validator = StyleValidator::new("typescript".to_string());
        assert!(validator.supports_language("typescript"));
    }

    #[test]
    fn test_complexity_validator_creation() {
        let validator = ComplexityValidator::new("typescript".to_string());
        assert!(validator.supports_language("typescript"));
    }

    #[test]
    fn test_security_validator_creation() {
        let validator = SecurityValidator::new("typescript".to_string());
        assert!(validator.supports_language("typescript"));
    }

    #[test]
    fn test_validator_factory_validate_rule() {
        let factory = ValidatorFactory::new();
        let validator = Arc::new(SyntaxValidator::new("typescript".to_string()));
        factory.register_validator("typescript", validator).unwrap();

        let rule = create_test_rule();
        let code = "let MyVariable = 5;";

        let violations = factory.validate_rule(code, "typescript", &rule, "test.ts").unwrap();
        assert_eq!(violations.len(), 1);
    }

    #[test]
    fn test_validator_factory_validate_rules() {
        let factory = ValidatorFactory::new();
        let validator = Arc::new(SyntaxValidator::new("typescript".to_string()));
        factory.register_validator("typescript", validator).unwrap();

        let rule = create_test_rule();
        let code = "let MyVariable = 5;\nlet AnotherVar = 10;";

        let violations = factory.validate_rules(code, "typescript", &[rule], "test.ts").unwrap();
        assert_eq!(violations.len(), 2);
    }

    #[test]
    fn test_validator_factory_unsupported_language() {
        let factory = ValidatorFactory::new();
        let rule = create_test_rule();
        let code = "let MyVariable = 5;";

        let result = factory.validate_rule(code, "python", &rule, "test.py");
        assert!(result.is_err());
    }
}

