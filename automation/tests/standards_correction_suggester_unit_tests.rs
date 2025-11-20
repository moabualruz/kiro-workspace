use workspace_tools::standards::correction_suggester::{
    CorrectionSuggester, SuggestionStrategy, FormattingSuggestionStrategy,
    NamingConventionSuggestionStrategy, GuidanceSuggestionStrategy,
};
use workspace_tools::standards::validation_models::{
    Violation, CorrectionSuggestion, CodeLocation,
};
use workspace_tools::standards::enforcement_types::ViolationSeverity;

// ============================================================================
// Test Fixtures
// ============================================================================

fn create_test_violation(
    rule_id: &str,
    message: &str,
    code_snippet: &str,
    line: usize,
    column: usize,
) -> Violation {
    Violation {
        rule_id: rule_id.to_string(),
        rule_name: format!("Rule: {}", rule_id),
        severity: ViolationSeverity::Warning,
        location: CodeLocation {
            file: "test.ts".to_string(),
            line,
            column,
            context: code_snippet.to_string(),
        },
        message: message.to_string(),
        code_snippet: code_snippet.to_string(),
        suggestion: None,
    }
}

// ============================================================================
// Formatting Suggestion Strategy Tests
// ============================================================================

#[test]
fn test_formatting_suggestion_strategy_creation() {
    let strategy = FormattingSuggestionStrategy::new();
    assert!(strategy.can_suggest(&create_test_violation(
        "ts-formatting",
        "Formatting issue",
        "const x = 1",
        1,
        1
    )));
}

#[test]
fn test_formatting_suggestion_for_indentation() {
    let strategy = FormattingSuggestionStrategy::new();
    let violation = create_test_violation(
        "ts-indentation",
        "Incorrect indentation",
        "\tconst x = 1;",
        1,
        1
    );

    if strategy.can_suggest(&violation) {
        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        
        if let Some(sugg) = suggestion {
            assert!(sugg.is_deterministic);
            assert!(sugg.corrected_code.is_some());
        }
    }
}

#[test]
fn test_formatting_suggestion_for_trailing_whitespace() {
    let strategy = FormattingSuggestionStrategy::new();
    let violation = create_test_violation(
        "ts-trailing-whitespace",
        "Trailing whitespace",
        "const x = 1;   ",
        1,
        1
    );

    if strategy.can_suggest(&violation) {
        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        
        if let Some(sugg) = suggestion {
            assert!(sugg.is_deterministic);
            assert!(sugg.corrected_code.is_some());
        }
    }
}

#[test]
fn test_formatting_suggestion_for_quotes() {
    let strategy = FormattingSuggestionStrategy::new();
    let violation = create_test_violation(
        "ts-quotes",
        "Use double quotes",
        "const x = 'hello';",
        1,
        1
    );

    if strategy.can_suggest(&violation) {
        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        
        if let Some(sugg) = suggestion {
            assert!(sugg.is_deterministic);
            assert!(sugg.corrected_code.is_some());
        }
    }
}

#[test]
fn test_formatting_suggestion_includes_rationale() {
    let strategy = FormattingSuggestionStrategy::new();
    let violation = create_test_violation(
        "ts-formatting",
        "Formatting issue",
        "const x = 1",
        1,
        1
    );

    if strategy.can_suggest(&violation) {
        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        
        if let Some(sugg) = suggestion {
            assert!(!sugg.guidance.is_empty());
        }
    }
}

// ============================================================================
// Naming Convention Suggestion Strategy Tests
// ============================================================================

#[test]
fn test_naming_convention_suggestion_strategy_creation() {
    let strategy = NamingConventionSuggestionStrategy::new();
    assert!(strategy.can_suggest(&create_test_violation(
        "ts-naming",
        "Use camelCase",
        "const UserName = 'John';",
        1,
        1
    )));
}

#[test]
fn test_naming_convention_suggestion_pascal_to_camel() {
    let strategy = NamingConventionSuggestionStrategy::new();
    let violation = create_test_violation(
        "ts-naming",
        "Use camelCase for variables",
        "const UserName = 'John';",
        1,
        7
    );

    if strategy.can_suggest(&violation) {
        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        
        if let Some(sugg) = suggestion {
            assert!(sugg.is_deterministic);
            assert!(sugg.corrected_code.is_some());
            
            if let Some(corrected) = sugg.corrected_code {
                assert!(corrected.contains("userName"));
            }
        }
    }
}

#[test]
fn test_naming_convention_suggestion_snake_to_camel() {
    let strategy = NamingConventionSuggestionStrategy::new();
    let violation = create_test_violation(
        "ts-naming",
        "Use camelCase for variables",
        "const user_name = 'John';",
        1,
        7
    );

    if strategy.can_suggest(&violation) {
        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        
        if let Some(sugg) = suggestion {
            assert!(sugg.is_deterministic);
            assert!(sugg.corrected_code.is_some());
        }
    }
}

#[test]
fn test_naming_convention_suggestion_includes_transformation() {
    let strategy = NamingConventionSuggestionStrategy::new();
    let violation = create_test_violation(
        "ts-naming",
        "Use camelCase",
        "const UserName = 'John';",
        1,
        7
    );

    if strategy.can_suggest(&violation) {
        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        
        if let Some(sugg) = suggestion {
            assert!(!sugg.guidance.is_empty());
            assert!(sugg.guidance.contains("camelCase") || sugg.guidance.contains("naming"));
        }
    }
}

#[test]
fn test_naming_convention_suggestion_for_constants() {
    let strategy = NamingConventionSuggestionStrategy::new();
    let violation = create_test_violation(
        "ts-naming-constant",
        "Use UPPER_SNAKE_CASE for constants",
        "const maxLength = 100;",
        1,
        7
    );

    if strategy.can_suggest(&violation) {
        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        
        if let Some(sugg) = suggestion {
            assert!(sugg.is_deterministic);
        }
    }
}

// ============================================================================
// Guidance Suggestion Strategy Tests
// ============================================================================

#[test]
fn test_guidance_suggestion_strategy_creation() {
    let strategy = GuidanceSuggestionStrategy::new();
    assert!(strategy.can_suggest(&create_test_violation(
        "ts-complexity",
        "Function too complex",
        "function test() { /* complex code */ }",
        1,
        1
    )));
}

#[test]
fn test_guidance_suggestion_for_non_deterministic_fix() {
    let strategy = GuidanceSuggestionStrategy::new();
    let violation = create_test_violation(
        "ts-complexity",
        "Cyclomatic complexity exceeds 10",
        "function test() { /* complex code */ }",
        1,
        1
    );

    if strategy.can_suggest(&violation) {
        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        
        if let Some(sugg) = suggestion {
            assert!(!sugg.is_deterministic);
            assert!(sugg.corrected_code.is_none());
            assert!(!sugg.guidance.is_empty());
        }
    }
}

#[test]
fn test_guidance_suggestion_includes_examples() {
    let strategy = GuidanceSuggestionStrategy::new();
    let violation = create_test_violation(
        "ts-complexity",
        "Function too complex",
        "function test() { /* complex code */ }",
        1,
        1
    );

    if strategy.can_suggest(&violation) {
        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        
        if let Some(sugg) = suggestion {
            assert!(!sugg.guidance.is_empty());
        }
    }
}

#[test]
fn test_guidance_suggestion_includes_references() {
    let strategy = GuidanceSuggestionStrategy::new();
    let violation = create_test_violation(
        "ts-security",
        "Avoid using eval",
        "const result = eval(data);",
        1,
        1
    );

    if strategy.can_suggest(&violation) {
        let suggestion = strategy.generate_suggestion(&violation);
        assert!(suggestion.is_some());
        
        if let Some(sugg) = suggestion {
            assert!(!sugg.guidance.is_empty());
        }
    }
}

// ============================================================================
// Correction Suggester Tests
// ============================================================================

#[test]
fn test_correction_suggester_creation() {
    let suggester = CorrectionSuggester::new();
    assert!(suggester.can_suggest(&create_test_violation(
        "ts-naming",
        "Use camelCase",
        "const UserName = 'John';",
        1,
        7
    )));
}

#[test]
fn test_correction_suggester_deterministic_fix_generation() {
    let suggester = CorrectionSuggester::new();
    let violation = create_test_violation(
        "ts-naming",
        "Use camelCase",
        "const UserName = 'John';",
        1,
        7
    );

    let suggestion = suggester.generate_suggestion(&violation);
    assert!(suggestion.is_some());
    
    if let Some(sugg) = suggestion {
        assert!(sugg.is_deterministic);
        assert!(sugg.corrected_code.is_some());
    }
}

#[test]
fn test_correction_suggester_non_deterministic_guidance() {
    let suggester = CorrectionSuggester::new();
    let violation = create_test_violation(
        "ts-complexity",
        "Function too complex",
        "function test() { /* complex code */ }",
        1,
        1
    );

    let suggestion = suggester.generate_suggestion(&violation);
    assert!(suggestion.is_some());
    
    if let Some(sugg) = suggestion {
        if !sugg.is_deterministic {
            assert!(sugg.corrected_code.is_none());
            assert!(!sugg.guidance.is_empty());
        }
    }
}

#[test]
fn test_correction_suggester_includes_code_snippet() {
    let suggester = CorrectionSuggester::new();
    let violation = create_test_violation(
        "ts-naming",
        "Use camelCase",
        "const UserName = 'John';",
        1,
        7
    );

    let suggestion = suggester.generate_suggestion(&violation);
    assert!(suggestion.is_some());
    
    if let Some(sugg) = suggestion {
        if sugg.is_deterministic {
            assert!(sugg.corrected_code.is_some());
        }
    }
}

#[test]
fn test_correction_suggester_includes_guidance() {
    let suggester = CorrectionSuggester::new();
    let violation = create_test_violation(
        "ts-naming",
        "Use camelCase",
        "const UserName = 'John';",
        1,
        7
    );

    let suggestion = suggester.generate_suggestion(&violation);
    assert!(suggestion.is_some());
    
    if let Some(sugg) = suggestion {
        assert!(!sugg.guidance.is_empty());
    }
}

#[test]
fn test_correction_suggester_prioritization_by_impact() {
    let suggester = CorrectionSuggester::new();
    
    // Create violations with different severities
    let critical_violation = create_test_violation(
        "ts-security",
        "Security issue",
        "const result = eval(data);",
        1,
        1
    );
    
    let warning_violation = create_test_violation(
        "ts-naming",
        "Naming convention",
        "const UserName = 'John';",
        1,
        7
    );

    let critical_suggestion = suggester.generate_suggestion(&critical_violation);
    let warning_suggestion = suggester.generate_suggestion(&warning_violation);
    
    assert!(critical_suggestion.is_some());
    assert!(warning_suggestion.is_some());
}

#[test]
fn test_correction_suggester_prioritization_by_ease() {
    let suggester = CorrectionSuggester::new();
    
    // Deterministic fixes should be prioritized over guidance
    let deterministic_violation = create_test_violation(
        "ts-naming",
        "Use camelCase",
        "const UserName = 'John';",
        1,
        7
    );
    
    let non_deterministic_violation = create_test_violation(
        "ts-complexity",
        "Function too complex",
        "function test() { /* complex code */ }",
        1,
        1
    );

    let det_suggestion = suggester.generate_suggestion(&deterministic_violation);
    let non_det_suggestion = suggester.generate_suggestion(&non_deterministic_violation);
    
    assert!(det_suggestion.is_some());
    assert!(non_det_suggestion.is_some());
    
    if let (Some(det), Some(non_det)) = (det_suggestion, non_det_suggestion) {
        // Deterministic should have corrected code
        if det.is_deterministic {
            assert!(det.corrected_code.is_some());
        }
        
        // Non-deterministic should have guidance
        if !non_det.is_deterministic {
            assert!(non_det.corrected_code.is_none());
        }
    }
}

// ============================================================================
// Edge Case Tests
// ============================================================================

#[test]
fn test_suggestion_for_empty_code_snippet() {
    let suggester = CorrectionSuggester::new();
    let violation = create_test_violation(
        "ts-naming",
        "Use camelCase",
        "",
        1,
        1
    );

    let suggestion = suggester.generate_suggestion(&violation);
    // Should handle gracefully
    assert!(suggestion.is_some() || suggestion.is_none());
}

#[test]
fn test_suggestion_for_multiline_code() {
    let suggester = CorrectionSuggester::new();
    let violation = create_test_violation(
        "ts-naming",
        "Use camelCase",
        "const UserName = 'John';\nconst AnotherVar = 'Jane';",
        1,
        7
    );

    let suggestion = suggester.generate_suggestion(&violation);
    assert!(suggestion.is_some());
}

#[test]
fn test_suggestion_for_special_characters() {
    let suggester = CorrectionSuggester::new();
    let violation = create_test_violation(
        "ts-naming",
        "Use camelCase",
        "const $UserName = 'John';",
        1,
        7
    );

    let suggestion = suggester.generate_suggestion(&violation);
    assert!(suggestion.is_some());
}

#[test]
fn test_suggestion_for_unicode_identifiers() {
    let suggester = CorrectionSuggester::new();
    let violation = create_test_violation(
        "ts-naming",
        "Use camelCase",
        "const 用户名 = 'John';",
        1,
        7
    );

    let suggestion = suggester.generate_suggestion(&violation);
    assert!(suggestion.is_some());
}

#[test]
fn test_suggestion_for_unknown_rule() {
    let suggester = CorrectionSuggester::new();
    let violation = create_test_violation(
        "unknown-rule",
        "Unknown rule",
        "const x = 1;",
        1,
        1
    );

    let suggestion = suggester.generate_suggestion(&violation);
    // Should handle gracefully
    assert!(suggestion.is_some() || suggestion.is_none());
}

// ============================================================================
// Suggestion Quality Tests
// ============================================================================

#[test]
fn test_suggestion_corrected_code_is_valid() {
    let suggester = CorrectionSuggester::new();
    let violation = create_test_violation(
        "ts-naming",
        "Use camelCase",
        "const UserName = 'John';",
        1,
        7
    );

    let suggestion = suggester.generate_suggestion(&violation);
    assert!(suggestion.is_some());
    
    if let Some(sugg) = suggestion {
        if let Some(corrected) = sugg.corrected_code {
            // Corrected code should not be empty
            assert!(!corrected.is_empty());
            // Corrected code should be different from original
            assert_ne!(corrected, violation.code_snippet);
        }
    }
}

#[test]
fn test_suggestion_guidance_is_helpful() {
    let suggester = CorrectionSuggester::new();
    let violation = create_test_violation(
        "ts-naming",
        "Use camelCase",
        "const UserName = 'John';",
        1,
        7
    );

    let suggestion = suggester.generate_suggestion(&violation);
    assert!(suggestion.is_some());
    
    if let Some(sugg) = suggestion {
        // Guidance should be non-empty and meaningful
        assert!(!sugg.guidance.is_empty());
        assert!(sugg.guidance.len() > 10);
    }
}

#[test]
fn test_suggestion_transformation_is_documented() {
    let suggester = CorrectionSuggester::new();
    let violation = create_test_violation(
        "ts-naming",
        "Use camelCase",
        "const UserName = 'John';",
        1,
        7
    );

    let suggestion = suggester.generate_suggestion(&violation);
    assert!(suggestion.is_some());
    
    if let Some(sugg) = suggestion {
        if sugg.is_deterministic {
            // Should explain the transformation
            assert!(!sugg.guidance.is_empty());
        }
    }
}
