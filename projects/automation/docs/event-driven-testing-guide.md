# Event-Driven Architecture Testing Guide

## Overview

This guide provides comprehensive testing strategies for event-driven components including unit tests, integration tests, and property-based tests.

## Testing Pyramid

The testing pyramid for event-driven architecture:

```
        /\
       /  \  E2E Tests (10%)
      /    \
     /------\
    /        \  Integration Tests (20%)
   /          \
  /------------\
 /              \ Unit Tests (70%)
/________________\
```

## Unit Testing

Unit tests verify individual components in isolation.

### Testing Event Handlers

#### Basic Handler Test

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn test_workspace_notification_handler_sends_notification() {
        // Arrange
        let notification_service = Arc::new(MockNotificationService::new());
        let handler = WorkspaceNotificationHandler::new(notification_service.clone());

        let event = WorkspaceCreatedEvent {
            workspace_id: "ws-123".to_string(),
            name: "Test Workspace".to_string(),
            timestamp: Utc::now(),
        };

        // Act
        let result = handler.handle(&event);

        // Assert
        assert!(result.is_ok());
        assert!(notification_service.was_called());
    }
}
```

#### Handler Error Handling Test

```rust
#[test]
fn test_workspace_notification_handler_error_handling() {
    // Arrange
    let notification_service = Arc::new(MockNotificationService::with_error());
    let handler = WorkspaceNotificationHandler::new(notification_service);

    let event = WorkspaceCreatedEvent {
        workspace_id: "ws-123".to_string(),
        name: "Test Workspace".to_string(),
        timestamp: Utc::now(),
    };

    // Act
    let result = handler.handle(&event);

    // Assert
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Failed to send notification"));
}
```

#### Handler with Invalid Event Type Test

```rust
#[test]
fn test_workspace_notification_handler_invalid_event_type() {
    // Arrange
    let notification_service = Arc::new(MockNotificationService::new());
    let handler = WorkspaceNotificationHandler::new(notification_service);

    let invalid_event = "not an event";

    // Act
    let result = handler.handle(&invalid_event);

    // Assert
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Invalid event type"));
}
```

### Testing Event Bus

#### Event Publishing Test

```rust
#[test]
fn test_event_bus_publishes_to_registered_handlers() {
    // Arrange
    let bus = EventBus::new();
    let handler = Arc::new(TestEventHandler::new());
    let metadata = HandlerMetadata::new(
        "TestHandler".to_string(),
        "String".to_string(),
        0
    );

    bus.subscribe::<String>(handler.clone(), metadata);

    // Act
    let result = bus.publish("test event".to_string());

    // Assert
    assert!(result.is_ok());
    assert_eq!(handler.call_count(), 1);
}
```

#### Multiple Handlers Test

```rust
#[test]
fn test_event_bus_publishes_to_multiple_handlers() {
    // Arrange
    let bus = EventBus::new();
    let handler1 = Arc::new(TestEventHandler::new());
    let handler2 = Arc::new(TestEventHandler::new());
    let metadata1 = HandlerMetadata::new("Handler1".to_string(), "String".to_string(), 0);
    let metadata2 = HandlerMetadata::new("Handler2".to_string(), "String".to_string(), 0);

    bus.subscribe::<String>(handler1.clone(), metadata1);
    bus.subscribe::<String>(handler2.clone(), metadata2);

    // Act
    let result = bus.publish("test event".to_string());

    // Assert
    assert!(result.is_ok());
    assert_eq!(handler1.call_count(), 1);
    assert_eq!(handler2.call_count(), 1);
}
```

#### Handler Error Isolation Test

```rust
#[test]
fn test_event_bus_handler_error_isolation() {
    // Arrange
    let bus = EventBus::new();
    let failing_handler = Arc::new(FailingEventHandler);
    let success_handler = Arc::new(TestEventHandler::new());
    let metadata1 = HandlerMetadata::new("FailingHandler".to_string(), "String".to_string(), 0);
    let metadata2 = HandlerMetadata::new("SuccessHandler".to_string(), "String".to_string(), 0);

    bus.subscribe::<String>(failing_handler, metadata1);
    bus.subscribe::<String>(success_handler.clone(), metadata2);

    // Act
    let result = bus.publish("test event".to_string());

    // Assert
    assert!(result.is_ok());  // Publishing succeeds despite handler failure
    assert_eq!(success_handler.call_count(), 1);  // Success handler still called
    assert_eq!(bus.handler_error_count(), 1);  // Error tracked
}
```

#### Handler Priority Test

```rust
#[test]
fn test_event_bus_handler_priority_ordering() {
    // Arrange
    let bus = EventBus::new();
    let handler1 = Arc::new(TestEventHandler::new());
    let handler2 = Arc::new(TestEventHandler::new());
    let handler3 = Arc::new(TestEventHandler::new());

    let metadata1 = HandlerMetadata::new("Handler1".to_string(), "String".to_string(), 1);
    let metadata2 = HandlerMetadata::new("Handler2".to_string(), "String".to_string(), 3);
    let metadata3 = HandlerMetadata::new("Handler3".to_string(), "String".to_string(), 2);

    bus.subscribe::<String>(handler1.clone(), metadata1);
    bus.subscribe::<String>(handler2.clone(), metadata2);
    bus.subscribe::<String>(handler3.clone(), metadata3);

    // Act
    let result = bus.publish("test event".to_string());

    // Assert
    assert!(result.is_ok());
    assert_eq!(handler1.call_count(), 1);
    assert_eq!(handler2.call_count(), 1);
    assert_eq!(handler3.call_count(), 1);

    // Verify priorities are correct
    let subscribers = bus.subscribers::<String>();
    let priorities: Vec<u32> = subscribers.iter().map(|m| m.priority).collect();
    assert!(priorities.contains(&1));
    assert!(priorities.contains(&2));
    assert!(priorities.contains(&3));
}
```

#### Subscription Management Test

```rust
#[test]
fn test_event_bus_subscription_management() {
    // Arrange
    let bus = EventBus::new();
    let handler = Arc::new(TestEventHandler::new());
    let metadata = HandlerMetadata::new("TestHandler".to_string(), "String".to_string(), 0);

    // Act & Assert - Subscribe
    bus.subscribe::<String>(handler.clone(), metadata);
    assert_eq!(bus.subscriber_count::<String>(), 1);

    // Act & Assert - Publish
    let result = bus.publish("test".to_string());
    assert!(result.is_ok());
    assert_eq!(handler.call_count(), 1);

    // Act & Assert - Unsubscribe
    let result = bus.unsubscribe::<String>();
    assert!(result.is_ok());
    assert_eq!(bus.subscriber_count::<String>(), 0);

    // Act & Assert - Publish after unsubscribe
    let result = bus.publish("test".to_string());
    assert!(result.is_ok());
    assert_eq!(handler.call_count(), 1);  // Not incremented
}
```

## Integration Testing

Integration tests verify multiple components working together.

### Testing Event Chains

```rust
#[test]
fn test_event_chain_workspace_creation_to_notification() {
    // Arrange
    let bus = Arc::new(EventBus::new());
    let workspace_service = Arc::new(MockWorkspaceService::new());
    let notification_service = Arc::new(MockNotificationService::new());

    // Register workspace handler
    let workspace_handler = Arc::new(WorkspaceEventHandler::new(
        workspace_service.clone(),
        bus.clone(),
    ));
    let metadata = HandlerMetadata::new(
        "WorkspaceHandler".to_string(),
        "WorkspaceCreated".to_string(),
        1
    );
    bus.subscribe::<WorkspaceCreatedEvent>(workspace_handler, metadata);

    // Register notification handler
    let notification_handler = Arc::new(NotificationEventHandler::new(
        notification_service.clone()
    ));
    let metadata = HandlerMetadata::new(
        "NotificationHandler".to_string(),
        "NotificationEvent".to_string(),
        0
    );
    bus.subscribe::<NotificationEvent>(notification_handler, metadata);

    // Act
    let event = WorkspaceCreatedEvent {
        workspace_id: "ws-123".to_string(),
        name: "Test Workspace".to_string(),
        timestamp: Utc::now(),
    };
    let result = bus.publish(event);

    // Assert
    assert!(result.is_ok());
    assert!(workspace_service.was_initialized());
    assert!(notification_service.was_called());
}
```

### Testing Multiple Subscribers

```rust
#[test]
fn test_multiple_subscribers_receive_same_event() {
    // Arrange
    let bus = Arc::new(EventBus::new());
    let handler1 = Arc::new(TestEventHandler::new());
    let handler2 = Arc::new(TestEventHandler::new());
    let handler3 = Arc::new(TestEventHandler::new());

    let metadata1 = HandlerMetadata::new("Handler1".to_string(), "String".to_string(), 0);
    let metadata2 = HandlerMetadata::new("Handler2".to_string(), "String".to_string(), 0);
    let metadata3 = HandlerMetadata::new("Handler3".to_string(), "String".to_string(), 0);

    bus.subscribe::<String>(handler1.clone(), metadata1);
    bus.subscribe::<String>(handler2.clone(), metadata2);
    bus.subscribe::<String>(handler3.clone(), metadata3);

    // Act
    let result = bus.publish("test event".to_string());

    // Assert
    assert!(result.is_ok());
    assert_eq!(handler1.call_count(), 1);
    assert_eq!(handler2.call_count(), 1);
    assert_eq!(handler3.call_count(), 1);
}
```

### Testing Dynamic Handler Registration

```rust
#[test]
fn test_dynamic_handler_registration() {
    // Arrange
    let bus = Arc::new(EventBus::new());
    let handler1 = Arc::new(TestEventHandler::new());

    // Act & Assert - Register first handler
    let metadata1 = HandlerMetadata::new("Handler1".to_string(), "String".to_string(), 0);
    bus.subscribe::<String>(handler1.clone(), metadata1);
    assert_eq!(bus.subscriber_count::<String>(), 1);

    // Publish event
    let result = bus.publish("test".to_string());
    assert!(result.is_ok());
    assert_eq!(handler1.call_count(), 1);

    // Act & Assert - Register second handler at runtime
    let handler2 = Arc::new(TestEventHandler::new());
    let metadata2 = HandlerMetadata::new("Handler2".to_string(), "String".to_string(), 0);
    bus.subscribe::<String>(handler2.clone(), metadata2);
    assert_eq!(bus.subscriber_count::<String>(), 2);

    // Publish event again
    let result = bus.publish("test".to_string());
    assert!(result.is_ok());
    assert_eq!(handler1.call_count(), 2);
    assert_eq!(handler2.call_count(), 1);
}
```

## Property-Based Testing

Property-based tests verify universal properties that should hold across all inputs.

### Property 1: Event Delivery Guarantee

**Property**: For any event published to the event bus and any handler subscribed to that event type, the handler SHALL be invoked with the published event.

```rust
#[cfg(test)]
mod property_tests {
    use proptest::prelude::*;
    use super::*;

    proptest! {
        #[test]
        fn prop_event_delivery_guarantee(
            event_type in ".*",
            handler_name in ".*"
        ) {
            // Arrange
            let bus = EventBus::new();
            let handler = Arc::new(TestEventHandler::new());
            let metadata = HandlerMetadata::new(
                handler_name.clone(),
                event_type.clone(),
                0
            );

            bus.subscribe::<String>(handler.clone(), metadata);

            // Act
            let result = bus.publish("test event".to_string());

            // Assert
            prop_assert!(result.is_ok());
            prop_assert_eq!(handler.call_count(), 1);
        }
    }
}
```

### Property 2: Handler Isolation

**Property**: For any set of handlers subscribed to the same event type, if one handler throws an error, all other handlers SHALL still be invoked.

```rust
proptest! {
    #[test]
    fn prop_handler_isolation(
        num_handlers in 1usize..10
    ) {
        // Arrange
        let bus = EventBus::new();
        let mut success_handlers = Vec::new();

        // Register one failing handler
        let failing_handler = Arc::new(FailingEventHandler);
        let metadata = HandlerMetadata::new(
            "FailingHandler".to_string(),
            "String".to_string(),
            0
        );
        bus.subscribe::<String>(failing_handler, metadata);

        // Register success handlers
        for i in 0..num_handlers {
            let handler = Arc::new(TestEventHandler::new());
            let metadata = HandlerMetadata::new(
                format!("Handler{}", i),
                "String".to_string(),
                0
            );
            bus.subscribe::<String>(handler.clone(), metadata);
            success_handlers.push(handler);
        }

        // Act
        let result = bus.publish("test event".to_string());

        // Assert
        prop_assert!(result.is_ok());
        for handler in success_handlers {
            prop_assert_eq!(handler.call_count(), 1);
        }
    }
}
```

### Property 3: Publisher Independence

**Property**: For any publisher emitting an event, the publisher SHALL not require knowledge of or direct dependency on any subscriber.

```rust
proptest! {
    #[test]
    fn prop_publisher_independence(
        workspace_id in "ws-.*",
        workspace_name in ".*"
    ) {
        // Arrange
        let bus = Arc::new(EventBus::new());
        let workspace_service = WorkspaceService::new(bus.clone());

        // Act - Publisher doesn't know about subscribers
        let result = workspace_service.create_workspace(workspace_name.clone());

        // Assert
        prop_assert!(result.is_ok());
        // Publisher succeeded without knowing about subscribers
    }
}
```

### Property 4: Event Immutability

**Property**: For any event published to the event bus, the event data SHALL not be modified during handler execution.

```rust
proptest! {
    #[test]
    fn prop_event_immutability(
        workspace_id in "ws-.*",
        workspace_name in ".*"
    ) {
        // Arrange
        let bus = EventBus::new();
        let original_event = WorkspaceCreatedEvent {
            workspace_id: workspace_id.clone(),
            name: workspace_name.clone(),
            timestamp: Utc::now(),
        };

        let handler = Arc::new(ImmutabilityCheckHandler::new(original_event.clone()));
        let metadata = HandlerMetadata::new(
            "ImmutabilityHandler".to_string(),
            "WorkspaceCreated".to_string(),
            0
        );
        bus.subscribe::<WorkspaceCreatedEvent>(handler, metadata);

        // Act
        let result = bus.publish(original_event.clone());

        // Assert
        prop_assert!(result.is_ok());
        // Event data remains unchanged
    }
}
```

### Property 5: Subscription Consistency

**Property**: For any handler subscribed to an event type, all future events of that type (published after subscription) SHALL be delivered to that handler until unsubscribed.

```rust
proptest! {
    #[test]
    fn prop_subscription_consistency(
        num_events in 1usize..10
    ) {
        // Arrange
        let bus = EventBus::new();
        let handler = Arc::new(TestEventHandler::new());
        let metadata = HandlerMetadata::new(
            "TestHandler".to_string(),
            "String".to_string(),
            0
        );

        bus.subscribe::<String>(handler.clone(), metadata);

        // Act - Publish multiple events
        for i in 0..num_events {
            let result = bus.publish(format!("event-{}", i));
            prop_assert!(result.is_ok());
        }

        // Assert - All events delivered
        prop_assert_eq!(handler.call_count(), num_events);
    }
}
```

## Mock Objects

### Mock Event Handler

```rust
pub struct TestEventHandler {
    call_count: Arc<AtomicUsize>,
}

impl TestEventHandler {
    pub fn new() -> Self {
        Self {
            call_count: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn call_count(&self) -> usize {
        self.call_count.load(Ordering::SeqCst)
    }
}

impl EventHandler for TestEventHandler {
    fn handle(&self, _event: &dyn Any) -> Result<(), String> {
        self.call_count.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn name(&self) -> &str {
        "TestEventHandler"
    }
}
```

### Mock Failing Handler

```rust
pub struct FailingEventHandler;

impl EventHandler for FailingEventHandler {
    fn handle(&self, _event: &dyn Any) -> Result<(), String> {
        Err("Handler failed".to_string())
    }

    fn name(&self) -> &str {
        "FailingEventHandler"
    }
}
```

### Mock Services

```rust
pub struct MockNotificationService {
    called: Arc<AtomicBool>,
    should_fail: bool,
}

impl MockNotificationService {
    pub fn new() -> Self {
        Self {
            called: Arc::new(AtomicBool::new(false)),
            should_fail: false,
        }
    }

    pub fn with_error() -> Self {
        Self {
            called: Arc::new(AtomicBool::new(false)),
            should_fail: true,
        }
    }

    pub fn was_called(&self) -> bool {
        self.called.load(Ordering::SeqCst)
    }

    pub fn send_notification(&self, _message: &str) -> Result<(), String> {
        if self.should_fail {
            Err("Service error".to_string())
        } else {
            self.called.store(true, Ordering::SeqCst);
            Ok(())
        }
    }
}
```

## Test Coverage

### Target Coverage

- **Unit Tests**: 80%+ coverage of event bus and handlers
- **Integration Tests**: 60%+ coverage of event flows
- **Property Tests**: 100% coverage of correctness properties

### Coverage Measurement

```bash
# Run tests with coverage
cargo tarpaulin --out Html --output-dir coverage

# View coverage report
open coverage/index.html
```

## Running Tests

### Run All Tests

```bash
cargo test --all
```

### Run Specific Test

```bash
cargo test test_event_bus_publishes_to_registered_handlers
```

### Run Tests with Output

```bash
cargo test -- --nocapture
```

### Run Property Tests

```bash
cargo test prop_
```

## Best Practices

1. **Test Isolation**: Each test should be independent
2. **Clear Names**: Test names should describe what is being tested
3. **Arrange-Act-Assert**: Follow AAA pattern in tests
4. **Mock Dependencies**: Use mocks for external services
5. **Test Error Cases**: Always test error handling
6. **Property Tests**: Use property tests for universal properties
7. **Performance**: Keep tests fast and focused

## See Also

- [Event-Driven Architecture Guide](./event-driven-architecture.md) - Overview and concepts
- [Event Handler Implementation Guide](./event-handler-implementation-guide.md) - Handler implementation
- [Event Pub/Sub Patterns Guide](./event-pubsub-patterns.md) - Pub/Sub patterns
- [Event-Driven API Reference](./event-driven-api-reference.md) - API documentation
