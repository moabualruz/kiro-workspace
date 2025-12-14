#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mode2_validation_config_default() {
        let config = Mode2ValidationConfig::default();
        assert!(config.validate_syntax);
        assert!(config.validate_schema);
        assert!(config.validate_rules);
        assert!(config.detect_regressions);
        assert!(config.verify_improvements);
        assert_eq!(config.min_similarity, 0.3);
        assert_eq!(config.max_similarity, 0.95);
        assert!(!config.allow_breaking_changes);
    }

    #[test]
    fn test_mode2_validator_creation() {
        let config = Mode2ValidationConfig::default();
        let validator = Mode2Validator::new(config);
        assert!(validator.config.validate_syntax);
    }

    #[test]
    fn test_validate_syntax_empty_code() {
        let validator = Mode2Validator::new(Mode2ValidationConfig::default());
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        let result = validator.validate_syntax("", &mut errors, &mut warnings);
        assert!(!result);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_validate_syntax_valid_code() {
        let validator = Mode2Validator::new(Mode2ValidationConfig::default());
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        let code = "fn main() { println!(\"Hello\"); }";
        let result = validator.validate_syntax(code, &mut errors, &mut warnings);
        assert!(result);
        assert_eq!(errors.len(), 0);
    }

    #[test]
    fn test_validate_syntax_unmatched_braces() {
        let validator = Mode2Validator::new(Mode2ValidationConfig::default());
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        let code = "fn main() { println!(\"Hello\"); ";
        let result = validator.validate_syntax(code, &mut errors, &mut warnings);
        assert!(!result);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_validate_syntax_unmatched_parentheses() {
        let validator = Mode2Validator::new(Mode2ValidationConfig::default());
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        let code = "fn main() { println!(\"Hello\"; }";
        let result = validator.validate_syntax(code, &mut errors, &mut warnings);
        assert!(!result);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_calculate_similarity_identical() {
        let validator = Mode2Validator::new(Mode2ValidationConfig::default());
        let code = "fn main() {\n    println!(\"Hello\");\n}";
        let similarity = validator.calculate_similarity(code, code);
        assert_eq!(similarity, 1.0);
    }

    #[test]
    fn test_calculate_similarity_different() {
        let validator = Mode2Validator::new(Mode2ValidationConfig::default());
        let original = "fn main() {}";
        let refined = "fn main() {\n    println!(\"Hello\");\n}";
        let similarity = validator.calculate_similarity(original, refined);
        assert!(similarity >= 0.0 && similarity <= 1.0);
    }

    #[test]
    fn test_file_validation_result_passed() {
        let result = FileValidationResult {
            file_path: "src/main.rs".to_string(),
            passed: true,
            syntax_valid: true,
            schema_valid: true,
            rules_compliant: true,
            no_regressions: true,
            improvements_verified: true,
            similarity_score: 0.8,
            errors: Vec::new(),
            warnings: Vec::new(),
            improvements: vec!["readability".to_string()],
            regressions: Vec::new(),
        };

        assert!(result.passed);
        assert!(result.syntax_valid);
        assert_eq!(result.improvements.len(), 1);
    }

    #[test]
    fn test_file_validation_result_failed() {
        let error = ValidationError {
            file: "src/main.rs".to_string(),
            message: "Syntax error".to_string(),
            code: "SYNTAX_ERROR".to_string(),
            line: Some(10),
        };

        let result = FileValidationResult {
            file_path: "src/main.rs".to_string(),
            passed: false,
            syntax_valid: false,
            schema_valid: true,
            rules_compliant: true,
            no_regressions: true,
            improvements_verified: false,
            similarity_score: 0.5,
            errors: vec![error],
            warnings: Vec::new(),
            improvements: Vec::new(),
            regressions: Vec::new(),
        };

        assert!(!result.passed);
        assert!(!result.syntax_valid);
        assert_eq!(result.errors.len(), 1);
    }
}


