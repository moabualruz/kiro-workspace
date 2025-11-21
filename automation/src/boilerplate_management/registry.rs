//! Boilerplate registry management

use crate::boilerplate_management::{BoilerplateError, BoilerplateMetadata, BoilerplateResult};
use std::collections::HashMap;

/// Registry for managing enterprise boilerplates
pub struct BoilerplateRegistry {
    /// Map of boilerplate ID to metadata
    boilerplates: HashMap<String, BoilerplateMetadata>,
}

impl BoilerplateRegistry {
    /// Create a new boilerplate registry
    pub fn new() -> Self {
        Self {
            boilerplates: HashMap::new(),
        }
    }

    /// Register a new boilerplate
    pub fn register(&mut self, metadata: BoilerplateMetadata) -> BoilerplateResult<()> {
        if metadata.id.is_empty() {
            return Err(BoilerplateError::InvalidConfiguration(
                "Boilerplate ID cannot be empty".to_string(),
            ));
        }

        self.boilerplates.insert(metadata.id.clone(), metadata);
        Ok(())
    }

    /// Get boilerplate metadata by ID
    pub fn get(&self, id: &str) -> BoilerplateResult<BoilerplateMetadata> {
        self.boilerplates
            .get(id)
            .cloned()
            .ok_or_else(|| BoilerplateError::NotFound(format!("Boilerplate '{}' not found", id)))
    }

    /// List all available boilerplates
    pub fn list(&self) -> Vec<BoilerplateMetadata> {
        self.boilerplates.values().cloned().collect()
    }

    /// Check if boilerplate exists
    pub fn exists(&self, id: &str) -> bool {
        self.boilerplates.contains_key(id)
    }

    /// Remove a boilerplate
    pub fn remove(&mut self, id: &str) -> BoilerplateResult<()> {
        self.boilerplates
            .remove(id)
            .ok_or_else(|| BoilerplateError::NotFound(format!("Boilerplate '{}' not found", id)))?;
        Ok(())
    }

    /// Get boilerplates by technology stack
    pub fn get_by_technology(&self, language: &str, framework: &str) -> Vec<BoilerplateMetadata> {
        self.boilerplates
            .values()
            .filter(|b| {
                b.technology_stack.language == language && b.technology_stack.framework == framework
            })
            .cloned()
            .collect()
    }
}

impl Default for BoilerplateRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_boilerplate() {
        let mut registry = BoilerplateRegistry::new();
        let metadata = create_test_boilerplate();

        assert!(registry.register(metadata.clone()).is_ok());
        assert!(registry.exists(&metadata.id));
    }

    #[test]
    fn test_get_boilerplate() {
        let mut registry = BoilerplateRegistry::new();
        let metadata = create_test_boilerplate();
        let id = metadata.id.clone();

        registry.register(metadata.clone()).unwrap();
        let retrieved = registry.get(&id).unwrap();

        assert_eq!(retrieved.id, metadata.id);
        assert_eq!(retrieved.name, metadata.name);
    }

    #[test]
    fn test_list_boilerplates() {
        let mut registry = BoilerplateRegistry::new();
        let metadata1 = create_test_boilerplate();
        let mut metadata2 = create_test_boilerplate();
        metadata2.id = "boilerplate-2".to_string();

        registry.register(metadata1).unwrap();
        registry.register(metadata2).unwrap();

        let list = registry.list();
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn test_remove_boilerplate() {
        let mut registry = BoilerplateRegistry::new();
        let metadata = create_test_boilerplate();
        let id = metadata.id.clone();

        registry.register(metadata).unwrap();
        assert!(registry.exists(&id));

        registry.remove(&id).unwrap();
        assert!(!registry.exists(&id));
    }

    fn create_test_boilerplate() -> BoilerplateMetadata {
        BoilerplateMetadata {
            id: "test-boilerplate".to_string(),
            name: "Test Boilerplate".to_string(),
            description: "A test boilerplate".to_string(),
            version: "1.0.0".to_string(),
            technology_stack: crate::boilerplate_management::TechnologyStack {
                language: "Rust".to_string(),
                framework: "Axum".to_string(),
                runtime: "Tokio".to_string(),
                package_manager: "Cargo".to_string(),
            },
            included_features: vec!["security".to_string(), "logging".to_string()],
            enterprise_features: vec![],
            documentation_url: "https://example.com/docs".to_string(),
            path: "/path/to/boilerplate".to_string(),
        }
    }
}
