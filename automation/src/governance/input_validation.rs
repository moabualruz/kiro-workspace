//! Input validation and sanitization module
//!
//! Provides comprehensive input validation and sanitization for all user inputs
//! to prevent injection attacks, malformed data, and security vulnerabilities.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Input validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    /// Field that failed validation
    pub field: String,

    /// Error message
    pub message: String,

    /// Validation rule that failed
    pub rule: String,

    /// Suggested fix
    pub suggestion: Option<String>,
}

/// Input validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Whether validation passed
    pub valid: bool,

    /// Validation errors
    pub errors: Vec<ValidationError>,

    /// Sanitized data
    pub sanitized_data: HashMap<String, String>,
}

/// Input validator for various data types
pub struct InputValidator {
    /// Email regex pattern
    email_pattern: Regex,

    /// URL regex pattern
    url_pattern: Regex,

    /// Alphanumeric pattern
    alphanumeric_pattern: Regex,

    /// UUID pattern
    uuid_pattern: Regex,

    /// File path pattern (safe paths only)
    filepath_pattern: Regex,
}

impl InputValidator {
    /// Create a new input validator
    pub fn new() -> Self {
        Self {
            email_pattern: Regex::new(
                r"^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$"
            ).unwrap(),
            url_pattern: Regex::new(
                r"^https?://[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*(?:/[^\s]*)?$"
            ).unwrap(),
            alphanumeric_pattern: Regex::new(r"^[a-zA-Z0-9_-]+$").unwrap(),
            uuid_pattern: Regex::new(
                r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$"
            ).unwrap(),
            filepath_pattern: Regex::new(r"^[a-zA-Z0-9._/\-]+$").unwrap(),
        }
    }

    /// Validate and sanitize an email address
    pub fn validate_email(&self, email: &str) -> Result<String, ValidationError> {
        if email.is_empty() {
            return Err(ValidationError {
                field: "email".to_string(),
                message: "Email cannot be empty".to_string(),
                rule: "required".to_string(),
                suggestion: Some("Provide a valid email address".to_string()),
            });
        }

        if email.len() > 254 {
            return Err(ValidationError {
                field: "email".to_string(),
                message: "Email is too long (max 254 characters)".to_string(),
                rule: "max_length".to_string(),
                suggestion: Some("Use a shorter email address".to_string()),
            });
        }

        if !self.email_pattern.is_match(email) {
            return Err(ValidationError {
                field: "email".to_string(),
                message: "Email format is invalid".to_string(),
                rule: "format".to_string(),
                suggestion: Some("Use format: user@example.com".to_string()),
            });
        }

        Ok(email.to_lowercase())
    }

    /// Validate and sanitize a URL
    pub fn validate_url(&self, url: &str) -> Result<String, ValidationError> {
        if url.is_empty() {
            return Err(ValidationError {
                field: "url".to_string(),
                message: "URL cannot be empty".to_string(),
                rule: "required".to_string(),
                suggestion: Some("Provide a valid URL".to_string()),
            });
        }

        if url.len() > 2048 {
            return Err(ValidationError {
                field: "url".to_string(),
                message: "URL is too long (max 2048 characters)".to_string(),
                rule: "max_length".to_string(),
                suggestion: Some("Use a shorter URL".to_string()),
            });
        }

        if !self.url_pattern.is_match(url) {
            return Err(ValidationError {
                field: "url".to_string(),
                message: "URL format is invalid".to_string(),
                rule: "format".to_string(),
                suggestion: Some("Use format: https://example.com".to_string()),
            });
        }

        Ok(url.to_string())
    }

    /// Validate and sanitize a project name
    pub fn validate_project_name(&self, name: &str) -> Result<String, ValidationError> {
        if name.is_empty() {
            return Err(ValidationError {
                field: "project_name".to_string(),
                message: "Project name cannot be empty".to_string(),
                rule: "required".to_string(),
                suggestion: Some("Provide a project name".to_string()),
            });
        }

        if name.len() > 100 {
            return Err(ValidationError {
                field: "project_name".to_string(),
                message: "Project name is too long (max 100 characters)".to_string(),
                rule: "max_length".to_string(),
                suggestion: Some("Use a shorter project name".to_string()),
            });
        }

        if !self.alphanumeric_pattern.is_match(name) {
            return Err(ValidationError {
                field: "project_name".to_string(),
                message: "Project name contains invalid characters".to_string(),
                rule: "format".to_string(),
                suggestion: Some("Use only alphanumeric characters, hyphens, and underscores".to_string()),
            });
        }

        Ok(name.to_string())
    }

    /// Validate and sanitize a UUID
    pub fn validate_uuid(&self, uuid: &str) -> Result<String, ValidationError> {
        if uuid.is_empty() {
            return Err(ValidationError {
                field: "uuid".to_string(),
                message: "UUID cannot be empty".to_string(),
                rule: "required".to_string(),
                suggestion: Some("Provide a valid UUID".to_string()),
            });
        }

        if !self.uuid_pattern.is_match(uuid) {
            return Err(ValidationError {
                field: "uuid".to_string(),
                message: "UUID format is invalid".to_string(),
                rule: "format".to_string(),
                suggestion: Some("Use format: 550e8400-e29b-41d4-a716-446655440000".to_string()),
            });
        }

        Ok(uuid.to_lowercase())
    }

    /// Validate and sanitize a file path
    pub fn validate_filepath(&self, path: &str) -> Result<String, ValidationError> {
        if path.is_empty() {
            return Err(ValidationError {
                field: "filepath".to_string(),
                message: "File path cannot be empty".to_string(),
                rule: "required".to_string(),
                suggestion: Some("Provide a valid file path".to_string()),
            });
        }

        if path.len() > 1024 {
            return Err(ValidationError {
                field: "filepath".to_string(),
                message: "File path is too long (max 1024 characters)".to_string(),
                rule: "max_length".to_string(),
                suggestion: Some("Use a shorter file path".to_string()),
            });
        }

        // Prevent path traversal attacks
        if path.contains("..") || path.contains("~") {
            return Err(ValidationError {
                field: "filepath".to_string(),
                message: "File path contains invalid sequences".to_string(),
                rule: "security".to_string(),
                suggestion: Some("Use absolute paths without .. or ~".to_string()),
            });
        }

        if !self.filepath_pattern.is_match(path) {
            return Err(ValidationError {
                field: "filepath".to_string(),
                message: "File path contains invalid characters".to_string(),
                rule: "format".to_string(),
                suggestion: Some("Use only alphanumeric characters, dots, slashes, hyphens, and underscores".to_string()),
            });
        }

        Ok(path.to_string())
    }

    /// Validate and sanitize a string (general purpose)
    pub fn validate_string(
        &self,
        value: &str,
        field_name: &str,
        max_length: usize,
    ) -> Result<String, ValidationError> {
        if value.is_empty() {
            return Err(ValidationError {
                field: field_name.to_string(),
                message: format!("{} cannot be empty", field_name),
                rule: "required".to_string(),
                suggestion: Some(format!("Provide a value for {}", field_name)),
            });
        }

        if value.len() > max_length {
            return Err(ValidationError {
                field: field_name.to_string(),
                message: format!(
                    "{} is too long (max {} characters)",
                    field_name, max_length
                ),
                rule: "max_length".to_string(),
                suggestion: Some(format!("Use a shorter {}", field_name)),
            });
        }

        Ok(value.to_string())
    }

    /// Validate a number is within range
    pub fn validate_number_range(
        &self,
        value: i64,
        field_name: &str,
        min: i64,
        max: i64,
    ) -> Result<i64, ValidationError> {
        if value < min || value > max {
            return Err(ValidationError {
                field: field_name.to_string(),
                message: format!(
                    "{} must be between {} and {}",
                    field_name, min, max
                ),
                rule: "range".to_string(),
                suggestion: Some(format!(
                    "Use a value between {} and {}",
                    min, max
                )),
            });
        }

        Ok(value)
    }

    /// Sanitize HTML content (remove dangerous tags)
    pub fn sanitize_html(&self, html: &str) -> String {
        // Remove script tags and their content
        let script_regex = Regex::new(r"(?i)<script[^>]*>.*?</script>").unwrap();
        let sanitized = script_regex.replace_all(html, "");

        // Remove event handlers
        let event_regex = Regex::new(r#"(?i)\s*on\w+\s*=\s*"[^"]*""#).unwrap();
        let sanitized = event_regex.replace_all(&sanitized, "");

        // Remove iframe tags
        let iframe_regex = Regex::new(r"(?i)<iframe[^>]*>.*?</iframe>").unwrap();
        let sanitized = iframe_regex.replace_all(&sanitized, "");

        sanitized.to_string()
    }

    /// Sanitize SQL input (basic protection)
    pub fn sanitize_sql(&self, input: &str) -> String {
        // Escape single quotes
        input.replace("'", "''")
    }

    /// Sanitize JSON string
    pub fn sanitize_json(&self, input: &str) -> String {
        // Escape special JSON characters
        input
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    }
}

impl Default for InputValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_email_valid() {
        let validator = InputValidator::new();
        let result = validator.validate_email("user@example.com");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "user@example.com");
    }

    #[test]
    fn test_validate_email_invalid() {
        let validator = InputValidator::new();
        let result = validator.validate_email("invalid-email");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_email_empty() {
        let validator = InputValidator::new();
        let result = validator.validate_email("");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_url_valid() {
        let validator = InputValidator::new();
        let result = validator.validate_url("https://example.com");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_url_invalid() {
        let validator = InputValidator::new();
        let result = validator.validate_url("not a url");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_project_name_valid() {
        let validator = InputValidator::new();
        let result = validator.validate_project_name("my-project_123");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_project_name_invalid_chars() {
        let validator = InputValidator::new();
        let result = validator.validate_project_name("my project!");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_filepath_valid() {
        let validator = InputValidator::new();
        let result = validator.validate_filepath("/projects/my-project/src/main.rs");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_filepath_traversal() {
        let validator = InputValidator::new();
        let result = validator.validate_filepath("/projects/../etc/passwd");
        assert!(result.is_err());
    }

    #[test]
    fn test_sanitize_html() {
        let validator = InputValidator::new();
        let html = "<p>Hello</p><script>alert('xss')</script>";
        let sanitized = validator.sanitize_html(html);
        assert!(!sanitized.contains("<script>"));
    }

    #[test]
    fn test_sanitize_sql() {
        let validator = InputValidator::new();
        let sql = "'; DROP TABLE users; --";
        let sanitized = validator.sanitize_sql(sql);
        assert_eq!(sanitized, "''; DROP TABLE users; --");
    }

    #[test]
    fn test_validate_number_range_valid() {
        let validator = InputValidator::new();
        let result = validator.validate_number_range(50, "port", 1, 65535);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 50);
    }

    #[test]
    fn test_validate_number_range_invalid() {
        let validator = InputValidator::new();
        let result = validator.validate_number_range(70000, "port", 1, 65535);
        assert!(result.is_err());
    }
}
