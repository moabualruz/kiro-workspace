# Event-Driven Architecture Guide

## Overview

The event-driven architecture enables loose coupling between components in the automation system through asynchronous event publishing and subscription. This guide documents the event types, handlers, pub/sub patterns, and best practices for implementing event-driven functionality.

**Key Benefits**:
- **Loose Coupling**: Publishers and subscribers operate independently
- **Scalability**: Asynchronous processing enables better resource utilization
- **Auditability**: Event streams provide complete audit trails
- **Extensibility**: New subscribers can be added without modifying publishers

## Architecture

### High-Level Design

```
┌─────────────────────────────────────────────────────────────┐
│                      Event Bus (Central)                     │
│  - Manages event publishing and subscription                 │
│  - Routes events to registered handlers                      │
│  - Handles error propagation and logging                     │
└─────────────────────────────────────────────────────────────┘
         ▲                                          ▲
         │ publishes                                │ publishes
         │                                          │
    ┌────────────┐                          ┌──────────────┐
    │ Publisher  │                          │  Publisher   │
    │ Component  │                          │  Component   │
    └────────────┘                          └──────────────┘
         │                                          │
         │ subscribes                               │ subscribes
         ▼                                          ▼
    ┌────────────┐                          ┌──────────────┐
    │ Subscriber │                          │  Subscriber  │
    │ Handler    │                          │  Handler     │
    └────────────┘                          └──────────────┘
```

### Event Flow

1. **Event Creation**: A component creates an event representing a business occurrence
2. **Event Publishing**: The component publishes the event to the event bus
3. **Event Routing**: The event bus routes the event to all registered subscribers
4. **Handler Invocation**: Each subscriber's handler is invoked with the event
5. **Error Isolation**: Handler errors are caught and logged without affecting other handlers

## Event Types

### Domain Events

Domain events represent significant business occurrences in the system. They are emitted by domain services and aggregates.

#### Workspace Events

**WorkspaceCreatedEvent**
- **Emitted when**: A new workspace is created
- **Payload**:
  - `workspace_id`: Unique identifier for the workspace
  - `name`: Name of the workspace
  - `timestamp`: When the event occurred
- **Example**:
  ```json
  {
    "event_type": "WorkspaceCreated",
    "workspace_id": "ws-123",
    "name": "My Workspace",
    "timestamp": "2025-01-15T10:30:45Z"
  }
  ```

**WorkspaceUpdatedEvent**
- **Emitted when**: A workspace is updated
- **Payload**:
  - `workspace_id`: Unique identifier for the workspace
  - `name`: Updated name of the workspace
  - `timestamp`: When the event occurred
- **Example**:
  ```json
  {
    "event_type": "WorkspaceUpdated",
    "workspace_id": "ws-123",
    "name": "Updated Workspace",
    "timestamp": "2025-01-15T10:35:00Z"
  }
  ```

**WorkspaceDeletedEvent**
- **Emitted when**: A workspace is deleted
- **Payload**:
  - `workspace_id`: Unique identifier for the workspace
  - `timestamp`: When the event occurred
- **Example**:
  ```json
  {
    "event_type": "WorkspaceDeleted",
    "workspace_id": "ws-123",
    "timestamp": "2025-01-15T10:40:00Z"
  }
  ```

#### Project Events

**ProjectCreatedEvent**
- **Emitted when**: A new project is created
- **Payload**:
  - `project_id`: Unique identifier for the project
  - `workspace_id`: Workspace containing the project
  - `name`: Name of the project
  - `timestamp`: When the event occurred
- **Example**:
  ```json
  {
    "event_type": "ProjectCreated",
    "project_id": "proj-456",
    "workspace_id": "ws-123",
    "name": "My Project",
    "timestamp": "2025-01-15T10:45:00Z"
  }
  ```

**ProjectUpdatedEvent**
- **Emitted when**: A project is updated
- **Payload**:
  - `project_id`: Unique identifier for the project
  - `workspace_id`: Workspace containing the project
  - `name`: Updated name of the project
  - `timestamp`: When the event occurred

**ProjectDeletedEvent**
- **Emitted when**: A project is deleted
- **Payload**:
  - `project_id`: Unique identifier for the project
  - `workspace_id`: Workspace that contained the project
  - `timestamp`: When the event occurred

#### Template Events

**TemplateCreatedEvent**
- **Emitted when**: A new template is created
- **Payload**:
  - `template_id`: Unique identifier for the template
  - `project_id`: Project containing the template
  - `name`: Name of the template
  - `timestamp`: When the event occurred

**TemplateUpdatedEvent**
- **Emitted when**: A template is updated
- **Payload**:
  - `template_id`: Unique identifier for the template
  - `project_id`: Project containing the template
  - `name`: Updated name of the template
  - `timestamp`: When the event occurred

**TemplateDeletedEvent**
- **Emitted when**: A template is deleted
- **Payload**:
  - `template_id`: Unique identifier for the template
  - `project_id`: Project that contained the template
  - `timestamp`: When the event occurred

### System Events

System events represent infrastructure or system-level occurrences.

**SystemStartedEvent**
- **Emitted when**: The system starts up
- **Payload**:
  - `system_id`: Unique identifier for the system instance
  - `version`: Version of the system
  - `timestamp`: When the event occurred
- **Example**:
  ```json
  {
    "event_type": "SystemStarted",
    "system_id": "sys-001",
    "version": "1.0.0",
    "timestamp": "2025-01-15T10:00:00Z"
  }
  ```

**SystemShutdownEvent**
- **Emitted when**: The system shuts down
- **Payload**:
  - `system_id`: Unique identifier for the system instance
  - `reason`: Reason for shutdown
  - `timestamp`: When the event occurred

**ConfigurationChangedEvent**
- **Emitted when**: System configuration changes
- **Payload**:
  - `system_id`: Unique identifier for the system instance
  - `config_key`: Configuration key that changed
  - `old_value`: Previous configuration value
  - `new_value`: New configuration value
  - `timestamp`: When the event occurred

**HealthCheckEvent**
- **Emitted when**: A health check is performed
- **Payload**:
  - `system_id`: Unique identifier for the system instance
  - `status`: Health status (e.g., "healthy", "degraded", "unhealthy")
  - `timestamp`: When the event occurred

### Integration Events

Integration events represent external system interactions.

**ExternalApiCalledEvent**
- **Emitted when**: An external API is called
- **Payload**:
  - `integration_id`: Unique identifier for the integration
  - `api_name`: Name of the external API
  - `endpoint`: API endpoint that was called
  - `method`: HTTP method (GET, POST, etc.)
  - `status_code`: HTTP response status code
  - `timestamp`: When the event occurred
- **Example**:
  ```json
  {
    "event_type": "ExternalApiCalled",
    "integration_id": "int-789",
    "api_name": "GitHub API",
    "endpoint": "/repos/owner/repo",
    "method": "GET",
    "status_code": 200,
    "timestamp": "2025-01-15T10:50:00Z"
  }
  ```

**WebhookReceivedEvent**
- **Emitted when**: A webhook is received from an external service
- **Payload**:
  - `integration_id`: Unique identifier for the integration
  - `webhook_name`: Name of the webhook
  - `source`: Source service sending the webhook
  - `event_type`: Type of event from the webhook
  - `timestamp`: When the event occurred

**IntegrationFailedEvent**
- **Emitted when**: An integration operation fails
- **Payload**:
  - `integration_id`: Unique identifier for the integration
  - `service_name`: Name of the external service
  - `error_message`: Error message describing the failure
  - `retry_count`: Number of retry attempts
  - `timestamp`: When the event occurred

**IntegrationSucceededEvent**
- **Emitted when**: An integration operation succeeds
- **Payload**:
  - `integration_id`: Unique identifier for the integration
  - `service_name`: Name of the external service
  - `result_summary`: Summary of the successful operation
  - `timestamp`: When the event occurred

## Event Bus

### Overview

The event bus is the central dispatcher for domain events. It maintains a registry of event subscribers and publishes events to all subscribers. Subscriber failures are isolated to prevent cascading failures.

### Core Concepts

**Event Subscription**: Subscribers register for specific event types with the event bus.

```rust
let bus = EventBus::new();
let handler = Arc::new(MyEventHandler::new());
let metadata = HandlerMetadata::new("MyHandler".to_string(), "WorkspaceCreated".to_string(), 0);
bus.subscribe::<WorkspaceCreatedEvent>(handler, metadata);
```

**Event Publishing**: Events are published to all subscribers of that type.

```rust
let event = WorkspaceCreatedEvent {
    workspace_id: "ws-123".to_string(),
    name: "My Workspace".to_string(),
    timestamp: Utc::now(),
};
bus.publish(event)?;
```

**Handler Invocation**: Handlers are executed in priority order (highest priority first).

**Error Isolation**: Handler errors are caught and logged without affecting other handlers.

### API Reference

#### Creating an Event Bus

```rust
use crate::application::EventBus;

let bus = EventBus::new();
```

#### Subscribing to Events

```rust
// Subscribe with metadata
let handler = Arc::new(MyEventHandler::new());
let metadata = HandlerMetadata::new(
    "MyHandler".to_string(),
    "WorkspaceCreated".to_string(),
    0  // priority
);
bus.subscribe::<WorkspaceCreatedEvent>(handler, metadata);

// Subscribe with default metadata
bus.subscribe_simple::<WorkspaceCreatedEvent>(handler);
```

#### Publishing Events

```rust
let event = WorkspaceCreatedEvent {
    workspace_id: "ws-123".to_string(),
    name: "My Workspace".to_string(),
    timestamp: Utc::now(),
};

match bus.publish(event) {
    Ok(()) => println!("Event published successfully"),
    Err(e) => eprintln!("Failed to publish event: {}", e),
}
```

#### Querying Subscribers

```rust
// Get subscriber count for an event type
let count = bus.subscriber_count::<WorkspaceCreatedEvent>();

// Get total subscriber count
let total = bus.total_subscriber_count();

// Get subscriber metadata
let subscribers = bus.subscribers::<WorkspaceCreatedEvent>();

// Get subscriber names
let names = bus.subscriber_names::<WorkspaceCreatedEvent>();
```

#### Unsubscribing from Events

```rust
bus.unsubscribe::<WorkspaceCreatedEvent>()?;
```

#### Error Handling

```rust
// Get handler errors
let errors = bus.get_handler_errors();

// Clear handler errors
bus.clear_handler_errors();

// Get error count
let count = bus.handler_error_count();
```

## Event Handlers

### Overview

Event handlers process events when they are published. They implement the `EventHandler` trait and are registered with the event bus.

### Handler Lifecycle

1. **Creation**: Handler is instantiated with necessary dependencies
2. **Registration**: Handler is registered with the event bus for specific event types
3. **Subscription**: Handler is added to the subscriber list for that event type
4. **Invocation**: Handler is called when a matching event is published
5. **Error Handling**: Errors are caught and logged; other handlers continue
6. **Unregistration**: Handler is removed from the subscriber list (optional)

### Handler Responsibilities

- Process event data
- Execute business logic
- Handle errors gracefully
- Log relevant information
- Optionally publish new events (event chains)

### Handler Implementation

#### Basic Handler

```rust
use crate::application::EventHandler;
use std::any::Any;

pub struct LoggingEventHandler;

impl EventHandler for LoggingEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        // Process event
        println!("Event received: {:?}", event);
        Ok(())
    }

    fn name(&self) -> &str {
        "LoggingEventHandler"
    }
}
```

#### Handler with Dependencies

```rust
use crate::application::EventHandler;
use std::sync::Arc;

pub struct NotificationEventHandler {
    notification_service: Arc<NotificationService>,
}

impl NotificationEventHandler {
    pub fn new(notification_service: Arc<NotificationService>) -> Self {
        Self { notification_service }
    }
}

impl EventHandler for NotificationEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        // Send notification
        self.notification_service.send_notification(event)
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn name(&self) -> &str {
        "NotificationEventHandler"
    }
}
```

#### Handler with Error Handling

```rust
impl EventHandler for MyEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        // Validate event
        if let Some(workspace_event) = event.downcast_ref::<WorkspaceCreatedEvent>() {
            // Process event
            self.process_workspace_created(workspace_event)
                .map_err(|e| format!("Failed to process event: {}", e))?;
            Ok(())
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "MyEventHandler"
    }
}
```

### Error Handling Patterns

**Graceful Error Handling**:
```rust
impl EventHandler for MyEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        match self.process_event(event) {
            Ok(()) => Ok(()),
            Err(e) => {
                eprintln!("Handler error: {}", e);
                // Log error but don't propagate
                Ok(())
            }
        }
    }

    fn name(&self) -> &str {
        "MyEventHandler"
    }
}
```

**Error Propagation**:
```rust
impl EventHandler for MyEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        // Propagate errors for critical operations
        self.process_event(event)
            .map_err(|e| format!("Critical error: {}", e))
    }

    fn name(&self) -> &str {
        "MyEventHandler"
    }
}
```

### Best Practices for Handler Design

1. **Keep Handlers Focused**: Each handler should handle one event type
2. **Validate Input**: Always validate event data before processing
3. **Handle Errors Explicitly**: Never silently swallow errors
4. **Log Relevant Information**: Include context in log messages
5. **Avoid Long-Running Operations**: Keep handlers lightweight
6. **Make Handlers Idempotent**: Safe to call multiple times
7. **Use Dependency Injection**: Pass dependencies to handlers
8. **Test Handlers Independently**: Unit test handlers in isolation

## Pub/Sub Patterns

### Publisher Pattern

Publishers emit events without knowing about subscribers.

```rust
pub struct WorkspaceService {
    event_bus: Arc<EventBus>,
}

impl WorkspaceService {
    pub fn create_workspace(&self, name: String) -> Result<String, Error> {
        // Create workspace
        let workspace_id = self.create_workspace_internal(&name)?;
        
        // Publish event (publisher doesn't know about subscribers)
        let event = WorkspaceCreatedEvent {
            workspace_id: workspace_id.clone(),
            name,
            timestamp: Utc::now(),
        };
        self.event_bus.publish(event)?;
        
        Ok(workspace_id)
    }
}
```

**Benefits**:
- Publishers don't depend on subscribers
- New subscribers can be added without modifying publishers
- Publishers can be tested without subscribers

### Subscriber Pattern

Subscribers register for event types and process events.

```rust
pub struct NotificationSubscriber {
    event_bus: Arc<EventBus>,
    notification_service: Arc<NotificationService>,
}

impl NotificationSubscriber {
    pub fn register(&self) -> Result<(), Error> {
        let handler = Arc::new(NotificationEventHandler::new(
            self.notification_service.clone()
        ));
        let metadata = HandlerMetadata::new(
            "NotificationHandler".to_string(),
            "WorkspaceCreated".to_string(),
            0
        );
        self.event_bus.subscribe::<WorkspaceCreatedEvent>(handler, metadata);
        Ok(())
    }
}
```

**Benefits**:
- Subscribers don't depend on publishers
- Multiple subscribers can process the same event
- Subscribers can be added/removed at runtime

### Event Chains

Handlers can publish new events, creating event chains.

```rust
pub struct WorkspaceEventHandler {
    event_bus: Arc<EventBus>,
}

impl EventHandler for WorkspaceEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(workspace_event) = event.downcast_ref::<WorkspaceCreatedEvent>() {
            // Process workspace creation
            self.process_workspace_created(workspace_event)?;
            
            // Publish new event (event chain)
            let notification_event = NotificationEvent {
                workspace_id: workspace_event.workspace_id.clone(),
                message: format!("Workspace '{}' created", workspace_event.name),
                timestamp: Utc::now(),
            };
            self.event_bus.publish(notification_event)
                .map_err(|e| e.to_string())?;
            
            Ok(())
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "WorkspaceEventHandler"
    }
}
```

### Correlation IDs

Correlation IDs trace event chains across the system.

```rust
pub struct Event {
    pub event_type: String,
    pub correlation_id: String,  // Trace event chains
    pub timestamp: DateTime<Utc>,
    pub payload: serde_json::Value,
}

// When publishing a new event in a handler, copy the correlation ID
let new_event = Event {
    event_type: "NotificationSent".to_string(),
    correlation_id: parent_event.correlation_id.clone(),  // Copy from parent
    timestamp: Utc::now(),
    payload: serde_json::json!({ "message": "..." }),
};
```

## Integration Examples

### Example 1: Workspace Creation with Notifications

```rust
// 1. Create workspace service
let workspace_service = Arc::new(WorkspaceService::new(event_bus.clone()));

// 2. Create notification handler
let notification_handler = Arc::new(NotificationEventHandler::new(
    notification_service.clone()
));
let metadata = HandlerMetadata::new(
    "NotificationHandler".to_string(),
    "WorkspaceCreated".to_string(),
    0
);
event_bus.subscribe::<WorkspaceCreatedEvent>(notification_handler, metadata);

// 3. Create workspace (publishes event)
let workspace_id = workspace_service.create_workspace("My Workspace".to_string())?;

// 4. Notification handler automatically receives and processes event
```

### Example 2: Event Chain with Multiple Handlers

```rust
// 1. Register workspace handler (publishes notification event)
let workspace_handler = Arc::new(WorkspaceEventHandler::new(event_bus.clone()));
let metadata1 = HandlerMetadata::new(
    "WorkspaceHandler".to_string(),
    "WorkspaceCreated".to_string(),
    1  // Higher priority
);
event_bus.subscribe::<WorkspaceCreatedEvent>(workspace_handler, metadata1);

// 2. Register notification handler (processes notification event)
let notification_handler = Arc::new(NotificationEventHandler::new(
    notification_service.clone()
));
let metadata2 = HandlerMetadata::new(
    "NotificationHandler".to_string(),
    "NotificationSent".to_string(),
    0
);
event_bus.subscribe::<NotificationEvent>(notification_handler, metadata2);

// 3. Create workspace
let workspace_id = workspace_service.create_workspace("My Workspace".to_string())?;

// 4. Event chain:
//    WorkspaceCreatedEvent -> WorkspaceEventHandler -> NotificationEvent -> NotificationEventHandler
```

### Example 3: Error Handling and Recovery

```rust
// 1. Register handler that might fail
let risky_handler = Arc::new(RiskyEventHandler::new());
let metadata = HandlerMetadata::new(
    "RiskyHandler".to_string(),
    "WorkspaceCreated".to_string(),
    0
);
event_bus.subscribe::<WorkspaceCreatedEvent>(risky_handler, metadata);

// 2. Register recovery handler
let recovery_handler = Arc::new(RecoveryEventHandler::new(event_bus.clone()));
let metadata = HandlerMetadata::new(
    "RecoveryHandler".to_string(),
    "WorkspaceCreated".to_string(),
    -1  // Lower priority, runs after risky handler
);
event_bus.subscribe::<WorkspaceCreatedEvent>(recovery_handler, metadata);

// 3. Publish event
event_bus.publish(event)?;

// 4. If risky handler fails, recovery handler still runs
// 5. Check for errors
let errors = event_bus.get_handler_errors();
if !errors.is_empty() {
    eprintln!("Handler errors occurred: {:?}", errors);
}
```

## Testing

### Unit Testing Handlers

```rust
#[test]
fn test_notification_handler_sends_notification() {
    let notification_service = Arc::new(MockNotificationService::new());
    let handler = NotificationEventHandler::new(notification_service.clone());
    
    let event = WorkspaceCreatedEvent {
        workspace_id: "ws-123".to_string(),
        name: "Test Workspace".to_string(),
        timestamp: Utc::now(),
    };
    
    let result = handler.handle(&event);
    assert!(result.is_ok());
    assert!(notification_service.was_called());
}
```

### Integration Testing Event Bus

```rust
#[test]
fn test_event_bus_delivers_events_to_subscribers() {
    let bus = EventBus::new();
    let handler = Arc::new(TestEventHandler::new());
    let metadata = HandlerMetadata::new(
        "TestHandler".to_string(),
        "WorkspaceCreated".to_string(),
        0
    );
    
    bus.subscribe::<WorkspaceCreatedEvent>(handler.clone(), metadata);
    
    let event = WorkspaceCreatedEvent {
        workspace_id: "ws-123".to_string(),
        name: "Test Workspace".to_string(),
        timestamp: Utc::now(),
    };
    
    let result = bus.publish(event);
    assert!(result.is_ok());
    assert_eq!(handler.call_count(), 1);
}
```

### Testing Error Isolation

```rust
#[test]
fn test_handler_errors_do_not_prevent_other_handlers() {
    let bus = EventBus::new();
    let failing_handler = Arc::new(FailingEventHandler::new());
    let success_handler = Arc::new(SuccessEventHandler::new());
    
    let metadata1 = HandlerMetadata::new(
        "FailingHandler".to_string(),
        "WorkspaceCreated".to_string(),
        0
    );
    let metadata2 = HandlerMetadata::new(
        "SuccessHandler".to_string(),
        "WorkspaceCreated".to_string(),
        0
    );
    
    bus.subscribe::<WorkspaceCreatedEvent>(failing_handler, metadata1);
    bus.subscribe::<WorkspaceCreatedEvent>(success_handler.clone(), metadata2);
    
    let event = WorkspaceCreatedEvent {
        workspace_id: "ws-123".to_string(),
        name: "Test Workspace".to_string(),
        timestamp: Utc::now(),
    };
    
    let result = bus.publish(event);
    assert!(result.is_ok());
    assert_eq!(success_handler.call_count(), 1);  // Still called despite failing handler
}
```

## Troubleshooting

### Handler Not Called

**Problem**: Handler is registered but not called when event is published

**Solution**:
1. Verify handler is registered: `bus.subscriber_count::<EventType>()`
2. Verify event type matches: Check event type name
3. Verify event is published: Add logging to publisher

### Handler Errors Not Visible

**Problem**: Handler errors are not visible in logs

**Solution**:
1. Check handler error tracking: `bus.get_handler_errors()`
2. Add logging to handler: `eprintln!("Handler error: {}", e)`
3. Check error isolation: Verify other handlers still execute

### Event Bus Not Shared

**Problem**: Different components have different event bus instances

**Solution**:
1. Use Arc to share event bus: `Arc<EventBus>`
2. Pass event bus to all components
3. Use dependency injection to provide event bus

## See Also

- [Command Bus Architecture Guide](./command-bus-guide.md) - Command pattern documentation
- [CQRS Pattern Documentation](./cqrs-patterns.md) - Command vs. Query separation
- [Error Handling Guide](./error-codes.md) - Detailed error codes and meanings
- [API Reference](./api-reference.md) - Complete API documentation
