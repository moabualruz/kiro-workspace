#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::configuration::{Severity, StandardCategory};

    fn create_test_standard() -> StandardDefinition {
        StandardDefinition {
            id: "naming".to_string(),
            name: "Naming Conventions".to_string(),
            description: "Enforce consistent naming patterns".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "camel-case".to_string(),
                name: "camelCase Variables".to_string(),
                description: "Variable names must use camelCase".to_string(),
                pattern: r"let\s+([A-Z][a-zA-Z0-9]*)\s*=".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        }
    }

    #[test]
    fn test_validator_creation() {
        let validator = BasicStandardsValidator::new();
        assert_eq!(validator.pattern_cache.lock().unwrap().len(), 0);
    }

    #[test]
    fn test_validate_rule_with_match() {
        let validator = BasicStandardsValidator::new();
        let standard = create_test_standard();
        let rule = &standard.rules[0];

        let code = "let MyVariable = 5;";
        let violations = validator
            .validate_rule(code, &standard.id, &standard.name, rule)
            .unwrap();

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].standard_id, "naming");
        assert_eq!(violations[0].rule_id, "camel-case");
    }

    #[test]
    fn test_validate_rule_no_match() {
        let validator = BasicStandardsValidator::new();
        let standard = create_test_standard();
        let rule = &standard.rules[0];

        let code = "let myVariable = 5;";
        let violations = validator
            .validate_rule(code, &standard.id, &standard.name, rule)
            .unwrap();

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_validate_against_standard() {
        let validator = BasicStandardsValidator::new();
        let standard = create_test_standard();

        let code = "let MyVariable = 5;\nlet anotherVar = 10;";
        let violations = validator
            .validate_against_standard(code, &standard)
            .unwrap();

        assert_eq!(violations.len(), 1);
    }

    #[test]
    fn test_pattern_caching() {
        let validator = BasicStandardsValidator::new();
        let pattern = r"let\s+([A-Z][a-zA-Z0-9]*)\s*=";

        // First call should compile and cache
        let _ = validator.get_pattern(pattern);
        assert_eq!(validator.pattern_cache.lock().unwrap().len(), 1);

        // Second call should use cache
        let _ = validator.get_pattern(pattern);
        assert_eq!(validator.pattern_cache.lock().unwrap().len(), 1);
    }

    #[test]
    fn test_invalid_pattern() {
        let validator = BasicStandardsValidator::new();
        let invalid_pattern = r"[invalid(";

        let result = validator.get_pattern(invalid_pattern);
        assert!(result.is_err());
    }

    #[test]
    fn test_code_location_extraction() {
        let validator = BasicStandardsValidator::new();
        let code = "let MyVariable = 5;";
        let location = validator.extract_location(code, "MyVariable", "test.ts");

        assert_eq!(location.file, "test.ts");
        assert_eq!(location.line, 1);
        assert!(location.column > 0);
    }

    #[test]
    fn test_multiline_code_location() {
        let validator = BasicStandardsValidator::new();
        let code = "let x = 1;\nlet MyVariable = 5;\nlet z = 3;";
        let location = validator.extract_location(code, "MyVariable", "test.ts");

        assert_eq!(location.line, 2);
    }

    #[test]
    fn test_snippet_extraction() {
        let validator = BasicStandardsValidator::new();
        let code = "let x = 1;\nlet MyVariable = 5;\nlet z = 3;";
        let snippet = validator.extract_snippet(code, 2);

        assert_eq!(snippet, "let MyVariable = 5;");
    }

    #[test]
    fn test_violation_severity_conversion() {
        let validator = BasicStandardsValidator::new();
        let standard = create_test_standard();
        let rule = &standard.rules[0];

        let code = "let MyVariable = 5;";
        let violations = validator
            .validate_rule(code, &standard.id, &standard.name, rule)
            .unwrap();

        assert_eq!(violations[0].severity, ViolationSeverity::Warning);
    }

    #[test]
    fn test_naming_pattern_camel_case() {
        assert!(NamingConventionValidator::matches_pattern(
            "myVariable",
            &NamingPattern::CamelCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "MyVariable",
            &NamingPattern::CamelCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "my_variable",
            &NamingPattern::CamelCase
        ));
    }

    #[test]
    fn test_naming_pattern_pascal_case() {
        assert!(NamingConventionValidator::matches_pattern(
            "MyVariable",
            &NamingPattern::PascalCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "myVariable",
            &NamingPattern::PascalCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "My_Variable",
            &NamingPattern::PascalCase
        ));
    }

    #[test]
    fn test_naming_pattern_snake_case() {
        assert!(NamingConventionValidator::matches_pattern(
            "my_variable",
            &NamingPattern::SnakeCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "myVariable",
            &NamingPattern::SnakeCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "MyVariable",
            &NamingPattern::SnakeCase
        ));
    }

    #[test]
    fn test_naming_pattern_screaming_snake_case() {
        assert!(NamingConventionValidator::matches_pattern(
            "MY_VARIABLE",
            &NamingPattern::ScreamingSnakeCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "my_variable",
            &NamingPattern::ScreamingSnakeCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "MyVariable",
            &NamingPattern::ScreamingSnakeCase
        ));
    }

    #[test]
    fn test_naming_pattern_kebab_case() {
        assert!(NamingConventionValidator::matches_pattern(
            "my-variable",
            &NamingPattern::KebabCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "myVariable",
            &NamingPattern::KebabCase
        ));
        assert!(!NamingConventionValidator::matches_pattern(
            "my_variable",
            &NamingPattern::KebabCase
        ));
    }

    #[test]
    fn test_extract_identifiers() {
        let code = "let myVar = 5;\nconst MyClass = class {};\nfunction doSomething() {}";
        let identifiers = NamingConventionValidator::extract_identifiers(code);

        assert!(identifiers.iter().any(|(name, _, _)| name == "myVar"));
        assert!(identifiers.iter().any(|(name, _, _)| name == "MyClass"));
        assert!(identifiers.iter().any(|(name, _, _)| name == "doSomething"));
    }

    #[test]
    fn test_suggest_fix_to_camel_case() {
        let fixed = NamingConventionValidator::suggest_fix("my_variable", &NamingPattern::CamelCase);
        assert_eq!(fixed, "myVariable");

        let fixed = NamingConventionValidator::suggest_fix("MyVariable", &NamingPattern::CamelCase);
        assert_eq!(fixed, "myVariable");
    }

    #[test]
    fn test_suggest_fix_to_pascal_case() {
        let fixed = NamingConventionValidator::suggest_fix("my_variable", &NamingPattern::PascalCase);
        assert_eq!(fixed, "MyVariable");

        let fixed = NamingConventionValidator::suggest_fix("myVariable", &NamingPattern::PascalCase);
        assert_eq!(fixed, "MyVariable");
    }

    #[test]
    fn test_suggest_fix_to_snake_case() {
        let fixed = NamingConventionValidator::suggest_fix("myVariable", &NamingPattern::SnakeCase);
        assert_eq!(fixed, "my_variable");

        let fixed = NamingConventionValidator::suggest_fix("MyVariable", &NamingPattern::SnakeCase);
        assert_eq!(fixed, "my_variable");
    }

    #[test]
    fn test_suggest_fix_to_screaming_snake_case() {
        let fixed = NamingConventionValidator::suggest_fix("myVariable", &NamingPattern::ScreamingSnakeCase);
        assert_eq!(fixed, "MY_VARIABLE");
    }

    #[test]
    fn test_suggest_fix_to_kebab_case() {
        let fixed = NamingConventionValidator::suggest_fix("myVariable", &NamingPattern::KebabCase);
        assert_eq!(fixed, "my-variable");

        let fixed = NamingConventionValidator::suggest_fix("my_variable", &NamingPattern::KebabCase);
        assert_eq!(fixed, "my-variable");
    }

    #[test]
    fn test_naming_pattern_description() {
        assert_eq!(NamingPattern::CamelCase.description(), "camelCase");
        assert_eq!(NamingPattern::PascalCase.description(), "PascalCase");
        assert_eq!(NamingPattern::SnakeCase.description(), "snake_case");
        assert_eq!(NamingPattern::ScreamingSnakeCase.description(), "SCREAMING_SNAKE_CASE");
        assert_eq!(NamingPattern::KebabCase.description(), "kebab-case");
    }

    #[test]
    fn test_check_line_length() {
        let code = "short line\nvery long line that exceeds the maximum length limit\nok";
        let violations = FormattingRuleValidator::check_line_length(code, 20);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].0, 2); // Line 2
        assert!(violations[0].1 > 20); // Length exceeds 20
    }

    #[test]
    fn test_check_line_length_no_violations() {
        let code = "short\nlines\nhere";
        let violations = FormattingRuleValidator::check_line_length(code, 20);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_check_indentation() {
        let code = "function test() {\n  let x = 1;\n   let y = 2;\n}";
        let violations = FormattingRuleValidator::check_indentation(code, 2);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].0, 3); // Line 3 has 3 spaces (not multiple of 2)
    }

    #[test]
    fn test_check_indentation_no_violations() {
        let code = "function test() {\n  let x = 1;\n  let y = 2;\n}";
        let violations = FormattingRuleValidator::check_indentation(code, 2);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_check_trailing_whitespace() {
        let code = "line without trailing\nline with trailing  \nclean line";
        let violations = FormattingRuleValidator::check_trailing_whitespace(code);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0], 2);
    }

    #[test]
    fn test_check_trailing_whitespace_no_violations() {
        let code = "clean line\nanother clean\nno trailing";
        let violations = FormattingRuleValidator::check_trailing_whitespace(code);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_check_multiple_blank_lines() {
        let code = "line 1\n\n\n\nline 2\n\nline 3";
        let violations = FormattingRuleValidator::check_multiple_blank_lines(code, 1);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].0, 2); // Starts at line 2
        assert_eq!(violations[0].1, 3); // 3 consecutive blank lines
    }

    #[test]
    fn test_check_multiple_blank_lines_no_violations() {
        let code = "line 1\n\nline 2\n\nline 3";
        let violations = FormattingRuleValidator::check_multiple_blank_lines(code, 1);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_check_tab_usage() {
        let code = "line without tabs\nline\twith\ttabs\nclean line";
        let violations = FormattingRuleValidator::check_tab_usage(code, false);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0], 2);
    }

    #[test]
    fn test_check_tab_usage_allowed() {
        let code = "line without tabs\nline\twith\ttabs\nclean line";
        let violations = FormattingRuleValidator::check_tab_usage(code, true);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_suggest_line_length_fix() {
        let suggestion = FormattingRuleValidator::suggest_line_length_fix("very long line", 10);
        assert!(suggestion.contains("exceeds maximum"));
    }

    #[test]
    fn test_suggest_indentation_fix() {
        let suggestion = FormattingRuleValidator::suggest_indentation_fix(2);
        assert!(suggestion.contains("multiple of 2"));
    }

    #[test]
    fn test_suggest_trailing_whitespace_fix() {
        let suggestion = FormattingRuleValidator::suggest_trailing_whitespace_fix();
        assert!(suggestion.contains("trailing whitespace"));
    }

    #[test]
    fn test_suggest_multiple_blank_lines_fix() {
        let suggestion = FormattingRuleValidator::suggest_multiple_blank_lines_fix(1);
        assert!(suggestion.contains("Maximum consecutive blank lines"));
    }

    #[test]
    fn test_suggest_tab_fix() {
        let suggestion = FormattingRuleValidator::suggest_tab_fix();
        assert!(suggestion.contains("Replace tabs"));
    }

    #[test]
    fn test_check_function_documentation() {
        let code = "/// This is documented\nfn documented() {}\n\nfn undocumented() {}";
        let violations = DocumentationValidator::check_function_documentation(code);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].1, "undocumented");
    }

    #[test]
    fn test_check_function_documentation_all_documented() {
        let code = "/// Function 1\nfn func1() {}\n\n/// Function 2\nfn func2() {}";
        let violations = DocumentationValidator::check_function_documentation(code);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_check_class_documentation() {
        let code = "/// This is documented\nstruct Documented {}\n\nstruct Undocumented {}";
        let violations = DocumentationValidator::check_class_documentation(code);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].1, "Undocumented");
    }

    #[test]
    fn test_check_class_documentation_all_documented() {
        let code = "/// Struct 1\nstruct Struct1 {}\n\n/// Struct 2\nstruct Struct2 {}";
        let violations = DocumentationValidator::check_class_documentation(code);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_check_jsdoc_comments() {
        let code = "/**\n * Documented function\n */\nfunction documented() {}\n\nfunction undocumented() {}";
        let violations = DocumentationValidator::check_jsdoc_comments(code);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].1, "undocumented");
    }

    #[test]
    fn test_check_python_docstrings() {
        let code = "def documented():\n    \"\"\"This is documented\"\"\"\n    pass\n\ndef undocumented():\n    pass";
        let violations = DocumentationValidator::check_python_docstrings(code);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].1, "undocumented");
    }

    #[test]
    fn test_suggest_documentation_fix_function() {
        let suggestion = DocumentationValidator::suggest_documentation_fix("function", "myFunc");
        assert!(suggestion.contains("myFunc"));
        assert!(suggestion.contains("JSDoc"));
    }

    #[test]
    fn test_suggest_documentation_fix_class() {
        let suggestion = DocumentationValidator::suggest_documentation_fix("class", "MyClass");
        assert!(suggestion.contains("MyClass"));
        assert!(suggestion.contains("class"));
    }

    #[test]
    fn test_has_any_documentation() {
        let code_with_docs = "/// This is documented\nfn test() {}";
        assert!(DocumentationValidator::has_any_documentation(code_with_docs));

        let code_without_docs = "fn test() {}";
        assert!(!DocumentationValidator::has_any_documentation(code_without_docs));
    }
}

