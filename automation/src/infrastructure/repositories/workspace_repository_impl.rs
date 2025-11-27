//! In-memory implementation of WorkspaceRepository
//!
//! This is a reference implementation demonstrating the repository pattern.
//! In production, this would be replaced with a database-backed implementation.

use crate::domain::entities::{entity::AggregateRoot, Workspace};
use crate::domain::repositories::{RepositoryError, WorkspaceRepository};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// In-memory implementation of WorkspaceRepository
///
/// This implementation stores workspaces in memory using a HashMap.
/// It's suitable for testing and demonstration purposes.
///
/// # Examples
///
/// ```ignore
/// use workspace_tools::infrastructure::repositories::WorkspaceRepositoryImpl;
/// use workspace_tools::domain::repositories::WorkspaceRepository;
///
/// let repo = WorkspaceRepositoryImpl::new();
/// let workspace = Workspace::new("ws-1", "My Workspace")?;
/// repo.save(&workspace)?;
/// let found = repo.find_by_id("ws-1")?;
/// ```
pub struct WorkspaceRepositoryImpl {
    store: Arc<RwLock<HashMap<String, Workspace>>>,
}

impl WorkspaceRepositoryImpl {
    /// Create a new in-memory workspace repository
    pub fn new() -> Self {
        Self {
            store: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for WorkspaceRepositoryImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkspaceRepository for WorkspaceRepositoryImpl {
    fn find_by_id(&self, id: &str) -> Result<Workspace, RepositoryError> {
        let store = self
            .store
            .read()
            .map_err(|e| RepositoryError::DatabaseError(format!("Lock error: {}", e)))?;

        store
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(format!("Workspace not found: {}", id)))
    }

    fn save(&self, workspace: &Workspace) -> Result<(), RepositoryError> {
        let mut store = self
            .store
            .write()
            .map_err(|e| RepositoryError::DatabaseError(format!("Lock error: {}", e)))?;

        store.insert(workspace.id().to_string(), workspace.clone());
        Ok(())
    }

    fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut store = self
            .store
            .write()
            .map_err(|e| RepositoryError::DatabaseError(format!("Lock error: {}", e)))?;

        store
            .remove(id)
            .ok_or_else(|| RepositoryError::NotFound(format!("Workspace not found: {}", id)))?;
        Ok(())
    }

    fn list(&self) -> Result<Vec<Workspace>, RepositoryError> {
        let store = self
            .store
            .read()
            .map_err(|e| RepositoryError::DatabaseError(format!("Lock error: {}", e)))?;

        // Pre-allocate Vec with exact capacity to reduce allocations
        let mut result = Vec::with_capacity(store.len());
        for workspace in store.values() {
            result.push(workspace.clone());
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
        let repo = WorkspaceRepositoryImpl::new();
        let workspace = Workspace::new("ws-1".to_string(), "Test Workspace".to_string())?;

        repo.save(&workspace)?;
        let found = repo.find_by_id("ws-1")?;

        assert_eq!(found.id(), workspace.id());
        Ok(())
    }

    #[test]
    fn test_find_not_found() {
        let repo = WorkspaceRepositoryImpl::new();
        let result = repo.find_by_id("nonexistent");

        assert!(result.is_err());
    }

    #[test]
    fn test_delete() -> Result<(), Box<dyn std::error::Error>> {
        let repo = WorkspaceRepositoryImpl::new();
        let workspace = Workspace::new("ws-1".to_string(), "Test Workspace".to_string())?;

        repo.save(&workspace)?;
        repo.delete("ws-1")?;

        let result = repo.find_by_id("ws-1");
        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn test_list() -> Result<(), Box<dyn std::error::Error>> {
        let repo = WorkspaceRepositoryImpl::new();
        let ws1 = Workspace::new("ws-1".to_string(), "Workspace 1".to_string())?;
        let ws2 = Workspace::new("ws-2".to_string(), "Workspace 2".to_string())?;

        repo.save(&ws1)?;
        repo.save(&ws2)?;

        let list = repo.list()?;
        assert_eq!(list.len(), 2);
        Ok(())
    }

    #[test]
    fn test_exists() -> Result<(), Box<dyn std::error::Error>> {
        let repo = WorkspaceRepositoryImpl::new();
        let workspace = Workspace::new("ws-1".to_string(), "Test Workspace".to_string())?;

        repo.save(&workspace)?;

        assert!(repo.exists("ws-1")?);
        assert!(!repo.exists("nonexistent")?);
        Ok(())
    }
}
