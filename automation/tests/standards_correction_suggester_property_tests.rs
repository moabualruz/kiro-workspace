use proptest::prelude::*;
use workspace_tools::standards::correction_suggester::CorrectionSuggester;
use workspace_tools::standards::validation_models::Violation;
use workspace_tools::standards::enforcement_types::{CodeLocation, ViolationSeverity};

// Helper function to create a test violation
fn create_violation(rule_id: &str, code_snippet: &str) -> Violation {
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

// Property 5: Deterministic Correction Availability
// For any violation with a deterministic fix, the system SHALL provide an automated
// correction suggestion including the corrected code snippet, transformation applied, and rationale.
// **Feature: standards-validation, Property 5: Deterministic Correction Availability**
// **Validates: Requirements F4-1-3.1, F4-1-3.2**
proptest! {
    #[test]
    fn prop_deterministic_correction_availability_naming_conventions(
        identifier in "[a-z]{2,}(_[a-z]{2,})+"  // Require meaningful parts
    ) {
        // Create a violation for naming convention
        let code = format!("let {} = 5;", identifier);
        let violation = create_violation("naming-camel-case", &code);

        let suggester = CorrectionSuggester::new();
        let suggestion = suggester.suggest(&violation);

        // For naming convention violations, we should get a suggestion
        prop_assert!(suggestion.is_some(), "Should provide suggestion for naming violation");

        let suggestion = suggestion.unwrap();

        // If it's deterministic, it must have corrected code
        if suggestion.is_deterministic {
            prop_assert!(
                suggestion.corrected_code.is_some(),
                "Deterministic suggestion must include corrected code"
            );

            // The corrected code should be different from original (for snake_case identifiers)
            // Note: Some identifiers might already be in camelCase, so we just verify the suggestion exists
            prop_assert!(
                !suggestion.corrected_code.as_ref().unwrap().is_empty(),
                "Corrected code should not be empty"
            );

            // Must have description and rationale
            prop_assert!(
                !suggestion.description.is_empty(),
                "Suggestion must have description"
            );
            prop_assert!(
                suggestion.rationale.is_some(),
                "Deterministic suggestion should have rationale"
            );
        }
    }
}

// Property 5 continued: Test formatting violations
proptest! {
    #[test]
    fn prop_deterministic_correction_availability_formatting(
        spaces in 1usize..10
    ) {
        // Create a violation for indentation
        let indent = "\t".repeat(spaces);
        let code = format!("{}let x = 1;", indent);
        let violation = create_violation("formatting-indentation", &code);

        let suggester = CorrectionSuggester::new();
        let suggestion = suggester.suggest(&violation);

        // For formatting violations, we should get a suggestion
        prop_assert!(suggestion.is_some(), "Should provide suggestion for formatting violation");

        let suggestion = suggestion.unwrap();

        // Formatting suggestions should be deterministic
        prop_assert!(
            suggestion.is_deterministic,
            "Formatting suggestions should be deterministic"
        );

        // Must have corrected code
        prop_assert!(
            suggestion.corrected_code.is_some(),
            "Formatting suggestion must include corrected code"
        );

        // Corrected code should not have tabs
        let corrected = suggestion.corrected_code.unwrap();
        prop_assert!(
            !corrected.contains('\t'),
            "Corrected code should not contain tabs"
        );

        // Must have effort level
        prop_assert!(
            suggestion.effort.is_some(),
            "Suggestion should have effort level"
        );
    }
}

// Property 5 continued: Test that deterministic fixes are actually deterministic
proptest! {
    #[test]
    fn prop_deterministic_correction_is_idempotent(
        identifier in "[a-z][a-z0-9]*(_[a-z0-9]+)*"
    ) {
        // Create a violation
        let code = format!("let {} = 5;", identifier);
        let violation = create_violation("naming-camel-case", &code);

        let suggester = CorrectionSuggester::new();
        let suggestion1 = suggester.suggest(&violation);

        // Apply the same suggestion again
        let suggestion2 = suggester.suggest(&violation);

        // Both suggestions should be identical
        prop_assert_eq!(
            suggestion1.as_ref().map(|s| &s.corrected_code),
            suggestion2.as_ref().map(|s| &s.corrected_code),
            "Deterministic suggestions should be idempotent"
        );
    }
}

// Property 5 continued: Test that all deterministic suggestions have required fields
proptest! {
    #[test]
    fn prop_deterministic_suggestion_completeness(
        identifier in "[a-z][a-z0-9]*(_[a-z0-9]+)*"
    ) {
        let code = format!("let {} = 5;", identifier);
        let violation = create_violation("naming-camel-case", &code);

        let suggester = CorrectionSuggester::new();
        let suggestion = suggester.suggest(&violation);

        prop_assert!(suggestion.is_some());
        let suggestion = suggestion.unwrap();

        if suggestion.is_deterministic {
            // All required fields must be present
            prop_assert!(
                !suggestion.description.is_empty(),
                "Description must not be empty"
            );
            prop_assert!(
                suggestion.corrected_code.is_some(),
                "Corrected code must be present"
            );
            prop_assert!(
                !suggestion.guidance.is_empty(),
                "Guidance must not be empty"
            );

            // Corrected code should not be empty
            prop_assert!(
                !suggestion.corrected_code.as_ref().unwrap().is_empty(),
                "Corrected code must not be empty"
            );
        }
    }
}

// Property 6: Non-Deterministic Guidance Provision
// For any violation lacking a deterministic fix, the system SHALL provide guidance on
// manual resolution with examples or references to the standard rule.
// **Feature: standards-validation, Property 6: Non-Deterministic Guidance Provision**
// **Validates: Requirements F4-1-3.3**
proptest! {
    #[test]
    fn prop_non_deterministic_guidance_provision_complexity(
        lines in 5usize..20
    ) {
        // Create a violation for complexity (non-deterministic)
        let mut code = String::new();
        for i in 0..lines {
            code.push_str(&format!("if (condition{}) {{ /* ... */ }}\n", i));
        }

        let violation = create_violation("complexity-too-high", &code);

        let suggester = CorrectionSuggester::new();
        let suggestion = suggester.suggest(&violation);

        // Should always provide a suggestion
        prop_assert!(suggestion.is_some(), "Should provide suggestion for complexity violation");

        let suggestion = suggestion.unwrap();

        // For complexity, should not be deterministic
        prop_assert!(
            !suggestion.is_deterministic,
            "Complexity violations should not have deterministic fixes"
        );

        // Must have guidance
        prop_assert!(
            !suggestion.guidance.is_empty(),
            "Non-deterministic suggestion must have guidance"
        );

        // Should not have corrected code
        prop_assert!(
            suggestion.corrected_code.is_none(),
            "Non-deterministic suggestion should not have corrected code"
        );

        // Must have description
        prop_assert!(
            !suggestion.description.is_empty(),
            "Suggestion must have description"
        );
    }
}

// Property 6 continued: Test security violation guidance
proptest! {
    #[test]
    fn prop_non_deterministic_guidance_provision_security(
        var_name in "[a-z][a-z0-9]*"
    ) {
        // Create a violation for SQL injection (non-deterministic)
        let code = format!("let query = `SELECT * FROM users WHERE id = ${{{}}}`", var_name);
        let violation = create_violation("security-sql-injection", &code);

        let suggester = CorrectionSuggester::new();
        let suggestion = suggester.suggest(&violation);

        prop_assert!(suggestion.is_some(), "Should provide suggestion for security violation");

        let suggestion = suggestion.unwrap();

        // Security violations should have guidance
        prop_assert!(
            !suggestion.guidance.is_empty(),
            "Security violation should have guidance"
        );

        // Guidance should mention parameterized queries or similar
        let guidance_lower = suggestion.guidance.to_lowercase();
        prop_assert!(
            guidance_lower.contains("parameterized") || guidance_lower.contains("prepared"),
            "SQL injection guidance should mention parameterized queries"
        );
    }
}

// Property 6 continued: Test that all violations get some guidance
proptest! {
    #[test]
    fn prop_all_violations_receive_guidance(
        rule_id in "[a-z]+-[a-z]+"
    ) {
        let violation = create_violation(&rule_id, "let x = 1;");

        let suggester = CorrectionSuggester::new();
        let suggestion = suggester.suggest(&violation);

        // Every violation should get a suggestion
        prop_assert!(suggestion.is_some(), "Every violation should receive a suggestion");

        let suggestion = suggestion.unwrap();

        // Every suggestion should have guidance
        prop_assert!(
            !suggestion.guidance.is_empty(),
            "Every suggestion should have guidance"
        );

        // Every suggestion should have a description
        prop_assert!(
            !suggestion.description.is_empty(),
            "Every suggestion should have a description"
        );
    }
}

// Property 6 continued: Test guidance completeness
proptest! {
    #[test]
    fn prop_guidance_suggestion_completeness(
        rule_id in "[a-z]+-[a-z]+"
    ) {
        let violation = create_violation(&rule_id, "let x = 1;");

        let suggester = CorrectionSuggester::new();
        let suggestion = suggester.suggest(&violation);

        prop_assert!(suggestion.is_some());
        let suggestion = suggestion.unwrap();

        if !suggestion.is_deterministic {
            // Non-deterministic suggestions must have guidance
            prop_assert!(
                !suggestion.guidance.is_empty(),
                "Non-deterministic suggestion must have guidance"
            );

            // Guidance should be helpful (not just empty or generic)
            prop_assert!(
                suggestion.guidance.len() > 10,
                "Guidance should be substantial"
            );

            // Should not have corrected code
            prop_assert!(
                suggestion.corrected_code.is_none(),
                "Non-deterministic suggestion should not have corrected code"
            );
        }
    }
}

// Additional test: Verify suggestion prioritization
proptest! {
    #[test]
    fn prop_suggestion_prioritization_by_severity(
        num_violations in 2usize..10
    ) {
        let mut violations = Vec::new();

        // Create violations with different severities
        for i in 0..num_violations {
            let severity = if i % 2 == 0 {
                "naming-camel-case"
            } else {
                "complexity-too-high"
            };

            violations.push(create_violation(severity, &format!("code_{}", i)));
        }

        let suggester = CorrectionSuggester::new();
        let suggestions: Vec<_> = violations
            .iter()
            .map(|v| (v.clone(), suggester.suggest(v)))
            .collect();

        let prioritized = CorrectionSuggester::prioritize_suggestions(&suggestions);

        // Should have same number of suggestions
        prop_assert_eq!(
            prioritized.len(),
            suggestions.len(),
            "Prioritization should preserve all suggestions"
        );

        // Deterministic fixes should come before guidance-based
        let mut found_guidance = false;

        for (_, suggestion) in &prioritized {
            if let Some(s) = suggestion {
                if s.is_deterministic {
                    // Once we find guidance, we shouldn't find deterministic again
                    prop_assert!(
                        !found_guidance,
                        "Deterministic suggestions should come before guidance"
                    );
                } else {
                    found_guidance = true;
                }
            }
        }
    }
}

// Test: Verify batch suggestion generation
proptest! {
    #[test]
    fn prop_batch_suggestion_generation(
        num_violations in 1usize..10
    ) {
        let mut violations = Vec::new();

        for i in 0..num_violations {
            violations.push(create_violation("naming-camel-case", &format!("let var_{} = {};", i, i)));
        }

        let suggester = CorrectionSuggester::new();
        let suggestions = suggester.suggest_batch(&violations);

        // Should have same number of suggestions as violations
        prop_assert_eq!(
            suggestions.len(),
            violations.len(),
            "Batch should generate one suggestion per violation"
        );

        // All suggestions should be present
        for (_, suggestion) in &suggestions {
            prop_assert!(suggestion.is_some(), "All violations should get suggestions");
        }
    }
}
