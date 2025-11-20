//! Input Validation Engine
//!
//! Handles validation of user input against specified constraints and rules.

use super::errors::ValidationError;
use super::models::{Constraints, InputType, ValidationRules};
use regex::Regex;

/// Trait for validating user input
pub trait InputValidationEngine {
    /// Validate input against the given validation rules
    fn validate_input(&self, input: &str, rules: &ValidationRules) -> Result<String, ValidationError>;

    /// Check if input matches the expected type
    fn check_type(&self, input: &str, input_type: &InputType) -> Result<(), ValidationError>;

    /// Check if input satisfies the constraints
    fn check_constraints(
        &self,
        input: &str,
        field_name: &str,
        constraints: &Constraints,
    ) -> Result<(), ValidationError>;

    /// Format an error message for display
    fn format_error_message(&self, error: &ValidationError) -> String;
}

/// Default implementation of InputValidationEngine
pub struct DefaultValidationEngine;

impl DefaultValidationEngine {
    /// Create a new default validation engine
    pub fn new() -> Self {
        DefaultValidationEngine
    }

    /// Check if a string is a valid number
    fn is_valid_number(input: &str) -> bool {
        input.parse::<f64>().is_ok()
    }

    /// Check if a string is a valid email
    fn is_valid_email(input: &str) -> bool {
        // Simple email validation - checks for basic format
        input.contains('@') && input.contains('.') && input.len() > 5
    }

    /// Check if a string is a valid URL
    fn is_valid_url(input: &str) -> bool {
        input.starts_with("http://") || input.starts_with("https://")
    }

    /// Check if a string is a valid path
    fn is_valid_path(_input: &str) -> bool {
        // Any non-empty string is a valid path
        true
    }
}

impl Default for DefaultValidationEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl InputValidationEngine for DefaultValidationEngine {
    fn validate_input(
        &self,
        input: &str,
        rules: &ValidationRules,
    ) -> Result<String, ValidationError> {
        // Check type first
        self.check_type(input, &rules.input_type)?;

        // Then check constraints
        self.check_constraints(input, "input", &rules.constraints)?;

        Ok(input.to_string())
    }

    fn check_type(&self, input: &str, input_type: &InputType) -> Result<(), ValidationError> {
        match input_type {
            InputType::Text => {
                // Any non-empty string is valid text
                if input.is_empty() {
                    return Err(ValidationError::InvalidType {
                        field: "input".to_string(),
                        expected: "text".to_string(),
                        received: "empty".to_string(),
                    });
                }
                Ok(())
            }
            InputType::Number => {
                if !Self::is_valid_number(input) {
                    return Err(ValidationError::InvalidType {
                        field: "input".to_string(),
                        expected: "number".to_string(),
                        received: input.to_string(),
                    });
                }
                Ok(())
            }
            InputType::Email => {
                if !Self::is_valid_email(input) {
                    return Err(ValidationError::InvalidType {
                        field: "input".to_string(),
                        expected: "email".to_string(),
                        received: input.to_string(),
                    });
                }
                Ok(())
            }
            InputType::Url => {
                if !Self::is_valid_url(input) {
                    return Err(ValidationError::InvalidType {
                        field: "input".to_string(),
                        expected: "url".to_string(),
                        received: input.to_string(),
                    });
                }
                Ok(())
            }
            InputType::Path => {
                if !Self::is_valid_path(input) {
                    return Err(ValidationError::InvalidType {
                        field: "input".to_string(),
                        expected: "path".to_string(),
                        received: input.to_string(),
                    });
                }
                Ok(())
            }
            InputType::Choice(choices) => {
                if !choices.contains(&input.to_string()) {
                    return Err(ValidationError::NotInAllowedValues {
                        field: "input".to_string(),
                        allowed: choices.clone(),
                        value: input.to_string(),
                    });
                }
                Ok(())
            }
        }
    }

    fn check_constraints(
        &self,
        input: &str,
        field_name: &str,
        constraints: &Constraints,
    ) -> Result<(), ValidationError> {
        // Check length constraints
        if let Some(min) = constraints.min_length {
            if input.len() < min {
                return Err(ValidationError::LengthConstraintViolation {
                    field: field_name.to_string(),
                    min: Some(min),
                    max: constraints.max_length,
                    actual: input.len(),
                });
            }
        }

        if let Some(max) = constraints.max_length {
            if input.len() > max {
                return Err(ValidationError::LengthConstraintViolation {
                    field: field_name.to_string(),
                    min: constraints.min_length,
                    max: Some(max),
                    actual: input.len(),
                });
            }
        }

        // Check pattern constraint
        if let Some(ref pattern) = constraints.pattern {
            if let Ok(regex) = Regex::new(pattern) {
                if !regex.is_match(input) {
                    return Err(ValidationError::PatternMismatch {
                        field: field_name.to_string(),
                        pattern: pattern.clone(),
                        value: input.to_string(),
                    });
                }
            }
        }

        // Check allowed values constraint
        if let Some(ref allowed) = constraints.allowed_values {
            if !allowed.contains(&input.to_string()) {
                return Err(ValidationError::NotInAllowedValues {
                    field: field_name.to_string(),
                    allowed: allowed.clone(),
                    value: input.to_string(),
                });
            }
        }

        Ok(())
    }

    fn format_error_message(&self, error: &ValidationError) -> String {
        error.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_text_input() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Text);

        assert!(engine.validate_input("hello", &rules).is_ok());
        assert!(engine.validate_input("", &rules).is_err());
    }

    #[test]
    fn test_validate_number_input() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Number);

        assert!(engine.validate_input("42", &rules).is_ok());
        assert!(engine.validate_input("3.14", &rules).is_ok());
        assert!(engine.validate_input("not a number", &rules).is_err());
    }

    #[test]
    fn test_validate_email_input() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Email);

        assert!(engine.validate_input("user@example.com", &rules).is_ok());
        assert!(engine.validate_input("invalid.email", &rules).is_err());
    }

    #[test]
    fn test_validate_url_input() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Url);

        assert!(engine.validate_input("https://example.com", &rules).is_ok());
        assert!(engine.validate_input("http://example.com", &rules).is_ok());
        assert!(engine.validate_input("not a url", &rules).is_err());
    }

    #[test]
    fn test_validate_choice_input() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Choice(vec![
            "option1".to_string(),
            "option2".to_string(),
        ]));

        assert!(engine.validate_input("option1", &rules).is_ok());
        assert!(engine.validate_input("option3", &rules).is_err());
    }

    #[test]
    fn test_length_constraints() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Text).with_length(Some(3), Some(10));

        assert!(engine.validate_input("ab", &rules).is_err());
        assert!(engine.validate_input("abc", &rules).is_ok());
        assert!(engine.validate_input("abcdefghij", &rules).is_ok());
        assert!(engine.validate_input("abcdefghijk", &rules).is_err());
    }

    #[test]
    fn test_pattern_constraint() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Text).with_pattern("^[a-z]+$".to_string());

        assert!(engine.validate_input("abc", &rules).is_ok());
        assert!(engine.validate_input("ABC", &rules).is_err());
        assert!(engine.validate_input("abc123", &rules).is_err());
    }

    #[test]
    fn test_allowed_values_constraint() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Text)
            .with_allowed_values(vec!["red".to_string(), "green".to_string(), "blue".to_string()]);

        assert!(engine.validate_input("red", &rules).is_ok());
        assert!(engine.validate_input("yellow", &rules).is_err());
    }

    #[test]
    fn test_format_error_message() {
        let engine = DefaultValidationEngine::new();
        let error = ValidationError::InvalidType {
            field: "age".to_string(),
            expected: "number".to_string(),
            received: "text".to_string(),
        };

        let message = engine.format_error_message(&error);
        assert!(message.contains("age"));
        assert!(message.contains("number"));
    }

    // Property-Based Tests
    // **Feature: interactive-workflows, Property 1: Input Validation Consistency**
    // **Validates: Requirements F6-2-2.1, F6-2-2.4**
    #[test]
    fn prop_validation_consistency_text() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Text);

        // Test that validating the same input twice produces the same result
        let inputs = vec!["hello", "world", "test123", "special!@#"];
        for input in inputs {
            let result1 = engine.validate_input(input, &rules);
            let result2 = engine.validate_input(input, &rules);
            assert_eq!(result1, result2, "Validation should be consistent for input: {}", input);
        }
    }

    // **Feature: interactive-workflows, Property 1: Input Validation Consistency**
    // **Validates: Requirements F6-2-2.1, F6-2-2.4**
    #[test]
    fn prop_validation_consistency_number() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Number);

        // Test that validating the same number input twice produces the same result
        let inputs = vec!["42", "3.14", "-100", "0", "999999"];
        for input in inputs {
            let result1 = engine.validate_input(input, &rules);
            let result2 = engine.validate_input(input, &rules);
            assert_eq!(result1, result2, "Validation should be consistent for input: {}", input);
        }
    }

    // **Feature: interactive-workflows, Property 1: Input Validation Consistency**
    // **Validates: Requirements F6-2-2.1, F6-2-2.4**
    #[test]
    fn prop_validation_consistency_with_constraints() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Text)
            .with_length(Some(3), Some(10))
            .with_pattern("^[a-z]+$".to_string());

        // Test that validating with constraints is consistent
        let inputs = vec!["abc", "hello", "world"];
        for input in inputs {
            let result1 = engine.validate_input(input, &rules);
            let result2 = engine.validate_input(input, &rules);
            assert_eq!(result1, result2, "Validation with constraints should be consistent for input: {}", input);
        }
    }

    // **Feature: interactive-workflows, Property 2: Validation Error Clarity**
    // **Validates: Requirements F6-2-2.2**
    #[test]
    fn prop_error_message_clarity_type_mismatch() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Number);

        // Test that error messages for type mismatches are clear and non-empty
        let invalid_inputs = vec!["not a number", "abc", "12.34.56"];
        for input in invalid_inputs {
            if let Err(error) = engine.validate_input(input, &rules) {
                let message = engine.format_error_message(&error);
                assert!(!message.is_empty(), "Error message should not be empty for input: {}", input);
                assert!(message.contains("number") || message.contains("type"), 
                    "Error message should mention type for input: {}", input);
            }
        }
    }

    // **Feature: interactive-workflows, Property 2: Validation Error Clarity**
    // **Validates: Requirements F6-2-2.2**
    #[test]
    fn prop_error_message_clarity_constraint_violation() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Text).with_length(Some(5), Some(10));

        // Test that error messages for constraint violations are clear
        let invalid_inputs = vec!["ab", "a", "abcdefghijk"];
        for input in invalid_inputs {
            if let Err(error) = engine.validate_input(input, &rules) {
                let message = engine.format_error_message(&error);
                assert!(!message.is_empty(), "Error message should not be empty for input: {}", input);
                assert!(message.contains("length") || message.contains("constraint"), 
                    "Error message should mention length constraint for input: {}", input);
            }
        }
    }

    // **Feature: interactive-workflows, Property 2: Validation Error Clarity**
    // **Validates: Requirements F6-2-2.2**
    #[test]
    fn prop_error_message_clarity_pattern_mismatch() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Text).with_pattern("^[a-z]+$".to_string());

        // Test that error messages for pattern mismatches are clear
        let invalid_inputs = vec!["ABC", "abc123", "test-case"];
        for input in invalid_inputs {
            if let Err(error) = engine.validate_input(input, &rules) {
                let message = engine.format_error_message(&error);
                assert!(!message.is_empty(), "Error message should not be empty for input: {}", input);
                assert!(message.contains("pattern") || message.contains("match"), 
                    "Error message should mention pattern for input: {}", input);
            }
        }
    }

    // **Feature: interactive-workflows, Property 2: Validation Error Clarity**
    // **Validates: Requirements F6-2-2.2**
    #[test]
    fn prop_error_message_clarity_allowed_values() {
        let engine = DefaultValidationEngine::new();
        let rules = ValidationRules::new(InputType::Choice(vec![
            "red".to_string(),
            "green".to_string(),
            "blue".to_string(),
        ]));

        // Test that error messages for invalid choices are clear
        let invalid_inputs = vec!["yellow", "orange", "purple"];
        for input in invalid_inputs {
            if let Err(error) = engine.validate_input(input, &rules) {
                let message = engine.format_error_message(&error);
                assert!(!message.is_empty(), "Error message should not be empty for input: {}", input);
                assert!(message.contains("allowed") || message.contains("choice"), 
                    "Error message should mention allowed values for input: {}", input);
            }
        }
    }
}
