//! Project command handlers.
//!
//! This module contains handlers for project management commands.
//! Handlers are responsible for:
//! - Parsing and validating input
//! - Calling application layer use cases
//! - Formatting responses
//! - Handling errors

use super::CommandHandler;
use crate::interface::cli::commands::project_commands::*;

/// Handler for creating a project
pub struct CreateProjectHandler {
    command: CreateProjectCommand,
}

impl CreateProjectHandler {
    pub fn new(command: CreateProjectCommand) -> Self {
        Self { command }
    }
}

impl CommandHandler for CreateProjectHandler {
    fn execute(&self) -> Result<String, String> {
        // Validate input
        if self.command.name.is_empty() {
            return Err("Project name cannot be empty".to_string());
        }

        // Delegate to application layer
        // For now, return a success message
        Ok(format!(
            "Project '{}' created successfully",
            self.command.name
        ))
    }
}

/// Handler for listing projects
pub struct ListProjectsHandler {
    command: ListProjectsCommand,
}

impl ListProjectsHandler {
    pub fn new(command: ListProjectsCommand) -> Self {
        Self { command }
    }
}

impl CommandHandler for ListProjectsHandler {
    fn execute(&self) -> Result<String, String> {
        // Delegate to application layer
        // For now, return a placeholder message
        let filter_msg = self
            .command
            .filter
            .as_ref()
            .map(|f| format!(" matching '{}'", f))
            .unwrap_or_default();

        Ok(format!("Listing all projects{}", filter_msg))
    }
}

/// Handler for deleting a project
pub struct DeleteProjectHandler {
    command: DeleteProjectCommand,
}

impl DeleteProjectHandler {
    pub fn new(command: DeleteProjectCommand) -> Self {
        Self { command }
    }
}

impl CommandHandler for DeleteProjectHandler {
    fn execute(&self) -> Result<String, String> {
        // Validate input
        if self.command.name.is_empty() {
            return Err("Project name cannot be empty".to_string());
        }

        // Delegate to application layer
        Ok(format!(
            "Project '{}' deleted successfully",
            self.command.name
        ))
    }
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{CreateProjectHandler, ListProjectsHandler, DeleteProjectHandler};
}
