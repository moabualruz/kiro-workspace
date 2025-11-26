//! Template repository trait definition
//!
//! Defines the contract for template data access operations.

use crate::domain::entities::Template;
use super::error::RepositoryError;

/// Repository trait for Template entities
///
/// Defines the contract for data access operations on Template entities.
/// Implementations are provided by the infrastructure layer.
///
/// # Examples
///
/// ```ignore
/// use workspace_tools::domain::repositories::TemplateRepository;
/// use std::sync::Arc;
///
/// let repo: Arc<dyn TemplateRepository> = ...;
/// let template = repo.find_by_id("tmpl-1")?;
/// ```
pub trait TemplateRepository: Send + Sync {
    /// Find a template by ID
    ///
    /// # Errors
    ///
    /// Returns `RepositoryError::NotFound` if the template doesn't exist.
    fn find_by_id(&self, id: &str) -> Result<Template, RepositoryError>;

    /// Save a template (create or update)
    ///
    /// # Errors
    ///
    /// Returns `RepositoryError::InvalidEntity` if the template is invalid.
    /// Returns `RepositoryError::DatabaseError` if the save operation fails.
    fn save(&self, template: &Template) -> Result<(), RepositoryError>;

    /// Delete a template by ID
    ///
    /// # Errors
    ///
    /// Returns `RepositoryError::NotFound` if the template doesn't exist.
    /// Returns `RepositoryError::DatabaseError` if the delete operation fails.
    fn delete(&self, id: &str) -> Result<(), RepositoryError>;

    /// List all templates in a project
    ///
    /// # Errors
    ///
    /// Returns `RepositoryError::DatabaseError` if the list operation fails.
    fn list_by_project(&self, project_id: &str) -> Result<Vec<Template>, RepositoryError>;

    /// Check if a template exists
    fn exists(&self, id: &str) -> Result<bool, RepositoryError>;
}
