#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_engine_creation() {
        let engine = ValidationEngine::new("1.0.0".to_string());
        assert_eq!(engine.validators(), 0);
        assert_eq!(engine.rules(), 0);
    }

    #[test]
    fn test_register_validator() {
        let mut engine = ValidationEngine::new("1.0.0".to_string());
        let rule_id = ValidationRuleId::new("syntax-001".to_string());
        let rule = ValidationRule::new(
            rule_id.clone(),
            "Syntax Check".to_string(),
            ValidationCategory::Syntax,
            Severity::Error,
            "Check syntax".to_string(),
        );

        engine.register_rule(rule);
        engine.register_validator(rule_id, Box::new(SyntaxValidator::new("rust".to_string())));

        assert_eq!(engine.validators(), 1);
        assert_eq!(engine.rules(), 1);
    }

    #[test]
    fn test_syntax_validator() {
        let validator = SyntaxValidator::new("rust".to_string());
        let context = ValidationContext::new(
            "test-project".to_string(),
            "main.rs".to_string(),
            "rust".to_string(),
        );

        let result = validator.validate("", &context);
        assert!(!result.is_valid());
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_syntax_validator_balanced_braces() {
        let validator = SyntaxValidator::new("rust".to_string());
        let context = ValidationContext::new(
            "test-project".to_string(),
            "main.rs".to_string(),
            "rust".to_string(),
        );

        let result = validator.validate("fn main() { println!(\"hello\"); }", &context);
        assert!(result.is_valid());
    }

    #[test]
    fn test_syntax_validator_unbalanced_braces() {
        let validator = SyntaxValidator::new("rust".to_string());
        let context = ValidationContext::new(
            "test-project".to_string(),
            "main.rs".to_string(),
            "rust".to_string(),
        );

        let result = validator.validate("fn main() { println!(\"hello\");", &context);
        assert!(!result.is_valid());
        assert!(!result.errors.is_empty());
    }

    #[test]
    #[ignore]
    fn test_schema_validator() {
        let validator = SchemaValidator::new();
        let context = ValidationContext::new(
            "test-project".to_string(),
            "config.json".to_string(),
            "json".to_string(),
        );

        let valid_json = r#"{"name": "test", "value": 42}"#;
        let result = validator.validate(valid_json, &context);
        assert!(result.is_valid());

        let invalid_json = r#"{"name": "test", "value": 42"#;
        let result = validator.validate(invalid_json, &context);
        assert!(!result.is_valid());
    }

    #[test]
    fn test_quality_validator() {
        let validator = QualityValidator::new();
        let context = ValidationContext::new(
            "test-project".to_string(),
            "main.rs".to_string(),
            "rust".to_string(),
        );

        let clean_code = "fn main() {\n    println!(\"hello\");\n}";
        let result = validator.validate(clean_code, &context);
        assert!(result.is_valid());

        let code_with_trailing_space = "fn main() { \n    println!(\"hello\");\n}";
        let result = validator.validate(code_with_trailing_space, &context);
        assert!(!result.warnings.is_empty());
    }

    #[test]
    fn test_validation_engine_validate() {
        let mut engine = ValidationEngine::new("1.0.0".to_string());

        let syntax_rule_id = ValidationRuleId::new("syntax-001".to_string());
        let syntax_rule = ValidationRule::new(
            syntax_rule_id.clone(),
            "Syntax Check".to_string(),
            ValidationCategory::Syntax,
            Severity::Error,
            "Check syntax".to_string(),
        );

        engine.register_rule(syntax_rule);
        engine.register_validator(
            syntax_rule_id,
            Box::new(SyntaxValidator::new("rust".to_string())),
        );

        let context = ValidationContext::new(
            "test-project".to_string(),
            "main.rs".to_string(),
            "rust".to_string(),
        );

        let result = engine.validate("fn main() { }", &context);
        assert!(result.is_valid());
        assert_eq!(result.metadata.validators_run, 1);
    }

    #[test]
    fn test_validation_engine_validate_categories() {
        let mut engine = ValidationEngine::new("1.0.0".to_string());

        let syntax_rule_id = ValidationRuleId::new("syntax-001".to_string());
        let syntax_rule = ValidationRule::new(
            syntax_rule_id.clone(),
            "Syntax Check".to_string(),
            ValidationCategory::Syntax,
            Severity::Error,
            "Check syntax".to_string(),
        );

        let quality_rule_id = ValidationRuleId::new("quality-001".to_string());
        let quality_rule = ValidationRule::new(
            quality_rule_id.clone(),
            "Quality Check".to_string(),
            ValidationCategory::Quality,
            Severity::Warning,
            "Check quality".to_string(),
        );

        engine.register_rule(syntax_rule);
        engine.register_rule(quality_rule);
        engine.register_validator(
            syntax_rule_id,
            Box::new(SyntaxValidator::new("rust".to_string())),
        );
        engine.register_validator(quality_rule_id, Box::new(QualityValidator::new()));

        let context = ValidationContext::new(
            "test-project".to_string(),
            "main.rs".to_string(),
            "rust".to_string(),
        );

        let result =
            engine.validate_categories("fn main() { }", &context, &[ValidationCategory::Syntax]);
        assert_eq!(result.metadata.validators_run, 1);
    }
}


