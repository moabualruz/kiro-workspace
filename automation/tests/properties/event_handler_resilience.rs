//! Property-based tests for event handler resilience
//!
//! **Feature: automation-refactor, Property 12: Event Handler Resilience**
//! **Validates: Requirements M3-4.4**
//!
//! These tests verify that the event bus continues publishing events even when some handlers fail,
//! and that errors are properly tracked and reported without affecting other handlers.
//!
//! # Property: Event Handler Resilience
//!
//! *For any* event and mixed set of successful and failing handlers, the event bus SHALL:
//! 1. Continue publishing despite handler failures
//! 2. Ensure one handler's failure doesn't affect other handlers
//! 3. Track and report all errors
//! 4. Maintain event delivery guarantees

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
struct FailingHandler {
    failure_reason: String,
}

impl FailingHandler {
    fn new(reason: String) -> Self {
        Self {
            failure_reason: reason,
        }
    }
}

impl EventHandler for FailingHandler {
    fn handle(&self, _event: &dyn Any) -> Result<(), String> {
        Err(self.failure_reason.clone())
    }

    fn name(&self) -> &str {
        "FailingHandler"
    }
}

/// Strategy for generating test events
fn arb_test_event() -> impl Strategy<Value = TestEvent> {
    (0u32..1000, "[a-zA-Z0-9_]{1,20}")
        .prop_map(|(id, message)| TestEvent { id, message })
}

/// Strategy for generating failure reasons
fn arb_failure_reason() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_]{1,20}"
}

proptest! {
    /// Property: Event bus continues despite handler failures
    #[test]
    fn prop_event_bus_continues_on_failure(event in arb_test_event()) {
        let bus = EventBus::new();
        let failing_handler = Arc::new(FailingHandler::new("Test failure".to_string()));
        let success_handler = Arc::new(SuccessHandler::new());

        let metadata1 = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);
        let metadata2 = HandlerMetadata::new("SuccessHandler".to_string(), "TestEvent".to_string(), 0);

        bus.subscribe::<TestEvent>(failing_handler as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<TestEvent>(success_handler.clone() as Arc<dyn EventHandler>, metadata2);

        let result = bus.publish(event);
        
        prop_assert!(result.is_ok(), "Publishing should succeed despite handler failure");
        prop_assert_eq!(success_handler.get_call_count(), 1, "Success handler should still be called");
    }

    /// Property: One handler's failure doesn't affect other handlers
    #[test]
    fn prop_handler_failure_isolation(event in arb_test_event()) {
        let bus = EventBus::new();
        let failing_handler = Arc::new(FailingHandler::new("Failure".to_string()));
        let success_handler1 = Arc::new(SuccessHandler::new());
        let success_handler2 = Arc::new(SuccessHandler::new());

        let metadata1 = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);
        let metadata2 = HandlerMetadata::new("SuccessHandler1".to_string(), "TestEvent".to_string(), 0);
        let metadata3 = HandlerMetadata::new("SuccessHandler2".to_string(), "TestEvent".to_string(), 0);

        bus.subscribe::<TestEvent>(failing_handler as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<TestEvent>(success_handler1.clone() as Arc<dyn EventHandler>, metadata2);
        bus.subscribe::<TestEvent>(success_handler2.clone() as Arc<dyn EventHandler>, metadata3);

        let result = bus.publish(event);
        
        prop_assert!(result.is_ok(), "Publishing should succeed");
        prop_assert_eq!(success_handler1.get_call_count(), 1, "First success handler should be called");
        prop_assert_eq!(success_handler2.get_call_count(), 1, "Second success handler should be called");
    }

    /// Property: Errors are tracked and reported
    #[test]
    fn prop_errors_tracked_and_reported(
        event in arb_test_event(),
        failure_reason in arb_failure_reason()
    ) {
        let bus = EventBus::new();
        let failing_handler = Arc::new(FailingHandler::new(failure_reason.clone()));
        let metadata = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);

        bus.subscribe::<TestEvent>(failing_handler as Arc<dyn EventHandler>, metadata);

        let result = bus.publish(event);
        
        prop_assert!(result.is_ok(), "Publishing should succeed");
        prop_assert_eq!(bus.handler_error_count(), 1, "Error should be tracked");
        
        let errors = bus.get_handler_errors();
        prop_assert_eq!(errors.len(), 1, "One error should be recorded");
        prop_assert_eq!(&errors[0].0, "FailingHandler", "Error should be from FailingHandler");
        prop_assert_eq!(&errors[0].1, &failure_reason, "Error reason should be preserved");
    }

    /// Property: Multiple handler failures are all tracked
    #[test]
    fn prop_multiple_failures_tracked(event in arb_test_event()) {
        let bus = EventBus::new();
        let failing_handler1 = Arc::new(FailingHandler::new("Failure1".to_string()));
        let failing_handler2 = Arc::new(FailingHandler::new("Failure2".to_string()));
        let success_handler = Arc::new(SuccessHandler::new());

        let metadata1 = HandlerMetadata::new("FailingHandler1".to_string(), "TestEvent".to_string(), 0);
        let metadata2 = HandlerMetadata::new("FailingHandler2".to_string(), "TestEvent".to_string(), 0);
        let metadata3 = HandlerMetadata::new("SuccessHandler".to_string(), "TestEvent".to_string(), 0);

        bus.subscribe::<TestEvent>(failing_handler1 as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<TestEvent>(failing_handler2 as Arc<dyn EventHandler>, metadata2);
        bus.subscribe::<TestEvent>(success_handler.clone() as Arc<dyn EventHandler>, metadata3);

        let result = bus.publish(event);
        
        prop_assert!(result.is_ok(), "Publishing should succeed");
        prop_assert_eq!(bus.handler_error_count(), 2, "Both errors should be tracked");
        prop_assert_eq!(success_handler.get_call_count(), 1, "Success handler should still be called");
    }

    /// Property: Event delivery continues across multiple publishes with failures
    #[test]
    fn prop_delivery_continues_across_publishes(
        events in prop::collection::vec(arb_test_event(), 1..5)
    ) {
        let bus = EventBus::new();
        let failing_handler = Arc::new(FailingHandler::new("Failure".to_string()));
        let success_handler = Arc::new(SuccessHandler::new());

        let metadata1 = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);
        let metadata2 = HandlerMetadata::new("SuccessHandler".to_string(), "TestEvent".to_string(), 0);

        bus.subscribe::<TestEvent>(failing_handler as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<TestEvent>(success_handler.clone() as Arc<dyn EventHandler>, metadata2);

        let event_count = events.len();
        for event in events {
            let result = bus.publish(event);
            prop_assert!(result.is_ok(), "Each publish should succeed");
        }
        
        prop_assert_eq!(
            success_handler.get_call_count(),
            event_count,
            "Success handler should be called for each event"
        );
        prop_assert_eq!(
            bus.handler_error_count(),
            event_count,
            "Error should be tracked for each event"
        );
    }
}

/// Unit test: Event bus continues despite handler failures
#[test]
fn test_event_bus_continues_on_failure() {
    let bus = EventBus::new();
    let failing_handler = Arc::new(FailingHandler::new("Test failure".to_string()));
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

    assert!(result.is_ok(), "Publishing should succeed despite handler failure");
    assert_eq!(success_handler.get_call_count(), 1);
}

/// Unit test: One handler's failure doesn't affect other handlers
#[test]
fn test_handler_failure_isolation() {
    let bus = EventBus::new();
    let failing_handler = Arc::new(FailingHandler::new("Failure".to_string()));
    let success_handler1 = Arc::new(SuccessHandler::new());
    let success_handler2 = Arc::new(SuccessHandler::new());

    let metadata1 = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);
    let metadata2 = HandlerMetadata::new("SuccessHandler1".to_string(), "TestEvent".to_string(), 0);
    let metadata3 = HandlerMetadata::new("SuccessHandler2".to_string(), "TestEvent".to_string(), 0);

    bus.subscribe::<TestEvent>(failing_handler as Arc<dyn EventHandler>, metadata1);
    bus.subscribe::<TestEvent>(success_handler1.clone() as Arc<dyn EventHandler>, metadata2);
    bus.subscribe::<TestEvent>(success_handler2.clone() as Arc<dyn EventHandler>, metadata3);

    let event = TestEvent {
        id: 1,
        message: "test".to_string(),
    };

    let result = bus.publish(event);

    assert!(result.is_ok());
    assert_eq!(success_handler1.get_call_count(), 1);
    assert_eq!(success_handler2.get_call_count(), 1);
}

/// Unit test: Errors are tracked and reported
#[test]
fn test_errors_tracked_and_reported() {
    let bus = EventBus::new();
    let failing_handler = Arc::new(FailingHandler::new("Test error".to_string()));
    let metadata = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);

    bus.subscribe::<TestEvent>(failing_handler as Arc<dyn EventHandler>, metadata);

    let event = TestEvent {
        id: 1,
        message: "test".to_string(),
    };

    let result = bus.publish(event);

    assert!(result.is_ok());
    assert_eq!(bus.handler_error_count(), 1);

    let errors = bus.get_handler_errors();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].0, "FailingHandler");
    assert_eq!(errors[0].1, "Test error");
}

/// Unit test: Multiple handler failures are all tracked
#[test]
fn test_multiple_failures_tracked() {
    let bus = EventBus::new();
    let failing_handler1 = Arc::new(FailingHandler::new("Failure1".to_string()));
    let failing_handler2 = Arc::new(FailingHandler::new("Failure2".to_string()));
    let success_handler = Arc::new(SuccessHandler::new());

    let metadata1 = HandlerMetadata::new("FailingHandler1".to_string(), "TestEvent".to_string(), 0);
    let metadata2 = HandlerMetadata::new("FailingHandler2".to_string(), "TestEvent".to_string(), 0);
    let metadata3 = HandlerMetadata::new("SuccessHandler".to_string(), "TestEvent".to_string(), 0);

    bus.subscribe::<TestEvent>(failing_handler1 as Arc<dyn EventHandler>, metadata1);
    bus.subscribe::<TestEvent>(failing_handler2 as Arc<dyn EventHandler>, metadata2);
    bus.subscribe::<TestEvent>(success_handler.clone() as Arc<dyn EventHandler>, metadata3);

    let event = TestEvent {
        id: 1,
        message: "test".to_string(),
    };

    let result = bus.publish(event);

    assert!(result.is_ok());
    assert_eq!(bus.handler_error_count(), 2);
    assert_eq!(success_handler.get_call_count(), 1);
}

/// Unit test: Event delivery continues across multiple publishes with failures
#[test]
fn test_delivery_continues_across_publishes() {
    let bus = EventBus::new();
    let failing_handler = Arc::new(FailingHandler::new("Failure".to_string()));
    let success_handler = Arc::new(SuccessHandler::new());

    let metadata1 = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);
    let metadata2 = HandlerMetadata::new("SuccessHandler".to_string(), "TestEvent".to_string(), 0);

    bus.subscribe::<TestEvent>(failing_handler as Arc<dyn EventHandler>, metadata1);
    bus.subscribe::<TestEvent>(success_handler.clone() as Arc<dyn EventHandler>, metadata2);

    for i in 0..5 {
        let event = TestEvent {
            id: i,
            message: format!("event{}", i),
        };
        let result = bus.publish(event);
        assert!(result.is_ok());
    }

    assert_eq!(success_handler.get_call_count(), 5);
    assert_eq!(bus.handler_error_count(), 5);
}

/// Unit test: Clear handler errors works correctly
#[test]
fn test_clear_handler_errors() {
    let bus = EventBus::new();
    let failing_handler = Arc::new(FailingHandler::new("Failure".to_string()));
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

/// Unit test: Publishing with no handlers succeeds
#[test]
fn test_publish_with_no_handlers() {
    let bus = EventBus::new();

    let event = TestEvent {
        id: 1,
        message: "test".to_string(),
    };

    let result = bus.publish(event);
    assert!(result.is_ok());
}

/// Unit test: Mixed success and failure handlers
#[test]
fn test_mixed_success_and_failure_handlers() {
    let bus = EventBus::new();
    let success_handler1 = Arc::new(SuccessHandler::new());
    let failing_handler = Arc::new(FailingHandler::new("Failure".to_string()));
    let success_handler2 = Arc::new(SuccessHandler::new());

    let metadata1 = HandlerMetadata::new("SuccessHandler1".to_string(), "TestEvent".to_string(), 0);
    let metadata2 = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);
    let metadata3 = HandlerMetadata::new("SuccessHandler2".to_string(), "TestEvent".to_string(), 0);

    bus.subscribe::<TestEvent>(success_handler1.clone() as Arc<dyn EventHandler>, metadata1);
    bus.subscribe::<TestEvent>(failing_handler as Arc<dyn EventHandler>, metadata2);
    bus.subscribe::<TestEvent>(success_handler2.clone() as Arc<dyn EventHandler>, metadata3);

    let event = TestEvent {
        id: 1,
        message: "test".to_string(),
    };

    let result = bus.publish(event);

    assert!(result.is_ok());
    assert_eq!(success_handler1.get_call_count(), 1);
    assert_eq!(success_handler2.get_call_count(), 1);
    assert_eq!(bus.handler_error_count(), 1);
}
