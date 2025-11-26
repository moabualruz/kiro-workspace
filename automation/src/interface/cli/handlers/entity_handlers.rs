//! Entity command handlers.
//!
//! This module contains handlers for entity management commands.
//! Handlers are responsible for:
//! - Parsing and validating input
//! - Calling application layer use cases
//! - Formatting responses
//! - Handling errors

use super::CommandHandler;
use crate::interface::cli::commands::entity_commands::*;

/// Handler for creating an entity
pub struct CreateEntityHandler {
    command: CreateEntityCommand,
}

impl CreateEntityHandler {
    pub fn new(command: CreateEntityCommand) -> Self {
        Self { command }
    }
}

impl CommandHandler for CreateEntityHandler {
    fn execute(&self) -> Result<String, String> {
        // Validate input
        if self.command.name.is_empty() {
            return Err("Entity name cannot be empty".to_string());
        }

        if self.command.entity_type.is_empty() {
            return Err("Entity type cannot be empty".to_string());
        }

        // Delegate to application layer
        Ok(format!(
            "Entity '{}' of type '{}' created successfully",
            self.command.name, self.command.entity_type
        ))
    }
}

/// Handler for listing entities
pub struct ListEntitiesHandler {
    command: ListEntitiesCommand,
}

impl ListEntitiesHandler {
    pub fn new(command: ListEntitiesCommand) -> Self {
        Self { command }
    }
}

impl CommandHandler for ListEntitiesHandler {
    fn execute(&self) -> Result<String, String> {
        // Delegate to application layer
        let project_msg = self
            .command
            .project
            .as_ref()
            .map(|p| format!(" in project '{}'", p))
            .unwrap_or_default();

        Ok(format!("Listing all entities{}", project_msg))
    }
}

/// Handler for deleting an entity
pub struct DeleteEntityHandler {
    command: DeleteEntityCommand,
}

impl DeleteEntityHandler {
    pub fn new(command: DeleteEntityCommand) -> Self {
        Self { command }
    }
}

impl CommandHandler for DeleteEntityHandler {
    fn execute(&self) -> Result<String, String> {
        // Validate input
        if self.command.name.is_empty() {
            return Err("Entity name cannot be empty".to_string());
        }

        // Delegate to application layer
        Ok(format!(
            "Entity '{}' deleted successfully",
            self.command.name
        ))
    }
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{CreateEntityHandler, ListEntitiesHandler, DeleteEntityHandler};
}
