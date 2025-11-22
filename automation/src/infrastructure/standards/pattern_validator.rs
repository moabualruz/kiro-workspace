use anyhow::{anyhow, Result};
use regex::Regex;

/// Pattern validation error with helpful guidance
#[derive(Debug, Clone)]
pub struct PatternValidationError {
    pub pattern: String,
    pub error: String,
    pub guidance: String,
}

impl std::fmt::Display for PatternValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Pattern Validation Error:\nPattern: {}\nError: {}\nGuidance: {}",
            self.pattern, self.error, self.guidance
        )
    }
}

/// Validator for regex patterns used in rule definitions
pub struct PatternValidator;

impl PatternValidator {
    /// Validate a regex pattern and provide helpful error messages
    pub fn validate_pattern(pattern: &str) -> Result<()> {
        if pattern.is_empty() {
            return Err(anyhow!("Pattern cannot be empty"));
        }

        match Regex::new(pattern) {
            Ok(_) => Ok(()),
            Err(e) => {
                let guidance = Self::get_guidance_for_error(&e.to_string());
                Err(anyhow!(
                    "Invalid regex pattern: {}\n\nGuidance: {}",
                    e,
                    guidance
                ))
            }
        }
    }

    /// Validate a pattern and return detailed error information
    pub fn validate_pattern_detailed(pattern: &str) -> Result<(), PatternValidationError> {
        if pattern.is_empty() {
            return Err(PatternValidationError {
                pattern: pattern.to_string(),
                error: "Pattern cannot be empty".to_string(),
                guidance: "Provide a valid regex pattern to match code elements".to_string(),
            });
        }

        match Regex::new(pattern) {
            Ok(_) => Ok(()),
            Err(e) => {
                let error_msg = e.to_string();
                let guidance = Self::get_guidance_for_error(&error_msg);
                Err(PatternValidationError {
                    pattern: pattern.to_string(),
                    error: error_msg,
                    guidance,
                })
            }
        }
    }

    /// Test a pattern against sample strings
    pub fn test_pattern(pattern: &str, test_strings: &[&str]) -> Result<Vec<bool>> {
        let regex = Regex::new(pattern).map_err(|e| anyhow!("Invalid regex pattern: {}", e))?;

        Ok(test_strings.iter().map(|s| regex.is_match(s)).collect())
    }

    /// Get helpful guidance for common regex errors
    fn get_guidance_for_error(error: &str) -> String {
        if error.contains("unclosed group") {
            "Make sure all opening parentheses '(' have matching closing parentheses ')'\nExample: ^[A-Z][a-zA-Z0-9]*$ (correct) vs ^[A-Z][a-zA-Z0-9]* (missing closing bracket)".to_string()
        } else if error.contains("unclosed character class") {
            "Make sure all opening brackets '[' have matching closing brackets ']'\nExample: ^[A-Z]$ (correct) vs ^[A-Z$ (missing closing bracket)".to_string()
        } else if error.contains("invalid escape") {
            "Check your escape sequences. Common escapes: \\d (digit), \\w (word), \\s (space), \\. (literal dot)\nExample: ^\\d{3}-\\d{4}$ matches phone numbers like 123-4567".to_string()
        } else if error.contains("invalid repetition") {
            "Check your quantifiers: * (0+), + (1+), ? (0-1), {n} (exactly n), {n,m} (n to m)\nExample: ^[A-Z]+$ (one or more uppercase) vs ^[A-Z]*$ (zero or more uppercase)".to_string()
        } else if error.contains("invalid character class range") {
            "In character classes, ranges must be in ascending order: [a-z] (correct) vs [z-a] (incorrect)\nExample: ^[a-zA-Z0-9]$ matches alphanumeric characters".to_string()
        } else if error.contains("look-around") {
            "Lookahead and lookbehind assertions may not be supported in all contexts\nSimpler alternative: use basic patterns like ^[A-Z][a-zA-Z0-9]*$".to_string()
        } else {
            format!(
                "Invalid regex pattern. Common patterns:\n\
                 - ^[A-Z][a-zA-Z0-9]*$ (PascalCase)\n\
                 - ^[a-z][a-zA-Z0-9]*$ (camelCase)\n\
                 - ^[A-Z_]+$ (SCREAMING_SNAKE_CASE)\n\
                 - ^[a-z_]+$ (snake_case)\n\
                 - ^[a-z-]+$ (kebab-case)\n\
                 Error details: {}",
                error
            )
        }
    }

    /// Provide common regex patterns for naming conventions
    pub fn get_common_patterns() -> Vec<(&'static str, &'static str, &'static str)> {
        vec![
            ("PascalCase", "^[A-Z][a-zA-Z0-9]*$", "MyClassName"),
            ("camelCase", "^[a-z][a-zA-Z0-9]*$", "myFunctionName"),
            ("snake_case", "^[a-z_][a-z0-9_]*$", "my_variable_name"),
            (
                "SCREAMING_SNAKE_CASE",
                "^[A-Z_][A-Z0-9_]*$",
                "MY_CONSTANT_NAME",
            ),
            ("kebab-case", "^[a-z][a-z0-9-]*$", "my-component-name"),
            ("UPPERCASE", "^[A-Z]+$", "CONSTANT"),
            ("lowercase", "^[a-z]+$", "variable"),
            ("with_numbers", "^[a-z0-9_]+$", "var_123"),
            ("with_hyphens", "^[a-z0-9-]+$", "my-id-123"),
        ]
    }
}
