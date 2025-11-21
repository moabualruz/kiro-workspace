//! Event-Driven Architecture Demo
//!
//! This library demonstrates event-driven patterns in Rust using async/await and channels.
//! It includes:
//!
//! - Event definitions and event bus
//! - Async event handlers
//! - Pub/sub pattern with tokio channels
//! - Event-driven workflows

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::mpsc;

/// Event bus error types
#[derive(Error, Debug)]
pub enum EventBusError {
    #[error("Failed to send event: {0}")]
    SendError(String),
    #[error("Handler error: {0}")]
    HandlerError(String),
}

/// Core event trait
pub trait Event: Send + Sync + 'static {
    /// Get event name
    fn name(&self) -> &str;
}

/// User-related events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserCreatedEvent {
    pub user_id: u64,
    pub username: String,
    pub email: String,
}

impl Event for UserCreatedEvent {
    fn name(&self) -> &str {
        "user.created"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserDeletedEvent {
    pub user_id: u64,
}

impl Event for UserDeletedEvent {
    fn name(&self) -> &str {
        "user.deleted"
    }
}

/// Order-related events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderCreatedEvent {
    pub order_id: u64,
    pub user_id: u64,
    pub amount: f64,
}

impl Event for OrderCreatedEvent {
    fn name(&self) -> &str {
        "order.created"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderCompletedEvent {
    pub order_id: u64,
}

impl Event for OrderCompletedEvent {
    fn name(&self) -> &str {
        "order.completed"
    }
}

/// Event handler trait
pub trait EventHandler: Send + Sync {
    /// Handle an event (synchronous for simplicity)
    fn handle(&self, event: &dyn std::any::Any) -> Result<(), EventBusError>;

    /// Get handler name
    fn name(&self) -> &str;
}

/// Simple event bus using channels
pub struct EventBus {
    tx: mpsc::UnboundedSender<Arc<dyn std::any::Any + Send + Sync>>,
}

impl EventBus {
    /// Create a new event bus
    pub fn new() -> (Self, EventBusReceiver) {
        let (tx, rx) = mpsc::unbounded_channel();
        (Self { tx }, EventBusReceiver { rx })
    }

    /// Publish an event
    pub fn publish<E: Event>(&self, event: E) -> Result<(), EventBusError> {
        let boxed: Arc<dyn std::any::Any + Send + Sync> = Arc::new(event);
        self.tx
            .send(boxed)
            .map_err(|e| EventBusError::SendError(e.to_string()))
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new().0
    }
}

/// Event bus receiver for consuming events
pub struct EventBusReceiver {
    rx: mpsc::UnboundedReceiver<Arc<dyn std::any::Any + Send + Sync>>,
}

impl EventBusReceiver {
    /// Receive the next event
    pub async fn recv(&mut self) -> Option<Arc<dyn std::any::Any + Send + Sync>> {
        self.rx.recv().await
    }
}

/// Example event handlers

pub struct EmailNotificationHandler;

impl EventHandler for EmailNotificationHandler {
    fn handle(&self, event: &dyn std::any::Any) -> Result<(), EventBusError> {
        if let Some(e) = event.downcast_ref::<UserCreatedEvent>() {
            println!(
                "[EMAIL] Sending welcome email to {} ({})",
                e.username, e.email
            );
            Ok(())
        } else if let Some(e) = event.downcast_ref::<OrderCreatedEvent>() {
            println!("[EMAIL] Sending order confirmation for order {}", e.order_id);
            Ok(())
        } else {
            Ok(())
        }
    }

    fn name(&self) -> &str {
        "email-notification"
    }
}

pub struct LoggingHandler;

impl EventHandler for LoggingHandler {
    fn handle(&self, event: &dyn std::any::Any) -> Result<(), EventBusError> {
        if let Some(e) = event.downcast_ref::<UserCreatedEvent>() {
            println!("[LOG] User created: {} ({})", e.user_id, e.username);
        } else if let Some(e) = event.downcast_ref::<UserDeletedEvent>() {
            println!("[LOG] User deleted: {}", e.user_id);
        } else if let Some(e) = event.downcast_ref::<OrderCreatedEvent>() {
            println!("[LOG] Order created: {} (${:.2})", e.order_id, e.amount);
        } else if let Some(e) = event.downcast_ref::<OrderCompletedEvent>() {
            println!("[LOG] Order completed: {}", e.order_id);
        }
        Ok(())
    }

    fn name(&self) -> &str {
        "logging"
    }
}

pub struct AnalyticsHandler;

impl EventHandler for AnalyticsHandler {
    fn handle(&self, event: &dyn std::any::Any) -> Result<(), EventBusError> {
        if let Some(e) = event.downcast_ref::<UserCreatedEvent>() {
            println!("[ANALYTICS] Tracking new user signup: {}", e.user_id);
        } else if let Some(e) = event.downcast_ref::<OrderCreatedEvent>() {
            println!("[ANALYTICS] Tracking order value: ${:.2}", e.amount);
        }
        Ok(())
    }

    fn name(&self) -> &str {
        "analytics"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_bus_creation() {
        let (bus, _rx) = EventBus::new();
        let event = UserCreatedEvent {
            user_id: 1,
            username: "alice".to_string(),
            email: "alice@example.com".to_string(),
        };
        assert!(bus.publish(event).is_ok());
    }

    #[test]
    fn test_event_publishing() {
        let (bus, _rx) = EventBus::new();
        let event = UserCreatedEvent {
            user_id: 1,
            username: "bob".to_string(),
            email: "bob@example.com".to_string(),
        };

        assert!(bus.publish(event).is_ok());
    }

    #[test]
    fn test_multiple_events() {
        let (bus, _rx) = EventBus::new();

        let event1 = UserCreatedEvent {
            user_id: 1,
            username: "alice".to_string(),
            email: "alice@example.com".to_string(),
        };

        let event2 = OrderCreatedEvent {
            order_id: 100,
            user_id: 1,
            amount: 99.99,
        };

        assert!(bus.publish(event1).is_ok());
        assert!(bus.publish(event2).is_ok());
    }
}
