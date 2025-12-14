//! In-memory implementation of ProjectRepository
//!
//! This is a reference implementation demonstrating the repository pattern.
//! In production, this would be replaced with a database-backed implementation.

use crate::domain::entities::{entity::AggregateRoot, Project};
use crate::domain::repositories::{ProjectRepository, RepositoryError};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// In-memory implementation of ProjectRepository
///
/// This implementation stores projects in memory using a HashMap.
/// It's suitable for testing and demonstration purposes.
///
/// # Examples
///
/// ```ignore
/// use workspace_tools::infrastructure::repositories::ProjectRepositoryImpl;
/// use workspace_tools::domain::repositories::ProjectRepository;
///
/// let repo = ProjectRepositoryImpl::new();
/// let project = Project::new("proj-1", "ws-1", "My Project")?;
/// repo.save(&project)?;
/// let found = repo.find_by_id("proj-1")?;
/// ```
pub struct ProjectRepositoryImpl {
    store: Arc<RwLock<HashMap<String, Project>>>,
}

impl ProjectRepositoryImpl {
    /// Create a new in-memory project repository
    pub fn new() -> Self {
        Self {
            store: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for ProjectRepositoryImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl ProjectRepository for ProjectRepositoryImpl {
    fn find_by_id(&self, id: &str) -> Result<Project, RepositoryError> {
        let store = self
            .store
            .read()
            .map_err(|e| RepositoryError::DatabaseError(format!("Lock error: {}", e)))?;

        store
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(format!("Project not found: {}", id)))
    }

    fn save(&self, project: &Project) -> Result<(), RepositoryError> {
        let mut store = self
            .store
            .write()
            .map_err(|e| RepositoryError::DatabaseError(format!("Lock error: {}", e)))?;

        store.insert(project.id().to_string(), project.clone());
        Ok(())
    }

    fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut store = self
            .store
            .write()
            .map_err(|e| RepositoryError::DatabaseError(format!("Lock error: {}", e)))?;

        store
            .remove(id)
            .ok_or_else(|| RepositoryError::NotFound(format!("Project not found: {}", id)))?;
        Ok(())
    }

    fn list_by_workspace(&self, workspace_id: &str) -> Result<Vec<Project>, RepositoryError> {
        let store = self
            .store
            .read()
            .map_err(|e| RepositoryError::DatabaseError(format!("Lock error: {}", e)))?;

        // Pre-allocate Vec with estimated capacity to reduce allocations
        let mut result = Vec::new();
        for project in store.values() {
            if project.workspace_id() == workspace_id {
                result.push(project.clone());
            }
        }
        Ok(result)
    }

    fn exists(&self, id: &str) -> Result<bool, RepositoryError> {
        let store = self
            .store
            .read()
            .map_err(|e| RepositoryError::DatabaseError(format!("Lock error: {}", e)))?;

        Ok(store.contains_key(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_save_and_find() -> Result<(), Box<dyn std::error::Error>> {
        let repo = ProjectRepositoryImpl::new();
        let project = Project::new(
            "proj-1".to_string(),
            "ws-1".to_string(),
            "Test Project".to_string(),
        )?;

        repo.save(&project)?;
        let found = repo.find_by_id("proj-1")?;

        assert_eq!(found.id(), project.id());
        Ok(())
    }

    #[test]
    fn test_find_not_found() {
        let repo = ProjectRepositoryImpl::new();
        let result = repo.find_by_id("nonexistent");

        assert!(result.is_err());
    }

    #[test]
    fn test_delete() -> Result<(), Box<dyn std::error::Error>> {
        let repo = ProjectRepositoryImpl::new();
        let project = Project::new(
            "proj-1".to_string(),
            "ws-1".to_string(),
            "Test Project".to_string(),
        )?;

        repo.save(&project)?;
        repo.delete("proj-1")?;

        let result = repo.find_by_id("proj-1");
        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn test_list_by_workspace() -> Result<(), Box<dyn std::error::Error>> {
        let repo = ProjectRepositoryImpl::new();
        let proj1 = Project::new(
            "proj-1".to_string(),
            "ws-1".to_string(),
            "Project 1".to_string(),
        )?;
        let proj2 = Project::new(
            "proj-2".to_string(),
            "ws-1".to_string(),
            "Project 2".to_string(),
        )?;
        let proj3 = Project::new(
            "proj-3".to_string(),
            "ws-2".to_string(),
            "Project 3".to_string(),
        )?;

        repo.save(&proj1)?;
        repo.save(&proj2)?;
        repo.save(&proj3)?;

        let list = repo.list_by_workspace("ws-1")?;
        assert_eq!(list.len(), 2);
        Ok(())
    }

    #[test]
    fn test_exists() -> Result<(), Box<dyn std::error::Error>> {
        let repo = ProjectRepositoryImpl::new();
        let project = Project::new(
            "proj-1".to_string(),
            "ws-1".to_string(),
            "Test Project".to_string(),
        )?;

        repo.save(&project)?;

        assert!(repo.exists("proj-1")?);
        assert!(!repo.exists("nonexistent")?);
        Ok(())
    }
}
