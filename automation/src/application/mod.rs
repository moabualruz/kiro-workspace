//! Application layer - Use case orchestration and command/query handling.
//!
//! This layer contains the application services, command handlers, query handlers,
//! and the command/event buses that orchestrate domain logic to fulfill user requests.
//! The application layer depends on the domain and infrastructure layers but is
//! independent of the presentation layer.
//!
//! # Architecture
//!
//! The application layer is organized into:
//! - **Commands**: Requests to perform actions
//! - **Queries**: Requests to retrieve data
//! - **Handlers**: Command and query handlers that process requests
//! - **DTOs**: Data transfer objects for request/response models
//! - **Services**: Application services that coordinate operations
//! - **Buses**: Command bus and event bus for dispatching and publishing
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::commands::CreateUserCommand;
//! use crate::application::handlers::CreateUserHandler;
//!
//! let handler = CreateUserHandler::new(user_repository, event_bus);
//! let command = CreateUserCommand::new(user_id, email);
//! let user = handler.handle(command)?;
//! ```

pub mod commands;
pub mod queries;
pub mod handlers;
pub mod dtos;
pub mod services;
pub mod command_bus;
pub mod event_bus;

pub use command_bus::CommandBus;
pub use event_bus::EventBus;

pub mod prelude {
    pub use super::{CommandBus, EventBus};
}
