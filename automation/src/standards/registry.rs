use super::configuration::StandardDefinition;
use super::errors::{StandardsEnforcementError, StandardsEnforcementResult};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Trait for managing standards lifecycle
pub trait StandardsRegistry: Send + Sync {
    /// Load standards from configuration
    fn load_standards(&mut self, standards: Vec<StandardDefinition>) -> StandardsEnforcementResult<()>;

    /// Get a standard by ID
    fn get_standard(&self, id: &str) -> StandardsEnforcementResult<StandardDefinition>;

    /// Get all standards
    fn get_all_standards(&self) -> StandardsEnforcementResult<Vec<StandardDefinition>>;

    /// Get standards for a specific language
    fn get_standards_for_language(&self, language: &str) -> StandardsEnforcementResult<Vec<StandardDefinition>>;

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
    pub fn with_standards(standards: Vec<StandardDefinition>) -> StandardsEnforcementResult<Self> {
        let registry = Self::new();
        let mut registry_mut = registry.clone();
        registry_mut.load_standards(standards)?;
        Ok(registry)
    }

    /// Get the number of standards in the registry
    pub fn count(&self) -> StandardsEnforcementResult<usize> {
        let standards = self
            .standards
            .read()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e)))?;
        Ok(standards.len())
    }

    /// Check if registry is empty
    pub fn is_empty(&self) -> StandardsEnforcementResult<bool> {
        let standards = self
            .standards
            .read()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e)))?;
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
    fn load_standards(&mut self, standards: Vec<StandardDefinition>) -> StandardsEnforcementResult<()> {
        let mut standards_map = self
            .standards
            .write()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to write standards: {}", e)))?;

        let mut enabled_map = self
            .enabled
            .write()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to write enabled map: {}", e)))?;

        for standard in standards {
            let id = standard.id.clone();
            standards_map.insert(id.clone(), standard);
            // New standards are enabled by default
            enabled_map.insert(id, true);
        }

        Ok(())
    }

    fn get_standard(&self, id: &str) -> StandardsEnforcementResult<StandardDefinition> {
        let standards = self
            .standards
            .read()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e)))?;

        standards
            .get(id)
            .cloned()
            .ok_or_else(|| StandardsEnforcementError::StandardNotFound(format!("Standard '{}' not found", id)))
    }

    fn get_all_standards(&self) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
        let standards = self
            .standards
            .read()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e)))?;

        Ok(standards.values().cloned().collect())
    }

    fn get_standards_for_language(&self, language: &str) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
        let standards = self
            .standards
            .read()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e)))?;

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
        let enabled = self
            .enabled
            .read()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to read enabled map: {}", e)))?;

        Ok(enabled.get(standard_id).copied().unwrap_or(false))
    }

    fn enable_standard(&mut self, standard_id: &str) -> StandardsEnforcementResult<()> {
        // Verify standard exists
        let standards = self
            .standards
            .read()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e)))?;

        if !standards.contains_key(standard_id) {
            return Err(StandardsEnforcementError::StandardNotFound(format!(
                "Standard '{}' not found",
                standard_id
            )));
        }

        drop(standards);

        let mut enabled = self
            .enabled
            .write()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to write enabled map: {}", e)))?;

        enabled.insert(standard_id.to_string(), true);
        Ok(())
    }

    fn disable_standard(&mut self, standard_id: &str) -> StandardsEnforcementResult<()> {
        // Verify standard exists
        let standards = self
            .standards
            .read()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e)))?;

        if !standards.contains_key(standard_id) {
            return Err(StandardsEnforcementError::StandardNotFound(format!(
                "Standard '{}' not found",
                standard_id
            )));
        }

        drop(standards);

        let mut enabled = self
            .enabled
            .write()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to write enabled map: {}", e)))?;

        enabled.insert(standard_id.to_string(), false);
        Ok(())
    }

    fn get_enabled_standards(&self) -> StandardsEnforcementResult<Vec<StandardDefinition>> {
        let standards = self
            .standards
            .read()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to read standards: {}", e)))?;

        let enabled = self
            .enabled
            .read()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to read enabled map: {}", e)))?;

        Ok(standards
            .values()
            .filter(|s| enabled.get(&s.id).copied().unwrap_or(false))
            .cloned()
            .collect())
    }

    fn clear(&mut self) -> StandardsEnforcementResult<()> {
        let mut standards = self
            .standards
            .write()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to write standards: {}", e)))?;

        let mut enabled = self
            .enabled
            .write()
            .map_err(|e| StandardsEnforcementError::ValidationError(format!("Failed to write enabled map: {}", e)))?;

        standards.clear();
        enabled.clear();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::configuration::{StandardCategory, StandardRuleDefinition};

    fn create_test_standard(id: &str, name: &str) -> StandardDefinition {
        StandardDefinition {
            id: id.to_string(),
            name: name.to_string(),
            description: format!("Test standard: {}", name),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule1".to_string(),
                name: "Test Rule".to_string(),
                description: "A test rule".to_string(),
                pattern: "^[a-z]+$".to_string(),
                severity: crate::standards::configuration::Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec!["typescript".to_string()],
            documentation_url: None,
        }
    }

    #[test]
    fn test_create_empty_registry() {
        let registry = InMemoryStandardsRegistry::new();
        assert!(registry.is_empty().unwrap());
        assert_eq!(registry.count().unwrap(), 0);
    }

    #[test]
    fn test_load_standards() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standards = vec![
            create_test_standard("naming", "Naming Conventions"),
            create_test_standard("formatting", "Formatting Rules"),
        ];

        registry.load_standards(standards).unwrap();
        assert_eq!(registry.count().unwrap(), 2);
    }

    #[test]
    fn test_get_standard() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standard = create_test_standard("naming", "Naming Conventions");
        registry.load_standards(vec![standard.clone()]).unwrap();

        let retrieved = registry.get_standard("naming").unwrap();
        assert_eq!(retrieved.id, "naming");
        assert_eq!(retrieved.name, "Naming Conventions");
    }

    #[test]
    fn test_get_standard_not_found() {
        let registry = InMemoryStandardsRegistry::new();
        let result = registry.get_standard("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_all_standards() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standards = vec![
            create_test_standard("naming", "Naming Conventions"),
            create_test_standard("formatting", "Formatting Rules"),
        ];

        registry.load_standards(standards).unwrap();
        let all = registry.get_all_standards().unwrap();
        assert_eq!(all.len(), 2);
    }

    #[test]
    fn test_enable_disable_standard() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standard = create_test_standard("naming", "Naming Conventions");
        registry.load_standards(vec![standard]).unwrap();

        // New standards are enabled by default
        assert!(registry.is_enabled("naming").unwrap());

        // Disable the standard
        registry.disable_standard("naming").unwrap();
        assert!(!registry.is_enabled("naming").unwrap());

        // Re-enable the standard
        registry.enable_standard("naming").unwrap();
        assert!(registry.is_enabled("naming").unwrap());
    }

    #[test]
    fn test_enable_nonexistent_standard() {
        let mut registry = InMemoryStandardsRegistry::new();
        let result = registry.enable_standard("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_disable_nonexistent_standard() {
        let mut registry = InMemoryStandardsRegistry::new();
        let result = registry.disable_standard("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_enabled_standards() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standards = vec![
            create_test_standard("naming", "Naming Conventions"),
            create_test_standard("formatting", "Formatting Rules"),
        ];

        registry.load_standards(standards).unwrap();

        // Both should be enabled by default
        let enabled = registry.get_enabled_standards().unwrap();
        assert_eq!(enabled.len(), 2);

        // Disable one
        registry.disable_standard("naming").unwrap();
        let enabled = registry.get_enabled_standards().unwrap();
        assert_eq!(enabled.len(), 1);
        assert_eq!(enabled[0].id, "formatting");
    }

    #[test]
    fn test_get_standards_for_language() {
        let mut registry = InMemoryStandardsRegistry::new();
        let mut ts_standard = create_test_standard("naming", "Naming Conventions");
        ts_standard.tags = vec!["typescript".to_string()];

        let mut rust_standard = create_test_standard("formatting", "Formatting Rules");
        rust_standard.tags = vec!["rust".to_string()];

        registry.load_standards(vec![ts_standard, rust_standard]).unwrap();

        let ts_standards = registry.get_standards_for_language("typescript").unwrap();
        assert_eq!(ts_standards.len(), 1);
        assert_eq!(ts_standards[0].id, "naming");

        let rust_standards = registry.get_standards_for_language("rust").unwrap();
        assert_eq!(rust_standards.len(), 1);
        assert_eq!(rust_standards[0].id, "formatting");
    }

    #[test]
    fn test_clear_registry() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standards = vec![
            create_test_standard("naming", "Naming Conventions"),
            create_test_standard("formatting", "Formatting Rules"),
        ];

        registry.load_standards(standards).unwrap();
        assert_eq!(registry.count().unwrap(), 2);

        registry.clear().unwrap();
        assert_eq!(registry.count().unwrap(), 0);
    }

    #[test]
    fn test_clone_registry() {
        let mut registry = InMemoryStandardsRegistry::new();
        let standard = create_test_standard("naming", "Naming Conventions");
        registry.load_standards(vec![standard]).unwrap();

        let cloned = registry.clone();
        assert_eq!(cloned.count().unwrap(), 1);
        assert!(cloned.is_enabled("naming").unwrap());
    }

    #[test]
    fn test_with_standards_constructor() {
        let standards = vec![
            create_test_standard("naming", "Naming Conventions"),
            create_test_standard("formatting", "Formatting Rules"),
        ];

        let registry = InMemoryStandardsRegistry::with_standards(standards).unwrap();
        assert_eq!(registry.count().unwrap(), 2);
    }
}
