//! In-memory implementation of TemplateRepository
//!
//! This is a reference implementation demonstrating the repository pattern.
//! In production, this would be replaced with a database-backed implementation.

use crate::domain::entities::{entity::AggregateRoot, Template};
use crate::domain::repositories::{RepositoryError, TemplateRepository};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// In-memory implementation of TemplateRepository
///
/// This implementation stores templates in memory using a HashMap.
/// It's suitable for testing and demonstration purposes.
///
/// # Examples
///
/// ```ignore
/// use workspace_tools::infrastructure::repositories::TemplateRepositoryImpl;
/// use workspace_tools::domain::repositories::TemplateRepository;
///
/// let repo = TemplateRepositoryImpl::new();
/// let template = Template::new("tmpl-1", "proj-1", "My Template")?;
/// repo.save(&template)?;
/// let found = repo.find_by_id("tmpl-1")?;
/// ```
pub struct TemplateRepositoryImpl {
    store: Arc<RwLock<HashMap<String, Template>>>,
}

impl TemplateRepositoryImpl {
    /// Create a new in-memory template repository
    pub fn new() -> Self {
        Self {
            store: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for TemplateRepositoryImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl TemplateRepository for TemplateRepositoryImpl {
    fn find_by_id(&self, id: &str) -> Result<Template, RepositoryError> {
        let store = self
            .store
            .read()
            .map_err(|e| RepositoryError::DatabaseError(format!("Lock error: {}", e)))?;

        store
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(format!("Template not found: {}", id)))
    }

    fn save(&self, template: &Template) -> Result<(), RepositoryError> {
        let mut store = self
            .store
            .write()
            .map_err(|e| RepositoryError::DatabaseError(format!("Lock error: {}", e)))?;

        store.insert(template.id().to_string(), template.clone());
        Ok(())
    }

    fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut store = self
            .store
            .write()
            .map_err(|e| RepositoryError::DatabaseError(format!("Lock error: {}", e)))?;

        store
            .remove(id)
            .ok_or_else(|| RepositoryError::NotFound(format!("Template not found: {}", id)))?;
        Ok(())
    }

    fn list_by_project(&self, project_id: &str) -> Result<Vec<Template>, RepositoryError> {
        let store = self
            .store
            .read()
            .map_err(|e| RepositoryError::DatabaseError(format!("Lock error: {}", e)))?;

        // Pre-allocate Vec with estimated capacity to reduce allocations
        let mut result = Vec::new();
        for template in store.values() {
            if template.project_id() == project_id {
                result.push(template.clone());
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
        let repo = TemplateRepositoryImpl::new();
        let template = Template::new(
            "tmpl-1".to_string(),
            "proj-1".to_string(),
            "Test Template".to_string(),
        )?;

        repo.save(&template)?;
        let found = repo.find_by_id("tmpl-1")?;

        assert_eq!(found.id(), template.id());
        Ok(())
    }

    #[test]
    fn test_find_not_found() {
        let repo = TemplateRepositoryImpl::new();
        let result = repo.find_by_id("nonexistent");

        assert!(result.is_err());
    }

    #[test]
    fn test_delete() -> Result<(), Box<dyn std::error::Error>> {
        let repo = TemplateRepositoryImpl::new();
        let template = Template::new(
            "tmpl-1".to_string(),
            "proj-1".to_string(),
            "Test Template".to_string(),
        )?;

        repo.save(&template)?;
        repo.delete("tmpl-1")?;

        let result = repo.find_by_id("tmpl-1");
        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn test_list_by_project() -> Result<(), Box<dyn std::error::Error>> {
        let repo = TemplateRepositoryImpl::new();
        let tmpl1 = Template::new(
            "tmpl-1".to_string(),
            "proj-1".to_string(),
            "Template 1".to_string(),
        )?;
        let tmpl2 = Template::new(
            "tmpl-2".to_string(),
            "proj-1".to_string(),
            "Template 2".to_string(),
        )?;
        let tmpl3 = Template::new(
            "tmpl-3".to_string(),
            "proj-2".to_string(),
            "Template 3".to_string(),
        )?;

        repo.save(&tmpl1)?;
        repo.save(&tmpl2)?;
        repo.save(&tmpl3)?;

        let list = repo.list_by_project("proj-1")?;
        assert_eq!(list.len(), 2);
        Ok(())
    }

    #[test]
    fn test_exists() -> Result<(), Box<dyn std::error::Error>> {
        let repo = TemplateRepositoryImpl::new();
        let template = Template::new(
            "tmpl-1".to_string(),
            "proj-1".to_string(),
            "Test Template".to_string(),
        )?;

        repo.save(&template)?;

        assert!(repo.exists("tmpl-1")?);
        assert!(!repo.exists("nonexistent")?);
        Ok(())
    }
}
