//! Error handling and conversion.
//!
//! This module is responsible for converting domain and application layer errors
//! into user-friendly error messages for display in the CLI.
//!
//! # Error Conversion
//!
//! The error handler converts errors from lower layers into appropriate CLI output:
//!
//! - Domain errors → User-friendly messages with suggestions
//! - Application errors → Contextual error messages
//! - Infrastructure errors → Generic error messages (don't expose internals)
//!
//! # Logging
//!
//! All errors are logged with full context for debugging, while users see
//! simplified, actionable error messages.
//!
//! # Implementation
//!
//! - `error_handler_impl`: Default error handler implementation

pub mod error_handler_impl;

// Re-export implementation
pub use error_handler_impl::DefaultErrorHandler;

/// Error handler trait
pub trait ErrorHandler: Send + Sync {
    /// Convert an error to a user-friendly message
    fn handle_error(&self, error: &str) -> String;
    
    /// Log an error with context
    fn log_error(&self, error: &str, context: &str);
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::ErrorHandler;
    pub use super::DefaultErrorHandler;
}
