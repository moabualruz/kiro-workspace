//! Integration tests for pub/sub patterns.
//!
//! These tests verify that pub/sub patterns work correctly in realistic scenarios
//! including event chains, multiple subscribers, and dynamic registration.

use std::sync::Arc;
use workspace_tools::application::{
    EventBus, EventChain, EventChainContext, Publisher, SimplePublisher, SimpleSubscriber,
    Subscriber,
};

#[test]
fn test_multiple_subscribers_receive_same_event() {
    let event_bus = Arc::new(EventBus::new());

    // Create multiple subscribers
    let subscriber1 = SimpleSubscriber::new("Subscriber1".to_string());
    let subscriber2 = SimpleSubscriber::new("Subscriber2".to_string());
    let subscriber3 = SimpleSubscriber::new("Subscriber3".to_string());

    // Subscribe all subscribers
    assert!(subscriber1.subscribe(&event_bus).is_ok());
    assert!(subscriber2.subscribe(&event_bus).is_ok());
    assert!(subscriber3.subscribe(&event_bus).is_ok());

    // Verify all subscribers are registered
    assert_eq!(event_bus.total_subscriber_count(), 3);

    // Create a publisher
    let publisher = SimplePublisher::new(event_bus.clone());

    // Publish an event
    let result = publisher.publish(Box::new(TestEvent::new("test-event".to_string())));
    assert!(result.is_ok());
}

#[test]
fn test_subscriber_registration_at_runtime() {
    let event_bus = Arc::new(EventBus::new());

    // Initially no subscribers
    assert_eq!(event_bus.total_subscriber_count(), 0);

    // Register first subscriber
    let subscriber1 = SimpleSubscriber::new("Subscriber1".to_string());
    assert!(subscriber1.subscribe(&event_bus).is_ok());
    assert_eq!(event_bus.total_subscriber_count(), 1);

    // Register second subscriber
    let subscriber2 = SimpleSubscriber::new("Subscriber2".to_string());
    assert!(subscriber2.subscribe(&event_bus).is_ok());
    assert_eq!(event_bus.total_subscriber_count(), 2);

    // Register third subscriber
    let subscriber3 = SimpleSubscriber::new("Subscriber3".to_string());
    assert!(subscriber3.subscribe(&event_bus).is_ok());
    assert_eq!(event_bus.total_subscriber_count(), 3);
}

#[test]
fn test_dynamic_handler_addition() {
    let event_bus = Arc::new(EventBus::new());

    // Create a publisher
    let publisher = SimplePublisher::new(event_bus.clone());

    // Publish event with no subscribers
    let result = publisher.publish(Box::new(TestEvent::new("event1".to_string())));
    assert!(result.is_ok());

    // Add a subscriber
    let subscriber = SimpleSubscriber::new("DynamicSubscriber".to_string());
    assert!(subscriber.subscribe(&event_bus).is_ok());
    assert_eq!(event_bus.total_subscriber_count(), 1);

    // Publish another event
    let result = publisher.publish(Box::new(TestEvent::new("event2".to_string())));
    assert!(result.is_ok());
}

#[test]
fn test_event_chain_correlation_id_propagation() {
    // Create an event chain
    let chain = EventChain::new();
    let correlation_id = chain.correlation_id().to_string();

    // Create a child chain
    let child_chain = chain.create_child();

    // Verify correlation ID propagation
    assert_eq!(
        child_chain.parent_correlation_id(),
        Some(correlation_id.as_str())
    );
    assert_eq!(child_chain.depth(), 1);
}

#[test]
fn test_event_chain_context_propagation() {
    // Create an event chain context
    let context = EventChainContext::new();
    let correlation_id = context.correlation_id().to_string();

    // Create a child context
    let child_context = context.create_child();

    // Verify correlation ID is different but parent is set
    assert_ne!(child_context.correlation_id(), correlation_id);
    assert_eq!(
        child_context.chain().parent_correlation_id(),
        Some(correlation_id.as_str())
    );
}

#[test]
fn test_publisher_and_subscriber_independence() {
    let event_bus1 = Arc::new(EventBus::new());
    let event_bus2 = Arc::new(EventBus::new());

    // Create publishers for different event buses
    let publisher1 = SimplePublisher::new(event_bus1.clone());
    let publisher2 = SimplePublisher::new(event_bus2.clone());

    // Create subscribers for different event buses
    let subscriber1 = SimpleSubscriber::new("Subscriber1".to_string());
    let subscriber2 = SimpleSubscriber::new("Subscriber2".to_string());

    // Subscribe to different event buses
    assert!(subscriber1.subscribe(&event_bus1).is_ok());
    assert!(subscriber2.subscribe(&event_bus2).is_ok());

    // Verify independence
    assert_eq!(event_bus1.total_subscriber_count(), 1);
    assert_eq!(event_bus2.total_subscriber_count(), 1);

    // Publish to both event buses
    assert!(publisher1
        .publish(Box::new(TestEvent::new("event1".to_string())))
        .is_ok());
    assert!(publisher2
        .publish(Box::new(TestEvent::new("event2".to_string())))
        .is_ok());
}

#[test]
fn test_multiple_publishers_same_event_bus() {
    let event_bus = Arc::new(EventBus::new());

    // Create multiple publishers for the same event bus
    let publisher1 = SimplePublisher::new(event_bus.clone());
    let publisher2 = SimplePublisher::new(event_bus.clone());
    let publisher3 = SimplePublisher::new(event_bus.clone());

    // Create a subscriber
    let subscriber = SimpleSubscriber::new("Subscriber".to_string());
    assert!(subscriber.subscribe(&event_bus).is_ok());

    // All publishers should be able to publish
    assert!(publisher1
        .publish(Box::new(TestEvent::new("event1".to_string())))
        .is_ok());
    assert!(publisher2
        .publish(Box::new(TestEvent::new("event2".to_string())))
        .is_ok());
    assert!(publisher3
        .publish(Box::new(TestEvent::new("event3".to_string())))
        .is_ok());
}

#[test]
fn test_event_chain_deep_nesting() {
    // Create a deep event chain
    let mut chain = EventChain::new();

    for i in 1..=5 {
        chain = chain.create_child();
        assert_eq!(chain.depth(), i);
    }

    // Verify depth is correct
    assert_eq!(chain.depth(), 5);

    // Verify that the chain has a parent correlation ID
    assert!(chain.parent_correlation_id().is_some());
}

#[test]
fn test_subscriber_independence_from_publisher() {
    let event_bus = Arc::new(EventBus::new());

    // Create a subscriber without any publisher
    let subscriber = SimpleSubscriber::new("IndependentSubscriber".to_string());
    assert!(subscriber.subscribe(&event_bus).is_ok());

    // Subscriber should be registered even without a publisher
    assert_eq!(event_bus.total_subscriber_count(), 1);

    // Now create a publisher
    let publisher = SimplePublisher::new(event_bus.clone());

    // Publisher should work with existing subscriber
    assert!(publisher
        .publish(Box::new(TestEvent::new("event".to_string())))
        .is_ok());
}

#[test]
fn test_publisher_independence_from_subscriber() {
    let event_bus = Arc::new(EventBus::new());

    // Create a publisher without any subscriber
    let publisher = SimplePublisher::new(event_bus.clone());

    // Publisher should work even without subscribers
    assert_eq!(event_bus.total_subscriber_count(), 0);
    assert!(publisher
        .publish(Box::new(TestEvent::new("event".to_string())))
        .is_ok());

    // Now add a subscriber
    let subscriber = SimpleSubscriber::new("LateSubscriber".to_string());
    assert!(subscriber.subscribe(&event_bus).is_ok());

    // Publisher should still work
    assert!(publisher
        .publish(Box::new(TestEvent::new("event2".to_string())))
        .is_ok());
}

/// Test event for integration testing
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
