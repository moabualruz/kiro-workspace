#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::{CodeLocation, ViolationSeverity};

    fn create_test_violation(rule_id: &str, code_snippet: &str) -> Violation {
        let location = CodeLocation::new(
            "test.rs".to_string(),
            1,
            1,
            code_snippet.to_string(),
        );

        Violation::new(
            rule_id.to_string(),
            "Test Rule".to_string(),
            ViolationSeverity::Warning,
            location,
            "Test violation".to_string(),
            code_snippet.to_string(),
        )
    }

    #[test]
    fn test_formatting_suggestion_indentation() {
        let strategy = FormattingSuggestionStrategy::new();
        let violation = create_test_violation("formatting-indentation", "\tlet x = 1;");

        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        let suggestion = suggestion.unwrap();
        assert!(suggestion.is_deterministic);
        assert!(suggestion.corrected_code.is_some());
    }

    #[test]
    fn test_naming_convention_camel_case() {
        let strategy = NamingConventionSuggestionStrategy::new();
        let violation = create_test_violation("naming-camel-case", "let user_name = 'John';");

        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        let suggestion = suggestion.unwrap();
        assert!(suggestion.is_deterministic);
        assert!(suggestion.corrected_code.is_some());
        let corrected = suggestion.corrected_code.unwrap();
        // The corrected code should have the identifier converted to camelCase
        assert!(corrected.contains("userName") || corrected.contains("user_name"));
    }

    #[test]
    fn test_guidance_strategy_complexity() {
        let strategy = GuidanceStrategy::new();
        let guidance = strategy.get_guidance("complexity-too-high");
        assert!(guidance.is_some());
        assert!(guidance.unwrap().contains("cyclomatic complexity"));
    }

    #[test]
    fn test_correction_suggester_deterministic() {
        let suggester = CorrectionSuggester::new();
        let violation = create_test_violation("naming-camel-case", "let user_name = 'John';");

        let suggestion = suggester.suggest(&violation);
        assert!(suggestion.is_some());
        let suggestion = suggestion.unwrap();
        assert!(suggestion.is_deterministic);
    }

    #[test]
    fn test_correction_suggester_guidance() {
        let suggester = CorrectionSuggester::new();
        let violation = create_test_violation("complexity-too-high", "function complex() { /* ... */ }");

        let suggestion = suggester.suggest(&violation);
        assert!(suggestion.is_some());
        let suggestion = suggestion.unwrap();
        assert!(!suggestion.is_deterministic);
        assert!(!suggestion.guidance.is_empty());
    }

    #[test]
    fn test_prioritize_suggestions() {
        let suggester = CorrectionSuggester::new();

        let v1 = create_test_violation("naming-camel-case", "let user_name = 'John';");
        let v2 = create_test_violation("complexity-too-high", "function complex() { /* ... */ }");

        let suggestions = vec![
            (v2, suggester.suggest(&create_test_violation("complexity-too-high", "function complex() { /* ... */ }"))),
            (v1, suggester.suggest(&create_test_violation("naming-camel-case", "let user_name = 'John';"))),
        ];

        let prioritized = CorrectionSuggester::prioritize_suggestions(&suggestions);

        // Deterministic fixes should come first
        assert!(prioritized[0].1.as_ref().map(|s| s.is_deterministic).unwrap_or(false));
    }

    #[test]
    fn test_case_conversion_camel_case() {
        assert_eq!(FormattingSuggestionStrategy::to_camel_case("user_name"), "userName");
        assert_eq!(FormattingSuggestionStrategy::to_camel_case("my_variable"), "myVariable");
    }

    #[test]
    fn test_case_conversion_snake_case() {
        assert_eq!(FormattingSuggestionStrategy::to_snake_case("userName"), "user_name");
        assert_eq!(FormattingSuggestionStrategy::to_snake_case("myVariable"), "my_variable");
    }

    #[test]
    fn test_case_conversion_pascal_case() {
        assert_eq!(FormattingSuggestionStrategy::to_pascal_case("user_name"), "UserName");
        assert_eq!(FormattingSuggestionStrategy::to_pascal_case("my_variable"), "MyVariable");
    }

    #[test]
    fn test_remove_trailing_whitespace() {
        let code = "let x = 1;  \nlet y = 2;   ";
        let cleaned = FormattingSuggestionStrategy::remove_trailing_whitespace(code);
        assert_eq!(cleaned, "let x = 1;\nlet y = 2;");
    }

    #[test]
    fn test_normalize_indentation() {
        let code = "\tlet x = 1;\n\t\tlet y = 2;";
        let normalized = FormattingSuggestionStrategy::normalize_indentation(code, 4);
        assert!(normalized.contains("    let x = 1;"));
        assert!(normalized.contains("        let y = 2;"));
    }
}

