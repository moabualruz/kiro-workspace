//! Interface layer - User-facing interfaces and external communication.
//!
//! This module contains the presentation layer components including CLI commands,
//! response formatting, error handling, and event listeners. The interface layer
//! is responsible for handling user interaction and delegating to the application layer.
//!
//! # Architecture
//!
//! The interface layer is organized into four main components:
//!
//! - **CLI**: Command-line interface with command definitions, parsers, and formatters
//! - **Error Handler**: Conversion of domain/application errors to user-friendly messages
//! - **Event Listeners**: Listeners for domain events that trigger side effects
//! - **Integration**: Dependency injection and layer wiring
//!
//! # Dependency Rules
//!
//! The interface layer depends on:
//! - Application layer (for use case orchestration)
//! - Domain layer (for domain types and events)
//!
//! The interface layer SHALL NOT depend on:
//! - Infrastructure layer (access only through application layer)
//! - Other interface components (except through public APIs)

pub mod cli;
pub mod error_handler;
pub mod event_listeners;
pub mod integration;

// Re-export public types for simplified imports
pub use cli::CliCommand;
pub use error_handler::ErrorHandler;
pub use event_listeners::EventListener;
pub use integration::ApplicationContext;

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::cli::prelude::*;
    pub use super::error_handler::prelude::*;
    pub use super::event_listeners::prelude::*;
    pub use super::integration::ApplicationContext;
}
