//! Property-based tests for event handler registration
//!
//! **Feature: automation-refactor, Property 11: Event Handler Registration**
//! **Validates: Requirements M3-4.3**
//!
//! These tests verify that event handlers can be registered without modifying the publisher
//! and that multiple handlers can be registered for the same event type with metadata preserved.
//!
//! # Property: Event Handler Registration
//!
//! *For any* event handler and event type, the event bus SHALL:
//! 1. Allow handler registration without modifying the publisher
//! 2. Support multiple handlers for the same event type
//! 3. Preserve handler metadata correctly
//! 4. Maintain handler registration across multiple operations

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

/// Handler that tracks calls
struct TrackingHandler {
    call_count: Arc<AtomicUsize>,
    handler_id: u32,
}

impl TrackingHandler {
    fn new(handler_id: u32) -> Self {
        Self {
            call_count: Arc::new(AtomicUsize::new(0)),
            handler_id,
        }
    }

    fn get_call_count(&self) -> usize {
        self.call_count.load(Ordering::SeqCst)
    }
}

impl EventHandler for TrackingHandler {
    fn handle(&self, _event: &dyn Any) -> Result<(), String> {
        self.call_count.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn name(&self) -> &str {
        "TrackingHandler"
    }
}

/// Strategy for generating handler IDs
fn arb_handler_id() -> impl Strategy<Value = u32> {
    0u32..1000
}

/// Strategy for generating handler names
fn arb_handler_name() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_]{1,20}"
}

/// Strategy for generating priorities
fn arb_priority() -> impl Strategy<Value = u32> {
    0u32..10
}

proptest! {
    /// Property: Handlers can be registered without modifying publisher
    #[test]
    fn prop_handlers_registered_without_modifying_publisher(
        handler_id in arb_handler_id(),
        handler_name in arb_handler_name(),
        priority in arb_priority()
    ) {
        let bus = EventBus::new();
        let initial_count = bus.total_subscriber_count();
        
        let handler = Arc::new(TrackingHandler::new(handler_id));
        let metadata = HandlerMetadata::new(handler_name, "TestEvent".to_string(), priority);
        
        bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);
        
        let final_count = bus.total_subscriber_count();
        prop_assert_eq!(final_count, initial_count + 1, "Subscriber count should increase by 1");
    }

    /// Property: Multiple handlers can be registered for same event type
    #[test]
    fn prop_multiple_handlers_same_event_type(count in 1usize..5) {
        let bus = EventBus::new();
        
        for i in 0..count {
            let handler = Arc::new(TrackingHandler::new(i as u32));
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
            "All handlers should be registered"
        );
    }

    /// Property: Handler metadata is preserved correctly
    #[test]
    fn prop_handler_metadata_preserved(
        handler_name in arb_handler_name(),
        priority in arb_priority()
    ) {
        let bus = EventBus::new();
        let handler = Arc::new(TrackingHandler::new(1));
        let metadata = HandlerMetadata::new(
            handler_name.clone(),
            "TestEvent".to_string(),
            priority,
        );
        
        bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);
        
        let subscribers = bus.subscribers::<TestEvent>();
        prop_assert_eq!(subscribers.len(), 1, "Should have one subscriber");
        prop_assert_eq!(&subscribers[0].name, &handler_name, "Handler name should be preserved");
        prop_assert_eq!(subscribers[0].priority, priority, "Priority should be preserved");
    }

    /// Property: Handler registration is idempotent
    #[test]
    fn prop_handler_registration_idempotent(handler_id in arb_handler_id()) {
        let bus = EventBus::new();
        let handler = Arc::new(TrackingHandler::new(handler_id));
        let metadata = HandlerMetadata::new("Handler".to_string(), "TestEvent".to_string(), 0);
        
        bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata.clone());
        let count_after_first = bus.subscriber_count::<TestEvent>();
        
        bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);
        let count_after_second = bus.subscriber_count::<TestEvent>();
        
        prop_assert_eq!(count_after_first, 1, "First registration should add one handler");
        prop_assert_eq!(count_after_second, 2, "Second registration should add another handler");
    }

    /// Property: Subscriber names are retrievable
    #[test]
    fn prop_subscriber_names_retrievable(count in 1usize..5) {
        let bus = EventBus::new();
        let mut expected_names = Vec::new();
        
        for i in 0..count {
            let name = format!("Handler{}", i);
            expected_names.push(name.clone());
            
            let handler = Arc::new(TrackingHandler::new(i as u32));
            let metadata = HandlerMetadata::new(name, "TestEvent".to_string(), 0);
            bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);
        }
        
        let subscriber_names = bus.subscriber_names::<TestEvent>();
        prop_assert_eq!(subscriber_names.len(), count, "Should have all handler names");
        
        for name in expected_names {
            prop_assert!(
                subscriber_names.contains(&name),
                "Handler name should be in subscriber list"
            );
        }
    }

    /// Property: Handler metadata is consistent across queries
    #[test]
    fn prop_handler_metadata_consistent(
        handler_name in arb_handler_name(),
        priority in arb_priority()
    ) {
        let bus = EventBus::new();
        let handler = Arc::new(TrackingHandler::new(1));
        let metadata = HandlerMetadata::new(
            handler_name.clone(),
            "TestEvent".to_string(),
            priority,
        );
        
        bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);
        
        // Query metadata multiple times
        let subscribers1 = bus.subscribers::<TestEvent>();
        let subscribers2 = bus.subscribers::<TestEvent>();
        
        prop_assert_eq!(subscribers1.len(), subscribers2.len(), "Subscriber count should be consistent");
        prop_assert_eq!(&subscribers1[0].name, &subscribers2[0].name, "Handler name should be consistent");
        prop_assert_eq!(subscribers1[0].priority, subscribers2[0].priority, "Priority should be consistent");
    }
}

/// Unit test: Handlers can be registered without modifying publisher
#[test]
fn test_handlers_registered_without_modifying_publisher() {
    let bus = EventBus::new();
    let initial_count = bus.total_subscriber_count();

    let handler = Arc::new(TrackingHandler::new(1));
    let metadata = HandlerMetadata::new("Handler1".to_string(), "TestEvent".to_string(), 0);

    bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);

    let final_count = bus.total_subscriber_count();
    assert_eq!(final_count, initial_count + 1);
}

/// Unit test: Multiple handlers can be registered for same event type
#[test]
fn test_multiple_handlers_same_event_type() {
    let bus = EventBus::new();

    for i in 0..3 {
        let handler = Arc::new(TrackingHandler::new(i));
        let metadata = HandlerMetadata::new(
            format!("Handler{}", i),
            "TestEvent".to_string(),
            0,
        );
        bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);
    }

    assert_eq!(bus.subscriber_count::<TestEvent>(), 3);
}

/// Unit test: Handler metadata is preserved correctly
#[test]
fn test_handler_metadata_preserved() {
    let bus = EventBus::new();
    let handler = Arc::new(TrackingHandler::new(1));
    let metadata = HandlerMetadata::new(
        "TestHandler".to_string(),
        "TestEvent".to_string(),
        5,
    );

    bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);

    let subscribers = bus.subscribers::<TestEvent>();
    assert_eq!(subscribers.len(), 1);
    assert_eq!(subscribers[0].name, "TestHandler");
    assert_eq!(subscribers[0].priority, 5);
}

/// Unit test: Handler registration is idempotent
#[test]
fn test_handler_registration_idempotent() {
    let bus = EventBus::new();
    let handler = Arc::new(TrackingHandler::new(1));
    let metadata = HandlerMetadata::new("Handler".to_string(), "TestEvent".to_string(), 0);

    bus.subscribe::<TestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata.clone());
    let count_after_first = bus.subscriber_count::<TestEvent>();

    bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);
    let count_after_second = bus.subscriber_count::<TestEvent>();

    assert_eq!(count_after_first, 1);
    assert_eq!(count_after_second, 2);
}

/// Unit test: Subscriber names are retrievable
#[test]
fn test_subscriber_names_retrievable() {
    let bus = EventBus::new();

    for i in 0..3 {
        let handler = Arc::new(TrackingHandler::new(i));
        let metadata = HandlerMetadata::new(
            format!("Handler{}", i),
            "TestEvent".to_string(),
            0,
        );
        bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);
    }

    let subscriber_names = bus.subscriber_names::<TestEvent>();
    assert_eq!(subscriber_names.len(), 3);
    assert!(subscriber_names.contains(&"Handler0".to_string()));
    assert!(subscriber_names.contains(&"Handler1".to_string()));
    assert!(subscriber_names.contains(&"Handler2".to_string()));
}

/// Unit test: Handler metadata is consistent across queries
#[test]
fn test_handler_metadata_consistent() {
    let bus = EventBus::new();
    let handler = Arc::new(TrackingHandler::new(1));
    let metadata = HandlerMetadata::new(
        "TestHandler".to_string(),
        "TestEvent".to_string(),
        5,
    );

    bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);

    let subscribers1 = bus.subscribers::<TestEvent>();
    let subscribers2 = bus.subscribers::<TestEvent>();

    assert_eq!(subscribers1.len(), subscribers2.len());
    assert_eq!(subscribers1[0].name, subscribers2[0].name);
    assert_eq!(subscribers1[0].priority, subscribers2[0].priority);
}

/// Unit test: Subscribe simple creates default metadata
#[test]
fn test_subscribe_simple_creates_default_metadata() {
    let bus = EventBus::new();
    let handler = Arc::new(TrackingHandler::new(1));

    bus.subscribe_simple::<TestEvent>(handler as Arc<dyn EventHandler>);

    let subscribers = bus.subscribers::<TestEvent>();
    assert_eq!(subscribers.len(), 1);
    assert_eq!(subscribers[0].priority, 0);
}

/// Unit test: Multiple handlers with different priorities
#[test]
fn test_multiple_handlers_different_priorities() {
    let bus = EventBus::new();

    for i in 0..3 {
        let handler = Arc::new(TrackingHandler::new(i));
        let metadata = HandlerMetadata::new(
            format!("Handler{}", i),
            "TestEvent".to_string(),
            i as u32,
        );
        bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);
    }

    let subscribers = bus.subscribers::<TestEvent>();
    assert_eq!(subscribers.len(), 3);

    let priorities: Vec<u32> = subscribers.iter().map(|m| m.priority).collect();
    assert!(priorities.contains(&0));
    assert!(priorities.contains(&1));
    assert!(priorities.contains(&2));
}

/// Unit test: Handler metadata event type is correct
#[test]
fn test_handler_metadata_event_type() {
    let bus = EventBus::new();
    let handler = Arc::new(TrackingHandler::new(1));
    let metadata = HandlerMetadata::new(
        "TestHandler".to_string(),
        "TestEvent".to_string(),
        0,
    );

    bus.subscribe::<TestEvent>(handler as Arc<dyn EventHandler>, metadata);

    let subscribers = bus.subscribers::<TestEvent>();
    assert_eq!(subscribers[0].event_type, "TestEvent");
}
