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
//! # Command Bus Pattern
//!
//! The command bus provides centralized command dispatch:
//!
//! ```ignore
//! use crate::application::CommandBus;
//! use crate::application::commands::CreateProjectCommand;
//! use std::sync::Arc;
//!
//! let command_bus = Arc::new(CommandBus::new());
//! let command = CreateProjectCommand::new("my-project".to_string(), ...);
//! let result = command_bus.dispatch(command)?;
//! ```
//!
//! # Event Bus Pattern
//!
//! The event bus enables event-driven communication:
//!
//! ```ignore
//! use crate::application::EventBus;
//! use crate::domain::events::DomainEvent;
//! use std::sync::Arc;
//!
//! let event_bus = Arc::new(EventBus::new());
//! // Subscribe to events
//! event_bus.subscribe::<MyEvent, MyEventHandler>(handler);
//! // Publish events
//! event_bus.publish(&event)?;
//! ```
//!
//! # Query Bus Pattern
//!
//! The query bus handles read operations:
//!
//! ```ignore
//! use crate::application::QueryBus;
//! use crate::application::queries::GetProjectQuery;
//! use std::sync::Arc;
//!
//! let query_bus = Arc::new(QueryBus::new());
//! let query = GetProjectQuery::new("project-123".to_string());
//! let result = query_bus.dispatch(query)?;
//! ```

pub mod command_bus;
pub mod commands;
pub mod dtos;
pub mod errors;
pub mod event_bus;
pub mod event_chain;
pub mod handlers;
pub mod pub_sub;
pub mod queries;
pub mod query_bus;
pub mod services;
pub mod validation;

pub use command_bus::CommandBus;
pub use errors::{CommandError, QueryError};
pub use event_bus::EventBus;
pub use event_chain::{EventChain, EventChainContext};
pub use pub_sub::{Publisher, SimplePublisher, SimpleSubscriber, Subscriber};
pub use query_bus::QueryBus;

pub mod prelude {
    pub use super::{
        CommandBus, CommandError, EventBus, Publisher, QueryBus, QueryError, Subscriber,
    };
}

#[cfg(test)]
mod command_bus_tests;
