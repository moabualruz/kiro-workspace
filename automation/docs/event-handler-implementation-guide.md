# Event Handler Implementation Guide

## Overview

This guide provides comprehensive instructions for implementing event handlers in the automation system. Event handlers process events published by the event bus and execute business logic in response.

## Handler Basics

### What is an Event Handler?

An event handler is a component that:
- Listens for specific event types
- Processes events when they are published
- Executes business logic in response to events
- Handles errors gracefully without affecting other handlers

### Handler Lifecycle

```
1. Creation
   ↓
2. Registration with Event Bus
   ↓
3. Subscription to Event Type
   ↓
4. Event Published
   ↓
5. Handler Invoked
   ↓
6. Business Logic Executed
   ↓
7. Error Handling (if needed)
   ↓
8. Unregistration (optional)
```

## Implementing Event Handlers

### Handler Trait

All event handlers must implement the `EventHandler` trait:

```rust
pub trait EventHandler: Send + Sync {
    /// Handle an event. Returns Ok(()) on success, Err with reason on failure.
    fn handle(&self, event: &dyn Any) -> Result<(), String>;
    
    /// Get the name of this handler for logging purposes.
    fn name(&self) -> &str;
}
```

### Basic Handler Implementation

Here's a simple handler that logs events:

```rust
use crate::application::EventHandler;
use std::any::Any;

pub struct LoggingEventHandler;

impl EventHandler for LoggingEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        println!("Event received: {:?}", event);
        Ok(())
    }

    fn name(&self) -> &str {
        "LoggingEventHandler"
    }
}
```

### Handler with Dependencies

Most handlers need access to services or repositories. Use dependency injection:

```rust
use crate::application::EventHandler;
use crate::domain::events::WorkspaceCreatedEvent;
use std::any::Any;
use std::sync::Arc;

pub struct WorkspaceNotificationHandler {
    notification_service: Arc<NotificationService>,
}

impl WorkspaceNotificationHandler {
    pub fn new(notification_service: Arc<NotificationService>) -> Self {
        Self { notification_service }
    }
}

impl EventHandler for WorkspaceNotificationHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        // Downcast to specific event type
        if let Some(workspace_event) = event.downcast_ref::<WorkspaceCreatedEvent>() {
            // Send notification
            self.notification_service
                .send_workspace_created_notification(&workspace_event.workspace_id)
                .map_err(|e| format!("Failed to send notification: {}", e))?;
            Ok(())
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "WorkspaceNotificationHandler"
    }
}
```

### Handler with Error Handling

Implement robust error handling:

```rust
use crate::application::EventHandler;
use crate::domain::events::ProjectCreatedEvent;
use std::any::Any;
use std::sync::Arc;

pub struct ProjectInitializationHandler {
    project_service: Arc<ProjectService>,
}

impl ProjectInitializationHandler {
    pub fn new(project_service: Arc<ProjectService>) -> Self {
        Self { project_service }
    }
}

impl EventHandler for ProjectInitializationHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        // Validate event type
        let project_event = event
            .downcast_ref::<ProjectCreatedEvent>()
            .ok_or_else(|| "Invalid event type".to_string())?;

        // Initialize project
        self.project_service
            .initialize_project(&project_event.project_id)
            .map_err(|e| {
                let error_msg = format!(
                    "Failed to initialize project {}: {}",
                    project_event.project_id, e
                );
                eprintln!("{}", error_msg);
                error_msg
            })?;

        Ok(())
    }

    fn name(&self) -> &str {
        "ProjectInitializationHandler"
    }
}
```

### Handler with Logging

Add comprehensive logging for observability:

```rust
use crate::application::EventHandler;
use crate::domain::events::TemplateCreatedEvent;
use std::any::Any;
use std::sync::Arc;

pub struct TemplateIndexingHandler {
    search_service: Arc<SearchService>,
}

impl TemplateIndexingHandler {
    pub fn new(search_service: Arc<SearchService>) -> Self {
        Self { search_service }
    }
}

impl EventHandler for TemplateIndexingHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        let template_event = event
            .downcast_ref::<TemplateCreatedEvent>()
            .ok_or_else(|| "Invalid event type".to_string())?;

        println!(
            "[TemplateIndexingHandler] Indexing template: {} in project: {}",
            template_event.template_id, template_event.project_id
        );

        match self.search_service.index_template(&template_event.template_id) {
            Ok(()) => {
                println!(
                    "[TemplateIndexingHandler] Successfully indexed template: {}",
                    template_event.template_id
                );
                Ok(())
            }
            Err(e) => {
                eprintln!(
                    "[TemplateIndexingHandler] Failed to index template {}: {}",
                    template_event.template_id, e
                );
                Err(format!("Indexing failed: {}", e))
            }
        }
    }

    fn name(&self) -> &str {
        "TemplateIndexingHandler"
    }
}
```

## Domain Event Handlers

### Workspace Event Handler

```rust
use crate::application::EventHandler;
use crate::domain::events::{
    WorkspaceCreatedEvent, WorkspaceUpdatedEvent, WorkspaceDeletedEvent,
};
use std::any::Any;
use std::sync::Arc;

pub struct WorkspaceEventHandler {
    workspace_service: Arc<WorkspaceService>,
    event_bus: Arc<EventBus>,
}

impl WorkspaceEventHandler {
    pub fn new(
        workspace_service: Arc<WorkspaceService>,
        event_bus: Arc<EventBus>,
    ) -> Self {
        Self {
            workspace_service,
            event_bus,
        }
    }

    fn handle_workspace_created(&self, event: &WorkspaceCreatedEvent) -> Result<(), String> {
        println!("Workspace created: {}", event.name);
        
        // Initialize workspace resources
        self.workspace_service
            .initialize_workspace(&event.workspace_id)
            .map_err(|e| format!("Failed to initialize workspace: {}", e))?;

        Ok(())
    }

    fn handle_workspace_updated(&self, event: &WorkspaceUpdatedEvent) -> Result<(), String> {
        println!("Workspace updated: {}", event.name);
        
        // Update workspace metadata
        self.workspace_service
            .update_workspace_metadata(&event.workspace_id, &event.name)
            .map_err(|e| format!("Failed to update workspace: {}", e))?;

        Ok(())
    }

    fn handle_workspace_deleted(&self, event: &WorkspaceDeletedEvent) -> Result<(), String> {
        println!("Workspace deleted: {}", event.workspace_id);
        
        // Clean up workspace resources
        self.workspace_service
            .cleanup_workspace(&event.workspace_id)
            .map_err(|e| format!("Failed to cleanup workspace: {}", e))?;

        Ok(())
    }
}

impl EventHandler for WorkspaceEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(workspace_event) = event.downcast_ref::<WorkspaceCreatedEvent>() {
            self.handle_workspace_created(workspace_event)
        } else if let Some(workspace_event) = event.downcast_ref::<WorkspaceUpdatedEvent>() {
            self.handle_workspace_updated(workspace_event)
        } else if let Some(workspace_event) = event.downcast_ref::<WorkspaceDeletedEvent>() {
            self.handle_workspace_deleted(workspace_event)
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "WorkspaceEventHandler"
    }
}
```

### Project Event Handler

```rust
use crate::application::EventHandler;
use crate::domain::events::{
    ProjectCreatedEvent, ProjectUpdatedEvent, ProjectDeletedEvent,
};
use std::any::Any;
use std::sync::Arc;

pub struct ProjectEventHandler {
    project_service: Arc<ProjectService>,
}

impl ProjectEventHandler {
    pub fn new(project_service: Arc<ProjectService>) -> Self {
        Self { project_service }
    }

    fn handle_project_created(&self, event: &ProjectCreatedEvent) -> Result<(), String> {
        println!(
            "Project created: {} in workspace: {}",
            event.name, event.workspace_id
        );
        
        self.project_service
            .initialize_project(&event.project_id)
            .map_err(|e| format!("Failed to initialize project: {}", e))?;

        Ok(())
    }

    fn handle_project_updated(&self, event: &ProjectUpdatedEvent) -> Result<(), String> {
        println!("Project updated: {}", event.name);
        
        self.project_service
            .update_project_metadata(&event.project_id, &event.name)
            .map_err(|e| format!("Failed to update project: {}", e))?;

        Ok(())
    }

    fn handle_project_deleted(&self, event: &ProjectDeletedEvent) -> Result<(), String> {
        println!("Project deleted: {}", event.project_id);
        
        self.project_service
            .cleanup_project(&event.project_id)
            .map_err(|e| format!("Failed to cleanup project: {}", e))?;

        Ok(())
    }
}

impl EventHandler for ProjectEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(project_event) = event.downcast_ref::<ProjectCreatedEvent>() {
            self.handle_project_created(project_event)
        } else if let Some(project_event) = event.downcast_ref::<ProjectUpdatedEvent>() {
            self.handle_project_updated(project_event)
        } else if let Some(project_event) = event.downcast_ref::<ProjectDeletedEvent>() {
            self.handle_project_deleted(project_event)
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "ProjectEventHandler"
    }
}
```

## System Event Handlers

### System Lifecycle Handler

```rust
use crate::application::EventHandler;
use crate::domain::events::{SystemStartedEvent, SystemShutdownEvent};
use std::any::Any;
use std::sync::Arc;

pub struct SystemLifecycleHandler {
    system_service: Arc<SystemService>,
}

impl SystemLifecycleHandler {
    pub fn new(system_service: Arc<SystemService>) -> Self {
        Self { system_service }
    }

    fn handle_system_started(&self, event: &SystemStartedEvent) -> Result<(), String> {
        println!("System started: version {}", event.version);
        
        self.system_service
            .initialize_system()
            .map_err(|e| format!("Failed to initialize system: {}", e))?;

        Ok(())
    }

    fn handle_system_shutdown(&self, event: &SystemShutdownEvent) -> Result<(), String> {
        println!("System shutdown: {}", event.reason);
        
        self.system_service
            .cleanup_system()
            .map_err(|e| format!("Failed to cleanup system: {}", e))?;

        Ok(())
    }
}

impl EventHandler for SystemLifecycleHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(system_event) = event.downcast_ref::<SystemStartedEvent>() {
            self.handle_system_started(system_event)
        } else if let Some(system_event) = event.downcast_ref::<SystemShutdownEvent>() {
            self.handle_system_shutdown(system_event)
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "SystemLifecycleHandler"
    }
}
```

## Integration Event Handlers

### External API Handler

```rust
use crate::application::EventHandler;
use crate::domain::events::ExternalApiCalledEvent;
use std::any::Any;
use std::sync::Arc;

pub struct ExternalApiMetricsHandler {
    metrics_service: Arc<MetricsService>,
}

impl ExternalApiMetricsHandler {
    pub fn new(metrics_service: Arc<MetricsService>) -> Self {
        Self { metrics_service }
    }
}

impl EventHandler for ExternalApiMetricsHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        let api_event = event
            .downcast_ref::<ExternalApiCalledEvent>()
            .ok_or_else(|| "Invalid event type".to_string())?;

        // Record metrics
        self.metrics_service
            .record_api_call(
                &api_event.api_name,
                &api_event.method,
                api_event.status_code,
            )
            .map_err(|e| format!("Failed to record metrics: {}", e))?;

        Ok(())
    }

    fn name(&self) -> &str {
        "ExternalApiMetricsHandler"
    }
}
```

### Webhook Handler

```rust
use crate::application::EventHandler;
use crate::domain::events::WebhookReceivedEvent;
use std::any::Any;
use std::sync::Arc;

pub struct WebhookProcessingHandler {
    webhook_service: Arc<WebhookService>,
}

impl WebhookProcessingHandler {
    pub fn new(webhook_service: Arc<WebhookService>) -> Self {
        Self { webhook_service }
    }
}

impl EventHandler for WebhookProcessingHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        let webhook_event = event
            .downcast_ref::<WebhookReceivedEvent>()
            .ok_or_else(|| "Invalid event type".to_string())?;

        // Process webhook
        self.webhook_service
            .process_webhook(
                &webhook_event.webhook_name,
                &webhook_event.source,
                &webhook_event.event_type,
            )
            .map_err(|e| format!("Failed to process webhook: {}", e))?;

        Ok(())
    }

    fn name(&self) -> &str {
        "WebhookProcessingHandler"
    }
}
```

## Error Handling Patterns

### Pattern 1: Graceful Degradation

When an error occurs, log it but don't fail:

```rust
impl EventHandler for MyHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        match self.process_event(event) {
            Ok(()) => Ok(()),
            Err(e) => {
                eprintln!("Handler error (non-critical): {}", e);
                // Log error but don't propagate
                Ok(())
            }
        }
    }

    fn name(&self) -> &str {
        "MyHandler"
    }
}
```

### Pattern 2: Error Propagation

For critical operations, propagate errors:

```rust
impl EventHandler for MyHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        // Propagate errors for critical operations
        self.process_event(event)
            .map_err(|e| format!("Critical error: {}", e))
    }

    fn name(&self) -> &str {
        "MyHandler"
    }
}
```

### Pattern 3: Retry Logic

Implement retry logic for transient failures:

```rust
impl EventHandler for MyHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        const MAX_RETRIES: u32 = 3;
        
        for attempt in 1..=MAX_RETRIES {
            match self.process_event(event) {
                Ok(()) => return Ok(()),
                Err(e) if attempt < MAX_RETRIES => {
                    eprintln!("Attempt {} failed: {}, retrying...", attempt, e);
                    std::thread::sleep(std::time::Duration::from_millis(100 * attempt as u64));
                }
                Err(e) => {
                    return Err(format!("Failed after {} attempts: {}", MAX_RETRIES, e));
                }
            }
        }
        
        Ok(())
    }

    fn name(&self) -> &str {
        "MyHandler"
    }
}
```

## Best Practices

### 1. Handler Design

- **Single Responsibility**: Each handler should handle one event type or related events
- **Stateless**: Handlers should be stateless or have minimal state
- **Idempotent**: Handlers should be safe to call multiple times
- **Lightweight**: Keep handlers focused on core logic

### 2. Error Handling

- **Explicit Error Handling**: Always handle errors explicitly
- **Meaningful Messages**: Include context in error messages
- **Logging**: Log errors with relevant information
- **No Silent Failures**: Never silently swallow errors

### 3. Dependencies

- **Dependency Injection**: Pass dependencies to handlers
- **Shared Resources**: Use Arc for shared resources
- **Minimal Dependencies**: Only inject what's needed

### 4. Testing

- **Unit Tests**: Test handlers in isolation
- **Mock Dependencies**: Use mocks for external services
- **Error Cases**: Test error handling paths
- **Integration Tests**: Test handlers with event bus

### 5. Performance

- **Avoid Blocking**: Don't perform long-running operations
- **Batch Operations**: Group related operations
- **Caching**: Cache frequently accessed data
- **Async Operations**: Use async for I/O-bound operations

## Handler Registration

### Registering Handlers at Startup

```rust
pub fn register_event_handlers(
    event_bus: Arc<EventBus>,
    workspace_service: Arc<WorkspaceService>,
    project_service: Arc<ProjectService>,
    notification_service: Arc<NotificationService>,
) {
    // Register workspace handlers
    let workspace_handler = Arc::new(WorkspaceEventHandler::new(
        workspace_service,
        event_bus.clone(),
    ));
    let metadata = HandlerMetadata::new(
        "WorkspaceEventHandler".to_string(),
        "WorkspaceCreated".to_string(),
        1,  // Higher priority
    );
    event_bus.subscribe::<WorkspaceCreatedEvent>(workspace_handler, metadata);

    // Register project handlers
    let project_handler = Arc::new(ProjectEventHandler::new(project_service));
    let metadata = HandlerMetadata::new(
        "ProjectEventHandler".to_string(),
        "ProjectCreated".to_string(),
        0,
    );
    event_bus.subscribe::<ProjectCreatedEvent>(project_handler, metadata);

    // Register notification handlers
    let notification_handler = Arc::new(WorkspaceNotificationHandler::new(
        notification_service,
    ));
    let metadata = HandlerMetadata::new(
        "WorkspaceNotificationHandler".to_string(),
        "WorkspaceCreated".to_string(),
        -1,  // Lower priority
    );
    event_bus.subscribe::<WorkspaceCreatedEvent>(notification_handler, metadata);
}
```

## Testing Event Handlers

### Unit Test Example

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_notification_handler_sends_notification() {
        let notification_service = Arc::new(MockNotificationService::new());
        let handler = WorkspaceNotificationHandler::new(notification_service.clone());

        let event = WorkspaceCreatedEvent {
            workspace_id: "ws-123".to_string(),
            name: "Test Workspace".to_string(),
            timestamp: Utc::now(),
        };

        let result = handler.handle(&event);
        assert!(result.is_ok());
        assert!(notification_service.was_called());
    }

    #[test]
    fn test_workspace_notification_handler_error_handling() {
        let notification_service = Arc::new(MockNotificationService::with_error());
        let handler = WorkspaceNotificationHandler::new(notification_service);

        let event = WorkspaceCreatedEvent {
            workspace_id: "ws-123".to_string(),
            name: "Test Workspace".to_string(),
            timestamp: Utc::now(),
        };

        let result = handler.handle(&event);
        assert!(result.is_err());
    }
}
```

## See Also

- [Event-Driven Architecture Guide](./event-driven-architecture.md) - Overview and concepts
- [Command Bus Architecture Guide](./command-bus-guide.md) - Command pattern documentation
- [Error Handling Guide](./error-codes.md) - Detailed error codes and meanings
- [API Reference](./api-reference.md) - Complete API documentation
