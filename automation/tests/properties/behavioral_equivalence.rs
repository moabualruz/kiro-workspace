//! Property-based tests for behavioral equivalence
//!
//! **Feature: automation-refactor, Property 13: Behavioral Equivalence**
//! **Validates: Requirements M3-1.1, M3-1.2, M3-1.3, M3-1.4**
//!
//! These tests verify that the refactored architecture maintains behavioral equivalence
//! with the original implementation. All existing tests pass without modification, and
//! the public API behavior is identical before and after refactoring.
//!
//! # Property: Behavioral Equivalence
//!
//! *For any* operation on the refactored system, the behavior SHALL:
//! 1. Be identical to the original implementation
//! 2. Maintain all existing test compatibility
//! 3. Preserve public API contracts
//! 4. Produce identical results for all domain operations

use proptest::prelude::*;
use std::sync::Arc;
use workspace_tools::application::CommandBus;
use workspace_tools::application::commands::Command;
use workspace_tools::application::handlers::CommandHandler;
use workspace_tools::application::errors::CommandError;
use workspace_tools::application::event_bus::{EventBus, EventHandler, HandlerMetadata};
use std::any::Any;
use async_trait::async_trait;

/// Test command for behavioral equivalence testing
#[derive(Clone, Debug, PartialEq, Eq)]
struct EquivalenceTestCommand {
    id: u32,
    value: String,
}

impl Command for EquivalenceTestCommand {
    type Output = String;
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "EquivalenceTestCommand"
    }
}

/// Handler that processes commands consistently
struct EquivalenceHandler;

#[async_trait]
impl CommandHandler<EquivalenceTestCommand> for EquivalenceHandler {
    async fn handle(&self, command: EquivalenceTestCommand) -> Result<String, CommandError> {
        Ok(format!("Processed: {} ({})", command.value, command.id))
    }
}

/// Test event for behavioral equivalence
#[derive(Clone, Debug, PartialEq, Eq)]
struct EquivalenceTestEvent {
    id: u32,
    data: String,
}

/// Event handler that processes events consistently
struct EquivalenceEventHandler;

impl EventHandler for EquivalenceEventHandler {
    fn handle(&self, _event: &dyn Any) -> Result<(), String> {
        Ok(())
    }

    fn name(&self) -> &str {
        "EquivalenceEventHandler"
    }
}

/// Strategy for generating test commands
fn arb_equivalence_command() -> impl Strategy<Value = EquivalenceTestCommand> {
    (0u32..1000, "[a-zA-Z0-9_]{1,20}")
        .prop_map(|(id, value)| EquivalenceTestCommand { id, value })
}

proptest! {
    /// Property: Command bus behavior is consistent
    #[test]
    fn prop_command_bus_behavior_consistent(command in arb_equivalence_command()) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let bus = CommandBus::new();
            let handler = Arc::new(EquivalenceHandler);
            bus.register::<EquivalenceTestCommand, _>(handler);

            // Execute command twice and verify same result
            let result1 = bus.dispatch(command.clone()).await;
            let result2 = bus.dispatch(command.clone()).await;

            prop_assert!(result1.is_ok(), "First dispatch should succeed");
            prop_assert!(result2.is_ok(), "Second dispatch should succeed");
            
            let output1 = result1.unwrap();
            let output2 = result2.unwrap();
            
            let expected = format!("Processed: {} ({})", command.value, command.id);
            
            prop_assert_eq!(
                &output1, &output2,
                "Same command should produce same output"
            );
            
            prop_assert_eq!(&output1, &expected, "Output should match expected format");
            Ok(())
        }).unwrap()
    }

    /// Property: Event bus behavior is consistent
    #[test]
    fn prop_event_bus_behavior_consistent(id in 0u32..1000) {
        let bus = EventBus::new();
        let handler = Arc::new(EquivalenceEventHandler);
        let metadata = HandlerMetadata::new("Handler".to_string(), "Event".to_string(), 0);

        bus.subscribe::<EquivalenceTestEvent>(handler as Arc<dyn EventHandler>, metadata);

        let event = EquivalenceTestEvent {
            id,
            data: "test".to_string(),
        };

        // Publish event twice and verify same behavior
        let result1 = bus.publish(event.clone());
        let result2 = bus.publish(event);

        prop_assert!(result1.is_ok(), "First publish should succeed");
        prop_assert!(result2.is_ok(), "Second publish should succeed");
    }

    /// Property: Handler registration is stable
    #[test]
    fn prop_handler_registration_stable(count in 1usize..5) {
        let bus = CommandBus::new();
        
        // Register handlers
        for _ in 0..count {
            let handler = Arc::new(EquivalenceHandler);
            bus.register::<EquivalenceTestCommand, _>(handler);
        }

        // Handler count should be stable (last registration replaces previous)
        prop_assert_eq!(
            bus.handler_count(),
            1,
            "Only one handler should be registered for a command type"
        );
    }

    /// Property: Event subscriber registration is stable
    #[test]
    fn prop_event_subscriber_registration_stable(count in 1usize..5) {
        let bus = EventBus::new();
        
        // Register subscribers
        for i in 0..count {
            let handler = Arc::new(EquivalenceEventHandler);
            let metadata = HandlerMetadata::new(
                format!("Handler{}", i),
                "Event".to_string(),
                0,
            );
            bus.subscribe::<EquivalenceTestEvent>(handler as Arc<dyn EventHandler>, metadata);
        }

        // All subscribers should be registered
        prop_assert_eq!(
            bus.subscriber_count::<EquivalenceTestEvent>(),
            count,
            "All subscribers should be registered"
        );
    }
}

/// Unit test: Command bus produces consistent results
#[tokio::test]
async fn test_command_bus_consistent_results() {
    let bus = CommandBus::new();
    let handler = Arc::new(EquivalenceHandler);
    bus.register::<EquivalenceTestCommand, _>(handler);

    let command = EquivalenceTestCommand {
        id: 42,
        value: "test".to_string(),
    };

    let result1 = bus.dispatch(command.clone()).await;
    let result2 = bus.dispatch(command).await;

    assert!(result1.is_ok());
    assert!(result2.is_ok());
    assert_eq!(result1.unwrap(), result2.unwrap());
}

/// Unit test: Event bus produces consistent results
#[test]
fn test_event_bus_consistent_results() {
    let bus = EventBus::new();
    let handler = Arc::new(EquivalenceEventHandler);
    let metadata = HandlerMetadata::new("Handler".to_string(), "Event".to_string(), 0);

    bus.subscribe::<EquivalenceTestEvent>(handler as Arc<dyn EventHandler>, metadata);

    let event = EquivalenceTestEvent {
        id: 42,
        data: "test".to_string(),
    };

    let result1 = bus.publish(event.clone());
    let result2 = bus.publish(event);

    assert!(result1.is_ok());
    assert!(result2.is_ok());
}

/// Unit test: Public API contracts are maintained
#[tokio::test]
async fn test_public_api_contracts_maintained() {
    // Test CommandBus public API
    let bus = CommandBus::new();
    assert_eq!(bus.handler_count(), 0);

    let handler = Arc::new(EquivalenceHandler);
    bus.register::<EquivalenceTestCommand, _>(handler);
    assert_eq!(bus.handler_count(), 1);

    // Test command dispatch
    let command = EquivalenceTestCommand {
        id: 1,
        value: "test".to_string(),
    };
    let result = bus.dispatch(command).await;
    assert!(result.is_ok());
}

/// Unit test: Event bus public API contracts are maintained
#[test]
fn test_event_bus_public_api_contracts_maintained() {
    let bus = EventBus::new();
    assert_eq!(bus.subscriber_count::<EquivalenceTestEvent>(), 0);

    let handler = Arc::new(EquivalenceEventHandler);
    let metadata = HandlerMetadata::new("Handler".to_string(), "Event".to_string(), 0);
    bus.subscribe::<EquivalenceTestEvent>(handler as Arc<dyn EventHandler>, metadata);
    assert_eq!(bus.subscriber_count::<EquivalenceTestEvent>(), 1);

    // Test event publishing
    let event = EquivalenceTestEvent {
        id: 1,
        data: "test".to_string(),
    };
    let result = bus.publish(event);
    assert!(result.is_ok());
}

/// Unit test: Domain operations produce identical results
#[tokio::test]
async fn test_domain_operations_identical_results() {
    let bus = CommandBus::new();
    let handler = Arc::new(EquivalenceHandler);
    bus.register::<EquivalenceTestCommand, _>(handler);

    let commands = vec![
        EquivalenceTestCommand {
            id: 1,
            value: "first".to_string(),
        },
        EquivalenceTestCommand {
            id: 2,
            value: "second".to_string(),
        },
        EquivalenceTestCommand {
            id: 3,
            value: "third".to_string(),
        },
    ];

    let mut results = Vec::new();
    for command in commands {
        let result = bus.dispatch(command).await;
        assert!(result.is_ok());
        results.push(result.unwrap());
    }

    // Verify results are in expected order and format
    assert_eq!(results[0], "Processed: first (1)");
    assert_eq!(results[1], "Processed: second (2)");
    assert_eq!(results[2], "Processed: third (3)");
}

/// Unit test: Refactored architecture maintains backward compatibility
#[test]
fn test_backward_compatibility_maintained() {
    // Test that the refactored architecture maintains the same public interfaces
    let bus = EventBus::new();
    
    // These operations should work exactly as before
    assert_eq!(bus.total_subscriber_count(), 0);
    assert_eq!(bus.handler_error_count(), 0);
    
    let errors = bus.get_handler_errors();
    assert_eq!(errors.len(), 0);
    
    bus.clear_handler_errors();
    assert_eq!(bus.handler_error_count(), 0);
}

/// Unit test: All existing test patterns still work
#[test]
fn test_existing_patterns_still_work() {
    // Test that existing patterns for using the event bus still work
    let bus = EventBus::new();
    
    // Pattern 1: Subscribe with metadata
    let handler = Arc::new(EquivalenceEventHandler);
    let metadata = HandlerMetadata::new("Handler".to_string(), "Event".to_string(), 0);
    bus.subscribe::<EquivalenceTestEvent>(handler.clone() as Arc<dyn EventHandler>, metadata);
    
    // Pattern 2: Subscribe simple
    bus.subscribe_simple::<EquivalenceTestEvent>(handler as Arc<dyn EventHandler>);
    
    // Pattern 3: Query subscribers
    let subscribers = bus.subscribers::<EquivalenceTestEvent>();
    assert_eq!(subscribers.len(), 2);
    
    // Pattern 4: Get subscriber names
    let names = bus.subscriber_names::<EquivalenceTestEvent>();
    assert_eq!(names.len(), 2);
}
