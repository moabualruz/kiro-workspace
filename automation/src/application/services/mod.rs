//! Application services for the application layer.
//!
//! Application services coordinate command/query execution with event publishing
//! and transaction management. They provide the main entry points for use cases.
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::services::ApplicationService;
//! use crate::application::{CommandBus, EventBus};
//! use std::sync::Arc;
//!
//! let command_bus = Arc::new(CommandBus::new());
//! let event_bus = Arc::new(EventBus::new());
//! let service = ApplicationService::new(command_bus, event_bus);
//! ```

pub mod application_service;

pub use application_service::ApplicationService;

/// Base trait for application services.
pub trait ApplicationServiceTrait: Send + Sync {
    /// Returns the service type name for logging and debugging.
    fn service_type(&self) -> &'static str;
}
