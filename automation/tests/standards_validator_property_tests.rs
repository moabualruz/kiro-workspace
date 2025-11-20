//! Property-based tests for standards validator
//!
//! **Feature: standards-enforcement, Property 1: Violation Detection Completeness**
//!
//! These tests verify the correctness properties of the standards validator:
//! - Property 1: Violation Detection Completeness - All violations matching a pattern should be detected

use workspace_tools::standards::validator::{
    BasicStandardsValidator, NamingConventionValidator, NamingPattern, FormattingRuleValidator,
    DocumentationValidator, StandardsValidator,
};
use workspace_tools::standards::configuration::{
    StandardDefinition, StandardRuleDefinition, StandardCategory, Severity,
};

// ============================================================================
// Property 1: Violation Detection Completeness
// ============================================================================
//
// **Property**: *For any* code and any set of standards, all violations
// matching the standard patterns should be detected by the validator.
//
// **Validates: Requirements F4-2-1.2, F4-2-1.3**
//
// Test Strategy: Generate code with known violations and verify that the
// validator detects all of them. We test with various patterns and code
// structures to ensure completeness.

#[test]
fn property_violation_detection_completeness_naming_patterns() {
    // Test data: (code, pattern, expected_violation_count)
    let test_cases = vec![
        // camelCase violations
        ("let MyVariable = 1;", NamingPattern::CamelCase, true),
        ("let my_variable = 1;", NamingPattern::CamelCase, true),
        ("let myVariable = 1;", NamingPattern::CamelCase, false),
        
        // PascalCase violations
        ("let myVariable = 1;", NamingPattern::PascalCase, true),
        ("let my_variable = 1;", NamingPattern::PascalCase, true),
        ("let MyVariable = 1;", NamingPattern::PascalCase, false),
        
        // snake_case violations
        ("let myVariable = 1;", NamingPattern::SnakeCase, true),
        ("let MyVariable = 1;", NamingPattern::SnakeCase, true),
        ("let my_variable = 1;", NamingPattern::SnakeCase, false),
        
        // SCREAMING_SNAKE_CASE violations
        ("let myVariable = 1;", NamingPattern::ScreamingSnakeCase, true),
        ("let my_variable = 1;", NamingPattern::ScreamingSnakeCase, true),
        ("let MY_VARIABLE = 1;", NamingPattern::ScreamingSnakeCase, false),
        
        // kebab-case violations
        ("let myVariable = 1;", NamingPattern::KebabCase, true),
        ("let my_variable = 1;", NamingPattern::KebabCase, true),
        ("let my-variable = 1;", NamingPattern::KebabCase, false),
    ];

    for (code, pattern, should_violate) in test_cases {
        // Extract identifier: "let MyVariable = 1;" -> "MyVariable"
        let parts: Vec<&str> = code.split_whitespace().collect();
        let identifier = if parts.len() >= 2 { parts[1] } else { "" };
        
        let matches = NamingConventionValidator::matches_pattern(identifier, &pattern);
        if should_violate {
            assert!(
                !matches,
                "Identifier '{}' should violate {} pattern",
                identifier,
                pattern.description()
            );
        } else {
            assert!(
                matches,
                "Identifier '{}' should match {} pattern",
                identifier,
                pattern.description()
            );
        }
    }
}

#[test]
fn property_violation_detection_completeness_formatting_rules() {
    // Test line length violations
    let code_short = "short line";
    let code_long = "this is a very long line that definitely exceeds the maximum allowed length";
    
    let violations_short = FormattingRuleValidator::check_line_length(code_short, 20);
    let violations_long = FormattingRuleValidator::check_line_length(code_long, 20);
    
    assert_eq!(violations_short.len(), 0, "Short line should not violate");
    assert_eq!(violations_long.len(), 1, "Long line should violate");
    
    // Test indentation violations
    let code_correct = "function test() {\n  let x = 1;\n  let y = 2;\n}";
    let code_incorrect = "function test() {\n  let x = 1;\n   let y = 2;\n}";
    
    let violations_correct = FormattingRuleValidator::check_indentation(code_correct, 2);
    let violations_incorrect = FormattingRuleValidator::check_indentation(code_incorrect, 2);
    
    assert_eq!(violations_correct.len(), 0, "Correct indentation should not violate");
    assert_eq!(violations_incorrect.len(), 1, "Incorrect indentation should violate");
    
    // Test trailing whitespace violations
    let code_clean = "clean line";
    let code_trailing = "line with trailing  ";
    
    let violations_clean = FormattingRuleValidator::check_trailing_whitespace(code_clean);
    let violations_trailing = FormattingRuleValidator::check_trailing_whitespace(code_trailing);
    
    assert_eq!(violations_clean.len(), 0, "Clean line should not violate");
    assert_eq!(violations_trailing.len(), 1, "Line with trailing whitespace should violate");
}

#[test]
fn property_violation_detection_completeness_documentation() {
    // Test function documentation
    let code_documented = "/// This is documented\nfn test() {}";
    let code_undocumented = "fn test() {}";
    
    let violations_documented = DocumentationValidator::check_function_documentation(code_documented);
    let violations_undocumented = DocumentationValidator::check_function_documentation(code_undocumented);
    
    assert_eq!(violations_documented.len(), 0, "Documented function should not violate");
    assert_eq!(violations_undocumented.len(), 1, "Undocumented function should violate");
    
    // Test class documentation
    let code_class_documented = "/// This is documented\nstruct Test {}";
    let code_class_undocumented = "struct Test {}";
    
    let violations_class_documented = DocumentationValidator::check_class_documentation(code_class_documented);
    let violations_class_undocumented = DocumentationValidator::check_class_documentation(code_class_undocumented);
    
    assert_eq!(violations_class_documented.len(), 0, "Documented class should not violate");
    assert_eq!(violations_class_undocumented.len(), 1, "Undocumented class should violate");
}

#[test]
fn property_violation_detection_completeness_multiple_violations() {
    // Test that all violations are detected when multiple exist
    let code = "let MyVar1 = 1;\nlet MyVar2 = 2;\nlet myVar3 = 3;";
    
    let violations = DocumentationValidator::check_function_documentation(code);
    // No functions in this code, so no violations
    assert_eq!(violations.len(), 0);
    
    // Test with actual violations
    let code_with_violations = "fn undoc1() {}\nfn undoc2() {}\n/// Documented\nfn doc1() {}";
    let violations = DocumentationValidator::check_function_documentation(code_with_violations);
    
    // Should detect both undocumented functions
    assert_eq!(violations.len(), 2, "Should detect all undocumented functions");
}

#[test]
fn property_violation_detection_consistency_across_runs() {
    // Test that validating the same code multiple times produces consistent results
    let code = "let MyVariable = 1;\nlet anotherVar = 2;";
    
    // Run validation multiple times
    for _ in 0..5 {
        let violations1 = DocumentationValidator::check_function_documentation(code);
        let violations2 = DocumentationValidator::check_function_documentation(code);
        
        assert_eq!(
            violations1.len(),
            violations2.len(),
            "Validation should be consistent across runs"
        );
    }
}

#[test]
fn property_violation_detection_pattern_matching_accuracy() {
    // Test that pattern matching is accurate for various naming conventions
    let validator = BasicStandardsValidator::new();
    
    // Create a test standard with a naming pattern rule
    let standard = StandardDefinition {
        id: "naming".to_string(),
        name: "Naming Conventions".to_string(),
        description: "Test naming conventions".to_string(),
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
    };
    
    // Test code with violations
    let code_with_violations = "let MyVar = 1;\nlet AnotherVar = 2;";
    let violations = validator
        .validate_against_standard(code_with_violations, &standard)
        .unwrap();
    
    assert_eq!(violations.len(), 2, "Should detect both violations");
    
    // Test code without violations
    let code_without_violations = "let myVar = 1;\nlet anotherVar = 2;";
    let violations = validator
        .validate_against_standard(code_without_violations, &standard)
        .unwrap();
    
    assert_eq!(violations.len(), 0, "Should detect no violations");
}

#[test]
fn property_violation_detection_edge_cases() {
    // Test edge cases: empty code, single character names, etc.
    
    // Empty code
    let empty_code = "";
    let violations = DocumentationValidator::check_function_documentation(empty_code);
    assert_eq!(violations.len(), 0, "Empty code should have no violations");
    
    // Single character variable
    let single_char = "let x = 1;";
    let violations = DocumentationValidator::check_function_documentation(single_char);
    assert_eq!(violations.len(), 0, "Single character should not cause violations");
    
    // Multiple consecutive violations
    let multiple = "fn a() {}\nfn b() {}\nfn c() {}";
    let violations = DocumentationValidator::check_function_documentation(multiple);
    assert_eq!(violations.len(), 3, "Should detect all consecutive violations");
}

#[test]
fn property_violation_remediation_suggestions_provided() {
    // Test that remediation suggestions are provided for violations
    
    // Naming convention suggestions
    let suggestion = NamingConventionValidator::suggest_fix("my_variable", &NamingPattern::CamelCase);
    assert_eq!(suggestion, "myVariable", "Should suggest correct camelCase");
    
    let suggestion = NamingConventionValidator::suggest_fix("myVariable", &NamingPattern::SnakeCase);
    assert_eq!(suggestion, "my_variable", "Should suggest correct snake_case");
    
    // Formatting suggestions
    let suggestion = FormattingRuleValidator::suggest_line_length_fix("long line", 5);
    assert!(suggestion.contains("exceeds"), "Should mention exceeding limit");
    
    let suggestion = FormattingRuleValidator::suggest_indentation_fix(2);
    assert!(suggestion.contains("multiple of 2"), "Should mention indentation multiple");
    
    // Documentation suggestions
    let suggestion = DocumentationValidator::suggest_documentation_fix("function", "myFunc");
    assert!(suggestion.contains("myFunc"), "Should mention function name");
    assert!(suggestion.contains("JSDoc"), "Should mention JSDoc");
}
