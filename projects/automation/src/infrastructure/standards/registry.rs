use super::configuration::StandardDefinition;
use super::errors::{StandardsEnforcementError, StandardsEnforcementResult};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Trait for managing standards lifecycle
pub trait StandardsRegistry: Send + Sync {
    /// Load standards from configuration
    fn load_standards(
        &mut self,
        standards: Vec<StandardDefinition>,
    ) -> StandardsEnforcementResult<()>;

    /// Get a standard by ID
    fn get_standard(&self, id: &str) -> StandardsEnforcementResult<StandardDefinition>;

    /// Get all standards
    fn get_all_standards(&self) -> StandardsEnforcementResult<Vec<StandardDefinition>>;

    /// Get standards for a specific language
    fn get_standards_for_language(
        &self,
        language: &str,
    ) -> StandardsEnforcementResult<Vec<StandardDefinition>>;

    /// Check if a standard is enabled
    fn is_enabled(&self, standard_id: &str) -> StandardsEnforcementResult<bool>;

    /// Enable a standard
    fn enable_standard(&mut self, standard_id: &str) -> StandardsEnforcementResult<()>;

    /// Disable a standard
    fn disable_standard(&mut self, standard_id: &str) -> StandardsEnforcementResult<()>;

    /// Get enabled standards
    fn get_enabled_standards(&self) -> StandardsEnforcementResult<Vec<StandardDefinition>>;

    /// Clear all standards
    fn clear(&mut self) -> StandardsEnforcementResult<()>;
}

/// In-memory implementation of StandardsRegistry
pub struct InMemoryStandardsRegistry {
    standards: Arc<RwLock<HashMap<String, StandardDefinition>>>,
    enabled: Arc<RwLock<HashMap<String, bool>>>,
}

impl InMemoryStandardsRegistry {
    /// Create a new in-memory registry
    pub fn new() -> Self {
        Self {
            standards: Arc::new(RwLock::new(HashMap::new())),
            enabled: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create a new registry with initial standards
    pub fn with_standards(standards: &[StandardDefinition]) -> StandardsEnforcementResult<Self> {
        let registry = Self::new();
        let mut registry_mut = registry.clone();
        registry_mut.load_standards(standards.to_vec())?;
        Ok(registry)
    }

    /// Get the number of standards in the registry
    pub fn count(&self) -> StandardsEnforcementResult<usize> {
        let standards = self.standards.read().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e))
        })?;
        Ok(standards.len())
    }

    /// Check if registry is empty
    pub fn is_empty(&self) -> StandardsEnforcementResult<bool> {
        let standards = self.standards.read().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e))
        })?;
        Ok(standards.is_empty())
    }
}

impl Clone for InMemoryStandardsRegistry {
    fn clone(&self) -> Self {
        Self {
            standards: Arc::clone(&self.standards),
            enabled: Arc::clone(&self.enabled),
        }
    }
}

impl Default for InMemoryStandardsRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl StandardsRegistry for InMemoryStandardsRegistry {
    fn load_standards(
        &mut self,
        standards: Vec<StandardDefinition>,
    ) -> StandardsEnforcementResult<()> {
        let mut standards_map = self.standards.write().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Failed to write standards: {}", e))
        })?;

        let mut enabled_map = self.enabled.write().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!(
                "Failed to write enabled map: {}",
                e
            ))
        })?;

        for standard in standards {
            let id = standard.id.clone();
            standards_map.insert(id.clone(), standard);
            // New standards are enabled by default
            enabled_map.insert(id, true);
        }

        Ok(())
    }

    fn get_standard(&self, id: &str) -> StandardsEnforcementResult<StandardDefinition> {
        let standards = self.standards.read().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e))
        })?;

        standards.get(id).cloned().ok_or_else(|| {
            StandardsEnforcementError::StandardNotFound(format!("Standard '{}' not found", id))
        })
    }

    fn get_all_standards(&self) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
        let standards = self.standards.read().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e))
        })?;

        Ok(standards.values().cloned().collect())
    }

    fn get_standards_for_language(
        &self,
        language: &str,
    ) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
        let standards = self.standards.read().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e))
        })?;

        let language_lower = language.to_lowercase();
        Ok(standards
            .values()
            .filter(|s| {
                s.tags
                    .iter()
                    .any(|tag| tag.to_lowercase() == language_lower)
            })
            .cloned()
            .collect())
    }

    fn is_enabled(&self, standard_id: &str) -> StandardsEnforcementResult<bool> {
        let enabled = self.enabled.read().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Failed to read enabled map: {}", e))
        })?;

        Ok(enabled.get(standard_id).copied().unwrap_or(false))
    }

    fn enable_standard(&mut self, standard_id: &str) -> StandardsEnforcementResult<()> {
        // Verify standard exists
        let standards = self.standards.read().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e))
        })?;

        if !standards.contains_key(standard_id) {
            return Err(StandardsEnforcementError::StandardNotFound(format!(
                "Standard '{}' not found",
                standard_id
            )));
        }

        drop(standards);

        let mut enabled = self.enabled.write().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!(
                "Failed to write enabled map: {}",
                e
            ))
        })?;

        enabled.insert(standard_id.to_string(), true);
        Ok(())
    }

    fn disable_standard(&mut self, standard_id: &str) -> StandardsEnforcementResult<()> {
        // Verify standard exists
        let standards = self.standards.read().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e))
        })?;

        if !standards.contains_key(standard_id) {
            return Err(StandardsEnforcementError::StandardNotFound(format!(
                "Standard '{}' not found",
                standard_id
            )));
        }

        drop(standards);

        let mut enabled = self.enabled.write().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!(
                "Failed to write enabled map: {}",
                e
            ))
        })?;

        enabled.insert(standard_id.to_string(), false);
        Ok(())
    }

    fn get_enabled_standards(&self) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
        let standards = self.standards.read().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e))
        })?;

        let enabled = self.enabled.read().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Failed to read enabled map: {}", e))
        })?;

        Ok(standards
            .values()
            .filter(|s| enabled.get(&s.id).copied().unwrap_or(false))
            .cloned()
            .collect())
    }

    fn clear(&mut self) -> StandardsEnforcementResult<()> {
        let mut standards = self.standards.write().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!("Failed to write standards: {}", e))
        })?;

        let mut enabled = self.enabled.write().map_err(|e| {
            StandardsEnforcementError::ValidationError(format!(
                "Failed to write enabled map: {}",
                e
            ))
        })?;

        standards.clear();
        enabled.clear();
        Ok(())
    }
}
