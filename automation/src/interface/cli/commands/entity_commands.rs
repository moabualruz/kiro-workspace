//! Entity management CLI commands.
//!
//! This module contains CLI command definitions for entity management operations.
//! Commands in this module delegate to the application layer for actual execution.

use super::CliCommand;

/// Entity creation command
pub struct CreateEntityCommand {
    pub name: String,
    pub entity_type: String,
    pub properties: Vec<(String, String)>,
}

impl CliCommand for CreateEntityCommand {
    fn name(&self) -> &str {
        "create"
    }

    fn description(&self) -> &str {
        "Create a new entity"
    }

    fn help(&self) -> &str {
        "Create a new domain entity\n\nUsage: wst entity create <name> --type <type> [--property <key=value>]..."
    }
}

/// Entity listing command
pub struct ListEntitiesCommand {
    pub project: Option<String>,
}

impl CliCommand for ListEntitiesCommand {
    fn name(&self) -> &str {
        "list"
    }

    fn description(&self) -> &str {
        "List all entities"
    }

    fn help(&self) -> &str {
        "List all entities in a project\n\nUsage: wst entity list [--project <name>]"
    }
}

/// Entity deletion command
pub struct DeleteEntityCommand {
    pub name: String,
    pub force: bool,
}

impl CliCommand for DeleteEntityCommand {
    fn name(&self) -> &str {
        "delete"
    }

    fn description(&self) -> &str {
        "Delete an entity"
    }

    fn help(&self) -> &str {
        "Delete a domain entity\n\nUsage: wst entity delete <name> [--force]"
    }
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{CreateEntityCommand, ListEntitiesCommand, DeleteEntityCommand};
}
