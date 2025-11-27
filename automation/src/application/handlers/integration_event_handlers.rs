//! Integration event handlers for event-driven architecture.
//!
//! This module provides handlers for integration events such as external API calls,
//! webhooks, and third-party service interactions. These handlers implement side effects
//! such as logging, monitoring, and error recovery.

use crate::application::event_bus::EventHandler;
use crate::domain::events::{
    ExternalApiCalledEvent, IntegrationFailedEvent, IntegrationSucceededEvent, WebhookReceivedEvent,
};
use std::any::Any;

/// Handler for external API called events.
pub struct ExternalApiCalledHandler;

impl ExternalApiCalledHandler {
    /// Creates a new ExternalApiCalledHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for ExternalApiCalledHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for ExternalApiCalledHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<ExternalApiCalledEvent>() {
            eprintln!(
                "ExternalApiCalledHandler: API called ({} {} {}, status: {})",
                evt.api_name, evt.method, evt.endpoint, evt.status_code
            );
            // In a real implementation, this would:
            // - Log API call metrics
            // - Update integration status
            // - Trigger alerts for failures
            // - Track API usage
            Ok(())
        } else {
            Err("Event is not an ExternalApiCalledEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "ExternalApiCalledHandler"
    }
}

/// Handler for webhook received events.
pub struct WebhookReceivedHandler;

impl WebhookReceivedHandler {
    /// Creates a new WebhookReceivedHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for WebhookReceivedHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for WebhookReceivedHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<WebhookReceivedEvent>() {
            eprintln!(
                "WebhookReceivedHandler: Webhook received ({} from {}, event: {})",
                evt.webhook_name, evt.source, evt.event_type
            );
            // In a real implementation, this would:
            // - Process webhook payload
            // - Update system state
            // - Trigger downstream actions
            // - Log webhook events
            Ok(())
        } else {
            Err("Event is not a WebhookReceivedEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "WebhookReceivedHandler"
    }
}

/// Handler for integration failed events.
pub struct IntegrationFailedHandler;

impl IntegrationFailedHandler {
    /// Creates a new IntegrationFailedHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for IntegrationFailedHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for IntegrationFailedHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<IntegrationFailedEvent>() {
            eprintln!(
                "IntegrationFailedHandler: Integration failed ({}: {}, retry: {})",
                evt.service_name, evt.error_message, evt.retry_count
            );
            // In a real implementation, this would:
            // - Log error details
            // - Trigger retry logic
            // - Send alerts
            // - Update integration status
            Ok(())
        } else {
            Err("Event is not an IntegrationFailedEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "IntegrationFailedHandler"
    }
}

/// Handler for integration succeeded events.
pub struct IntegrationSucceededHandler;

impl IntegrationSucceededHandler {
    /// Creates a new IntegrationSucceededHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for IntegrationSucceededHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for IntegrationSucceededHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(evt) = event.downcast_ref::<IntegrationSucceededEvent>() {
            eprintln!(
                "IntegrationSucceededHandler: Integration succeeded ({}: {})",
                evt.service_name, evt.result_summary
            );
            // In a real implementation, this would:
            // - Log success metrics
            // - Update integration status
            // - Clear any error states
            // - Trigger downstream actions
            Ok(())
        } else {
            Err("Event is not an IntegrationSucceededEvent".to_string())
        }
    }

    fn name(&self) -> &str {
        "IntegrationSucceededHandler"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_external_api_called_handler_creation() {
        let handler = ExternalApiCalledHandler::new();
        assert_eq!(handler.name(), "ExternalApiCalledHandler");
    }

    #[test]
    fn test_external_api_called_handler_default() {
        let handler = ExternalApiCalledHandler::default();
        assert_eq!(handler.name(), "ExternalApiCalledHandler");
    }

    #[test]
    fn test_webhook_received_handler_creation() {
        let handler = WebhookReceivedHandler::new();
        assert_eq!(handler.name(), "WebhookReceivedHandler");
    }

    #[test]
    fn test_integration_failed_handler_creation() {
        let handler = IntegrationFailedHandler::new();
        assert_eq!(handler.name(), "IntegrationFailedHandler");
    }

    #[test]
    fn test_integration_succeeded_handler_creation() {
        let handler = IntegrationSucceededHandler::new();
        assert_eq!(handler.name(), "IntegrationSucceededHandler");
    }

    #[test]
    fn test_external_api_called_handler_handles_event() {
        use chrono::Utc;

        let handler = ExternalApiCalledHandler::new();
        let event = ExternalApiCalledEvent {
            integration_id: "int-123".to_string(),
            api_name: "GitHub API".to_string(),
            endpoint: "/repos".to_string(),
            method: "GET".to_string(),
            status_code: 200,
            timestamp: Utc::now(),
        };

        let result = handler.handle(&event);
        assert!(result.is_ok());
    }

    #[test]
    fn test_external_api_called_handler_rejects_wrong_event() {
        let handler = ExternalApiCalledHandler::new();
        let wrong_event = "not an event";

        let result = handler.handle(&wrong_event);
        assert!(result.is_err());
    }

    #[test]
    fn test_webhook_received_handler_handles_event() {
        use chrono::Utc;

        let handler = WebhookReceivedHandler::new();
        let event = WebhookReceivedEvent {
            integration_id: "int-123".to_string(),
            webhook_name: "push_webhook".to_string(),
            source: "GitHub".to_string(),
            event_type: "push".to_string(),
            timestamp: Utc::now(),
        };

        let result = handler.handle(&event);
        assert!(result.is_ok());
    }

    #[test]
    fn test_integration_failed_handler_handles_event() {
        use chrono::Utc;

        let handler = IntegrationFailedHandler::new();
        let event = IntegrationFailedEvent {
            integration_id: "int-123".to_string(),
            service_name: "GitHub API".to_string(),
            error_message: "Connection timeout".to_string(),
            retry_count: 1,
            timestamp: Utc::now(),
        };

        let result = handler.handle(&event);
        assert!(result.is_ok());
    }

    #[test]
    fn test_integration_succeeded_handler_handles_event() {
        use chrono::Utc;

        let handler = IntegrationSucceededHandler::new();
        let event = IntegrationSucceededEvent {
            integration_id: "int-123".to_string(),
            service_name: "GitHub API".to_string(),
            result_summary: "Successfully fetched 10 repositories".to_string(),
            timestamp: Utc::now(),
        };

        let result = handler.handle(&event);
        assert!(result.is_ok());
    }
}
