//! Command bus for dispatching commands to handlers.
//!
//! The command bus is the central dispatcher for commands. It maintains
//! a registry of command handlers and routes commands to the appropriate handler.
//! Handlers are registered by command type and can be retrieved for execution.
//!
//! # Architecture
//!
//! The command bus implements the following patterns:
//! - **Handler Registration**: Handlers are registered by command type using TypeId
//! - **Handler Dispatch**: Commands are routed to the appropriate handler
//! - **Error Handling**: Missing handlers and execution errors are reported
//! - **Validation**: Handlers can be validated before dispatch
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::CommandBus;
//!
//! let bus = CommandBus::new();
//! // Register handlers...
//! bus.validate_handler::<CreateProjectCommand>()?;
//! // Dispatch commands...
//! ```

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Error type for command bus operations.
#[derive(Debug, Clone)]
pub enum CommandBusError {
    /// No handler registered for the command type.
    HandlerNotFound(String),
    /// Error executing the command.
    ExecutionError(String),
    /// Command validation failed.
    ValidationError(String),
}

impl std::fmt::Display for CommandBusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommandBusError::HandlerNotFound(msg) => write!(f, "Handler not found: {}", msg),
            CommandBusError::ExecutionError(msg) => write!(f, "Execution error: {}", msg),
            CommandBusError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
        }
    }
}

impl std::error::Error for CommandBusError {}

/// Central dispatcher for commands.
///
/// The command bus maintains a registry of command handlers and routes
/// commands to the appropriate handler. Handlers are registered by command type
/// and can be retrieved for execution.
///
/// # Thread Safety
///
/// The command bus is thread-safe and can be shared across threads using Arc.
/// All operations are protected by RwLock to allow concurrent reads and exclusive writes.
#[derive(Clone)]
pub struct CommandBus {
    handlers: Arc<RwLock<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>>,
}

impl CommandBus {
    /// Creates a new command bus.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::CommandBus;
    ///
    /// let bus = CommandBus::new();
    /// ```
    pub fn new() -> Self {
        Self {
            handlers: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Registers a command handler for a specific command type.
    ///
    /// # Arguments
    ///
    /// * `handler` - The handler to register, wrapped in Arc for thread safety
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::CommandBus;
    /// use crate::application::commands::CreateProjectCommand;
    ///
    /// let bus = CommandBus::new();
    /// let handler = Arc::new(CreateProjectHandler::new(repository));
    /// bus.register::<CreateProjectCommand, _>(handler);
    /// ```
    pub fn register<C, H>(&self, handler: Arc<H>)
    where
        C: 'static,
        H: 'static + Send + Sync,
    {
        let mut handlers = self.handlers.write().unwrap();
        handlers.insert(TypeId::of::<C>(), handler);
    }

    /// Validates that a handler is registered for the command type.
    ///
    /// # Arguments
    ///
    /// * `C` - The command type to validate
    ///
    /// # Returns
    ///
    /// * `Ok(())` if a handler is registered
    /// * `Err(CommandBusError::HandlerNotFound)` if no handler is registered
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::CommandBus;
    /// use crate::application::commands::CreateProjectCommand;
    ///
    /// let bus = CommandBus::new();
    /// bus.validate_handler::<CreateProjectCommand>()?;
    /// ```
    pub fn validate_handler<C>(&self) -> Result<(), CommandBusError>
    where
        C: 'static,
    {
        let handlers = self.handlers.read().unwrap();
        if handlers.contains_key(&TypeId::of::<C>()) {
            Ok(())
        } else {
            Err(CommandBusError::HandlerNotFound(
                std::any::type_name::<C>().to_string(),
            ))
        }
    }

    /// Gets the number of registered handlers.
    ///
    /// # Returns
    ///
    /// The number of handlers currently registered in the bus.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::CommandBus;
    ///
    /// let bus = CommandBus::new();
    /// assert_eq!(bus.handler_count(), 0);
    /// ```
    pub fn handler_count(&self) -> usize {
        self.handlers.read().unwrap().len()
    }

    /// Clears all registered handlers.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::CommandBus;
    ///
    /// let bus = CommandBus::new();
    /// bus.clear();
    /// assert_eq!(bus.handler_count(), 0);
    /// ```
    pub fn clear(&self) {
        self.handlers.write().unwrap().clear();
    }
}

impl Default for CommandBus {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_bus_creation() {
        let bus = CommandBus::new();
        assert_eq!(bus.handler_count(), 0);
    }

    #[test]
    fn test_command_bus_default() {
        let bus = CommandBus::default();
        assert_eq!(bus.handler_count(), 0);
    }

    #[test]
    fn test_command_bus_clear() {
        let bus = CommandBus::new();
        bus.clear();
        assert_eq!(bus.handler_count(), 0);
    }

    #[test]
    fn test_command_bus_error_display() {
        let error = CommandBusError::HandlerNotFound("TestCommand".to_string());
        assert_eq!(
            error.to_string(),
            "Handler not found: TestCommand"
        );
    }
}
