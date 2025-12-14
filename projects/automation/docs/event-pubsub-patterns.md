# Event Pub/Sub Patterns Guide

## Overview

The Pub/Sub (Publish/Subscribe) pattern enables loose coupling between components by allowing publishers to emit events without knowing about subscribers, and subscribers to listen for events without knowing about publishers.

This guide documents the pub/sub patterns used in the automation system, including publisher patterns, subscriber patterns, event chains, and correlation IDs.

## Core Concepts

### Publisher

A publisher is a component that emits events to the event bus without knowing about subscribers.

**Characteristics**:
- Emits events when significant business occurrences happen
- Does not depend on subscribers
- Does not know how many subscribers exist
- Does not care if subscribers process events successfully

### Subscriber

A subscriber is a component that listens for specific event types and processes them.

**Characteristics**:
- Registers with the event bus for specific event types
- Processes events when they are published
- Does not depend on publishers
- Can be added or removed at runtime

### Event Bus

The event bus is the central dispatcher that connects publishers and subscribers.

**Responsibilities**:
- Maintains registry of subscribers
- Routes events to appropriate subscribers
- Handles error isolation
- Provides subscription management

## Publisher Pattern

### Basic Publisher

A publisher emits events without knowing about subscribers:

```rust
pub struct WorkspaceService {
    event_bus: Arc<EventBus>,
    repository: Arc<WorkspaceRepository>,
}

impl WorkspaceService {
    pub fn create_workspace(&self, name: String) -> Result<String, Error> {
        // Create workspace in repository
        let workspace_id = self.repository.create(&name)?;
        
        // Publish event (publisher doesn't know about subscribers)
        let event = WorkspaceCreatedEvent {
            workspace_id: workspace_id.clone(),
            name,
            timestamp: Utc::now(),
        };
        
        // Publish to event bus
        self.event_bus.publish(event)
            .map_err(|e| Error::PublishFailed(e.to_string()))?;
        
        Ok(workspace_id)
    }
}
```

### Publisher Benefits

1. **Independence**: Publishers don't depend on subscribers
2. **Extensibility**: New subscribers can be added without modifying publishers
3. **Testability**: Publishers can be tested without subscribers
4. **Reusability**: Publishers can be used in different contexts

### Publisher Best Practices

1. **Emit at the Right Time**: Publish events after state changes are persisted
2. **Include Relevant Data**: Include all data subscribers might need
3. **Use Meaningful Names**: Event names should clearly indicate what happened
4. **Handle Publish Errors**: Log publish errors but don't fail the operation
5. **Avoid Circular Dependencies**: Publishers should not depend on subscribers

## Subscriber Pattern

### Basic Subscriber

A subscriber registers for event types and processes events:

```rust
pub struct NotificationSubscriber {
    event_bus: Arc<EventBus>,
    notification_service: Arc<NotificationService>,
}

impl NotificationSubscriber {
    pub fn register(&self) -> Result<(), Error> {
        // Create handler
        let handler = Arc::new(NotificationEventHandler::new(
            self.notification_service.clone()
        ));
        
        // Create metadata
        let metadata = HandlerMetadata::new(
            "NotificationHandler".to_string(),
            "WorkspaceCreated".to_string(),
            0
        );
        
        // Subscribe to event type
        self.event_bus.subscribe::<WorkspaceCreatedEvent>(handler, metadata);
        
        Ok(())
    }
}
```

### Subscriber Registration

Subscribers typically register at application startup:

```rust
pub fn initialize_subscribers(
    event_bus: Arc<EventBus>,
    notification_service: Arc<NotificationService>,
    logging_service: Arc<LoggingService>,
) -> Result<(), Error> {
    // Register notification subscriber
    let notification_subscriber = NotificationSubscriber::new(
        event_bus.clone(),
        notification_service,
    );
    notification_subscriber.register()?;
    
    // Register logging subscriber
    let logging_subscriber = LoggingSubscriber::new(
        event_bus.clone(),
        logging_service,
    );
    logging_subscriber.register()?;
    
    Ok(())
}
```

### Subscriber Benefits

1. **Independence**: Subscribers don't depend on publishers
2. **Flexibility**: Multiple subscribers can process the same event
3. **Modularity**: Subscribers can be developed independently
4. **Testability**: Subscribers can be tested in isolation

### Subscriber Best Practices

1. **Register at Startup**: Register subscribers when the application starts
2. **Handle Errors Gracefully**: Don't let subscriber errors affect other subscribers
3. **Keep Handlers Lightweight**: Avoid long-running operations in handlers
4. **Use Dependency Injection**: Pass dependencies to subscribers
5. **Log Relevant Information**: Include context in log messages

## Event Chains

Event chains occur when a handler publishes new events, creating a chain of events.

### Simple Event Chain

```
WorkspaceCreatedEvent
    ↓
WorkspaceEventHandler
    ↓
NotificationEvent (published by handler)
    ↓
NotificationEventHandler
```

### Implementing Event Chains

```rust
pub struct WorkspaceEventHandler {
    event_bus: Arc<EventBus>,
    workspace_service: Arc<WorkspaceService>,
}

impl EventHandler for WorkspaceEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(workspace_event) = event.downcast_ref::<WorkspaceCreatedEvent>() {
            // Process workspace creation
            self.workspace_service
                .initialize_workspace(&workspace_event.workspace_id)
                .map_err(|e| e.to_string())?;
            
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

### Complex Event Chain

```
ProjectCreatedEvent
    ↓
ProjectInitializationHandler
    ↓
ProjectInitializedEvent (published by handler)
    ↓
├─ ProjectIndexingHandler → ProjectIndexedEvent
├─ ProjectNotificationHandler → NotificationSentEvent
└─ ProjectMetricsHandler → MetricsRecordedEvent
```

### Event Chain Best Practices

1. **Avoid Deep Chains**: Keep event chains shallow (2-3 levels)
2. **Use Correlation IDs**: Trace event chains with correlation IDs
3. **Handle Errors**: Implement error handling for each level
4. **Document Chains**: Document event chain flows
5. **Monitor Performance**: Track event chain execution time

## Correlation IDs

Correlation IDs trace events through event chains and across system boundaries.

### Correlation ID Structure

```rust
pub struct Event {
    pub event_type: String,
    pub correlation_id: String,  // Trace event chains
    pub timestamp: DateTime<Utc>,
    pub payload: serde_json::Value,
}
```

### Using Correlation IDs

```rust
pub struct WorkspaceEventHandler {
    event_bus: Arc<EventBus>,
}

impl EventHandler for WorkspaceEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(workspace_event) = event.downcast_ref::<WorkspaceCreatedEvent>() {
            // Get correlation ID from parent event
            let correlation_id = workspace_event.correlation_id.clone();
            
            // Process event
            self.process_workspace_created(workspace_event)?;
            
            // Publish new event with same correlation ID
            let notification_event = NotificationEvent {
                workspace_id: workspace_event.workspace_id.clone(),
                message: format!("Workspace '{}' created", workspace_event.name),
                correlation_id,  // Copy from parent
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

### Correlation ID Benefits

1. **Traceability**: Trace events through the system
2. **Debugging**: Identify related events in logs
3. **Monitoring**: Track event flow and performance
4. **Auditing**: Create complete audit trails

## Integration Examples

### Example 1: Workspace Creation with Notifications

**Scenario**: When a workspace is created, send a notification to the user.

**Flow**:
1. User creates workspace
2. WorkspaceService publishes WorkspaceCreatedEvent
3. NotificationEventHandler receives event
4. NotificationEventHandler sends notification

**Implementation**:

```rust
// 1. Publisher: WorkspaceService
pub struct WorkspaceService {
    event_bus: Arc<EventBus>,
}

impl WorkspaceService {
    pub fn create_workspace(&self, name: String) -> Result<String, Error> {
        let workspace_id = self.create_workspace_internal(&name)?;
        
        let event = WorkspaceCreatedEvent {
            workspace_id: workspace_id.clone(),
            name,
            timestamp: Utc::now(),
        };
        
        self.event_bus.publish(event)?;
        Ok(workspace_id)
    }
}

// 2. Subscriber: NotificationEventHandler
pub struct NotificationEventHandler {
    notification_service: Arc<NotificationService>,
}

impl EventHandler for NotificationEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(workspace_event) = event.downcast_ref::<WorkspaceCreatedEvent>() {
            self.notification_service
                .send_workspace_created_notification(&workspace_event.workspace_id)
                .map_err(|e| e.to_string())?;
            Ok(())
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "NotificationEventHandler"
    }
}

// 3. Registration
let event_bus = Arc::new(EventBus::new());
let notification_service = Arc::new(NotificationService::new());

let handler = Arc::new(NotificationEventHandler::new(notification_service));
let metadata = HandlerMetadata::new(
    "NotificationHandler".to_string(),
    "WorkspaceCreated".to_string(),
    0
);
event_bus.subscribe::<WorkspaceCreatedEvent>(handler, metadata);
```

### Example 2: Project Creation with Multiple Handlers

**Scenario**: When a project is created, initialize it, send notifications, and record metrics.

**Flow**:
1. User creates project
2. ProjectService publishes ProjectCreatedEvent
3. Multiple handlers process the event:
   - ProjectInitializationHandler initializes the project
   - NotificationEventHandler sends notification
   - MetricsEventHandler records metrics

**Implementation**:

```rust
// 1. Publisher: ProjectService
pub struct ProjectService {
    event_bus: Arc<EventBus>,
}

impl ProjectService {
    pub fn create_project(&self, workspace_id: String, name: String) -> Result<String, Error> {
        let project_id = self.create_project_internal(&workspace_id, &name)?;
        
        let event = ProjectCreatedEvent {
            project_id: project_id.clone(),
            workspace_id,
            name,
            timestamp: Utc::now(),
        };
        
        self.event_bus.publish(event)?;
        Ok(project_id)
    }
}

// 2. Subscribers
pub struct ProjectInitializationHandler {
    project_service: Arc<ProjectService>,
}

impl EventHandler for ProjectInitializationHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(project_event) = event.downcast_ref::<ProjectCreatedEvent>() {
            self.project_service
                .initialize_project(&project_event.project_id)
                .map_err(|e| e.to_string())?;
            Ok(())
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "ProjectInitializationHandler"
    }
}

pub struct ProjectNotificationHandler {
    notification_service: Arc<NotificationService>,
}

impl EventHandler for ProjectNotificationHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(project_event) = event.downcast_ref::<ProjectCreatedEvent>() {
            self.notification_service
                .send_project_created_notification(&project_event.project_id)
                .map_err(|e| e.to_string())?;
            Ok(())
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "ProjectNotificationHandler"
    }
}

pub struct ProjectMetricsHandler {
    metrics_service: Arc<MetricsService>,
}

impl EventHandler for ProjectMetricsHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(project_event) = event.downcast_ref::<ProjectCreatedEvent>() {
            self.metrics_service
                .record_project_created(&project_event.project_id)
                .map_err(|e| e.to_string())?;
            Ok(())
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "ProjectMetricsHandler"
    }
}

// 3. Registration
let event_bus = Arc::new(EventBus::new());

// Register initialization handler (highest priority)
let init_handler = Arc::new(ProjectInitializationHandler::new(project_service.clone()));
let metadata = HandlerMetadata::new(
    "ProjectInitializationHandler".to_string(),
    "ProjectCreated".to_string(),
    2  // Highest priority
);
event_bus.subscribe::<ProjectCreatedEvent>(init_handler, metadata);

// Register notification handler
let notif_handler = Arc::new(ProjectNotificationHandler::new(notification_service));
let metadata = HandlerMetadata::new(
    "ProjectNotificationHandler".to_string(),
    "ProjectCreated".to_string(),
    1
);
event_bus.subscribe::<ProjectCreatedEvent>(notif_handler, metadata);

// Register metrics handler (lowest priority)
let metrics_handler = Arc::new(ProjectMetricsHandler::new(metrics_service));
let metadata = HandlerMetadata::new(
    "ProjectMetricsHandler".to_string(),
    "ProjectCreated".to_string(),
    0
);
event_bus.subscribe::<ProjectCreatedEvent>(metrics_handler, metadata);
```

### Example 3: Event Chain with Error Handling

**Scenario**: When a workspace is created, initialize it and then send notifications. If initialization fails, still send a notification.

**Flow**:
1. User creates workspace
2. WorkspaceService publishes WorkspaceCreatedEvent
3. WorkspaceInitializationHandler initializes workspace
4. WorkspaceInitializationHandler publishes WorkspaceInitializedEvent
5. NotificationEventHandler sends notification

**Implementation**:

```rust
pub struct WorkspaceInitializationHandler {
    event_bus: Arc<EventBus>,
    workspace_service: Arc<WorkspaceService>,
}

impl EventHandler for WorkspaceInitializationHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(workspace_event) = event.downcast_ref::<WorkspaceCreatedEvent>() {
            // Initialize workspace
            let init_result = self.workspace_service
                .initialize_workspace(&workspace_event.workspace_id);
            
            // Publish event regardless of initialization result
            let notification_event = match init_result {
                Ok(()) => WorkspaceInitializedEvent {
                    workspace_id: workspace_event.workspace_id.clone(),
                    status: "initialized".to_string(),
                    timestamp: Utc::now(),
                },
                Err(e) => WorkspaceInitializedEvent {
                    workspace_id: workspace_event.workspace_id.clone(),
                    status: format!("initialization_failed: {}", e),
                    timestamp: Utc::now(),
                },
            };
            
            self.event_bus.publish(notification_event)
                .map_err(|e| e.to_string())?;
            
            Ok(())
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "WorkspaceInitializationHandler"
    }
}
```

## Loose Coupling Benefits

### 1. Independence

Publishers and subscribers operate independently:
- Publishers don't know about subscribers
- Subscribers don't know about publishers
- Changes to one don't affect the other

### 2. Extensibility

New subscribers can be added without modifying publishers:
- Add new handlers at runtime
- No changes to existing code
- Supports plugin architecture

### 3. Testability

Components can be tested in isolation:
- Test publishers without subscribers
- Test subscribers without publishers
- Mock event bus for testing

### 4. Scalability

Event-driven architecture scales better:
- Asynchronous processing
- Parallel handler execution
- Distributed event processing

### 5. Maintainability

Loose coupling improves maintainability:
- Clear separation of concerns
- Easier to understand code
- Easier to modify and extend

## Common Patterns

### Pattern 1: Fan-Out

One event triggers multiple handlers:

```
WorkspaceCreatedEvent
    ├─ NotificationHandler
    ├─ MetricsHandler
    ├─ IndexingHandler
    └─ AuditHandler
```

### Pattern 2: Event Chain

One event triggers another event:

```
WorkspaceCreatedEvent
    ↓
WorkspaceInitializedEvent
    ↓
NotificationSentEvent
```

### Pattern 3: Conditional Routing

Event routing based on conditions:

```rust
impl EventHandler for ConditionalHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(workspace_event) = event.downcast_ref::<WorkspaceCreatedEvent>() {
            if workspace_event.name.contains("test") {
                // Handle test workspace
                self.handle_test_workspace(workspace_event)?;
            } else {
                // Handle production workspace
                self.handle_production_workspace(workspace_event)?;
            }
            Ok(())
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "ConditionalHandler"
    }
}
```

### Pattern 4: Aggregation

Multiple events aggregated into one:

```rust
pub struct AggregationHandler {
    event_bus: Arc<EventBus>,
    events: Arc<Mutex<Vec<Event>>>,
}

impl EventHandler for AggregationHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        // Collect events
        let mut events = self.events.lock().unwrap();
        events.push(event.clone());
        
        // When threshold reached, publish aggregated event
        if events.len() >= 10 {
            let aggregated = AggregatedEvent {
                events: events.drain(..).collect(),
                timestamp: Utc::now(),
            };
            self.event_bus.publish(aggregated)
                .map_err(|e| e.to_string())?;
        }
        
        Ok(())
    }

    fn name(&self) -> &str {
        "AggregationHandler"
    }
}
```

## Troubleshooting

### Handlers Not Called

**Problem**: Handlers are registered but not called when events are published

**Solution**:
1. Verify handler is registered: `bus.subscriber_count::<EventType>()`
2. Verify event type matches: Check event type name
3. Verify event is published: Add logging to publisher

### Event Chains Not Working

**Problem**: Event chains are not executing as expected

**Solution**:
1. Verify handler publishes event: Add logging to handler
2. Verify event bus is shared: Use Arc<EventBus>
3. Verify subscriber is registered: Check subscriber registration

### Performance Issues

**Problem**: Event processing is slow

**Solution**:
1. Reduce handler complexity: Keep handlers lightweight
2. Avoid blocking operations: Use async for I/O
3. Monitor event processing: Add metrics and logging

## See Also

- [Event-Driven Architecture Guide](./event-driven-architecture.md) - Overview and concepts
- [Event Handler Implementation Guide](./event-handler-implementation-guide.md) - Handler implementation
- [Command Bus Architecture Guide](./command-bus-guide.md) - Command pattern documentation
- [API Reference](./api-reference.md) - Complete API documentation
