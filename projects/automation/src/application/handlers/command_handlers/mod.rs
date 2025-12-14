//! Command handler implementations.
//!
//! Command handlers process commands by orchestrating domain logic
//! and coordinating with repositories and services. Each handler is responsible
//! for a specific command type and uses dependency injection for external dependencies.
//!
//! # Architecture
//!
//! Command handlers follow these patterns:
//! - **Single Responsibility**: Each handler processes one command type
//! - **Dependency Injection**: All external dependencies are injected
//! - **Error Handling**: Errors are propagated with context
//! - **Event Publishing**: Domain events are published after successful execution
//! - **Validation**: Commands are validated before processing
//! - **Async Operations**: All handlers support async/await for concurrent processing
//!
//! # Associated Types
//!
//! CommandHandler is generic over command type `C` which must implement the `Command` trait.
//! The handler uses the command's associated types:
//! - `C::Output`: The result type returned on success
//! - `C::Error`: The error type returned on failure
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::handlers::command_handlers::CommandHandler;
//! use crate::application::commands::CreateProjectCommand;
//! use crate::application::errors::CommandError;
//!
//! pub struct CreateProjectHandler {
//!     // dependencies...
//! }
//!
//! #[async_trait::async_trait]
//! impl CommandHandler<CreateProjectCommand> for CreateProjectHandler {
//!     async fn handle(&self, command: CreateProjectCommand) -> Result<String, CommandError> {
//!         // Validate command
//!         if command.name.is_empty() {
//!             return Err(CommandError::ValidationError {
//!                 command_type: "CreateProject".to_string(),
//!                 reason: "Project name cannot be empty".to_string(),
//!             });
//!         }
//!
//!         // Execute business logic
//!         let project_id = format!("project-{}", uuid::Uuid::new_v4());
//!
//!         Ok(project_id)
//!     }
//! }
//! ```

pub mod entity_handlers;
pub mod generation_handlers;
pub mod project_handlers;

pub use entity_handlers::{
    CreateEntityHandler, DeleteEntityHandler, GetEntityHandler, ListEntitiesHandler,
};
pub use generation_handlers::{
    GenerateCodeHandler, ScaffoldProjectHandler, ValidateGeneratedCodeHandler,
};
pub use project_handlers::{
    ArchiveProjectHandler, CreateProjectHandler, GetProjectHandler, ListProjectsHandler,
};

use async_trait::async_trait;

#[cfg(test)]
mod tests;

/// Base trait for command handlers.
///
/// Command handlers process commands by orchestrating domain logic.
/// Handlers must be async to support concurrent command processing.
///
/// # Type Parameters
///
/// - `C`: The command type being handled. Must implement the `Command` trait.
///
/// # Associated Methods
///
/// - `handle`: Async method that processes the command and returns the result.
///
/// # Invariants
///
/// - Each command type has exactly one handler implementation
/// - Handlers must validate commands before processing
/// - Handlers must propagate errors with context information
/// - Handlers must be thread-safe (Send + Sync)
/// - Handlers must support concurrent execution (async)
/// - Handlers must modify application state (commands are write operations)
///
/// # Error Handling
///
/// Handlers should return appropriate error types:
/// - `ValidationError`: Command fields failed validation
/// - `ExecutionError`: Business logic failed during execution
/// - `NotFound`: Referenced entity doesn't exist
/// - `Conflict`: State conflict prevents operation
///
/// # Examples
///
/// ```ignore
/// use crate::application::handlers::command_handlers::CommandHandler;
/// use crate::application::commands::CreateProjectCommand;
/// use crate::application::errors::CommandError;
///
/// pub struct CreateProjectHandler {
///     repository: Arc<ProjectRepository>,
/// }
///
/// #[async_trait::async_trait]
/// impl CommandHandler<CreateProjectCommand> for CreateProjectHandler {
///     async fn handle(&self, command: CreateProjectCommand) -> Result<String, CommandError> {
///         // Validate
///         if command.name.is_empty() {
///             return Err(CommandError::ValidationError {
///                 command_type: "CreateProject".to_string(),
///                 reason: "Project name cannot be empty".to_string(),
///             });
///         }
///
///         // Execute
///         let project_id = self.repository.create(&command)
///             .await
///             .map_err(|e| CommandError::ExecutionError {
///                 command_type: "CreateProject".to_string(),
///                 reason: e.to_string(),
///             })?;
///
///         Ok(project_id)
///     }
/// }
/// ```
#[async_trait]
pub trait CommandHandler<C>: Send + Sync
where
    C: crate::application::commands::Command,
{
    /// Handles the command and returns the result.
    ///
    /// This method is async to support concurrent command processing.
    /// Implementations should:
    /// 1. Validate the command fields
    /// 2. Execute the business logic
    /// 3. Modify application state
    /// 4. Return the result or error
    ///
    /// # Arguments
    ///
    /// * `command` - The command to handle
    ///
    /// # Returns
    ///
    /// * `Ok(C::Output)` if the command was handled successfully
    /// * `Err(C::Error)` if the command failed
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Command validation fails
    /// - Business logic execution fails
    /// - Referenced entities don't exist
    /// - State conflicts prevent the operation
    async fn handle(&self, command: C) -> Result<C::Output, C::Error>;
}
