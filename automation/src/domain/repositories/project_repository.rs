//! Project repository trait definition
//!
//! Defines the contract for project data access operations.

use crate::domain::entities::Project;
use super::error::RepositoryError;

/// Repository trait for Project entities
///
/// Defines the contract for data access operations on Project entities.
/// Implementations are provided by the infrastructure layer.
///
/// # Examples
///
/// ```ignore
/// use workspace_tools::domain::repositories::ProjectRepository;
/// use std::sync::Arc;
///
/// let repo: Arc<dyn ProjectRepository> = ...;
/// let project = repo.find_by_id("proj-1")?;
/// ```
pub trait ProjectRepository: Send + Sync {
    /// Find a project by ID
    ///
    /// # Errors
    ///
    /// Returns `RepositoryError::NotFound` if the project doesn't exist.
    fn find_by_id(&self, id: &str) -> Result<Project, RepositoryError>;

    /// Save a project (create or update)
    ///
    /// # Errors
    ///
    /// Returns `RepositoryError::InvalidEntity` if the project is invalid.
    /// Returns `RepositoryError::DatabaseError` if the save operation fails.
    fn save(&self, project: &Project) -> Result<(), RepositoryError>;

    /// Delete a project by ID
    ///
    /// # Errors
    ///
    /// Returns `RepositoryError::NotFound` if the project doesn't exist.
    /// Returns `RepositoryError::DatabaseError` if the delete operation fails.
    fn delete(&self, id: &str) -> Result<(), RepositoryError>;

    /// List all projects in a workspace
    ///
    /// # Errors
    ///
    /// Returns `RepositoryError::DatabaseError` if the list operation fails.
    fn list_by_workspace(&self, workspace_id: &str) -> Result<Vec<Project>, RepositoryError>;

    /// Check if a project exists
    fn exists(&self, id: &str) -> Result<bool, RepositoryError>;
}
