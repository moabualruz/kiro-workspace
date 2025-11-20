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
        let regex = Regex::new(pattern)
            .map_err(|e| anyhow!("Invalid regex pattern: {}", e))?;

        Ok(test_strings
            .iter()
            .map(|s| regex.is_match(s))
            .collect())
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
            ("SCREAMING_SNAKE_CASE", "^[A-Z_][A-Z0-9_]*$", "MY_CONSTANT_NAME"),
            ("kebab-case", "^[a-z][a-z0-9-]*$", "my-component-name"),
            ("UPPERCASE", "^[A-Z]+$", "CONSTANT"),
            ("lowercase", "^[a-z]+$", "variable"),
            ("with_numbers", "^[a-z0-9_]+$", "var_123"),
            ("with_hyphens", "^[a-z0-9-]+$", "my-id-123"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_valid_pattern() {
        assert!(PatternValidator::validate_pattern("^[A-Z][a-zA-Z0-9]*$").is_ok());
        assert!(PatternValidator::validate_pattern("^[a-z][a-zA-Z0-9]*$").is_ok());
        assert!(PatternValidator::validate_pattern("^[A-Z_]+$").is_ok());
    }

    #[test]
    fn test_validate_invalid_pattern_unclosed_group() {
        let result = PatternValidator::validate_pattern("^[A-Z");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("unclosed"));
    }

    #[test]
    fn test_validate_invalid_pattern_bad_escape() {
        let result = PatternValidator::validate_pattern("^[A-Z]\\q$");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_pattern_detailed() {
        let result = PatternValidator::validate_pattern_detailed("^[A-Z][a-zA-Z0-9]*$");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_pattern_detailed_error() {
        let result = PatternValidator::validate_pattern_detailed("[invalid(");
        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(!error.guidance.is_empty());
    }

    #[test]
    fn test_test_pattern_matches() {
        let result = PatternValidator::test_pattern("^[A-Z][a-zA-Z0-9]*$", &["MyClass", "myClass", "MY_CLASS"]);
        assert!(result.is_ok());
        let matches = result.unwrap();
        assert_eq!(matches, vec![true, false, false]);
    }

    #[test]
    fn test_test_pattern_invalid() {
        let result = PatternValidator::test_pattern("[invalid(", &["test"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_common_patterns() {
        let patterns = PatternValidator::get_common_patterns();
        assert!(!patterns.is_empty());
        assert!(patterns.iter().any(|(name, _, _)| name == &"PascalCase"));
        assert!(patterns.iter().any(|(name, _, _)| name == &"camelCase"));
        assert!(patterns.iter().any(|(name, _, _)| name == &"snake_case"));
    }

    #[test]
    fn test_guidance_for_unclosed_group() {
        let guidance = PatternValidator::get_guidance_for_error("unclosed group");
        assert!(guidance.contains("parentheses"));
    }

    #[test]
    fn test_guidance_for_unclosed_bracket() {
        let guidance = PatternValidator::get_guidance_for_error("unclosed character class");
        assert!(guidance.contains("brackets"));
    }

    #[test]
    fn test_guidance_for_invalid_escape() {
        let guidance = PatternValidator::get_guidance_for_error("invalid escape");
        assert!(guidance.contains("\\d"));
    }

    #[test]
    fn test_guidance_for_invalid_repetition() {
        let guidance = PatternValidator::get_guidance_for_error("invalid repetition");
        assert!(guidance.contains("*"));
    }

    #[test]
    fn test_empty_pattern() {
        let result = PatternValidator::validate_pattern("");
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_pattern_detailed() {
        let result = PatternValidator::validate_pattern_detailed("");
        assert!(result.is_err());
        let error = result.unwrap_err();
        assert_eq!(error.error, "Pattern cannot be empty");
    }

    #[test]
    fn test_complex_valid_patterns() {
        let patterns = vec![
            "^[A-Z][a-zA-Z0-9]*$",
            "^[a-z][a-zA-Z0-9]*$",
            "^[A-Z_][A-Z0-9_]*$",
            "^[a-z_][a-z0-9_]*$",
            "^[a-z][a-z0-9-]*$",
            "^\\d{3}-\\d{4}$",
            "^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}$",
        ];

        for pattern in patterns {
            assert!(
                PatternValidator::validate_pattern(pattern).is_ok(),
                "Pattern should be valid: {}",
                pattern
            );
        }
    }
}
