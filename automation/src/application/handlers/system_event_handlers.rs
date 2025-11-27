//! System event handlers for event-driven architecture.
//!
//! This module provides handlers for system-level events such as startup,
//! shutdown, and configuration changes. These handlers implement side effects
//! such as logging, monitoring, and system state management.

use crate::application::event_bus::EventHandler;
use crate::domain::events::{
    SystemStartedEvent, SystemShutdownEvent, ConfigurationChangedEvent, HealthCheckEvent,
};
use std::any::Any;

/// Handler for system started events.
pub struct SystemStartedHandler;

impl SystemStartedHandler {
    /// Creates a new SystemStartedHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for SystemStartedHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for SystemStartedHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<SystemStartedEvent>() {
            eprintln!(
                "SystemStartedHandler: System started (version: {}, ID: {})",
                evt.version, evt.system_id
            );
            // In a real implementation, this would:
            // - Initialize system services
            // - Load configuration
            // - Start monitoring
            // - Log startup metrics
            Ok(())
        } else {
            Err("Event is not a SystemStartedEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "SystemStartedHandler"
    }
}

/// Handler for system shutdown events.
pub struct SystemShutdownHandler;

impl SystemShutdownHandler {
    /// Creates a new SystemShutdownHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for SystemShutdownHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for SystemShutdownHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<SystemShutdownEvent>() {
            eprintln!(
                "SystemShutdownHandler: System shutdown (reason: {}, ID: {})",
                evt.reason, evt.system_id
            );
            // In a real implementation, this would:
            // - Gracefully shutdown services
            // - Flush pending operations
            // - Close connections
            // - Log shutdown metrics
            Ok(())
        } else {
            Err("Event is not a SystemShutdownEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "SystemShutdownHandler"
    }
}

/// Handler for configuration changed events.
pub struct ConfigurationChangedHandler;

impl ConfigurationChangedHandler {
    /// Creates a new ConfigurationChangedHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for ConfigurationChangedHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for ConfigurationChangedHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<ConfigurationChangedEvent>() {
            eprintln!(
                "ConfigurationChangedHandler: Configuration changed (key: {}, {} -> {})",
                evt.config_key, evt.old_value, evt.new_value
            );
            // In a real implementation, this would:
            // - Update system configuration
            // - Notify affected services
            // - Log configuration changes
            // - Validate new configuration
            Ok(())
        } else {
            Err("Event is not a ConfigurationChangedEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "ConfigurationChangedHandler"
    }
}

/// Handler for health check events.
pub struct HealthCheckHandler;

impl HealthCheckHandler {
    /// Creates a new HealthCheckHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for HealthCheckHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for HealthCheckHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<HealthCheckEvent>() {
            eprintln!(
                "HealthCheckHandler: Health check (status: {}, ID: {})",
                evt.status, evt.system_id
            );
            // In a real implementation, this would:
            // - Update health status
            // - Trigger alerts if unhealthy
            // - Log health metrics
            // - Update monitoring systems
            Ok(())
        } else {
            Err("Event is not a HealthCheckEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "HealthCheckHandler"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_system_started_handler_creation() {
        let handler = SystemStartedHandler::new();
        assert_eq!(handler.name(), "SystemStartedHandler");
    }

    #[test]
    fn test_system_started_handler_default() {
        let handler = SystemStartedHandler::default();
        assert_eq!(handler.name(), "SystemStartedHandler");
    }

    #[test]
    fn test_system_shutdown_handler_creation() {
        let handler = SystemShutdownHandler::new();
        assert_eq!(handler.name(), "SystemShutdownHandler");
    }

    #[test]
    fn test_configuration_changed_handler_creation() {
        let handler = ConfigurationChangedHandler::new();
        assert_eq!(handler.name(), "ConfigurationChangedHandler");
    }

    #[test]
    fn test_health_check_handler_creation() {
        let handler = HealthCheckHandler::new();
        assert_eq!(handler.name(), "HealthCheckHandler");
    }

    #[test]
    fn test_system_started_handler_handles_event() {
        use chrono::Utc;

        let handler = SystemStartedHandler::new();
        let event = SystemStartedEvent {
            system_id: "sys-123".to_string(),
            version: "1.0.0".to_string(),
            timestamp: Utc::now(),
        };

        let result = handler.handle(&event);
        assert!(result.is_ok());
    }

    #[test]
    fn test_system_started_handler_rejects_wrong_event() {
        let handler = SystemStartedHandler::new();
        let wrong_event = "not an event";

        let result = handler.handle(&wrong_event);
        assert!(result.is_err());
    }

    #[test]
    fn test_system_shutdown_handler_handles_event() {
        use chrono::Utc;

        let handler = SystemShutdownHandler::new();
        let event = SystemShutdownEvent {
            system_id: "sys-123".to_string(),
            reason: "Maintenance".to_string(),
            timestamp: Utc::now(),
        };

        let result = handler.handle(&event);
        assert!(result.is_ok());
    }

    #[test]
    fn test_configuration_changed_handler_handles_event() {
        use chrono::Utc;

        let handler = ConfigurationChangedHandler::new();
        let event = ConfigurationChangedEvent {
            system_id: "sys-123".to_string(),
            config_key: "log_level".to_string(),
            old_value: "INFO".to_string(),
            new_value: "DEBUG".to_string(),
            timestamp: Utc::now(),
        };

        let result = handler.handle(&event);
        assert!(result.is_ok());
    }

    #[test]
    fn test_health_check_handler_handles_event() {
        use chrono::Utc;

        let handler = HealthCheckHandler::new();
        let event = HealthCheckEvent {
            system_id: "sys-123".to_string(),
            status: "healthy".to_string(),
            timestamp: Utc::now(),
        };

        let result = handler.handle(&event);
        assert!(result.is_ok());
    }
}
