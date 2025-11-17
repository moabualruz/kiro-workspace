//! Generation error types

use thiserror::Error;

/// Result type for generation operations
pub type GenerationResult<T> = Result<T, GenerationError>;

/// Generation error types
#[derive(Error, Debug)]
pub enum GenerationError {
    #[error("Template not found: {0}")]
    TemplateNotFound(String),

    #[error("Template error: {0}")]
    Template(String),

    #[error("Generation failed: {0}")]
    Failed(String),

    #[error("Validation failed: {0}")]
    ValidationFailed(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl GenerationError {
    /// Create a template not found error
    pub fn template_not_found(msg: impl Into<String>) -> Self {
        GenerationError::TemplateNotFound(msg.into())
    }

    /// Create a template error
    pub fn template(msg: impl Into<String>) -> Self {
        GenerationError::Template(msg.into())
    }

    /// Create a generation failed error
    pub fn failed(msg: impl Into<String>) -> Self {
        GenerationError::Failed(msg.into())
    }

    /// Create a validation failed error
    pub fn validation_failed(msg: impl Into<String>) -> Self {
        GenerationError::ValidationFailed(msg.into())
    }

    /// Create an internal error
    pub fn internal(msg: impl Into<String>) -> Self {
        GenerationError::Internal(msg.into())
    }
}
