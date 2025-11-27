//! Project management CLI commands.
//!
//! This module contains CLI command definitions for project management operations.
//! Commands in this module delegate to the application layer for actual execution.

use super::CliCommand;

/// Project creation command
pub struct CreateProjectCommand {
    pub name: String,
    pub description: Option<String>,
}

impl CliCommand for CreateProjectCommand {
    fn name(&self) -> &str {
        "create"
    }

    fn description(&self) -> &str {
        "Create a new project"
    }

    fn help(&self) -> &str {
        "Create a new project in the workspace\n\nUsage: wst project create <name> [--description <desc>]"
    }
}

/// Project listing command
pub struct ListProjectsCommand {
    pub filter: Option<String>,
}

impl CliCommand for ListProjectsCommand {
    fn name(&self) -> &str {
        "list"
    }

    fn description(&self) -> &str {
        "List all projects"
    }

    fn help(&self) -> &str {
        "List all projects in the workspace\n\nUsage: wst project list [--filter <pattern>]"
    }
}

/// Project deletion command
pub struct DeleteProjectCommand {
    pub name: String,
    pub force: bool,
}

impl CliCommand for DeleteProjectCommand {
    fn name(&self) -> &str {
        "delete"
    }

    fn description(&self) -> &str {
        "Delete a project"
    }

    fn help(&self) -> &str {
        "Delete a project from the workspace\n\nUsage: wst project delete <name> [--force]"
    }
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{CreateProjectCommand, DeleteProjectCommand, ListProjectsCommand};
}
