//! Boilerplate registry management

use crate::infrastructure::boilerplate_management::{
    BoilerplateError, BoilerplateMetadata, BoilerplateResult,
};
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
