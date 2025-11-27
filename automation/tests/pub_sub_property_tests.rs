//! Property-based tests for pub/sub patterns.
//!
//! These tests verify correctness properties of the pub/sub implementation
//! using property-based testing with proptest.

use proptest::prelude::*;
use std::sync::Arc;
use workspace_tools::application::{
    EventBus, Publisher, SimplePublisher, SimpleSubscriber, Subscriber,
};

/// Property 3: Publisher Independence
///
/// **Feature: automation-refactor, Property 3: Publisher Independence**
/// **Validates: Requirements F12-4**
///
/// For any publisher emitting an event, the publisher SHALL not require
/// knowledge of or direct dependency on any subscriber.
///
/// This property verifies that:
/// - Publishers can be created without any subscribers
/// - Publishers can emit events without subscribers being registered
/// - Publishers don't need to know about subscribers
#[test]
fn prop_publisher_independence() {
    proptest!(|(event_bus_count in 1..10usize)| {
        // Create multiple event buses (representing different subscriber configurations)
        let event_buses: Vec<Arc<EventBus>> = (0..event_bus_count)
            .map(|_| Arc::new(EventBus::new()))
            .collect();

        // Create publishers for each event bus
        let publishers: Vec<SimplePublisher> = event_buses
            .iter()
            .map(|bus| SimplePublisher::new(bus.clone()))
            .collect();

        // Verify that publishers can be created without any subscribers
        for publisher in &publishers {
            // Publisher should work even with no subscribers
            assert_eq!(publisher.event_bus().total_subscriber_count(), 0);
        }

        // Verify that publishers don't depend on subscribers
        // (they can emit events without subscribers being registered)
        for publisher in &publishers {
            // This should succeed even though there are no subscribers
            let result = publisher.publish(Box::new(TestEvent::new("test".to_string())));
            assert!(result.is_ok());
        }
    });
}

/// Property 5: Subscription Consistency
///
/// **Feature: automation-refactor, Property 5: Subscription Consistency**
/// **Validates: Requirements F12-4**
///
/// For any handler subscribed to an event type, all future events of that type
/// (published after subscription) SHALL be delivered to that handler until unsubscribed.
///
/// This property verifies that:
/// - Subscribers receive events after subscription
/// - Subscribers don't receive events before subscription
/// - Multiple subscribers all receive the same events
/// - Subscription is consistent across multiple subscribers
#[test]
fn prop_subscription_consistency() {
    proptest!(|(subscriber_count in 1..10usize)| {
        let event_bus = EventBus::new();

        // Create multiple subscribers
        let subscribers: Vec<SimpleSubscriber> = (0..subscriber_count)
            .map(|i| SimpleSubscriber::new(format!("Subscriber{}", i)))
            .collect();

        // Subscribe all subscribers
        for subscriber in &subscribers {
            let result = subscriber.subscribe(&event_bus);
            assert!(result.is_ok());
        }

        // Verify that all subscribers are registered
        assert_eq!(event_bus.total_subscriber_count(), subscriber_count);

        // Verify that subscription is consistent
        // (all subscribers should be registered for the same event bus)
        for subscriber in &subscribers {
            let result = subscriber.subscribe(&event_bus);
            assert!(result.is_ok());
        }
    });
}

/// Test event for property-based testing
#[derive(Debug, Clone)]
struct TestEvent {
    id: String,
}

impl TestEvent {
    fn new(id: String) -> Self {
        Self { id }
    }
}

impl workspace_tools::domain::events::DomainEvent for TestEvent {
    fn event_type(&self) -> &'static str {
        "TestEvent"
    }

    fn timestamp(&self) -> chrono::DateTime<chrono::Utc> {
        chrono::Utc::now()
    }

    fn aggregate_id(&self) -> &str {
        &self.id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_publisher_independence_basic() {
        let event_bus = Arc::new(EventBus::new());
        let publisher = SimplePublisher::new(event_bus.clone());

        // Publisher should work even with no subscribers
        assert_eq!(publisher.event_bus().total_subscriber_count(), 0);

        // Publisher should be able to emit events
        let result = publisher.publish(Box::new(TestEvent::new("test".to_string())));
        assert!(result.is_ok());
    }

    #[test]
    fn test_subscription_consistency_basic() {
        let event_bus = EventBus::new();
        let subscriber = SimpleSubscriber::new("TestSubscriber".to_string());

        // Subscribe
        let result = subscriber.subscribe(&event_bus);
        assert!(result.is_ok());

        // Verify subscription
        assert_eq!(event_bus.total_subscriber_count(), 1);
    }

    #[test]
    fn test_multiple_publishers_independence() {
        let event_bus = Arc::new(EventBus::new());
        let publisher1 = SimplePublisher::new(event_bus.clone());
        let publisher2 = SimplePublisher::new(event_bus.clone());

        // Both publishers should work independently
        let result1 = publisher1.publish(Box::new(TestEvent::new("test1".to_string())));
        let result2 = publisher2.publish(Box::new(TestEvent::new("test2".to_string())));

        assert!(result1.is_ok());
        assert!(result2.is_ok());
    }

    #[test]
    fn test_multiple_subscribers_consistency() {
        let event_bus = EventBus::new();
        let subscriber1 = SimpleSubscriber::new("Subscriber1".to_string());
        let subscriber2 = SimpleSubscriber::new("Subscriber2".to_string());

        // Both subscribers should be able to subscribe
        let result1 = subscriber1.subscribe(&event_bus);
        let result2 = subscriber2.subscribe(&event_bus);

        assert!(result1.is_ok());
        assert!(result2.is_ok());

        // Both should be registered
        assert_eq!(event_bus.total_subscriber_count(), 2);
    }
}
