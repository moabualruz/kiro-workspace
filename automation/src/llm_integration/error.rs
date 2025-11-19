//! Error types for LLM integration
//!
//! This module defines error types and result types for LLM operations.

use std::fmt;

/// Result type for LLM operations
pub type Result<T> = std::result::Result<T, LLMError>;

/// Errors that can occur during LLM operations
#[derive(Debug, Clone)]
pub enum LLMError {
    /// LLM component is unavailable
    Unavailable(String),
    /// LLM operation timed out
    Timeout(String),
    /// LLM returned invalid output
    InvalidOutput(String),
    /// Validation of refined code failed
    ValidationFailed(ValidationError),
    /// Network error communicating with LLM
    NetworkError(String),
    /// Configuration error
    ConfigError(String),
    /// Serialization/deserialization error
    SerializationError(String),
    /// Other errors
    Other(String),
}

/// Error details for validation failures
#[derive(Debug, Clone)]
pub struct ValidationError {
    /// Description of the validation error
    pub description: String,
    /// Location of the error (e.g., line number)
    pub location: Option<String>,
    /// Suggestion for fixing the error
    pub suggestion: Option<String>,
}

impl fmt::Display for LLMError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LLMError::Unavailable(msg) => write!(f, "LLM unavailable: {}", msg),
            LLMError::Timeout(msg) => write!(f, "LLM timeout: {}", msg),
            LLMError::InvalidOutput(msg) => write!(f, "Invalid LLM output: {}", msg),
            LLMError::ValidationFailed(err) => write!(f, "Validation failed: {}", err.description),
            LLMError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            LLMError::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
            LLMError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            LLMError::Other(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl std::error::Error for LLMError {}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.description)?;
        if let Some(location) = &self.location {
            write!(f, " at {}", location)?;
        }
        if let Some(suggestion) = &self.suggestion {
            write!(f, " (suggestion: {})", suggestion)?;
        }
        Ok(())
    }
}

impl std::error::Error for ValidationError {}

impl ValidationError {
    /// Create a new validation error
    pub fn new(description: String) -> Self {
        Self {
            description,
            location: None,
            suggestion: None,
        }
    }

    /// Add location information to the error
    pub fn with_location(mut self, location: String) -> Self {
        self.location = Some(location);
        self
    }

    /// Add a suggestion to the error
    pub fn with_suggestion(mut self, suggestion: String) -> Self {
        self.suggestion = Some(suggestion);
        self
    }
}

impl From<ValidationError> for LLMError {
    fn from(err: ValidationError) -> Self {
        LLMError::ValidationFailed(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_llm_error_display() {
        let err = LLMError::Unavailable("service not running".to_string());
        assert_eq!(err.to_string(), "LLM unavailable: service not running");

        let err = LLMError::Timeout("30 seconds".to_string());
        assert_eq!(err.to_string(), "LLM timeout: 30 seconds");

        let err = LLMError::InvalidOutput("syntax error".to_string());
        assert_eq!(err.to_string(), "Invalid LLM output: syntax error");
    }

    #[test]
    fn test_validation_error_creation() {
        let err = ValidationError::new("syntax error".to_string());
        assert_eq!(err.description, "syntax error");
        assert!(err.location.is_none());
        assert!(err.suggestion.is_none());
    }

    #[test]
    fn test_validation_error_with_location() {
        let err = ValidationError::new("syntax error".to_string())
            .with_location("line 42".to_string());
        assert_eq!(err.location, Some("line 42".to_string()));
    }

    #[test]
    fn test_validation_error_with_suggestion() {
        let err = ValidationError::new("syntax error".to_string())
            .with_suggestion("add semicolon".to_string());
        assert_eq!(err.suggestion, Some("add semicolon".to_string()));
    }

    #[test]
    fn test_validation_error_display() {
        let err = ValidationError::new("syntax error".to_string())
            .with_location("line 42".to_string())
            .with_suggestion("add semicolon".to_string());
        assert_eq!(
            err.to_string(),
            "syntax error at line 42 (suggestion: add semicolon)"
        );
    }

    #[test]
    fn test_validation_error_to_llm_error() {
        let val_err = ValidationError::new("syntax error".to_string());
        let llm_err: LLMError = val_err.into();
        match llm_err {
            LLMError::ValidationFailed(_) => (),
            _ => panic!("Expected ValidationFailed"),
        }
    }
}
