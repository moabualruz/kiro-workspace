//! Error handler implementation.
//!
//! This module provides the concrete implementation of error handling,
//! converting domain and application errors to user-friendly messages.

use super::ErrorHandler;
use std::collections::HashMap;

/// Default error handler implementation
pub struct DefaultErrorHandler {
    error_messages: HashMap<String, String>,
}

impl DefaultErrorHandler {
    /// Create a new error handler with default messages
    pub fn new() -> Self {
        let mut error_messages = HashMap::new();

        // Domain errors
        error_messages.insert(
            "InvalidInput".to_string(),
            "The provided input is invalid. Please check your input and try again.".to_string(),
        );
        error_messages.insert(
            "NotFound".to_string(),
            "The requested resource was not found.".to_string(),
        );
        error_messages.insert(
            "AlreadyExists".to_string(),
            "The resource already exists.".to_string(),
        );
        error_messages.insert(
            "ValidationError".to_string(),
            "Validation failed. Please check your input.".to_string(),
        );

        // Application errors
        error_messages.insert(
            "CommandExecutionFailed".to_string(),
            "The command execution failed. Please try again.".to_string(),
        );
        error_messages.insert(
            "QueryExecutionFailed".to_string(),
            "The query execution failed. Please try again.".to_string(),
        );

        // Infrastructure errors
        error_messages.insert(
            "DatabaseError".to_string(),
            "A database error occurred. Please try again later.".to_string(),
        );
        error_messages.insert(
            "ConnectionError".to_string(),
            "A connection error occurred. Please check your network and try again.".to_string(),
        );

        Self { error_messages }
    }

    /// Register a custom error message
    pub fn register_error(&mut self, error_type: String, message: String) {
        self.error_messages.insert(error_type, message);
    }

    /// Get the user-friendly message for an error
    fn get_user_message(&self, error: &str) -> String {
        // Try to find a registered message for this error type
        for (error_type, message) in &self.error_messages {
            if error.contains(error_type) {
                return message.clone();
            }
        }

        // Default message for unknown errors
        "An unexpected error occurred. Please try again.".to_string()
    }
}

impl ErrorHandler for DefaultErrorHandler {
    fn handle_error(&self, error: &str) -> String {
        self.get_user_message(error)
    }

    fn log_error(&self, error: &str, context: &str) {
        // In a real implementation, this would log to a proper logging system
        eprintln!("[ERROR] {}: {}", context, error);
    }
}

impl Default for DefaultErrorHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handle_known_error() {
        let handler = DefaultErrorHandler::new();
        let result = handler.handle_error("InvalidInput");
        assert!(result.contains("invalid"));
    }

    #[test]
    fn test_handle_unknown_error() {
        let handler = DefaultErrorHandler::new();
        let result = handler.handle_error("UnknownError");
        assert!(result.contains("unexpected"));
    }

    #[test]
    fn test_register_custom_error() {
        let mut handler = DefaultErrorHandler::new();
        handler.register_error("CustomError".to_string(), "Custom message".to_string());
        let result = handler.handle_error("CustomError");
        assert_eq!(result, "Custom message");
    }

    #[test]
    fn test_log_error() {
        let handler = DefaultErrorHandler::new();
        // This should not panic
        handler.log_error("Test error", "test_context");
    }
}
