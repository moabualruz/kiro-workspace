//! Property-based tests for Event Delivery Guarantee
//!
//! This module contains property-based tests that verify the Event Delivery Guarantee property
//! for the event-driven architecture feature F12.
//!
//! **Feature: automation-refactor, Property 1: Event Delivery Guarantee**
//! **Validates: Requirements F12-2, F12-4**

use proptest::prelude::*;
use std::sync::{Arc, Mutex};
use workspace_tools::application::event_bus::{EventHandler, HandlerMetadata};
use workspace_tools::application::EventBus;

/// Test event type for property testing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TestEvent {
    id: u32,
    data: [u8; 20],
}

/// Test handler that tracks received events
#[derive(Debug)]
struct TrackingEventHandler {
    name: String,
    received_events: Arc<Mutex<Vec<TestEvent>>>,
}

impl TrackingEventHandler {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            received_events: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn get_received_events(&self) -> Vec<TestEvent> {
        self.received_events.lock().unwrap().clone()
    }

    fn get_event_count(&self) -> usize {
        self.received_events.lock().unwrap().len()
    }
}

impl EventHandler for TrackingEventHandler {
    fn handle(&self, event: &dyn std::any::Any) -> Result<(), String> {
        if let Some(test_event) = event.downcast_ref::<TestEvent>() {
            self.received_events
                .lock()
                .unwrap()
                .push(test_event.clone());
            Ok(())
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        &self.name
    }
}

/// Generate arbitrary test events
fn arb_test_event() -> impl Strategy<Value = TestEvent> {
    (0u32..1000, prop::array::uniform20(0u8..255)).prop_map(|(id, data)| TestEvent { id, data })
}

/// Property: Event Delivery Guarantee - Single Subscriber
///
/// When an event is published and a handler is subscribed to that event type,
/// the handler SHALL receive the event.
proptest! {
    #[test]
    fn prop_event_delivery_single_subscriber(event in arb_test_event()) {
        let bus = EventBus::new();
        let handler = Arc::new(TrackingEventHandler::new("TestHandler"));
        let metadata = HandlerMetadata::new("TestHandler".to_string(), "TestEvent".to_string(), 0);

        // Subscribe handler
        bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata);

        // Publish event
        let publish_result = bus.publish(event.clone());
        prop_assert!(publish_result.is_ok());

        // Verify handler received the event
        let received_events = handler.get_received_events();
        prop_assert_eq!(received_events.len(), 1);
        prop_assert_eq!(received_events[0], event);
    }
}

/// Property: Event Delivery Guarantee - Multiple Subscribers
///
/// When an event is published and multiple handlers are subscribed to that event type,
/// ALL handlers SHALL receive the event.
proptest! {
    #[test]
    fn prop_event_delivery_multiple_subscribers(
        event in arb_test_event(),
        num_subscribers in 1usize..10
    ) {
        let bus = EventBus::new();
        let mut handlers = Vec::new();

        // Register multiple handlers
        for i in 0..num_subscribers {
            let handler = Arc::new(TrackingEventHandler::new(&format!("Handler_{}", i)));
            let metadata = HandlerMetadata::new(
                format!("Handler_{}", i),
                "TestEvent".to_string(),
                0
            );
            bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata);
            handlers.push(handler);
        }

        // Publish event
        let publish_result = bus.publish(event.clone());
        prop_assert!(publish_result.is_ok());

        // Verify ALL handlers received the event
        for handler in &handlers {
            let received_events = handler.get_received_events();
            prop_assert_eq!(received_events.len(), 1, "Handler should receive exactly one event");
            prop_assert_eq!(received_events[0], event, "Handler should receive the published event");
        }
    }
}

/// Property: Event Delivery Guarantee - Multiple Events
///
/// When multiple events are published sequentially, all subscribers SHALL receive
/// all events in the order they were published.
proptest! {
    #[test]
    fn prop_event_delivery_multiple_events(
        events in prop::collection::vec(arb_test_event(), 1..20),
        num_subscribers in 1usize..5
    ) {
        let bus = EventBus::new();
        let mut handlers = Vec::new();

        // Register multiple handlers
        for i in 0..num_subscribers {
            let handler = Arc::new(TrackingEventHandler::new(&format!("Handler_{}", i)));
            let metadata = HandlerMetadata::new(
                format!("Handler_{}", i),
                "TestEvent".to_string(),
                0
            );
            bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata);
            handlers.push(handler);
        }

        // Publish all events
        for event in &events {
            let publish_result = bus.publish(event.clone());
            prop_assert!(publish_result.is_ok());
        }

        // Verify ALL handlers received ALL events in order
        for handler in &handlers {
            let received_events = handler.get_received_events();
            prop_assert_eq!(received_events.len(), events.len(), "Handler should receive all events");

            // Verify events are in the correct order
            for (i, (expected, received)) in events.iter().zip(received_events.iter()).enumerate() {
                prop_assert_eq!(received, expected, "Event {} should match", i);
            }
        }
    }
}

/// Property: Event Delivery Guarantee - No Subscribers
///
/// When an event is published with no subscribers, publishing should still succeed
/// (no error should occur).
proptest! {
    #[test]
    fn prop_event_delivery_no_subscribers(event in arb_test_event()) {
        let bus = EventBus::new();

        // Publish event with no subscribers
        let publish_result = bus.publish(event);
        prop_assert!(publish_result.is_ok(), "Publishing should succeed even with no subscribers");
    }
}

/// Property: Event Delivery Guarantee - Subscription After Publishing
///
/// When a handler is subscribed AFTER an event is published, the handler
/// should NOT receive the previously published event (only future events).
proptest! {
    #[test]
    fn prop_event_delivery_subscription_after_publishing(
        event1 in arb_test_event(),
        event2 in arb_test_event()
    ) {
        let bus = EventBus::new();

        // Publish first event with no subscribers
        let publish_result1 = bus.publish(event1.clone());
        prop_assert!(publish_result1.is_ok());

        // Now subscribe a handler
        let handler = Arc::new(TrackingEventHandler::new("Handler"));
        let metadata = HandlerMetadata::new("Handler".to_string(), "TestEvent".to_string(), 0);
        bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata);

        // Publish second event
        let publish_result2 = bus.publish(event2.clone());
        prop_assert!(publish_result2.is_ok());

        // Verify handler only received the second event, not the first
        let received_events = handler.get_received_events();
        prop_assert_eq!(received_events.len(), 1, "Handler should only receive events published after subscription");
        prop_assert_eq!(received_events[0], event2, "Handler should receive the second event");
    }
}

/// Property: Event Delivery Guarantee - Handler Priority Doesn't Affect Delivery
///
/// All handlers should receive events regardless of their priority setting.
/// Priority only affects execution order, not delivery.
proptest! {
    #[test]
    fn prop_event_delivery_priority_independence(
        event in arb_test_event(),
        priorities in prop::collection::vec(0u32..100, 1..5)
    ) {
        let bus = EventBus::new();
        let mut handlers = Vec::new();

        // Register handlers with different priorities
        for (i, priority) in priorities.iter().enumerate() {
            let handler = Arc::new(TrackingEventHandler::new(&format!("Handler_{}", i)));
            let metadata = HandlerMetadata::new(
                format!("Handler_{}", i),
                "TestEvent".to_string(),
                *priority
            );
            bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata);
            handlers.push(handler);
        }

        // Publish event
        let publish_result = bus.publish(event.clone());
        prop_assert!(publish_result.is_ok());

        // Verify ALL handlers received the event, regardless of priority
        for handler in &handlers {
            let received_events = handler.get_received_events();
            prop_assert_eq!(received_events.len(), 1, "All handlers should receive the event");
            prop_assert_eq!(received_events[0], event, "All handlers should receive the same event");
        }
    }
}

/// Property: Event Delivery Guarantee - Unsubscribe Prevents Delivery
///
/// When a handler is unsubscribed, it should NOT receive future events.
proptest! {
    #[test]
    fn prop_event_delivery_unsubscribe_prevents_delivery(
        event1 in arb_test_event(),
        event2 in arb_test_event()
    ) {
        let bus = EventBus::new();
        let handler = Arc::new(TrackingEventHandler::new("Handler"));
        let metadata = HandlerMetadata::new("Handler".to_string(), "TestEvent".to_string(), 0);

        // Subscribe handler
        bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata);

        // Publish first event
        let publish_result1 = bus.publish(event1.clone());
        prop_assert!(publish_result1.is_ok());

        // Verify handler received first event
        prop_assert_eq!(handler.get_event_count(), 1);

        // Unsubscribe handler
        let unsubscribe_result = bus.unsubscribe::<TestEvent>();
        prop_assert!(unsubscribe_result.is_ok());

        // Publish second event
        let publish_result2 = bus.publish(event2);
        prop_assert!(publish_result2.is_ok());

        // Verify handler did NOT receive second event
        prop_assert_eq!(handler.get_event_count(), 1, "Handler should not receive events after unsubscription");
    }
}

/// Property: Event Delivery Guarantee - Event Immutability During Delivery
///
/// Events should not be modified during delivery to handlers.
/// All handlers should receive the exact same event data.
proptest! {
    #[test]
    fn prop_event_delivery_immutability(
        event in arb_test_event(),
        num_subscribers in 1usize..5
    ) {
        let bus = EventBus::new();
        let mut handlers = Vec::new();

        // Register multiple handlers
        for i in 0..num_subscribers {
            let handler = Arc::new(TrackingEventHandler::new(&format!("Handler_{}", i)));
            let metadata = HandlerMetadata::new(
                format!("Handler_{}", i),
                "TestEvent".to_string(),
                0
            );
            bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata);
            handlers.push(handler);
        }

        // Publish event
        let publish_result = bus.publish(event.clone());
        prop_assert!(publish_result.is_ok());

        // Verify all handlers received the EXACT same event (immutable)
        for handler in &handlers {
            let received_events = handler.get_received_events();
            prop_assert_eq!(received_events.len(), 1);
            prop_assert_eq!(received_events[0].id, event.id, "Event ID should not be modified");
            prop_assert_eq!(&received_events[0].data, &event.data, "Event data should not be modified");
        }
    }
}

/// Property: Event Delivery Guarantee - Concurrent Subscribers
///
/// When handlers are subscribed concurrently (in rapid succession),
/// all should receive published events.
proptest! {
    #[test]
    fn prop_event_delivery_concurrent_subscribers(
        event in arb_test_event(),
        num_subscribers in 1usize..10
    ) {
        let bus = EventBus::new();
        let mut handlers = Vec::new();

        // Rapidly subscribe multiple handlers
        for i in 0..num_subscribers {
            let handler = Arc::new(TrackingEventHandler::new(&format!("Handler_{}", i)));
            let metadata = HandlerMetadata::new(
                format!("Handler_{}", i),
                "TestEvent".to_string(),
                0
            );
            bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata);
            handlers.push(handler);
        }

        // Publish event
        let publish_result = bus.publish(event.clone());
        prop_assert!(publish_result.is_ok());

        // Verify all handlers received the event
        for handler in &handlers {
            let received_events = handler.get_received_events();
            prop_assert_eq!(received_events.len(), 1, "All concurrently subscribed handlers should receive the event");
            prop_assert_eq!(received_events[0], event);
        }
    }
}
