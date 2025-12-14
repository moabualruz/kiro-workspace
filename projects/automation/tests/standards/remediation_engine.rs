#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::{CodeLocation, ViolationSeverity};

    fn create_test_violation(
        standard_id: &str,
        message: &str,
        file: &str,
    ) -> StandardViolation {
        let location = CodeLocation::new(
            file.to_string(),
            1,
            1,
            "test code".to_string(),
        );
        StandardViolation::new(
            standard_id.to_string(),
            "Test Standard".to_string(),
            "test-rule".to_string(),
            ViolationSeverity::Warning,
            location,
            message.to_string(),
            "test snippet".to_string(),
        )
    }

    #[test]
    fn test_engine_creation() {
        let engine = DefaultRemediationEngine::new();
        assert!(!engine.language_templates.is_empty());
    }

    #[test]
    fn test_suggest_naming_camelcase() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Variable names must use camelCase",
            "test.ts",
        );

        let suggestion = engine.suggest_naming_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("camelCase"));
    }

    #[test]
    fn test_suggest_naming_pascalcase() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Class names must use PascalCase",
            "test.ts",
        );

        let suggestion = engine.suggest_naming_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("PascalCase"));
    }

    #[test]
    fn test_suggest_naming_snake_case() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Function names must use snake_case",
            "test.py",
        );

        let suggestion = engine.suggest_naming_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("snake_case"));
    }

    #[test]
    fn test_suggest_formatting_line_length() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "formatting",
            "Line exceeds maximum length of 120 characters",
            "test.ts",
        );

        let suggestion = engine.suggest_formatting_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("line"));
    }

    #[test]
    fn test_suggest_formatting_indentation() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "formatting",
            "Indentation must be 2 spaces",
            "test.ts",
        );

        let suggestion = engine.suggest_formatting_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("indentation"));
    }

    #[test]
    fn test_suggest_formatting_trailing_whitespace() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "formatting",
            "Trailing whitespace detected",
            "test.ts",
        );

        let suggestion = engine.suggest_formatting_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("trailing"));
    }

    #[test]
    fn test_suggest_documentation_missing_function() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "documentation",
            "Missing documentation for function",
            "test.ts",
        );

        let suggestion = engine.suggest_documentation_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("function"));
    }

    #[test]
    fn test_suggest_documentation_missing_class() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "documentation",
            "Missing documentation for class",
            "test.ts",
        );

        let suggestion = engine.suggest_documentation_fix(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("class"));
    }

    #[test]
    fn test_extract_language_typescript() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation("test", "test", "test.ts");
        let language = engine.extract_language(&violation);
        assert_eq!(language, "typescript");
    }

    #[test]
    fn test_extract_language_rust() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation("test", "test", "test.rs");
        let language = engine.extract_language(&violation);
        assert_eq!(language, "rust");
    }

    #[test]
    fn test_extract_language_python() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation("test", "test", "test.py");
        let language = engine.extract_language(&violation);
        assert_eq!(language, "python");
    }

    #[test]
    fn test_extract_language_go() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation("test", "test", "test.go");
        let language = engine.extract_language(&violation);
        assert_eq!(language, "go");
    }

    #[test]
    fn test_extract_language_java() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation("test", "test", "test.java");
        let language = engine.extract_language(&violation);
        assert_eq!(language, "java");
    }

    #[test]
    fn test_generate_suggestion_naming() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Variable names must use camelCase",
            "test.ts",
        );

        let suggestion = engine.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        assert!(suggestion.unwrap().contains("camelCase"));
    }

    #[test]
    fn test_generate_suggestion_formatting() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "formatting",
            "Line exceeds maximum length",
            "test.ts",
        );

        let suggestion = engine.generate_suggestion(&violation);
        assert!(suggestion.is_some());
    }

    #[test]
    fn test_generate_suggestion_documentation() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "documentation",
            "Missing documentation for function",
            "test.ts",
        );

        let suggestion = engine.generate_suggestion(&violation);
        assert!(suggestion.is_some());
    }

    #[test]
    fn test_generate_all_suggestions() {
        let engine = DefaultRemediationEngine::new();
        let violations = vec![
            create_test_violation(
                "naming-conventions",
                "Variable names must use camelCase",
                "test.ts",
            ),
            create_test_violation(
                "formatting",
                "Line exceeds maximum length",
                "test.ts",
            ),
            create_test_violation(
                "documentation",
                "Missing documentation for function",
                "test.ts",
            ),
        ];

        let suggestions = engine.generate_all_suggestions(&violations);
        assert_eq!(suggestions.len(), 3);
    }

    #[test]
    fn test_generate_all_suggestions_deduplication() {
        let engine = DefaultRemediationEngine::new();
        let violations = vec![
            create_test_violation(
                "naming-conventions",
                "Variable names must use camelCase",
                "test.ts",
            ),
            create_test_violation(
                "naming-conventions",
                "Variable names must use camelCase",
                "test.ts",
            ),
        ];

        let suggestions = engine.generate_all_suggestions(&violations);
        assert_eq!(suggestions.len(), 1);
    }

    #[test]
    fn test_language_specific_suggestion_typescript() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Variable names must use camelCase",
            "test.ts",
        );

        let suggestion = engine.suggest_language_specific_fix(&violation, "typescript");
        assert!(suggestion.is_some());
    }

    #[test]
    fn test_language_specific_suggestion_rust() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Function names must use snake_case",
            "test.rs",
        );

        let suggestion = engine.suggest_language_specific_fix(&violation, "rust");
        assert!(suggestion.is_some());
    }

    #[test]
    fn test_language_specific_suggestion_python() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Function names must use snake_case",
            "test.py",
        );

        let suggestion = engine.suggest_language_specific_fix(&violation, "python");
        assert!(suggestion.is_some());
    }

    #[test]
    fn test_suggest_naming_fix_not_naming_standard() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "formatting",
            "Variable names must use camelCase",
            "test.ts",
        );

        let suggestion = engine.suggest_naming_fix(&violation);
        assert!(suggestion.is_none());
    }

    #[test]
    fn test_suggest_formatting_fix_not_formatting_standard() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "naming-conventions",
            "Line exceeds maximum length",
            "test.ts",
        );

        let suggestion = engine.suggest_formatting_fix(&violation);
        assert!(suggestion.is_none());
    }

    #[test]
    fn test_suggest_documentation_fix_not_documentation_standard() {
        let engine = DefaultRemediationEngine::new();
        let violation = create_test_violation(
            "formatting",
            "Missing documentation for function",
            "test.ts",
        );

        let suggestion = engine.suggest_documentation_fix(&violation);
        assert!(suggestion.is_none());
    }
}

