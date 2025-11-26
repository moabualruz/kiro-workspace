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

pub mod project_handlers;
pub mod entity_handlers;
pub mod generation_handlers;

pub use project_handlers::{
    CreateProjectHandler, ListProjectsHandler, GetProjectHandler, ArchiveProjectHandler,
};
pub use entity_handlers::{
    CreateEntityHandler, ListEntitiesHandler, GetEntityHandler, DeleteEntityHandler,
};
pub use generation_handlers::{
    GenerateCodeHandler, ScaffoldProjectHandler, ValidateGeneratedCodeHandler,
};

#[cfg(test)]
mod tests;

/// Base trait for command handlers.
pub trait CommandHandler<C>: Send + Sync {
    /// The result type returned by the handler.
    type Result: Send + Sync;

    /// Handles the command and returns the result.
    fn handle(&self, command: C) -> Result<Self::Result, Box<dyn std::error::Error + Send + Sync>>;
}
