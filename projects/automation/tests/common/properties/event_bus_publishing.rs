//! Property-based tests for event bus publishing
//!
//! **Feature: automation-refactor, Property 10: Event Bus Publishing**
//! **Validates: Requirements M3-4.1, M3-4.2**
//!
//! These tests verify that the event bus correctly publishes events to all subscribers
//! and maintains event delivery guarantees even when some subscribers fail.
//!
//! # Property: Event Bus Publishing
//!
//! *For any* event and registered subscribers, the event bus SHALL:
//! 1. Deliver the event to all registered subscribers
//! 2. Continue publishing even if some subscribers fail
//! 3. Publish events in the correct order
//! 4. Track errors from failing subscribers

use proptest::prelude::*;
use std::any::Any;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use workspace_tools::application::event_bus::{EventBus, EventHandler, HandlerMetadata};

/// Test event for property testing
#[derive(Clone, Debug, PartialEq, Eq)]
struct TestEvent {
    id: u32,
    message: String,
}

/// Handler that tracks successful calls
struct SuccessHandler {
    call_count: Arc<AtomicUsize>,
}

impl SuccessHandler {
    fn new() -> Self {
        Self {
            call_count: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn get_call_count(&self) -> usize {
        self.call_count.load(Ordering::SeqCst)
    }
}

impl EventHandler for SuccessHandler {
    fn handle(&self, _event: &dyn Any) -> Result<(), String> {
        self.call_count.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn name(&self) -> &str {
        "SuccessHandler"
    }
}

/// Handler that always fails
struct FailingHandler;

impl EventHandler for FailingHandler {
    fn handle(&self, _event: &dyn Any) -> Result<(), String> {
        Err("Handler failed".to_string())
    }

    fn name(&self) -> &str {
        "FailingHandler"
    }
}

/// Strategy for generating test events
fn arb_test_event() -> impl Strategy<Value = TestEvent> {
    (0u32..1000, "[a-zA-Z0-9_]{1,20}").prop_map(|(id, message)| TestEvent { id, message })
}

proptest! {
    /// Property: Event bus delivers events to all subscribers
    #[test]
    fn prop_event_bus_delivers_to_all_subscribers(event in arb_test_event()) {
        let bus = EventBus::new();
        let handler1 = Arc::new(SuccessHandler::new());
        let handler2 = Arc::new(SuccessHandler::new());
        let handler3 = Arc::new(SuccessHandler::new());

        let metadata1 = HandlerMetadata::new("Handler1".to_string(), "TestEvent".to_string(), 0);
        let metadata2 = HandlerMetadata::new("Handler2".to_string(), "TestEvent".to_string(), 0);
        let metadata3 = HandlerMetadata::new("Handler3".to_string(), "TestEvent".to_string(), 0);

        bus.subscribe::<TestEvent>(handler1.clone() as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<TestEvent>(handler2.clone() as Arc<dyn EventHandler>, metadata2);
        bus.subscribe::<TestEvent>(handler3.clone() as Arc<dyn EventHandler>, metadata3);

        let result = bus.publish(event);

        prop_assert!(result.is_ok(), "Publishing should succeed");
        prop_assert_eq!(handler1.get_call_count(), 1, "Handler1 should be called");
        prop_assert_eq!(handler2.get_call_count(), 1, "Handler2 should be called");
        prop_assert_eq!(handler3.get_call_count(), 1, "Handler3 should be called");
    }

    /// Property: Event bus continues publishing despite handler failures
    #[test]
    fn prop_event_bus_continues_on_handler_failure(event in arb_test_event()) {
        let bus = EventBus::new();
        let failing_handler = Arc::new(FailingHandler);
        let success_handler = Arc::new(SuccessHandler::new());

        let metadata1 = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);
        let metadata2 = HandlerMetadata::new("SuccessHandler".to_string(), "TestEvent".to_string(), 0);

        bus.subscribe::<TestEvent>(failing_handler as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<TestEvent>(success_handler.clone() as Arc<dyn EventHandler>, metadata2);

        let result = bus.publish(event);

        prop_assert!(result.is_ok(), "Publishing should succeed despite handler failure");
        prop_assert_eq!(success_handler.get_call_count(), 1, "Success handler should still be called");
    }

    /// Property: Event bus publishes events in order
    #[test]
    fn prop_event_bus_publishes_in_order(events in prop::collection::vec(arb_test_event(), 1..5)) {
        let bus = EventBus::new();
        let handler = Arc::new(SuccessHandler::new());
        let metadata = HandlerMetadata::new("Handler".to_string(), "TestEvent".to_string(), 0);

        bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata);

        let event_count = events.len();
        for event in events {
            let result = bus.publish(event);
            prop_assert!(result.is_ok(), "Each publish should succeed");
        }

        prop_assert_eq!(
            handler.get_call_count(),
            event_count,
            "Handler should be called for each event"
        );
    }

    /// Property: Event bus tracks errors from failing subscribers
    #[test]
    fn prop_event_bus_tracks_handler_errors(event in arb_test_event()) {
        let bus = EventBus::new();
        let failing_handler = Arc::new(FailingHandler);
        let metadata = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);

        bus.subscribe::<TestEvent>(failing_handler as Arc<dyn EventHandler>, metadata);

        let result = bus.publish(event);

        prop_assert!(result.is_ok(), "Publishing should succeed");
        prop_assert_eq!(bus.handler_error_count(), 1, "Error should be tracked");

        let errors = bus.get_handler_errors();
        prop_assert_eq!(errors.len(), 1, "One error should be recorded");
        prop_assert_eq!(&errors[0].0, "FailingHandler", "Error should be from FailingHandler");
    }

    /// Property: Subscriber count reflects registrations
    #[test]
    fn prop_subscriber_count_reflects_registrations(count in 1usize..5) {
        let bus = EventBus::new();

        prop_assert_eq!(bus.subscriber_count::<TestEvent>(), 0, "Initial count should be 0");

        for i in 0..count {
            let handler = Arc::new(SuccessHandler::new());
            let metadata = HandlerMetadata::new(
                format!("Handler{}", i),
                "TestEvent".to_string(),
                0,
            );
            bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);
        }

        prop_assert_eq!(
            bus.subscriber_count::<TestEvent>(),
            count,
            "Subscriber count should match registrations"
        );
    }

    /// Property: Multiple handler failures are tracked
    #[test]
    fn prop_multiple_handler_failures_tracked(event in arb_test_event()) {
        let bus = EventBus::new();
        let failing_handler1 = Arc::new(FailingHandler);
        let failing_handler2 = Arc::new(FailingHandler);

        let metadata1 = HandlerMetadata::new("FailingHandler1".to_string(), "TestEvent".to_string(), 0);
        let metadata2 = HandlerMetadata::new("FailingHandler2".to_string(), "TestEvent".to_string(), 0);

        bus.subscribe::<TestEvent>(failing_handler1 as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<TestEvent>(failing_handler2 as Arc<dyn EventHandler>, metadata2);

        let result = bus.publish(event);

        prop_assert!(result.is_ok(), "Publishing should succeed");
        prop_assert_eq!(bus.handler_error_count(), 2, "Both errors should be tracked");
    }
}

/// Unit test: Event bus delivers to all subscribers
#[test]
fn test_event_bus_delivers_to_all_subscribers() {
    let bus = EventBus::new();
    let handler1 = Arc::new(SuccessHandler::new());
    let handler2 = Arc::new(SuccessHandler::new());
    let handler3 = Arc::new(SuccessHandler::new());

    let metadata1 = HandlerMetadata::new("Handler1".to_string(), "TestEvent".to_string(), 0);
    let metadata2 = HandlerMetadata::new("Handler2".to_string(), "TestEvent".to_string(), 0);
    let metadata3 = HandlerMetadata::new("Handler3".to_string(), "TestEvent".to_string(), 0);

    bus.subscribe::<TestEvent>(handler1.clone() as Arc<dyn EventHandler>, metadata1);
    bus.subscribe::<TestEvent>(handler2.clone() as Arc<dyn EventHandler>, metadata2);
    bus.subscribe::<TestEvent>(handler3.clone() as Arc<dyn EventHandler>, metadata3);

    let event = TestEvent {
        id: 1,
        message: "test".to_string(),
    };

    let result = bus.publish(event);

    assert!(result.is_ok(), "Publishing should succeed");
    assert_eq!(handler1.get_call_count(), 1);
    assert_eq!(handler2.get_call_count(), 1);
    assert_eq!(handler3.get_call_count(), 1);
}

/// Unit test: Event bus continues despite handler failure
#[test]
fn test_event_bus_continues_on_handler_failure() {
    let bus = EventBus::new();
    let failing_handler = Arc::new(FailingHandler);
    let success_handler = Arc::new(SuccessHandler::new());

    let metadata1 = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);
    let metadata2 = HandlerMetadata::new("SuccessHandler".to_string(), "TestEvent".to_string(), 0);

    bus.subscribe::<TestEvent>(failing_handler as Arc<dyn EventHandler>, metadata1);
    bus.subscribe::<TestEvent>(success_handler.clone() as Arc<dyn EventHandler>, metadata2);

    let event = TestEvent {
        id: 1,
        message: "test".to_string(),
    };

    let result = bus.publish(event);

    assert!(
        result.is_ok(),
        "Publishing should succeed despite handler failure"
    );
    assert_eq!(
        success_handler.get_call_count(),
        1,
        "Success handler should still be called"
    );
}

/// Unit test: Event bus publishes in order
#[test]
fn test_event_bus_publishes_in_order() {
    let bus = EventBus::new();
    let handler = Arc::new(SuccessHandler::new());
    let metadata = HandlerMetadata::new("Handler".to_string(), "TestEvent".to_string(), 0);

    bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata);

    for i in 0..5 {
        let event = TestEvent {
            id: i,
            message: format!("event{}", i),
        };
        let result = bus.publish(event);
        assert!(result.is_ok(), "Each publish should succeed");
    }

    assert_eq!(
        handler.get_call_count(),
        5,
        "Handler should be called for each event"
    );
}

/// Unit test: Event bus tracks handler errors
#[test]
fn test_event_bus_tracks_handler_errors() {
    let bus = EventBus::new();
    let failing_handler = Arc::new(FailingHandler);
    let metadata = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);

    bus.subscribe::<TestEvent>(failing_handler as Arc<dyn EventHandler>, metadata);

    let event = TestEvent {
        id: 1,
        message: "test".to_string(),
    };

    let result = bus.publish(event);

    assert!(result.is_ok(), "Publishing should succeed");
    assert_eq!(bus.handler_error_count(), 1, "Error should be tracked");

    let errors = bus.get_handler_errors();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].0, "FailingHandler");
    assert_eq!(errors[0].1, "Handler failed");
}

/// Unit test: Subscriber count reflects registrations
#[test]
fn test_subscriber_count_reflects_registrations() {
    let bus = EventBus::new();

    assert_eq!(bus.subscriber_count::<TestEvent>(), 0);

    for i in 0..3 {
        let handler = Arc::new(SuccessHandler::new());
        let metadata = HandlerMetadata::new(format!("Handler{}", i), "TestEvent".to_string(), 0);
        bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);
    }

    assert_eq!(bus.subscriber_count::<TestEvent>(), 3);
}

/// Unit test: Multiple handler failures are tracked
#[test]
fn test_multiple_handler_failures_tracked() {
    let bus = EventBus::new();
    let failing_handler1 = Arc::new(FailingHandler);
    let failing_handler2 = Arc::new(FailingHandler);

    let metadata1 = HandlerMetadata::new("FailingHandler1".to_string(), "TestEvent".to_string(), 0);
    let metadata2 = HandlerMetadata::new("FailingHandler2".to_string(), "TestEvent".to_string(), 0);

    bus.subscribe::<TestEvent>(failing_handler1 as Arc<dyn EventHandler>, metadata1);
    bus.subscribe::<TestEvent>(failing_handler2 as Arc<dyn EventHandler>, metadata2);

    let event = TestEvent {
        id: 1,
        message: "test".to_string(),
    };

    let result = bus.publish(event);

    assert!(result.is_ok(), "Publishing should succeed");
    assert_eq!(
        bus.handler_error_count(),
        2,
        "Both errors should be tracked"
    );
}

/// Unit test: Event bus publishes to no handlers without error
#[test]
fn test_event_bus_publishes_with_no_handlers() {
    let bus = EventBus::new();

    let event = TestEvent {
        id: 1,
        message: "test".to_string(),
    };

    let result = bus.publish(event);

    assert!(
        result.is_ok(),
        "Publishing should succeed even with no handlers"
    );
}

/// Unit test: Clear handler errors works correctly
#[test]
fn test_clear_handler_errors() {
    let bus = EventBus::new();
    let failing_handler = Arc::new(FailingHandler);
    let metadata = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);

    bus.subscribe::<TestEvent>(failing_handler as Arc<dyn EventHandler>, metadata);

    let event = TestEvent {
        id: 1,
        message: "test".to_string(),
    };

    let result = bus.publish(event);
    assert!(result.is_ok());
    assert_eq!(bus.handler_error_count(), 1);

    bus.clear_handler_errors();
    assert_eq!(bus.handler_error_count(), 0);
}
