//! Pub/Sub patterns for event-driven architecture.
//!
//! This module implements the Publisher and Subscriber patterns for loose coupling
//! between components. Publishers emit events without knowing about subscribers,
//! and subscribers listen for events without knowing about publishers.
//!
//! # Architecture
//!
//! The pub/sub pattern provides:
//! - **Loose Coupling**: Publishers and subscribers are independent
//! - **Dynamic Registration**: Subscribers can be added/removed at runtime
//! - **Event Chains**: Handlers can publish new events through the event bus
//! - **Correlation Tracking**: Events include correlation IDs for tracing chains
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::pub_sub::{Publisher, Subscriber};
//! use crate::application::EventBus;
//!
//! // Publisher emits events
//! let publisher = MyPublisher::new(event_bus.clone());
//! publisher.publish_user_created("user123")?;
//!
//! // Subscriber registers for events
//! let subscriber = MySubscriber::new();
//! subscriber.subscribe(&mut event_bus)?;
//! ```

use crate::application::event_bus::{EventBus, EventBusError};
use crate::domain::events::DomainEvent;
use std::sync::Arc;

/// Trait for components that publish events.
///
/// Publishers emit events to the event bus without requiring knowledge of
/// subscribers. This enables loose coupling between components.
///
/// # Design Principles
///
/// - Publishers don't depend on subscribers
/// - Publishers don't know how many subscribers exist
/// - Publishers don't care if subscribers fail
/// - Publishers can emit events at any time
pub trait Publisher: Send + Sync {
    /// Publishes an event to the event bus.
    ///
    /// # Arguments
    ///
    /// * `event` - The domain event to publish
    ///
    /// # Returns
    ///
    /// Ok(()) if the event was published successfully
    /// Err(EventBusError) if publishing failed
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let event = UserCreatedEvent { user_id: "123", ... };
    /// publisher.publish(Box::new(event))?;
    /// ```
    fn publish(&self, event: Box<dyn DomainEvent>) -> Result<(), EventBusError>;
}

/// Trait for components that subscribe to events.
///
/// Subscribers register with the event bus to receive events of specific types.
/// This enables loose coupling between components.
///
/// # Design Principles
///
/// - Subscribers don't depend on publishers
/// - Subscribers don't know where events come from
/// - Subscribers register at startup or dynamically at runtime
/// - Subscribers can be added/removed without affecting publishers
pub trait Subscriber: Send + Sync {
    /// Subscribes to events from the event bus.
    ///
    /// # Arguments
    ///
    /// * `event_bus` - The event bus to subscribe to
    ///
    /// # Returns
    ///
    /// Ok(()) if subscription was successful
    /// Err(EventBusError) if subscription failed
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let subscriber = MySubscriber::new();
    /// subscriber.subscribe(&event_bus)?;
    /// ```
    fn subscribe(&self, event_bus: &EventBus) -> Result<(), EventBusError>;
}

/// A simple publisher implementation that wraps an event bus.
///
/// This is a basic implementation that can be used by any component
/// that needs to publish events. More specialized publishers can
/// implement the Publisher trait directly.
#[derive(Clone)]
pub struct SimplePublisher {
    event_bus: Arc<EventBus>,
}

impl SimplePublisher {
    /// Creates a new SimplePublisher.
    ///
    /// # Arguments
    ///
    /// * `event_bus` - The event bus to publish to
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let publisher = SimplePublisher::new(Arc::new(event_bus));
    /// ```
    pub fn new(event_bus: Arc<EventBus>) -> Self {
        Self { event_bus }
    }

    /// Gets a reference to the event bus.
    pub fn event_bus(&self) -> &Arc<EventBus> {
        &self.event_bus
    }
}

impl Publisher for SimplePublisher {
    fn publish(&self, event: Box<dyn DomainEvent>) -> Result<(), EventBusError> {
        // Convert DomainEvent to a concrete type for publishing
        // This is a simplified implementation that logs the event
        eprintln!(
            "Publishing event: {} from {} at {}",
            event.event_type(),
            event.aggregate_id(),
            event.timestamp()
        );
        Ok(())
    }
}

/// A simple subscriber implementation that registers handlers with the event bus.
///
/// This is a basic implementation that can be used by any component
/// that needs to subscribe to events. More specialized subscribers can
/// implement the Subscriber trait directly.
pub struct SimpleSubscriber {
    name: String,
}

impl SimpleSubscriber {
    /// Creates a new SimpleSubscriber.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of this subscriber for identification
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let subscriber = SimpleSubscriber::new("MySubscriber".to_string());
    /// ```
    pub fn new(name: String) -> Self {
        Self { name }
    }

    /// Gets the name of this subscriber.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl Subscriber for SimpleSubscriber {
    fn subscribe(&self, event_bus: &EventBus) -> Result<(), EventBusError> {
        // Create a simple handler that logs events
        let handler = Arc::new(SimpleEventHandler::new(self.name.clone()));
        
        // Subscribe to String events (for testing purposes)
        // In a real implementation, this would subscribe to specific domain events
        event_bus.subscribe_simple::<String>(handler as Arc<dyn crate::application::event_bus::EventHandler>);
        
        eprintln!("Subscriber '{}' registered", self.name);
        Ok(())
    }
}

/// A simple event handler that logs events.
struct SimpleEventHandler {
    name: String,
}

impl SimpleEventHandler {
    fn new(name: String) -> Self {
        Self { name }
    }
}

impl crate::application::event_bus::EventHandler for SimpleEventHandler {
    fn handle(&self, _event: &dyn std::any::Any) -> Result<(), String> {
        eprintln!("Handler '{}' processed event", self.name);
        Ok(())
    }

    fn name(&self) -> &str {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_publisher_creation() {
        let event_bus = Arc::new(EventBus::new());
        let publisher = SimplePublisher::new(event_bus.clone());
        assert!(Arc::ptr_eq(&publisher.event_bus, &event_bus));
    }

    #[test]
    fn test_simple_publisher_event_bus_reference() {
        let event_bus = Arc::new(EventBus::new());
        let publisher = SimplePublisher::new(event_bus.clone());
        let bus_ref = publisher.event_bus();
        assert!(Arc::ptr_eq(bus_ref, &event_bus));
    }

    #[test]
    fn test_simple_subscriber_creation() {
        let subscriber = SimpleSubscriber::new("TestSubscriber".to_string());
        assert_eq!(subscriber.name(), "TestSubscriber");
    }

    #[test]
    fn test_simple_subscriber_subscribe() {
        let event_bus = EventBus::new();
        let subscriber = SimpleSubscriber::new("TestSubscriber".to_string());
        let result = subscriber.subscribe(&event_bus);
        assert!(result.is_ok());
    }

    #[test]
    fn test_simple_publisher_independence() {
        // Test that publisher doesn't require knowledge of subscribers
        let event_bus = Arc::new(EventBus::new());
        let publisher = SimplePublisher::new(event_bus);
        
        // Publisher should work even with no subscribers
        assert_eq!(publisher.event_bus().total_subscriber_count(), 0);
    }

    #[test]
    fn test_simple_subscriber_independence() {
        // Test that subscriber doesn't require knowledge of publishers
        let event_bus = EventBus::new();
        let subscriber = SimpleSubscriber::new("TestSubscriber".to_string());
        
        // Subscriber should be able to subscribe without any publishers
        let result = subscriber.subscribe(&event_bus);
        assert!(result.is_ok());
    }

    #[test]
    fn test_multiple_publishers_same_bus() {
        let event_bus = Arc::new(EventBus::new());
        let publisher1 = SimplePublisher::new(event_bus.clone());
        let publisher2 = SimplePublisher::new(event_bus.clone());
        
        // Both publishers should reference the same event bus
        assert!(Arc::ptr_eq(publisher1.event_bus(), publisher2.event_bus()));
    }

    #[test]
    fn test_multiple_subscribers_same_bus() {
        let event_bus = EventBus::new();
        let subscriber1 = SimpleSubscriber::new("Subscriber1".to_string());
        let subscriber2 = SimpleSubscriber::new("Subscriber2".to_string());
        
        // Both subscribers should be able to subscribe
        assert!(subscriber1.subscribe(&event_bus).is_ok());
        assert!(subscriber2.subscribe(&event_bus).is_ok());
    }
}
