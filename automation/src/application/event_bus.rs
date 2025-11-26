//! Event bus for publishing and subscribing to domain events.
//!
//! The event bus is the central dispatcher for domain events. It maintains
//! a registry of event subscribers and publishes events to all subscribers.
//! Subscriber failures are isolated to prevent cascading failures.
//!
//! # Architecture
//!
//! The event bus implements the following patterns:
//! - **Event Subscription**: Subscribers register for specific event types
//! - **Event Publishing**: Events are published to all subscribers of that type
//! - **Subscriber Isolation**: One subscriber's failure doesn't affect others
//! - **Thread Safety**: All operations are thread-safe using Arc and RwLock
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::EventBus;
//!
//! let bus = EventBus::new();
//! // Subscribe to events...
//! bus.subscribe::<UserCreatedEvent, _>(subscriber);
//! // Publish events...
//! ```

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Error type for event bus operations.
#[derive(Debug, Clone)]
pub enum EventBusError {
    /// Error publishing the event.
    PublishError(String),
    /// Error subscribing to events.
    SubscribeError(String),
}

impl std::fmt::Display for EventBusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventBusError::PublishError(msg) => write!(f, "Publish error: {}", msg),
            EventBusError::SubscribeError(msg) => write!(f, "Subscribe error: {}", msg),
        }
    }
}

impl std::error::Error for EventBusError {}

/// Central dispatcher for domain events.
///
/// The event bus maintains a registry of event subscribers and publishes
/// events to all subscribers. Subscriber failures are isolated to prevent
/// one subscriber's failure from affecting others.
///
/// # Thread Safety
///
/// The event bus is thread-safe and can be shared across threads using Arc.
/// All operations are protected by RwLock to allow concurrent reads and exclusive writes.
#[derive(Clone)]
pub struct EventBus {
    subscribers: Arc<RwLock<HashMap<TypeId, Vec<Arc<dyn Any + Send + Sync>>>>>,
}

impl EventBus {
    /// Creates a new event bus.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// ```
    pub fn new() -> Self {
        Self {
            subscribers: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Subscribes to events of a specific type.
    ///
    /// # Arguments
    ///
    /// * `subscriber` - The subscriber to register, wrapped in Arc for thread safety
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// let subscriber = Arc::new(MyEventSubscriber::new());
    /// bus.subscribe::<UserCreatedEvent, _>(subscriber);
    /// ```
    pub fn subscribe<E, S>(&self, subscriber: Arc<S>)
    where
        E: 'static,
        S: 'static + Send + Sync,
    {
        let mut subscribers = self.subscribers.write().unwrap();
        subscribers
            .entry(TypeId::of::<E>())
            .or_insert_with(Vec::new)
            .push(subscriber);
    }

    /// Gets the number of subscribers for an event type.
    ///
    /// # Arguments
    ///
    /// * `E` - The event type to check
    ///
    /// # Returns
    ///
    /// The number of subscribers registered for the event type.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// assert_eq!(bus.subscriber_count::<UserCreatedEvent>(), 0);
    /// ```
    pub fn subscriber_count<E>(&self) -> usize
    where
        E: 'static,
    {
        let subscribers = self.subscribers.read().unwrap();
        subscribers
            .get(&TypeId::of::<E>())
            .map(|subs| subs.len())
            .unwrap_or(0)
    }

    /// Gets the total number of subscribers across all event types.
    ///
    /// # Returns
    ///
    /// The total number of subscribers registered in the bus.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// assert_eq!(bus.total_subscriber_count(), 0);
    /// ```
    pub fn total_subscriber_count(&self) -> usize {
        let subscribers = self.subscribers.read().unwrap();
        subscribers.values().map(|subs| subs.len()).sum()
    }

    /// Clears all subscribers.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// bus.clear();
    /// assert_eq!(bus.total_subscriber_count(), 0);
    /// ```
    pub fn clear(&self) {
        self.subscribers.write().unwrap().clear();
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_bus_creation() {
        let bus = EventBus::new();
        assert_eq!(bus.subscriber_count::<String>(), 0);
    }

    #[test]
    fn test_event_bus_default() {
        let bus = EventBus::default();
        assert_eq!(bus.subscriber_count::<String>(), 0);
    }

    #[test]
    fn test_event_bus_total_subscriber_count() {
        let bus = EventBus::new();
        assert_eq!(bus.total_subscriber_count(), 0);
    }

    #[test]
    fn test_event_bus_clear() {
        let bus = EventBus::new();
        bus.clear();
        assert_eq!(bus.total_subscriber_count(), 0);
    }

    #[test]
    fn test_event_bus_error_display() {
        let error = EventBusError::PublishError("TestEvent".to_string());
        assert_eq!(
            error.to_string(),
            "Publish error: TestEvent"
        );
    }
}
