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
pub mod domain_event_handlers;
pub mod system_event_handlers;
pub mod integration_event_handlers;
pub mod handler_registry;
pub mod handler_error_tracking;
pub mod example_handlers;

#[cfg(test)]
mod event_handler_tests;

#[cfg(test)]
mod system_integration_tests;

pub use command_handlers::*;
pub use query_handlers::*;
pub use event_handlers::{
    EventHandler, LoggingEventHandler, ProjectEventHandler, EntityEventHandler,
    GenerationEventHandler,
};
pub use domain_event_handlers::{
    WorkspaceCreatedHandler as DomainWorkspaceCreatedHandler,
    WorkspaceUpdatedHandler, WorkspaceDeletedHandler,
    ProjectCreatedHandler, ProjectUpdatedHandler, ProjectDeletedHandler,
};
pub use system_event_handlers::{
    SystemStartedHandler as SystemStartedEventHandler,
    SystemShutdownHandler, ConfigurationChangedHandler, HealthCheckHandler,
};
pub use integration_event_handlers::{
    ExternalApiCalledHandler, WebhookReceivedHandler, IntegrationFailedHandler, IntegrationSucceededHandler,
};
pub use handler_registry::{HandlerRegistry, HandlerMetadata, HandlerRegistration};
pub use handler_error_tracking::{HandlerError, HandlerErrorTracker, HandlerMetrics};
pub use example_handlers::{
    WorkspaceCreatedHandler, SystemStartedHandler, ExternalServiceCalledHandler,
    IdempotentEventHandler,
};
