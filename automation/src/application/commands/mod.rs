//! Command types for the application layer.
//!
//! Commands represent requests to perform actions that modify state.
//! Each command should be immutable and contain all information needed
//! to execute the operation.
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::commands::CreateProjectCommand;
//!
//! let command = CreateProjectCommand::new(
//!     "my-project".to_string(),
//!     "layered".to_string(),
//!     "rust".to_string(),
//!     "backend".to_string(),
//!     vec![],
//! );
//! ```

pub mod project_commands;
pub mod entity_commands;
pub mod generation_commands;

pub use project_commands::{
    CreateProjectCommand, ListProjectsCommand, GetProjectCommand, ArchiveProjectCommand,
};
pub use entity_commands::{
    CreateEntityCommand, ListEntitiesCommand, GetEntityCommand, DeleteEntityCommand,
    EntityRelationship,
};
pub use generation_commands::{
    GenerateCodeCommand, ScaffoldProjectCommand, ValidateGeneratedCodeCommand,
};

/// Base trait for all commands.
pub trait Command: Send + Sync {
    /// Returns the command type name for logging and debugging.
    fn command_type(&self) -> &'static str;
}
