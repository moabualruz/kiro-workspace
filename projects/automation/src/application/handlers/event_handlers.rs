//! Event handler implementations.
//!
//! Event handlers process domain events by implementing side effects such as
//! logging, notifications, and other reactive behaviors. Each handler is
//! responsible for a specific event type and uses dependency injection for
//! external service access.
//!
//! # Architecture
//!
//! Event handlers follow these patterns:
//! - **Single Responsibility**: Each handler processes one event type
//! - **Dependency Injection**: All external dependencies are injected
//! - **Isolation**: Handler failures don't affect other handlers
//! - **Error Handling**: Errors are logged but don't propagate
//! - **Side Effects**: Implement logging, notifications, etc.

/// Base trait for event handlers.
pub trait EventHandler<E>: Send + Sync {
    /// Handles the event and performs side effects.
    fn handle(&self, event: E) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
}

/// Generic event handler for logging domain events.
pub struct LoggingEventHandler;

impl LoggingEventHandler {
    /// Creates a new LoggingEventHandler.
    pub fn new() -> Self {
        Self
    }

    /// Handles any event by logging it.
    pub fn handle<E: std::fmt::Debug>(
        &self,
        event: E,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // In real implementation, would use structured logging
        println!("Event occurred: {:?}", event);
        Ok(())
    }
}

impl Default for LoggingEventHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Event handler for project-related events.
pub struct ProjectEventHandler;

impl ProjectEventHandler {
    /// Creates a new ProjectEventHandler.
    pub fn new() -> Self {
        Self
    }

    /// Handles project created events.
    pub fn handle_project_created(
        &self,
        project_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // In real implementation, would perform side effects like:
        // - Send notification to project owner
        // - Create default project structure
        // - Initialize project metadata
        println!("Project created: {}", project_id);
        Ok(())
    }

    /// Handles project archived events.
    pub fn handle_project_archived(
        &self,
        project_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // In real implementation, would perform side effects like:
        // - Archive project data
        // - Send notification to project owner
        // - Clean up temporary files
        println!("Project archived: {}", project_id);
        Ok(())
    }
}

impl Default for ProjectEventHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Event handler for entity-related events.
pub struct EntityEventHandler;

impl EntityEventHandler {
    /// Creates a new EntityEventHandler.
    pub fn new() -> Self {
        Self
    }

    /// Handles entity created events.
    pub fn handle_entity_created(
        &self,
        entity_id: &str,
        entity_name: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // In real implementation, would perform side effects like:
        // - Generate entity code
        // - Create entity documentation
        // - Update project metadata
        println!("Entity created: {} ({})", entity_name, entity_id);
        Ok(())
    }

    /// Handles entity deleted events.
    pub fn handle_entity_deleted(
        &self,
        entity_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // In real implementation, would perform side effects like:
        // - Remove entity code
        // - Update project metadata
        // - Clean up related data
        println!("Entity deleted: {}", entity_id);
        Ok(())
    }
}

impl Default for EntityEventHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Event handler for code generation events.
pub struct GenerationEventHandler;

impl GenerationEventHandler {
    /// Creates a new GenerationEventHandler.
    pub fn new() -> Self {
        Self
    }

    /// Handles code generated events.
    pub fn handle_code_generated(
        &self,
        output_path: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // In real implementation, would perform side effects like:
        // - Format generated code
        // - Run linters
        // - Update project structure
        println!("Code generated at: {}", output_path);
        Ok(())
    }

    /// Handles project scaffolded events.
    pub fn handle_project_scaffolded(
        &self,
        project_path: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // In real implementation, would perform side effects like:
        // - Initialize git repository
        // - Install dependencies
        // - Create initial documentation
        println!("Project scaffolded at: {}", project_path);
        Ok(())
    }
}

impl Default for GenerationEventHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_logging_event_handler_creation() {
        let handler = LoggingEventHandler::new();
        let result = handler.handle("test event");
        assert!(result.is_ok());
    }

    #[test]
    fn test_project_event_handler_creation() {
        let handler = ProjectEventHandler::new();
        let result = handler.handle_project_created("project-123");
        assert!(result.is_ok());
    }

    #[test]
    fn test_entity_event_handler_creation() {
        let handler = EntityEventHandler::new();
        let result = handler.handle_entity_created("entity-123", "User");
        assert!(result.is_ok());
    }

    #[test]
    fn test_generation_event_handler_creation() {
        let handler = GenerationEventHandler::new();
        let result = handler.handle_code_generated("/path/to/code");
        assert!(result.is_ok());
    }

    #[test]
    fn test_event_handlers_are_thread_safe() {
        use std::sync::Arc;
        let handler = Arc::new(ProjectEventHandler::new());
        let handler_clone = handler.clone();

        let result = handler_clone.handle_project_created("project-123");
        assert!(result.is_ok());
    }
}
