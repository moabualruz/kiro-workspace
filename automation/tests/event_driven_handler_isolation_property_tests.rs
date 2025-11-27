//! Property-based tests for Handler Isolation
//!
//! This module contains property-based tests that verify the Handler Isolation property
//! for the event-driven architecture feature F12.
//!
//! **Feature: automation-refactor, Property 2: Handler Isolation**
//! **Validates: Requirements F12-3**

use proptest::prelude::*;
use std::sync::{Arc, Mutex};
use workspace_tools::application::event_bus::{EventHandler, HandlerMetadata};
use workspace_tools::application::EventBus;

/// Test event type for property testing
#[derive(Debug, Clone)]
struct TestEvent {
    id: u32,
    data: String,
}

/// Test handler that can be configured to fail
#[derive(Debug)]
struct ConfigurableEventHandler {
    name: String,
    should_fail: bool,
    failure_message: String,
    execution_count: Arc<Mutex<usize>>,
    received_events: Arc<Mutex<Vec<TestEvent>>>,
}

impl ConfigurableEventHandler {
    fn new(name: &str, should_fail: bool, failure_message: &str) -> Self {
        Self {
            name: name.to_string(),
            should_fail,
            failure_message: failure_message.to_string(),
            execution_count: Arc::new(Mutex::new(0)),
            received_events: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn get_execution_count(&self) -> usize {
        *self.execution_count.lock().unwrap()
    }

    fn get_received_events(&self) -> Vec<TestEvent> {
        self.received_events.lock().unwrap().clone()
    }
}

impl EventHandler for ConfigurableEventHandler {
    fn handle(&self, event: &dyn std::any::Any) -> Result<(), String> {
        // Increment execution count regardless of success/failure
        *self.execution_count.lock().unwrap() += 1;

        if let Some(test_event) = event.downcast_ref::<TestEvent>() {
            if self.should_fail {
                Err(self.failure_message.clone())
            } else {
                self.received_events
                    .lock()
                    .unwrap()
                    .push(test_event.clone());
                Ok(())
            }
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
    (0u32..1000, "[a-zA-Z0-9]{1,20}").prop_map(|(id, data)| TestEvent { id, data })
}

/// Generate arbitrary failure messages
fn arb_failure_message() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9 ]{5,50}".prop_map(|s| format!("Error: {}", s))
}

/// Property: Handler Isolation - Single Failing Handler
///
/// When one handler fails, other handlers should still execute successfully.
/// This verifies that handler errors don't prevent other handlers from executing.
proptest! {
    #[test]
    fn prop_handler_isolation_single_failure(
        event in arb_test_event(),
        failure_message in arb_failure_message(),
        num_success_handlers in 1usize..5
    ) {
        let bus = EventBus::new();
        let mut success_handlers = Vec::new();

        // Register one failing handler
        let failing_handler = Arc::new(ConfigurableEventHandler::new(
            "FailingHandler",
            true,
            &failure_message
        ));
        let metadata = HandlerMetadata::new("FailingHandler".to_string(), "TestEvent".to_string(), 0);
        bus.subscribe::<TestEvent>(failing_handler.clone() as Arc<dyn EventHandler>, metadata);

        // Register multiple successful handlers
        for i in 0..num_success_handlers {
            let success_handler = Arc::new(ConfigurableEventHandler::new(
                &format!("SuccessHandler_{}", i),
                false,
                ""
            ));
            let metadata = HandlerMetadata::new(
                format!("SuccessHandler_{}", i),
                "TestEvent".to_string(),
                0
            );
            bus.subscribe::<TestEvent>(success_handler.clone() as Arc<dyn EventHandler>, metadata);
            success_handlers.push(success_handler);
        }

        // Publish event
        let publish_result = bus.publish(event.clone());
        prop_assert!(publish_result.is_ok()); // Publishing should succeed despite handler failure

        // Verify failing handler was executed but failed
        prop_assert_eq!(failing_handler.get_execution_count(), 1);
        prop_assert_eq!(failing_handler.get_received_events().len(), 0); // Should not have received event due to failure

        // Verify all successful handlers were executed and received the event
        for handler in &success_handlers {
            prop_assert_eq!(handler.get_execution_count(), 1);
            let received_events = handler.get_received_events();
            prop_assert_eq!(received_events.len(), 1);
            prop_assert_eq!(received_events[0].id, event.id);
            prop_assert_eq!(&received_events[0].data, &event.data);
        }
    }
}

/// Property: Handler Isolation - Multiple Failing Handlers
///
/// When multiple handlers fail, remaining handlers should still execute successfully.
proptest! {
    #[test]
    fn prop_handler_isolation_multiple_failures(
        event in arb_test_event(),
        num_failing_handlers in 1usize..4,
        num_success_handlers in 1usize..4
    ) {
        let bus = EventBus::new();
        let mut failing_handlers = Vec::new();
        let mut success_handlers = Vec::new();

        // Register multiple failing handlers
        for i in 0..num_failing_handlers {
            let failing_handler = Arc::new(ConfigurableEventHandler::new(
                &format!("FailingHandler_{}", i),
                true,
                &format!("Failure from handler {}", i)
            ));
            let metadata = HandlerMetadata::new(
                format!("FailingHandler_{}", i),
                "TestEvent".to_string(),
                0
            );
            bus.subscribe::<TestEvent>(failing_handler.clone() as Arc<dyn EventHandler>, metadata);
            failing_handlers.push(failing_handler);
        }

        // Register multiple successful handlers
        for i in 0..num_success_handlers {
            let success_handler = Arc::new(ConfigurableEventHandler::new(
                &format!("SuccessHandler_{}", i),
                false,
                ""
            ));
            let metadata = HandlerMetadata::new(
                format!("SuccessHandler_{}", i),
                "TestEvent".to_string(),
                0
            );
            bus.subscribe::<TestEvent>(success_handler.clone() as Arc<dyn EventHandler>, metadata);
            success_handlers.push(success_handler);
        }

        // Publish event
        let publish_result = bus.publish(event.clone());
        prop_assert!(publish_result.is_ok()); // Publishing should succeed despite handler failures

        // Verify all failing handlers were executed
        for handler in &failing_handlers {
            prop_assert_eq!(handler.get_execution_count(), 1);
            prop_assert_eq!(handler.get_received_events().len(), 0);
        }

        // Verify all successful handlers were executed and received the event
        for handler in &success_handlers {
            prop_assert_eq!(handler.get_execution_count(), 1);
            let received_events = handler.get_received_events();
            prop_assert_eq!(received_events.len(), 1);
            prop_assert_eq!(received_events[0].id, event.id);
            prop_assert_eq!(&received_events[0].data, &event.data);
        }
    }
}

/// Property: Handler Isolation - Alternating Failures
///
/// When handlers are mixed (some fail, some succeed), all should be executed
/// and successful handlers should receive events.
proptest! {
    #[test]
    fn prop_handler_isolation_alternating_failures(
        event in arb_test_event(),
        num_handlers in 2usize..6
    ) {
        let bus = EventBus::new();
        let mut handlers = Vec::new();

        // Register handlers alternating between success and failure
        for i in 0..num_handlers {
            let should_fail = i % 2 == 0;
            let handler = Arc::new(ConfigurableEventHandler::new(
                &format!("Handler_{}", i),
                should_fail,
                &format!("Failure from handler {}", i)
            ));
            let metadata = HandlerMetadata::new(
                format!("Handler_{}", i),
                "TestEvent".to_string(),
                0
            );
            bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata);
            handlers.push((handler, should_fail));
        }

        // Publish event
        let publish_result = bus.publish(event.clone());
        prop_assert!(publish_result.is_ok()); // Publishing should succeed despite handler failures

        // Verify all handlers were executed
        for (handler, should_fail) in &handlers {
            prop_assert_eq!(handler.get_execution_count(), 1);

            if *should_fail {
                // Failing handlers should not have received the event
                prop_assert_eq!(handler.get_received_events().len(), 0);
            } else {
                // Successful handlers should have received the event
                let received_events = handler.get_received_events();
                prop_assert_eq!(received_events.len(), 1);
                prop_assert_eq!(received_events[0].id, event.id);
                prop_assert_eq!(&received_events[0].data, &event.data);
            }
        }
    }
}

/// Property: Handler Isolation - No Cascade Failures
///
/// Handler failures should not cascade to prevent other handlers from executing.
/// Each handler should be executed independently.
proptest! {
    #[test]
    fn prop_handler_isolation_no_cascade_failures(
        events in prop::collection::vec(arb_test_event(), 1..5),
        num_handlers in 2usize..5
    ) {
        let bus = EventBus::new();
        let mut handlers = Vec::new();

        // Register handlers
        for i in 0..num_handlers {
            let should_fail = i == 0; // Only first handler fails
            let handler = Arc::new(ConfigurableEventHandler::new(
                &format!("Handler_{}", i),
                should_fail,
                "First handler always fails"
            ));
            let metadata = HandlerMetadata::new(
                format!("Handler_{}", i),
                "TestEvent".to_string(),
                0
            );
            bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata);
            handlers.push((handler, should_fail));
        }

        // Publish multiple events
        for event in &events {
            let publish_result = bus.publish(event.clone());
            prop_assert!(publish_result.is_ok());
        }

        // Verify all handlers were executed for all events
        for (handler, should_fail) in &handlers {
            prop_assert_eq!(handler.get_execution_count(), events.len());

            if *should_fail {
                // Failing handler should not have received any events
                prop_assert_eq!(handler.get_received_events().len(), 0);
            } else {
                // Successful handlers should have received all events
                let received_events = handler.get_received_events();
                prop_assert_eq!(received_events.len(), events.len());

                // Verify all events were received in order
                for (i, (expected, received)) in events.iter().zip(received_events.iter()).enumerate() {
                    prop_assert_eq!(received.id, expected.id, "Event {} order mismatch", i);
                    prop_assert_eq!(&received.data, &expected.data, "Event {} data mismatch", i);
                }
            }
        }
    }
}

/// Property: Handler Isolation - Execution Count Accuracy
///
/// Each handler should be executed exactly once per published event,
/// regardless of other handlers' success or failure.
proptest! {
    #[test]
    fn prop_handler_isolation_execution_count_accuracy(
        events in prop::collection::vec(arb_test_event(), 1..10),
        num_handlers in 1usize..5
    ) {
        let bus = EventBus::new();
        let mut handlers = Vec::new();

        // Register handlers with mixed success/failure
        for i in 0..num_handlers {
            let should_fail = i % 2 == 0;
            let handler = Arc::new(ConfigurableEventHandler::new(
                &format!("Handler_{}", i),
                should_fail,
                &format!("Handler {} fails", i)
            ));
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

        // Verify each handler was executed exactly once per event
        for handler in &handlers {
            let execution_count = handler.get_execution_count();
            prop_assert_eq!(execution_count, events.len(), "Handler should execute once per event");
        }
    }
}
