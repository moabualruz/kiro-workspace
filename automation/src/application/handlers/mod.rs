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
pub mod domain_event_handlers;
pub mod event_handlers;
pub mod example_handlers;
pub mod handler_error_tracking;
pub mod handler_registry;
pub mod integration_event_handlers;
pub mod query_handlers;
pub mod system_event_handlers;

#[cfg(test)]
mod event_handler_tests;

#[cfg(test)]
mod system_integration_tests;

pub use command_handlers::*;
pub use domain_event_handlers::{
    ProjectCreatedHandler, ProjectDeletedHandler, ProjectUpdatedHandler,
    WorkspaceCreatedHandler as DomainWorkspaceCreatedHandler, WorkspaceDeletedHandler,
    WorkspaceUpdatedHandler,
};
pub use event_handlers::{
    EntityEventHandler, EventHandler, GenerationEventHandler, LoggingEventHandler,
    ProjectEventHandler,
};
pub use example_handlers::{
    ExternalServiceCalledHandler, IdempotentEventHandler, SystemStartedHandler,
    WorkspaceCreatedHandler,
};
pub use handler_error_tracking::{HandlerError, HandlerErrorTracker, HandlerMetrics};
pub use handler_registry::{HandlerMetadata, HandlerRegistration, HandlerRegistry};
pub use integration_event_handlers::{
    ExternalApiCalledHandler, IntegrationFailedHandler, IntegrationSucceededHandler,
    WebhookReceivedHandler,
};
pub use query_handlers::*;
pub use system_event_handlers::{
    ConfigurationChangedHandler, HealthCheckHandler, SystemShutdownHandler,
    SystemStartedHandler as SystemStartedEventHandler,
};
