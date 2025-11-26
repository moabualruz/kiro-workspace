//! Command and query handlers for the application layer.
//!
//! Handlers process commands and queries by orchestrating domain logic
//! and coordinating with infrastructure services. Each handler should
//! have a single responsibility and use dependency injection for
//! external dependencies.
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::handlers::CreateUserHandler;
//! use crate::application::commands::CreateUserCommand;
//!
//! let handler = CreateUserHandler::new(user_repository, event_bus);
//! let command = CreateUserCommand::new(user_id, email);
//! let user = handler.handle(command)?;
//! ```

pub mod command_handlers;
pub mod query_handlers;
pub mod event_handlers;

pub use command_handlers::*;
pub use query_handlers::*;
pub use event_handlers::{
    EventHandler, LoggingEventHandler, ProjectEventHandler, EntityEventHandler,
    GenerationEventHandler,
};
