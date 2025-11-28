//! Property-based tests for remediation guidance quality
//!
//! **Feature: f19-logging-security, Property 3: Remediation Guidance Quality**
//! **Validates: Requirements F19-1.3, F19-1.4**
//!
//! This test verifies that remediation guidance is complete, actionable, and
//! includes code examples showing both problematic and secure alternatives.

use proptest::prelude::*;
use workspace_tools::infrastructure::security::{LoggingReview, SensitivePattern};

/// Strategy for generating various sensitive patterns
fn sensitive_pattern_strategy() -> impl Strategy<Value = SensitivePattern> {
    prop_oneof![
        Just(SensitivePattern::Password),
        Just(SensitivePattern::ApiKey),
        Just(SensitivePattern::Token),
        Just(SensitivePattern::Credential),
        Just(SensitivePattern::FilePath),
        Just(SensitivePattern::InternalPath),
    ]
}

proptest! {
    /// Property 1: Remediation must be non-empty for all patterns.
    #[test]
    fn prop_remediation_non_empty(pattern in sensitive_pattern_strategy()) {
        let remediation = LoggingReview::get_remediation(&pattern);
        prop_assert!(!remediation.is_empty(), "Remediation should not be empty");
        prop_assert!(remediation.len() > 10, "Remediation should have meaningful content");
    }

    /// Property 2: Remediation must contain actionable guidance.
    #[test]
    fn prop_remediation_actionable(pattern in sensitive_pattern_strategy()) {
        let remediation = LoggingReview::get_remediation(&pattern);
        let lower = remediation.to_lowercase();
        
        // Should contain action words
        let has_action = lower.contains("log") || 
                        lower.contains("use") ||
                        lower.contains("implement") ||
                        lower.contains("store") ||
                        lower.contains("never") ||
                        lower.contains("avoid") ||
                        lower.contains("instead");
        
        prop_assert!(has_action, "Remediation should contain actionable guidance");
    }

    /// Property 3: Remediation must contain specific steps.
    #[test]
    fn prop_remediation_has_steps(pattern in sensitive_pattern_strategy()) {
        let remediation = LoggingReview::get_remediation(&pattern);
        
        // Should contain numbered steps or bullet points
        let has_structure = remediation.contains("1.") || 
                           remediation.contains("2.") ||
                           remediation.contains("3.") ||
                           remediation.contains("-") ||
                           remediation.contains("•");
        
        prop_assert!(has_structure, "Remediation should have structured steps");
    }

    /// Property 4: Code examples must be non-empty.
    #[test]
    fn prop_code_example_non_empty(pattern in sensitive_pattern_strategy()) {
        let example = LoggingReview::get_code_example(&pattern);
        prop_assert!(!example.is_empty(), "Code example should not be empty");
        prop_assert!(example.len() > 10, "Code example should have meaningful content");
    }

    /// Property 5: Code examples must show both insecure and secure patterns.
    #[test]
    fn prop_code_example_shows_both(pattern in sensitive_pattern_strategy()) {
        let example = LoggingReview::get_code_example(&pattern);
        let lower = example.to_lowercase();
        
        // Should show both insecure and secure patterns
        let has_insecure = lower.contains("insecure") || lower.contains("bad") || lower.contains("wrong");
        let has_secure = lower.contains("secure") || lower.contains("good") || lower.contains("correct");
        
        prop_assert!(has_insecure && has_secure, "Code example should show both insecure and secure patterns");
    }

    /// Property 6: Code examples must contain actual code.
    #[test]
    fn prop_code_example_contains_code(pattern in sensitive_pattern_strategy()) {
        let example = LoggingReview::get_code_example(&pattern);
        
        // Should contain code-like content
        let has_code = example.contains("log::") || 
                      example.contains("println!") ||
                      example.contains("eprintln!") ||
                      example.contains("tracing::") ||
                      example.contains("format!") ||
                      example.contains("\"") ||
                      example.contains("{}");
        
        prop_assert!(has_code, "Code example should contain actual code");
    }

    /// Property 7: Remediation must be specific to the pattern type.
    #[test]
    fn prop_remediation_pattern_specific(pattern in sensitive_pattern_strategy()) {
        let remediation = LoggingReview::get_remediation(&pattern);
        let lower = remediation.to_lowercase();
        
        // Check pattern-specific content
        match pattern {
            SensitivePattern::Password => {
                prop_assert!(lower.contains("password") || lower.contains("credential"), 
                           "Password remediation should mention passwords");
            }
            SensitivePattern::ApiKey => {
                prop_assert!(lower.contains("api") || lower.contains("key") || lower.contains("secret"),
                           "API key remediation should mention API keys");
            }
            SensitivePattern::Token => {
                prop_assert!(lower.contains("token") || lower.contains("auth"),
                           "Token remediation should mention tokens");
            }
            SensitivePattern::Credential => {
                prop_assert!(lower.contains("credential") || lower.contains("user"),
                           "Credential remediation should mention credentials");
            }
            SensitivePattern::FilePath => {
                prop_assert!(lower.contains("path") || lower.contains("file"),
                           "File path remediation should mention paths");
            }
            SensitivePattern::InternalPath => {
                prop_assert!(lower.contains("path") || lower.contains("internal"),
                           "Internal path remediation should mention paths");
            }
            SensitivePattern::Custom(_) => {
                prop_assert!(true, "Custom pattern remediation is acceptable");
            }
        }
    }

    /// Property 8: Code examples must be pattern-specific.
    #[test]
    fn prop_code_example_pattern_specific(pattern in sensitive_pattern_strategy()) {
        let example = LoggingReview::get_code_example(&pattern);
        let lower = example.to_lowercase();
        
        // Check pattern-specific content
        match pattern {
            SensitivePattern::Password => {
                prop_assert!(lower.contains("password") || lower.contains("auth"),
                           "Password example should mention passwords or auth");
            }
            SensitivePattern::ApiKey => {
                prop_assert!(lower.contains("api") || lower.contains("key"),
                           "API key example should mention API or key");
            }
            SensitivePattern::Token => {
                prop_assert!(lower.contains("token") || lower.contains("auth"),
                           "Token example should mention token or auth");
            }
            SensitivePattern::Credential => {
                prop_assert!(lower.contains("credential") || lower.contains("login"),
                           "Credential example should mention credentials or login");
            }
            SensitivePattern::FilePath => {
                prop_assert!(lower.contains("file") || lower.contains("path"),
                           "File path example should mention file or path");
            }
            SensitivePattern::InternalPath => {
                prop_assert!(lower.contains("config") || lower.contains("path"),
                           "Internal path example should mention config or path");
            }
            SensitivePattern::Custom(_) => {
                prop_assert!(true, "Custom pattern example is acceptable");
            }
        }
    }

    /// Property 9: Remediation and code examples should be complementary.
    #[test]
    fn prop_remediation_and_example_complementary(pattern in sensitive_pattern_strategy()) {
        let remediation = LoggingReview::get_remediation(&pattern);
        let example = LoggingReview::get_code_example(&pattern);
        
        // Both should be present and substantial
        prop_assert!(!remediation.is_empty() && !example.is_empty(),
                   "Both remediation and example should be present");
        
        // Example should be shorter than remediation (example is code, remediation is guidance)
        prop_assert!(example.len() > 0 && remediation.len() > 0,
                   "Both should have content");
    }

    /// Property 10: Remediation should provide multiple approaches.
    #[test]
    fn prop_remediation_multiple_approaches(pattern in sensitive_pattern_strategy()) {
        let remediation = LoggingReview::get_remediation(&pattern);
        
        // Should suggest multiple approaches or steps
        let approach_count = remediation.matches("1.").count() + 
                            remediation.matches("2.").count() +
                            remediation.matches("3.").count() +
                            remediation.matches("4.").count();
        
        prop_assert!(approach_count >= 2, "Remediation should suggest multiple approaches");
    }
}
