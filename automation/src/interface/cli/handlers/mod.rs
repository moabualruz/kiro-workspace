//! CLI command handlers.
//!
//! This module contains the handlers that execute CLI commands by delegating
//! to the application layer. Handlers are responsible for:
//!
//! - Parsing and validating input
//! - Calling application layer use cases
//! - Formatting responses
//! - Handling errors and presenting them to users
//!
//! # Handler Organization
//!
//! Handlers are organized by domain:
//! - `project_handlers`: Project management command handlers
//! - `entity_handlers`: Entity management command handlers
//! - `generation_handlers`: Code generation command handlers
//!
//! # Design Principles
//!
//! - Each handler processes one command type
//! - Handlers validate input before delegation
//! - Handlers delegate business logic to application layer
//! - Handlers format responses for CLI output
//! - Handlers convert errors to user-friendly messages

pub mod entity_handlers;
pub mod generation_handlers;
pub mod project_handlers;

// Re-export handler types
pub use entity_handlers::prelude::*;
pub use generation_handlers::prelude::*;
pub use project_handlers::prelude::*;

/// Base trait for command handlers
pub trait CommandHandler: Send + Sync {
    /// Execute the command and return a result
    fn execute(&self) -> Result<String, String>;
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::entity_handlers::prelude::*;
    pub use super::generation_handlers::prelude::*;
    pub use super::project_handlers::prelude::*;
    pub use super::CommandHandler;
}
