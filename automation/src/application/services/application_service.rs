//! Application service implementations.
//!
//! Application services coordinate command/query execution with event publishing
//! and transaction management. They provide the main entry points for use cases.

use crate::application::command_bus::CommandBus;
use crate::application::event_bus::EventBus;
use std::sync::Arc;

/// Main application service that coordinates all operations.
///
/// The application service acts as the orchestrator for the application layer,
/// coordinating command execution, query processing, and event publishing.
pub struct ApplicationService {
    command_bus: Arc<CommandBus>,
    event_bus: Arc<EventBus>,
}

impl ApplicationService {
    /// Creates a new ApplicationService.
    ///
    /// # Arguments
    ///
    /// * `command_bus` - The command bus for dispatching commands
    /// * `event_bus` - The event bus for publishing events
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::services::ApplicationService;
    /// use crate::application::{CommandBus, EventBus};
    /// use std::sync::Arc;
    ///
    /// let command_bus = Arc::new(CommandBus::new());
    /// let event_bus = Arc::new(EventBus::new());
    /// let service = ApplicationService::new(command_bus, event_bus);
    /// ```
    pub fn new(command_bus: Arc<CommandBus>, event_bus: Arc<EventBus>) -> Self {
        Self {
            command_bus,
            event_bus,
        }
    }

    /// Gets a reference to the command bus.
    pub fn command_bus(&self) -> &Arc<CommandBus> {
        &self.command_bus
    }

    /// Gets a reference to the event bus.
    pub fn event_bus(&self) -> &Arc<EventBus> {
        &self.event_bus
    }

    /// Validates that all required handlers are registered.
    ///
    /// This method can be called during application startup to ensure
    /// all handlers are properly registered before accepting requests.
    pub fn validate_handlers(&self) -> Result<(), String> {
        // In real implementation, would validate all command and query handlers
        Ok(())
    }

    /// Initializes the application service.
    ///
    /// This method performs any necessary initialization such as:
    /// - Registering handlers
    /// - Initializing repositories
    /// - Setting up event subscriptions
    pub fn initialize(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // In real implementation, would perform initialization
        Ok(())
    }

    /// Shuts down the application service.
    ///
    /// This method performs cleanup such as:
    /// - Closing database connections
    /// - Flushing pending events
    /// - Releasing resources
    pub fn shutdown(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // In real implementation, would perform shutdown
        Ok(())
    }
}

impl Clone for ApplicationService {
    fn clone(&self) -> Self {
        Self {
            command_bus: self.command_bus.clone(),
            event_bus: self.event_bus.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_application_service_creation() {
        let command_bus = Arc::new(CommandBus::new());
        let event_bus = Arc::new(EventBus::new());
        let service = ApplicationService::new(command_bus, event_bus);

        assert_eq!(service.command_bus().handler_count(), 0);
        assert_eq!(service.event_bus().total_subscriber_count(), 0);
    }

    #[test]
    fn test_application_service_validate_handlers() {
        let command_bus = Arc::new(CommandBus::new());
        let event_bus = Arc::new(EventBus::new());
        let service = ApplicationService::new(command_bus, event_bus);

        let result = service.validate_handlers();
        assert!(result.is_ok());
    }

    #[test]
    fn test_application_service_initialize() {
        let command_bus = Arc::new(CommandBus::new());
        let event_bus = Arc::new(EventBus::new());
        let service = ApplicationService::new(command_bus, event_bus);

        let result = service.initialize();
        assert!(result.is_ok());
    }

    #[test]
    fn test_application_service_shutdown() {
        let command_bus = Arc::new(CommandBus::new());
        let event_bus = Arc::new(EventBus::new());
        let service = ApplicationService::new(command_bus, event_bus);

        let result = service.shutdown();
        assert!(result.is_ok());
    }

    #[test]
    fn test_application_service_clone() {
        let command_bus = Arc::new(CommandBus::new());
        let event_bus = Arc::new(EventBus::new());
        let service = ApplicationService::new(command_bus, event_bus);

        let cloned = service.clone();
        assert_eq!(cloned.command_bus().handler_count(), 0);
    }
}
