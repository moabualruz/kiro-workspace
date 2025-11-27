//! Command types for the application layer.
//!
//! Commands represent requests to perform actions that modify state.
//! Each command should be immutable and contain all information needed
//! to execute the operation.
//!
//! # Architecture
//!
//! Commands follow the CQRS (Command Query Responsibility Segregation) pattern:
//! - Commands modify application state
//! - Each command type has exactly one corresponding handler
//! - Handlers are registered with the command bus for dispatch
//! - Commands are immutable after creation
//!
//! # Associated Types
//!
//! Each command defines two associated types:
//! - `Output`: The result type returned by the handler on success
//! - `Error`: The error type returned by the handler on failure
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::commands::{Command, CreateProjectCommand};
//! use crate::application::errors::CommandError;
//!
//! // Define a command
//! let command = CreateProjectCommand::new(
//!     "my-project".to_string(),
//!     "layered".to_string(),
//!     "rust".to_string(),
//!     "backend".to_string(),
//!     vec![],
//! );
//!
//! // Commands implement the Command trait with associated types
//! // type Output = String (the project ID)
//! // type Error = CommandError (error handling)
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
///
/// Commands represent requests to perform actions that modify state.
/// Each command must define its output type and error type for type-safe dispatch.
///
/// # Associated Types
///
/// - `Output`: The result type returned by the handler on success. Must be `Send + Sync`.
/// - `Error`: The error type returned by the handler on failure. Must implement `std::error::Error`.
///
/// # Invariants
///
/// - Commands are immutable after creation
/// - Commands contain only input data, no derived state
/// - Commands are thread-safe (Send + Sync)
/// - Each command type has exactly one corresponding handler
///
/// # Examples
///
/// ```ignore
/// use crate::application::commands::Command;
/// use crate::application::errors::CommandError;
///
/// #[derive(Debug, Clone)]
/// pub struct CreateUserCommand {
///     pub name: String,
///     pub email: String,
/// }
///
/// impl Command for CreateUserCommand {
///     type Output = String;  // Returns user ID
///     type Error = CommandError;
///
///     fn command_type(&self) -> &'static str {
///         "CreateUser"
///     }
/// }
/// ```
pub trait Command: Send + Sync {
    /// The output type returned by the command handler.
    ///
    /// This is the result type on successful command execution.
    /// Must be `Send + Sync` for thread-safe dispatch.
    type Output: Send + Sync;

    /// The error type returned if the command fails.
    ///
    /// Must implement `std::error::Error` for proper error handling.
    /// Must be `Send + Sync` for thread-safe error propagation.
    type Error: Send + Sync + std::error::Error;

    /// Returns the command type name for logging and debugging.
    ///
    /// This is used for error messages, logging, and command bus routing.
    /// Should return a descriptive name like "CreateProject" or "UpdateUser".
    fn command_type(&self) -> &'static str;
}
