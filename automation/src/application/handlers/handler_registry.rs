//! Handler registry for managing event handler registration and lookup.
//!
//! The handler registry maintains a registry of event handlers with their metadata,
//! enabling efficient lookup by event type and execution by priority order.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Metadata about a registered event handler.
///
/// Tracks information about a handler including its name, the event type it handles,
/// and its execution priority. Handlers with higher priority are executed first.
#[derive(Debug, Clone)]
pub struct HandlerMetadata {
    /// Name of the handler for identification and logging
    pub name: String,
    /// Event type this handler is subscribed to
    pub event_type: String,
    /// Execution priority (higher values execute first)
    pub priority: u32,
}

impl HandlerMetadata {
    /// Creates a new HandlerMetadata.
    ///
    /// # Arguments
    ///
    /// * `name` - Name of the handler
    /// * `event_type` - Event type the handler subscribes to
    /// * `priority` - Execution priority (default 0)
    pub fn new(name: impl Into<String>, event_type: impl Into<String>, priority: u32) -> Self {
        Self {
            name: name.into(),
            event_type: event_type.into(),
            priority,
        }
    }

    /// Creates a new HandlerMetadata with default priority (0).
    pub fn with_default_priority(name: impl Into<String>, event_type: impl Into<String>) -> Self {
        Self::new(name, event_type, 0)
    }
}

/// Handler registration entry
#[derive(Clone)]
pub struct HandlerRegistration {
    /// Metadata about the handler
    pub metadata: HandlerMetadata,
    /// Handler ID for tracking
    pub handler_id: String,
}

impl HandlerRegistration {
    /// Creates a new handler registration
    pub fn new(metadata: HandlerMetadata, handler_id: impl Into<String>) -> Self {
        Self {
            metadata,
            handler_id: handler_id.into(),
        }
    }
}

/// Registry for event handlers with metadata tracking.
///
/// The handler registry maintains a mapping of event types to their registered handlers,
/// along with metadata for each handler. This enables efficient lookup and execution
/// by priority order.
///
/// # Thread Safety
///
/// The registry is thread-safe and can be shared across threads using Arc.
/// All operations are protected by RwLock to allow concurrent reads and exclusive writes.
#[derive(Clone)]
pub struct HandlerRegistry {
    /// Map of event type to list of handler registrations
    handlers: Arc<RwLock<HashMap<String, Vec<HandlerRegistration>>>>,
    /// Map of handler ID to metadata for quick lookup
    handler_metadata: Arc<RwLock<HashMap<String, HandlerMetadata>>>,
}

impl HandlerRegistry {
    /// Creates a new handler registry
    pub fn new() -> Self {
        Self {
            handlers: Arc::new(RwLock::new(HashMap::new())),
            handler_metadata: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Registers a handler with metadata
    ///
    /// # Arguments
    ///
    /// * `metadata` - Handler metadata (name, event type, priority)
    /// * `handler_id` - Unique identifier for the handler
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the handler was registered successfully.
    /// Returns `Err` if the handler is already registered.
    pub fn register_handler(
        &self,
        metadata: HandlerMetadata,
        handler_id: impl Into<String>,
    ) -> Result<(), String> {
        let handler_id = handler_id.into();
        let event_type = metadata.event_type.clone();

        // Check if handler is already registered
        {
            let handler_meta = self.handler_metadata.read().map_err(|e| e.to_string())?;
            if handler_meta.contains_key(&handler_id) {
                return Err(format!("Handler '{}' is already registered", handler_id));
            }
        }

        // Validate event type is not empty
        if event_type.is_empty() {
            return Err("Event type cannot be empty".to_string());
        }

        // Register the handler
        {
            let mut handlers = self.handlers.write().map_err(|e| e.to_string())?;
            handlers
                .entry(event_type)
                .or_insert_with(Vec::new)
                .push(HandlerRegistration::new(
                    metadata.clone(),
                    handler_id.clone(),
                ));
        }

        // Store metadata for quick lookup
        {
            let mut handler_meta = self.handler_metadata.write().map_err(|e| e.to_string())?;
            handler_meta.insert(handler_id, metadata);
        }

        Ok(())
    }

    /// Unregisters a handler
    ///
    /// # Arguments
    ///
    /// * `handler_id` - The handler ID to unregister
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the handler was unregistered successfully.
    /// Returns `Err` if the handler is not found.
    pub fn unregister_handler(&self, handler_id: &str) -> Result<(), String> {
        // Get the event type for this handler
        let event_type = {
            let handler_meta = self.handler_metadata.read().map_err(|e| e.to_string())?;
            handler_meta
                .get(handler_id)
                .map(|m| m.event_type.clone())
                .ok_or_else(|| format!("Handler '{}' not found", handler_id))?
        };

        // Remove from handlers registry
        {
            let mut handlers = self.handlers.write().map_err(|e| e.to_string())?;
            if let Some(handler_list) = handlers.get_mut(&event_type) {
                handler_list.retain(|h| h.handler_id != handler_id);
                if handler_list.is_empty() {
                    handlers.remove(&event_type);
                }
            }
        }

        // Remove from metadata registry
        {
            let mut handler_meta = self.handler_metadata.write().map_err(|e| e.to_string())?;
            handler_meta.remove(handler_id);
        }

        Ok(())
    }

    /// Gets handlers for an event type, sorted by priority (highest first)
    ///
    /// # Arguments
    ///
    /// * `event_type` - The event type to look up
    ///
    /// # Returns
    ///
    /// Returns a vector of handler registrations sorted by priority (highest first).
    pub fn get_handlers_for_event(
        &self,
        event_type: &str,
    ) -> Result<Vec<HandlerRegistration>, String> {
        let handlers = self.handlers.read().map_err(|e| e.to_string())?;

        if let Some(handler_list) = handlers.get(event_type) {
            let mut sorted = handler_list.clone();
            // Sort by priority (highest first)
            sorted.sort_by(|a, b| b.metadata.priority.cmp(&a.metadata.priority));
            Ok(sorted)
        } else {
            Ok(Vec::new())
        }
    }

    /// Gets metadata for a specific handler
    ///
    /// # Arguments
    ///
    /// * `handler_id` - The handler ID to look up
    ///
    /// # Returns
    ///
    /// Returns `Some(metadata)` if the handler is registered, `None` otherwise.
    pub fn get_handler_metadata(
        &self,
        handler_id: &str,
    ) -> Result<Option<HandlerMetadata>, String> {
        let handler_meta = self.handler_metadata.read().map_err(|e| e.to_string())?;
        Ok(handler_meta.get(handler_id).cloned())
    }

    /// Checks if a handler is registered
    ///
    /// # Arguments
    ///
    /// * `handler_id` - The handler ID to check
    ///
    /// # Returns
    ///
    /// Returns `true` if the handler is registered, `false` otherwise.
    pub fn has_handler(&self, handler_id: &str) -> Result<bool, String> {
        let handler_meta = self.handler_metadata.read().map_err(|e| e.to_string())?;
        Ok(handler_meta.contains_key(handler_id))
    }

    /// Checks if an event type is registered
    ///
    /// # Arguments
    ///
    /// * `event_type` - The event type to check
    ///
    /// # Returns
    ///
    /// Returns `true` if the event type has registered handlers, `false` otherwise.
    pub fn has_event_type(&self, event_type: &str) -> Result<bool, String> {
        let handlers = self.handlers.read().map_err(|e| e.to_string())?;
        Ok(handlers.contains_key(event_type))
    }

    /// Gets the count of handlers for an event type
    ///
    /// # Arguments
    ///
    /// * `event_type` - The event type to check
    ///
    /// # Returns
    ///
    /// Returns the number of handlers registered for the event type.
    pub fn handler_count_for_event(&self, event_type: &str) -> Result<usize, String> {
        let handlers = self.handlers.read().map_err(|e| e.to_string())?;
        Ok(handlers.get(event_type).map(|h| h.len()).unwrap_or(0))
    }

    /// Gets the total count of registered handlers
    ///
    /// # Returns
    ///
    /// Returns the total number of registered handlers.
    pub fn total_handler_count(&self) -> Result<usize, String> {
        let handler_meta = self.handler_metadata.read().map_err(|e| e.to_string())?;
        Ok(handler_meta.len())
    }

    /// Gets all registered event types
    ///
    /// # Returns
    ///
    /// Returns a vector of all event types with registered handlers.
    pub fn list_event_types(&self) -> Result<Vec<String>, String> {
        let handlers = self.handlers.read().map_err(|e| e.to_string())?;
        Ok(handlers.keys().cloned().collect())
    }

    /// Gets all handler metadata
    ///
    /// # Returns
    ///
    /// Returns a vector of all registered handler metadata.
    pub fn list_all_handlers(&self) -> Result<Vec<HandlerMetadata>, String> {
        let handler_meta = self.handler_metadata.read().map_err(|e| e.to_string())?;
        Ok(handler_meta.values().cloned().collect())
    }

    /// Clears all registered handlers
    pub fn clear(&self) -> Result<(), String> {
        self.handlers.write().map_err(|e| e.to_string())?.clear();
        self.handler_metadata
            .write()
            .map_err(|e| e.to_string())?
            .clear();
        Ok(())
    }
}

impl Default for HandlerRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_creation() {
        let registry = HandlerRegistry::new();
        assert_eq!(registry.total_handler_count().unwrap(), 0);
    }

    #[test]
    fn test_registry_default() {
        let registry = HandlerRegistry::default();
        assert_eq!(registry.total_handler_count().unwrap(), 0);
    }

    #[test]
    fn test_register_handler() {
        let registry = HandlerRegistry::new();
        let metadata = HandlerMetadata::new("TestHandler", "UserCreated", 0);

        assert!(registry.register_handler(metadata, "handler-1").is_ok());
        assert_eq!(registry.total_handler_count().unwrap(), 1);
    }

    #[test]
    fn test_register_duplicate_handler() {
        let registry = HandlerRegistry::new();
        let metadata = HandlerMetadata::new("TestHandler", "UserCreated", 0);

        assert!(registry
            .register_handler(metadata.clone(), "handler-1")
            .is_ok());
        assert!(registry.register_handler(metadata, "handler-1").is_err());
    }

    #[test]
    fn test_register_handler_empty_event_type() {
        let registry = HandlerRegistry::new();
        let metadata = HandlerMetadata::new("TestHandler", "", 0);

        assert!(registry.register_handler(metadata, "handler-1").is_err());
    }

    #[test]
    fn test_unregister_handler() {
        let registry = HandlerRegistry::new();
        let metadata = HandlerMetadata::new("TestHandler", "UserCreated", 0);

        registry.register_handler(metadata, "handler-1").unwrap();
        assert_eq!(registry.total_handler_count().unwrap(), 1);

        assert!(registry.unregister_handler("handler-1").is_ok());
        assert_eq!(registry.total_handler_count().unwrap(), 0);
    }

    #[test]
    fn test_unregister_nonexistent_handler() {
        let registry = HandlerRegistry::new();
        assert!(registry.unregister_handler("handler-1").is_err());
    }

    #[test]
    fn test_get_handlers_for_event() {
        let registry = HandlerRegistry::new();
        let metadata1 = HandlerMetadata::new("Handler1", "UserCreated", 1);
        let metadata2 = HandlerMetadata::new("Handler2", "UserCreated", 3);
        let metadata3 = HandlerMetadata::new("Handler3", "UserCreated", 2);

        registry.register_handler(metadata1, "handler-1").unwrap();
        registry.register_handler(metadata2, "handler-2").unwrap();
        registry.register_handler(metadata3, "handler-3").unwrap();

        let handlers = registry.get_handlers_for_event("UserCreated").unwrap();
        assert_eq!(handlers.len(), 3);

        // Verify sorted by priority (highest first)
        assert_eq!(handlers[0].metadata.priority, 3);
        assert_eq!(handlers[1].metadata.priority, 2);
        assert_eq!(handlers[2].metadata.priority, 1);
    }

    #[test]
    fn test_get_handlers_for_nonexistent_event() {
        let registry = HandlerRegistry::new();
        let handlers = registry.get_handlers_for_event("NonExistent").unwrap();
        assert_eq!(handlers.len(), 0);
    }

    #[test]
    fn test_get_handler_metadata() {
        let registry = HandlerRegistry::new();
        let metadata = HandlerMetadata::new("TestHandler", "UserCreated", 5);

        registry
            .register_handler(metadata.clone(), "handler-1")
            .unwrap();

        let retrieved = registry.get_handler_metadata("handler-1").unwrap();
        assert!(retrieved.is_some());
        let retrieved_meta = retrieved.unwrap();
        assert_eq!(retrieved_meta.name, "TestHandler");
        assert_eq!(retrieved_meta.priority, 5);
    }

    #[test]
    fn test_get_nonexistent_handler_metadata() {
        let registry = HandlerRegistry::new();
        let retrieved = registry.get_handler_metadata("handler-1").unwrap();
        assert!(retrieved.is_none());
    }

    #[test]
    fn test_has_handler() {
        let registry = HandlerRegistry::new();
        let metadata = HandlerMetadata::new("TestHandler", "UserCreated", 0);

        registry.register_handler(metadata, "handler-1").unwrap();

        assert!(registry.has_handler("handler-1").unwrap());
        assert!(!registry.has_handler("handler-2").unwrap());
    }

    #[test]
    fn test_has_event_type() {
        let registry = HandlerRegistry::new();
        let metadata = HandlerMetadata::new("TestHandler", "UserCreated", 0);

        registry.register_handler(metadata, "handler-1").unwrap();

        assert!(registry.has_event_type("UserCreated").unwrap());
        assert!(!registry.has_event_type("ProjectCreated").unwrap());
    }

    #[test]
    fn test_handler_count_for_event() {
        let registry = HandlerRegistry::new();
        let metadata1 = HandlerMetadata::new("Handler1", "UserCreated", 0);
        let metadata2 = HandlerMetadata::new("Handler2", "UserCreated", 0);

        registry.register_handler(metadata1, "handler-1").unwrap();
        registry.register_handler(metadata2, "handler-2").unwrap();

        assert_eq!(registry.handler_count_for_event("UserCreated").unwrap(), 2);
        assert_eq!(
            registry.handler_count_for_event("ProjectCreated").unwrap(),
            0
        );
    }

    #[test]
    fn test_total_handler_count() {
        let registry = HandlerRegistry::new();
        let metadata1 = HandlerMetadata::new("Handler1", "UserCreated", 0);
        let metadata2 = HandlerMetadata::new("Handler2", "ProjectCreated", 0);

        registry.register_handler(metadata1, "handler-1").unwrap();
        registry.register_handler(metadata2, "handler-2").unwrap();

        assert_eq!(registry.total_handler_count().unwrap(), 2);
    }

    #[test]
    fn test_list_event_types() {
        let registry = HandlerRegistry::new();
        let metadata1 = HandlerMetadata::new("Handler1", "UserCreated", 0);
        let metadata2 = HandlerMetadata::new("Handler2", "ProjectCreated", 0);

        registry.register_handler(metadata1, "handler-1").unwrap();
        registry.register_handler(metadata2, "handler-2").unwrap();

        let event_types = registry.list_event_types().unwrap();
        assert_eq!(event_types.len(), 2);
        assert!(event_types.contains(&"UserCreated".to_string()));
        assert!(event_types.contains(&"ProjectCreated".to_string()));
    }

    #[test]
    fn test_list_all_handlers() {
        let registry = HandlerRegistry::new();
        let metadata1 = HandlerMetadata::new("Handler1", "UserCreated", 0);
        let metadata2 = HandlerMetadata::new("Handler2", "ProjectCreated", 0);

        registry.register_handler(metadata1, "handler-1").unwrap();
        registry.register_handler(metadata2, "handler-2").unwrap();

        let handlers = registry.list_all_handlers().unwrap();
        assert_eq!(handlers.len(), 2);
    }

    #[test]
    fn test_clear_registry() {
        let registry = HandlerRegistry::new();
        let metadata = HandlerMetadata::new("TestHandler", "UserCreated", 0);

        registry.register_handler(metadata, "handler-1").unwrap();
        assert_eq!(registry.total_handler_count().unwrap(), 1);

        registry.clear().unwrap();
        assert_eq!(registry.total_handler_count().unwrap(), 0);
    }

    #[test]
    fn test_handler_metadata_creation() {
        let metadata = HandlerMetadata::new("TestHandler", "UserCreated", 5);
        assert_eq!(metadata.name, "TestHandler");
        assert_eq!(metadata.event_type, "UserCreated");
        assert_eq!(metadata.priority, 5);
    }

    #[test]
    fn test_handler_metadata_with_default_priority() {
        let metadata = HandlerMetadata::with_default_priority("TestHandler", "UserCreated");
        assert_eq!(metadata.name, "TestHandler");
        assert_eq!(metadata.event_type, "UserCreated");
        assert_eq!(metadata.priority, 0);
    }

    #[test]
    fn test_multiple_event_types() {
        let registry = HandlerRegistry::new();
        let metadata1 = HandlerMetadata::new("Handler1", "UserCreated", 0);
        let metadata2 = HandlerMetadata::new("Handler2", "UserCreated", 0);
        let metadata3 = HandlerMetadata::new("Handler3", "ProjectCreated", 0);

        registry.register_handler(metadata1, "handler-1").unwrap();
        registry.register_handler(metadata2, "handler-2").unwrap();
        registry.register_handler(metadata3, "handler-3").unwrap();

        assert_eq!(registry.handler_count_for_event("UserCreated").unwrap(), 2);
        assert_eq!(
            registry.handler_count_for_event("ProjectCreated").unwrap(),
            1
        );
        assert_eq!(registry.total_handler_count().unwrap(), 3);
    }

    #[test]
    fn test_unregister_removes_event_type_when_empty() {
        let registry = HandlerRegistry::new();
        let metadata = HandlerMetadata::new("Handler1", "UserCreated", 0);

        registry.register_handler(metadata, "handler-1").unwrap();
        assert!(registry.has_event_type("UserCreated").unwrap());

        registry.unregister_handler("handler-1").unwrap();
        assert!(!registry.has_event_type("UserCreated").unwrap());
    }
}
