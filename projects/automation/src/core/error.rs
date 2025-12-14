//! Core error types for AutoHelper
//!
//! Defines error types for core abstractions and operations.

use thiserror::Error;

/// Result type for core operations
pub type CoreResult<T> = Result<T, CoreError>;

/// Core error types
#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Workspace error: {0}")]
    Workspace(String),

    #[error("Project error: {0}")]
    Project(String),

    #[error("Entity error: {0}")]
    Entity(String),

    #[error("Invalid workspace identity: {0}")]
    InvalidIdentity(String),

    #[error("Invalid project metadata: {0}")]
    InvalidMetadata(String),

    #[error("Invalid entity definition: {0}")]
    InvalidEntity(String),

    #[error("Namespace collision: {0}")]
    NamespaceCollision(String),

    #[error("Invalid namespace: {0}")]
    InvalidNamespace(String),

    #[error("Namespace not found: {0}")]
    NamespaceNotFound(String),

    #[error("Namespace error: {0}")]
    Namespace(String),

    #[error("Invalid index: {0}")]
    InvalidIndex(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Storage error: {0}")]
    Storage(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Project not found: {0}")]
    ProjectNotFound(String),

    #[error("Validation failed: {0}")]
    ValidationFailed(String),

    #[error("Not found: {0}")]
    NotFound(String),
}

impl CoreError {
    /// Create a workspace error
    pub fn workspace(msg: impl Into<String>) -> Self {
        CoreError::Workspace(msg.into())
    }

    /// Create a project error
    pub fn project(msg: impl Into<String>) -> Self {
        CoreError::Project(msg.into())
    }

    /// Create an entity error
    pub fn entity(msg: impl Into<String>) -> Self {
        CoreError::Entity(msg.into())
    }

    /// Create a namespace error
    pub fn namespace(msg: impl Into<String>) -> Self {
        CoreError::Namespace(msg.into())
    }

    /// Create a serialization error
    pub fn serialization(msg: impl Into<String>) -> Self {
        CoreError::Serialization(msg.into())
    }

    /// Create an internal error
    pub fn internal(msg: impl Into<String>) -> Self {
        CoreError::Internal(msg.into())
    }
}

impl From<crate::infrastructure::storage::StorageError> for CoreError {
    fn from(err: crate::infrastructure::storage::StorageError) -> Self {
        CoreError::Storage(err.to_string())
    }
}
