//! Workspace repository trait definition
//!
//! Defines the contract for workspace data access operations.

use crate::domain::entities::Workspace;
use super::error::RepositoryError;

/// Repository trait for Workspace entities
///
/// Defines the contract for data access operations on Workspace entities.
/// Implementations are provided by the infrastructure layer.
///
/// # Examples
///
/// ```ignore
/// use workspace_tools::domain::repositories::WorkspaceRepository;
/// use std::sync::Arc;
///
/// let repo: Arc<dyn WorkspaceRepository> = ...;
/// let workspace = repo.find_by_id("ws-1")?;
/// ```
pub trait WorkspaceRepository: Send + Sync {
    /// Find a workspace by ID
    ///
    /// # Errors
    ///
    /// Returns `RepositoryError::NotFound` if the workspace doesn't exist.
    fn find_by_id(&self, id: &str) -> Result<Workspace, RepositoryError>;

    /// Save a workspace (create or update)
    ///
    /// # Errors
    ///
    /// Returns `RepositoryError::InvalidEntity` if the workspace is invalid.
    /// Returns `RepositoryError::DatabaseError` if the save operation fails.
    fn save(&self, workspace: &Workspace) -> Result<(), RepositoryError>;

    /// Delete a workspace by ID
    ///
    /// # Errors
    ///
    /// Returns `RepositoryError::NotFound` if the workspace doesn't exist.
    /// Returns `RepositoryError::DatabaseError` if the delete operation fails.
    fn delete(&self, id: &str) -> Result<(), RepositoryError>;

    /// List all workspaces
    ///
    /// # Errors
    ///
    /// Returns `RepositoryError::DatabaseError` if the list operation fails.
    fn list(&self) -> Result<Vec<Workspace>, RepositoryError>;

    /// Check if a workspace exists
    fn exists(&self, id: &str) -> Result<bool, RepositoryError>;
}
