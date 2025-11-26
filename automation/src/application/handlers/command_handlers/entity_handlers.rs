//! Entity command handler implementations.

use crate::application::commands::{
    CreateEntityCommand, ListEntitiesCommand, GetEntityCommand, DeleteEntityCommand,
};
use crate::application::event_bus::EventBus;
use std::sync::Arc;

/// Handler for CreateEntityCommand.
pub struct CreateEntityHandler {
    event_bus: Arc<EventBus>,
}

impl CreateEntityHandler {
    /// Creates a new CreateEntityHandler.
    pub fn new(event_bus: Arc<EventBus>) -> Self {
        Self { event_bus }
    }

    /// Handles the CreateEntityCommand.
    pub fn handle(&self, command: CreateEntityCommand) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Validate command
        if command.project_id.is_empty() {
            return Err("Project ID cannot be empty".into());
        }
        if command.entity_name.is_empty() {
            return Err("Entity name cannot be empty".into());
        }

        // Create entity (in real implementation, would use domain layer)
        let entity_id = format!("entity-{}", command.entity_name.to_lowercase());

        // Publish domain events (in real implementation)
        // self.event_bus.publish(&EntityCreatedEvent { ... })?;

        Ok(entity_id)
    }
}

/// Handler for ListEntitiesCommand.
pub struct ListEntitiesHandler;

impl ListEntitiesHandler {
    /// Creates a new ListEntitiesHandler.
    pub fn new() -> Self {
        Self
    }

    /// Handles the ListEntitiesCommand.
    pub fn handle(&self, command: ListEntitiesCommand) -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
        // Validate command
        if command.project_id.is_empty() {
            return Err("Project ID cannot be empty".into());
        }

        // In real implementation, would query repository with filter
        let _filter = command.filter;

        Ok(vec![])
    }
}

impl Default for ListEntitiesHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Handler for GetEntityCommand.
pub struct GetEntityHandler;

impl GetEntityHandler {
    /// Creates a new GetEntityHandler.
    pub fn new() -> Self {
        Self
    }

    /// Handles the GetEntityCommand.
    pub fn handle(&self, command: GetEntityCommand) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Validate command
        if command.project_id.is_empty() {
            return Err("Project ID cannot be empty".into());
        }
        if command.entity_id.is_empty() {
            return Err("Entity ID cannot be empty".into());
        }

        // In real implementation, would query repository by entity_id
        Ok(command.entity_id)
    }
}

impl Default for GetEntityHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Handler for DeleteEntityCommand.
pub struct DeleteEntityHandler {
    event_bus: Arc<EventBus>,
}

impl DeleteEntityHandler {
    /// Creates a new DeleteEntityHandler.
    pub fn new(event_bus: Arc<EventBus>) -> Self {
        Self { event_bus }
    }

    /// Handles the DeleteEntityCommand.
    pub fn handle(&self, command: DeleteEntityCommand) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Validate command
        if command.project_id.is_empty() {
            return Err("Project ID cannot be empty".into());
        }
        if command.entity_id.is_empty() {
            return Err("Entity ID cannot be empty".into());
        }

        // Delete entity (in real implementation, would use domain layer)
        // self.event_bus.publish(&EntityDeletedEvent { ... })?;

        Ok(())
    }
}
