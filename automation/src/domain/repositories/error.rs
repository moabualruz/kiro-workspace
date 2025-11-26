//! Repository error types
//!
//! Defines error types for repository operations.

use std::fmt;

/// Repository error type
#[derive(Debug, Clone)]
pub enum RepositoryError {
    /// Entity not found
    NotFound(String),
    /// Entity already exists
    AlreadyExists(String),
    /// Invalid entity
    InvalidEntity(String),
    /// Database error
    DatabaseError(String),
    /// Serialization error
    SerializationError(String),
    /// Other error
    Other(String),
}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RepositoryError::NotFound(msg) => write!(f, "Not found: {}", msg),
            RepositoryError::AlreadyExists(msg) => write!(f, "Already exists: {}", msg),
            RepositoryError::InvalidEntity(msg) => write!(f, "Invalid entity: {}", msg),
            RepositoryError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
            RepositoryError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            RepositoryError::Other(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl std::error::Error for RepositoryError {}
