//! Input Validation Engine
//!
//! Handles validation of user input against specified constraints and rules.

use super::errors::ValidationError;
use super::models::{Constraints, InputType, ValidationRules};
use regex::Regex;

/// Trait for validating user input
pub trait InputValidationEngine {
    /// Validate input against the given validation rules
    fn validate_input(
        &self,
        input: &str,
        rules: &ValidationRules,
    ) -> Result<String, ValidationError>;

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
            },
            InputType::Number => {
                if !Self::is_valid_number(input) {
                    return Err(ValidationError::InvalidType {
                        field: "input".to_string(),
                        expected: "number".to_string(),
                        received: input.to_string(),
                    });
                }
                Ok(())
            },
            InputType::Email => {
                if !Self::is_valid_email(input) {
                    return Err(ValidationError::InvalidType {
                        field: "input".to_string(),
                        expected: "email".to_string(),
                        received: input.to_string(),
                    });
                }
                Ok(())
            },
            InputType::Url => {
                if !Self::is_valid_url(input) {
                    return Err(ValidationError::InvalidType {
                        field: "input".to_string(),
                        expected: "url".to_string(),
                        received: input.to_string(),
                    });
                }
                Ok(())
            },
            InputType::Path => {
                if !Self::is_valid_path(input) {
                    return Err(ValidationError::InvalidType {
                        field: "input".to_string(),
                        expected: "path".to_string(),
                        received: input.to_string(),
                    });
                }
                Ok(())
            },
            InputType::Choice(choices) => {
                if !choices.contains(&input.to_string()) {
                    return Err(ValidationError::NotInAllowedValues {
                        field: "input".to_string(),
                        allowed: choices.clone(),
                        value: input.to_string(),
                    });
                }
                Ok(())
            },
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
