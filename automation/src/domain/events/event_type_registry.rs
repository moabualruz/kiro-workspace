//! Event type registry for managing event schemas and metadata.
//!
//! The event type registry maintains a registry of all known event types
//! and their schemas. This enables validation and discovery of event types
//! at runtime.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Schema information for an event type
#[derive(Debug, Clone)]
pub struct EventSchema {
    /// Name of the event type
    pub name: String,
    /// Description of what this event represents
    pub description: String,
    /// Version of the event schema
    pub version: u32,
}

impl EventSchema {
    /// Creates a new event schema
    pub fn new(name: impl Into<String>, description: impl Into<String>, version: u32) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            version,
        }
    }
}

/// Registry for event types and their schemas
///
/// The event type registry maintains a mapping of event type names to their
/// schemas. This enables validation and discovery of event types at runtime.
///
/// # Thread Safety
///
/// The registry is thread-safe and can be shared across threads using Arc.
/// All operations are protected by RwLock to allow concurrent reads and exclusive writes.
#[derive(Clone)]
pub struct EventTypeRegistry {
    types: Arc<RwLock<HashMap<String, EventSchema>>>,
}

impl EventTypeRegistry {
    /// Creates a new event type registry
    pub fn new() -> Self {
        Self {
            types: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Registers an event type with its schema
    ///
    /// # Arguments
    ///
    /// * `name` - The event type name (e.g., "WorkspaceCreated")
    /// * `schema` - The event schema
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the type was registered successfully.
    /// Returns `Err` if the type is already registered with a different schema.
    pub fn register_type(&self, name: impl Into<String>, schema: EventSchema) -> Result<(), String> {
        let name = name.into();
        let mut types = self.types.write().map_err(|e| e.to_string())?;

        if let Some(existing) = types.get(&name) {
            if existing.version != schema.version {
                return Err(format!(
                    "Event type '{}' already registered with version {}",
                    name, existing.version
                ));
            }
        }

        types.insert(name, schema);
        Ok(())
    }

    /// Gets the schema for an event type
    ///
    /// # Arguments
    ///
    /// * `name` - The event type name
    ///
    /// # Returns
    ///
    /// Returns `Some(schema)` if the type is registered, `None` otherwise.
    pub fn get_type(&self, name: &str) -> Option<EventSchema> {
        let types = self.types.read().ok()?;
        types.get(name).cloned()
    }

    /// Checks if an event type is registered
    ///
    /// # Arguments
    ///
    /// * `name` - The event type name
    ///
    /// # Returns
    ///
    /// Returns `true` if the type is registered, `false` otherwise.
    pub fn has_type(&self, name: &str) -> bool {
        self.types
            .read()
            .map(|types| types.contains_key(name))
            .unwrap_or(false)
    }

    /// Lists all registered event types
    ///
    /// # Returns
    ///
    /// Returns a vector of all registered event type names.
    pub fn list_types(&self) -> Result<Vec<String>, String> {
        let types = self.types.read().map_err(|e| e.to_string())?;
        Ok(types.keys().cloned().collect())
    }

    /// Gets the count of registered event types
    ///
    /// # Returns
    ///
    /// Returns the number of registered event types.
    pub fn type_count(&self) -> usize {
        self.types
            .read()
            .map(|types| types.len())
            .unwrap_or(0)
    }

    /// Clears all registered event types
    pub fn clear(&self) {
        if let Ok(mut types) = self.types.write() {
            types.clear();
        }
    }
}

impl Default for EventTypeRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_creation() {
        let registry = EventTypeRegistry::new();
        assert_eq!(registry.type_count(), 0);
    }

    #[test]
    fn test_registry_default() {
        let registry = EventTypeRegistry::default();
        assert_eq!(registry.type_count(), 0);
    }

    #[test]
    fn test_register_type() {
        let registry = EventTypeRegistry::new();
        let schema = EventSchema::new("WorkspaceCreated", "Workspace was created", 1);
        
        assert!(registry.register_type("WorkspaceCreated", schema).is_ok());
        assert_eq!(registry.type_count(), 1);
    }

    #[test]
    fn test_get_type() {
        let registry = EventTypeRegistry::new();
        let schema = EventSchema::new("WorkspaceCreated", "Workspace was created", 1);
        
        registry.register_type("WorkspaceCreated", schema.clone()).unwrap();
        
        let retrieved = registry.get_type("WorkspaceCreated");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().name, "WorkspaceCreated");
    }

    #[test]
    fn test_get_nonexistent_type() {
        let registry = EventTypeRegistry::new();
        assert!(registry.get_type("NonExistent").is_none());
    }

    #[test]
    fn test_has_type() {
        let registry = EventTypeRegistry::new();
        let schema = EventSchema::new("WorkspaceCreated", "Workspace was created", 1);
        
        registry.register_type("WorkspaceCreated", schema).unwrap();
        
        assert!(registry.has_type("WorkspaceCreated"));
        assert!(!registry.has_type("NonExistent"));
    }

    #[test]
    fn test_list_types() {
        let registry = EventTypeRegistry::new();
        
        let schema1 = EventSchema::new("WorkspaceCreated", "Workspace was created", 1);
        let schema2 = EventSchema::new("ProjectCreated", "Project was created", 1);
        
        registry.register_type("WorkspaceCreated", schema1).unwrap();
        registry.register_type("ProjectCreated", schema2).unwrap();
        
        let types = registry.list_types().unwrap();
        assert_eq!(types.len(), 2);
        assert!(types.contains(&"WorkspaceCreated".to_string()));
        assert!(types.contains(&"ProjectCreated".to_string()));
    }

    #[test]
    fn test_register_duplicate_type_same_version() {
        let registry = EventTypeRegistry::new();
        let schema = EventSchema::new("WorkspaceCreated", "Workspace was created", 1);
        
        assert!(registry.register_type("WorkspaceCreated", schema.clone()).is_ok());
        // Registering again with same version should succeed
        assert!(registry.register_type("WorkspaceCreated", schema).is_ok());
    }

    #[test]
    fn test_register_duplicate_type_different_version() {
        let registry = EventTypeRegistry::new();
        let schema1 = EventSchema::new("WorkspaceCreated", "Workspace was created", 1);
        let schema2 = EventSchema::new("WorkspaceCreated", "Workspace was created", 2);
        
        assert!(registry.register_type("WorkspaceCreated", schema1).is_ok());
        // Registering with different version should fail
        assert!(registry.register_type("WorkspaceCreated", schema2).is_err());
    }

    #[test]
    fn test_clear_registry() {
        let registry = EventTypeRegistry::new();
        let schema = EventSchema::new("WorkspaceCreated", "Workspace was created", 1);
        
        registry.register_type("WorkspaceCreated", schema).unwrap();
        assert_eq!(registry.type_count(), 1);
        
        registry.clear();
        assert_eq!(registry.type_count(), 0);
    }
}
