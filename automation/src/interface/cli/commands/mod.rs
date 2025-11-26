//! CLI command definitions.
//!
//! This module contains the definitions of all CLI commands that users can invoke.
//! Each command is a thin wrapper around an application layer use case.
//!
//! # Command Organization
//!
//! Commands are organized by domain:
//! - `project_commands`: Project management commands
//! - `entity_commands`: Entity management commands
//! - `generation_commands`: Code generation commands
//!
//! # Design Principles
//!
//! - Each command is a simple data structure with parsed arguments
//! - Commands implement the `CliCommand` trait for metadata
//! - Commands are thin wrappers; business logic is in handlers
//! - Commands include help text and usage examples

pub mod project_commands;
pub mod entity_commands;
pub mod generation_commands;

// Re-export command types
pub use project_commands::prelude::*;
pub use entity_commands::prelude::*;
pub use generation_commands::prelude::*;

/// Base trait for all CLI commands
pub trait CliCommand: Send + Sync {
    /// Get the command name
    fn name(&self) -> &str;
    
    /// Get the command description
    fn description(&self) -> &str;
    
    /// Get help text for the command
    fn help(&self) -> &str;
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::CliCommand;
    pub use super::project_commands::prelude::*;
    pub use super::entity_commands::prelude::*;
    pub use super::generation_commands::prelude::*;
}
