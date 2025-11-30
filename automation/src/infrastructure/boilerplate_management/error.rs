//! Error types for boilerplate management

use std::fmt;

/// Result type for boilerplate operations
pub type BoilerplateResult<T> = Result<T, BoilerplateError>;

/// Errors that can occur during boilerplate operations
#[derive(Debug, Clone)]
pub enum BoilerplateError {
    /// Boilerplate not found
    NotFound(String),
    /// Invalid boilerplate configuration
    InvalidConfiguration(String),
    /// Feature compatibility error
    FeatureCompatibility(String),
    /// Project generation failed
    GenerationFailed(String),
    /// Standards violation
    StandardsViolation(String),
    /// Storage error
    StorageError(String),
    /// Serialization error
    SerializationError(String),
    /// Document integration error
    DocumentIntegration(String),
    /// Architectural pattern not found
    PatternNotFound(String),
}

impl fmt::Display for BoilerplateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BoilerplateError::NotFound(msg) => write!(f, "Boilerplate not found: {}", msg),
            BoilerplateError::InvalidConfiguration(msg) => {
                write!(f, "Invalid configuration: {}", msg)
            },
            BoilerplateError::FeatureCompatibility(msg) => {
                write!(f, "Feature compatibility error: {}", msg)
            },
            BoilerplateError::GenerationFailed(msg) => write!(f, "Generation failed: {}", msg),
            BoilerplateError::StandardsViolation(msg) => write!(f, "Standards violation: {}", msg),
            BoilerplateError::StorageError(msg) => write!(f, "Storage error: {}", msg),
            BoilerplateError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            BoilerplateError::DocumentIntegration(msg) => {
                write!(f, "Document integration error: {}", msg)
            },
            BoilerplateError::PatternNotFound(msg) => {
                write!(f, "Architectural pattern not found: {}", msg)
            },
        }
    }
}

impl std::error::Error for BoilerplateError {}
