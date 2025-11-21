// Template: Custom Error Type
// Use this template when defining domain-specific error types
// Replace {{ErrorType}} with your error type name

use std::fmt;
use thiserror::Error;

/// Custom error type for {{ErrorType}} operations
/// Using thiserror for automatic Display and Error trait implementations
#[derive(Error, Debug)]
pub enum {{ErrorType}} {
    /// Error when input validation fails
    #[error("Validation error: {0}")]
    ValidationError(String),

    /// Error when resource is not found
    #[error("Resource not found: {0}")]
    NotFound(String),

    /// Error when operation is not allowed
    #[error("Operation not allowed: {0}")]
    OperationNotAllowed(String),

    /// Error when parsing fails
    #[error("Parse error: {0}")]
    ParseError(#[from] std::num::ParseIntError),

    /// Error when IO operation fails
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    /// Error with context from another error
    #[error("Processing failed: {0}")]
    ProcessingError(String),

    /// Catch-all for other errors
    #[error("Unknown error: {0}")]
    Other(String),
}

impl {{ErrorType}} {
    /// Create a validation error with context
    pub fn validation(msg: impl Into<String>) -> Self {
        {{ErrorType}}::ValidationError(msg.into())
    }

    /// Create a not found error with context
    pub fn not_found(resource: impl Into<String>) -> Self {
        {{ErrorType}}::NotFound(resource.into())
    }

    /// Create an operation not allowed error
    pub fn operation_not_allowed(reason: impl Into<String>) -> Self {
        {{ErrorType}}::OperationNotAllowed(reason.into())
    }

    /// Check if this is a validation error
    pub fn is_validation_error(&self) -> bool {
        matches!(self, {{ErrorType}}::ValidationError(_))
    }

    /// Check if this is a not found error
    pub fn is_not_found(&self) -> bool {
        matches!(self, {{ErrorType}}::NotFound(_))
    }
}

/// Result type alias for {{ErrorType}} operations
pub type Result<T> = std::result::Result<T, {{ErrorType}}>;

// Example usage in a function
pub fn validate_input(input: &str) -> Result<String> {
    if input.is_empty() {
        return Err({{ErrorType}}::validation("Input cannot be empty"));
    }

    if input.len() > 1000 {
        return Err({{ErrorType}}::validation("Input too long"));
    }

    Ok(input.to_string())
}

pub fn find_resource(id: &str) -> Result<String> {
    if id == "0" {
        return Err({{ErrorType}}::not_found(format!("Resource with id {}", id)));
    }

    Ok(format!("Resource {}", id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_error() {
        let err = {{ErrorType}}::validation("test error");
        assert!(err.is_validation_error());
        assert_eq!(err.to_string(), "Validation error: test error");
    }

    #[test]
    fn test_not_found_error() {
        let err = {{ErrorType}}::not_found("user-123");
        assert!(err.is_not_found());
        assert_eq!(err.to_string(), "Resource not found: user-123");
    }

    #[test]
    fn test_validate_input_empty() {
        let result = validate_input("");
        assert!(result.is_err());
        assert!(result.unwrap_err().is_validation_error());
    }

    #[test]
    fn test_validate_input_valid() {
        let result = validate_input("valid input");
        assert!(result.is_ok());
    }

    #[test]
    fn test_find_resource_not_found() {
        let result = find_resource("0");
        assert!(result.is_err());
        assert!(result.unwrap_err().is_not_found());
    }

    #[test]
    fn test_find_resource_found() {
        let result = find_resource("123");
        assert!(result.is_ok());
    }
}
