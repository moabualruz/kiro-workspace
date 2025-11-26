//! Layer integration and dependency injection.
//!
//! This module is responsible for wiring up all layers and setting up
//! dependency injection for the application.

use crate::interface::cli::formatters::prelude::*;
use crate::interface::error_handler::prelude::*;
use crate::interface::event_listeners::prelude::*;
use std::sync::Arc;

/// Application context containing all wired dependencies
pub struct ApplicationContext {
    /// Error handler for converting errors to user-friendly messages
    pub error_handler: Arc<dyn ErrorHandler>,
    
    /// Output formatter for formatting responses
    pub formatter: Arc<dyn OutputFormatter>,
    
    /// Event listeners for handling domain events
    pub event_listeners: Vec<Arc<dyn EventListener>>,
}

impl ApplicationContext {
    /// Create a new application context with default configuration
    pub fn new() -> Self {
        Self {
            error_handler: Arc::new(DefaultErrorHandler::new()),
            formatter: Arc::new(TextFormatter::new()),
            event_listeners: vec![
                Arc::new(LoggingEventListener::new()),
                Arc::new(NotificationEventListener::new()),
            ],
        }
    }

    /// Create a new application context with JSON output format
    pub fn with_json_format() -> Self {
        Self {
            error_handler: Arc::new(DefaultErrorHandler::new()),
            formatter: Arc::new(JsonFormatter::new()),
            event_listeners: vec![
                Arc::new(LoggingEventListener::new()),
                Arc::new(NotificationEventListener::new()),
            ],
        }
    }

    /// Create a new application context with custom error handler
    pub fn with_error_handler(error_handler: Arc<dyn ErrorHandler>) -> Self {
        Self {
            error_handler,
            formatter: Arc::new(TextFormatter::new()),
            event_listeners: vec![
                Arc::new(LoggingEventListener::new()),
                Arc::new(NotificationEventListener::new()),
            ],
        }
    }

    /// Add an event listener to the context
    pub fn add_event_listener(&mut self, listener: Arc<dyn EventListener>) {
        self.event_listeners.push(listener);
    }

    /// Publish an event to all registered listeners
    pub fn publish_event(&self, event_type: &str, event_data: &str) -> Result<(), String> {
        for listener in &self.event_listeners {
            listener.on_event(event_type, event_data)?;
        }
        Ok(())
    }

    /// Handle an error and return a formatted message
    pub fn handle_error(&self, error: &str) -> String {
        let user_message = self.error_handler.handle_error(error);
        self.formatter.format_error(&user_message)
    }

    /// Format a success response
    pub fn format_success(&self, message: &str) -> String {
        self.formatter.format_success(message)
    }
}

impl Default for ApplicationContext {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_default_context() {
        let context = ApplicationContext::new();
        assert_eq!(context.event_listeners.len(), 2);
    }

    #[test]
    fn test_create_json_context() {
        let context = ApplicationContext::with_json_format();
        assert_eq!(context.formatter.format(), OutputFormat::Json);
    }

    #[test]
    fn test_publish_event() {
        let context = ApplicationContext::new();
        let result = context.publish_event("TestEvent", "test data");
        assert!(result.is_ok());
    }

    #[test]
    fn test_handle_error() {
        let context = ApplicationContext::new();
        let result = context.handle_error("InvalidInput");
        assert!(!result.is_empty());
    }

    #[test]
    fn test_format_success() {
        let context = ApplicationContext::new();
        let result = context.format_success("Operation completed");
        assert!(result.contains("Operation completed"));
    }
}
