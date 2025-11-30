//! CLI Command Bus Integration Layer
//!
//! Provides integration between the CLI layer and the application command bus.
//! Handles conversion from CLI arguments to command objects and from command results
//! to CLI output, with proper error handling and display.
//!
//! # Architecture
//!
//! The CLI integration layer bridges the gap between:
//! - **CLI Input**: Command-line arguments parsed by the CLI parser
//! - **Commands**: Application-layer command objects
//! - **Results**: Command execution results
//! - **CLI Output**: User-friendly output formatting
//!
//! # Examples
//!
//! ```ignore
//! use crate::cli::command_bus_integration::CliCommandBusIntegration;
//! use crate::application::CommandBus;
//!
//! let integration = CliCommandBusIntegration::new(command_bus);
//! integration.display_result(result)?;
//! ```

use anyhow::Result;
use std::fmt;

use crate::application::errors::CommandError;
use crate::application::CommandBus;

/// CLI Command Bus Integration
///
/// Provides utilities for integrating CLI commands with the application command bus.
/// Handles conversion between CLI arguments and command objects, and formats results
/// for display to the user.
pub struct CliCommandBusIntegration {
    command_bus: CommandBus,
}

impl CliCommandBusIntegration {
    /// Creates a new CLI command bus integration instance
    ///
    /// # Arguments
    ///
    /// * `command_bus` - The command bus to use for dispatching commands
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::cli::command_bus_integration::CliCommandBusIntegration;
    /// use crate::application::CommandBus;
    ///
    /// let bus = CommandBus::new();
    /// let integration = CliCommandBusIntegration::new(bus);
    /// ```
    pub fn new(command_bus: CommandBus) -> Self {
        Self { command_bus }
    }

    /// Gets a reference to the command bus
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let bus = integration.command_bus();
    /// ```
    pub fn command_bus(&self) -> &CommandBus {
        &self.command_bus
    }

    /// Displays a command result to the user
    ///
    /// Formats the result in a user-friendly way and prints it to stdout.
    /// For errors, prints to stderr with appropriate formatting.
    ///
    /// # Arguments
    ///
    /// * `result` - The result to display
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let result = Ok("Command executed successfully");
    /// integration.display_result(&result)?;
    /// ```
    pub fn display_result<T: fmt::Display>(&self, result: &Result<T, CommandError>) -> Result<()> {
        match result {
            Ok(output) => {
                println!("{}", output);
                Ok(())
            },
            Err(error) => {
                eprintln!("Error: {}", self.format_error(error));
                Err(anyhow::anyhow!("{}", error))
            },
        }
    }

    /// Formats a command error for display
    ///
    /// Converts a CommandError into a user-friendly error message with context.
    ///
    /// # Arguments
    ///
    /// * `error` - The error to format
    ///
    /// # Returns
    ///
    /// A formatted error message string
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let error = CommandError::ValidationError {
    ///     command_type: "CreateUserCommand".to_string(),
    ///     reason: "Invalid input".to_string(),
    /// };
    /// let message = integration.format_error(&error);
    /// ```
    pub fn format_error(&self, error: &CommandError) -> String {
        match error {
            CommandError::ValidationError {
                command_type,
                reason,
            } => {
                format!("Validation failed for {}: {}", command_type, reason)
            },
            CommandError::ExecutionError {
                command_type,
                reason,
            } => {
                format!("Failed to execute {}: {}", command_type, reason)
            },
            CommandError::NotFound {
                command_type,
                resource_type,
                resource_id,
            } => {
                format!(
                    "{} not found for {}: {}",
                    resource_type, command_type, resource_id
                )
            },
            CommandError::Conflict {
                command_type,
                reason,
            } => {
                format!("Conflict in {}: {}", command_type, reason)
            },
            CommandError::HandlerNotFound { command_type } => {
                format!("No handler registered for command: {}", command_type)
            },
        }
    }

    /// Converts a command error to an anyhow error
    ///
    /// Useful for propagating command errors through the CLI layer.
    ///
    /// # Arguments
    ///
    /// * `error` - The command error to convert
    ///
    /// # Returns
    ///
    /// An anyhow error with the formatted error message
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let error = CommandError::ValidationError("Invalid input".to_string());
    /// let anyhow_error = integration.to_anyhow_error(&error);
    /// ```
    pub fn to_anyhow_error(&self, error: &CommandError) -> anyhow::Error {
        anyhow::anyhow!("{}", self.format_error(error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_integration_creation() {
        let bus = CommandBus::new();
        let integration = CliCommandBusIntegration::new(bus);
        assert_eq!(integration.command_bus().handler_count(), 0);
    }

    #[test]
    fn test_format_validation_error() {
        let bus = CommandBus::new();
        let integration = CliCommandBusIntegration::new(bus);
        let error = CommandError::ValidationError {
            command_type: "CreateUserCommand".to_string(),
            reason: "Invalid email".to_string(),
        };
        let formatted = integration.format_error(&error);
        assert!(formatted.contains("Validation failed"));
        assert!(formatted.contains("CreateUserCommand"));
        assert!(formatted.contains("Invalid email"));
    }

    #[test]
    fn test_format_execution_error() {
        let bus = CommandBus::new();
        let integration = CliCommandBusIntegration::new(bus);
        let error = CommandError::ExecutionError {
            command_type: "CreateUserCommand".to_string(),
            reason: "Database connection failed".to_string(),
        };
        let formatted = integration.format_error(&error);
        assert!(formatted.contains("Failed to execute"));
        assert!(formatted.contains("CreateUserCommand"));
        assert!(formatted.contains("Database connection failed"));
    }

    #[test]
    fn test_format_not_found_error() {
        let bus = CommandBus::new();
        let integration = CliCommandBusIntegration::new(bus);
        let error = CommandError::NotFound {
            command_type: "UpdateUserCommand".to_string(),
            resource_type: "User".to_string(),
            resource_id: "user-123".to_string(),
        };
        let formatted = integration.format_error(&error);
        assert!(formatted.contains("not found"));
        assert!(formatted.contains("User"));
        assert!(formatted.contains("user-123"));
    }

    #[test]
    fn test_format_conflict_error() {
        let bus = CommandBus::new();
        let integration = CliCommandBusIntegration::new(bus);
        let error = CommandError::Conflict {
            command_type: "CreateUserCommand".to_string(),
            reason: "Email already exists".to_string(),
        };
        let formatted = integration.format_error(&error);
        assert!(formatted.contains("Conflict"));
        assert!(formatted.contains("CreateUserCommand"));
        assert!(formatted.contains("Email already exists"));
    }

    #[test]
    fn test_format_handler_not_found_error() {
        let bus = CommandBus::new();
        let integration = CliCommandBusIntegration::new(bus);
        let error = CommandError::HandlerNotFound {
            command_type: "UnknownCommand".to_string(),
        };
        let formatted = integration.format_error(&error);
        assert!(formatted.contains("No handler registered"));
        assert!(formatted.contains("UnknownCommand"));
    }

    #[test]
    fn test_to_anyhow_error() {
        let bus = CommandBus::new();
        let integration = CliCommandBusIntegration::new(bus);
        let error = CommandError::ValidationError {
            command_type: "TestCommand".to_string(),
            reason: "Invalid input".to_string(),
        };
        let anyhow_error = integration.to_anyhow_error(&error);
        assert!(anyhow_error.to_string().contains("Validation"));
    }
}
