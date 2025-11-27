//! Comprehensive unit tests for event handlers.
//!
//! This module tests:
//! - Handler invocation with correct events
//! - Handler error handling and isolation
//! - Handler idempotency (safe to call multiple times)
//! - Handler state management
//! - Handler execution order by priority

use crate::application::handlers::{
    HandlerRegistry, HandlerMetadata, HandlerErrorTracker, HandlerError,
    WorkspaceCreatedHandler, SystemStartedHandler, ExternalServiceCalledHandler,
    IdempotentEventHandler,
};
use std::sync::Arc;

#[test]
fn test_handler_invocation_with_correct_event() {
    let handler = WorkspaceCreatedHandler::new();
    
    // Initially no invocations
    assert_eq!(handler.get_invocation_count(), 0);
    
    // Invoke handler
    let result = handler.handle("workspace-1", "My Workspace");
    assert!(result.is_ok());
    
    // Verify invocation was recorded
    assert_eq!(handler.get_invocation_count(), 1);
}

#[test]
fn test_handler_invocation_multiple_events() {
    let handler = WorkspaceCreatedHandler::new();
    
    // Invoke handler multiple times
    handler.handle("workspace-1", "Workspace 1").unwrap();
    handler.handle("workspace-2", "Workspace 2").unwrap();
    handler.handle("workspace-3", "Workspace 3").unwrap();
    
    // Verify all invocations were recorded
    assert_eq!(handler.get_invocation_count(), 3);
}

#[test]
fn test_handler_error_handling_and_isolation() {
    let error_tracker = HandlerErrorTracker::new();
    
    // Record an error
    let error = HandlerError::new("Handler1", "UserCreated", "Connection failed")
        .with_context("retry_count", "3");
    
    error_tracker.record_error(error).unwrap();
    
    // Verify error was recorded
    assert_eq!(error_tracker.error_count().unwrap(), 1);
    
    // Record another error from different handler
    let error2 = HandlerError::new("Handler2", "ProjectCreated", "Timeout");
    error_tracker.record_error(error2).unwrap();
    
    // Verify both errors are tracked
    assert_eq!(error_tracker.error_count().unwrap(), 2);
    
    // Verify errors are isolated by handler
    let handler1_errors = error_tracker.get_handler_errors("Handler1").unwrap();
    assert_eq!(handler1_errors.len(), 1);
    
    let handler2_errors = error_tracker.get_handler_errors("Handler2").unwrap();
    assert_eq!(handler2_errors.len(), 1);
}

#[test]
fn test_handler_error_isolation_prevents_cascade() {
    let error_tracker = HandlerErrorTracker::new();
    
    // Record multiple errors from same handler
    for i in 0..5 {
        let error = HandlerError::new("Handler1", "Event", format!("Error {}", i));
        error_tracker.record_error(error).unwrap();
    }
    
    // Verify all errors are tracked
    assert_eq!(error_tracker.error_count().unwrap(), 5);
    
    // Verify handler metrics show failures
    let metrics = error_tracker.get_handler_metrics("Handler1").unwrap();
    assert!(metrics.is_some());
    let m = metrics.unwrap();
    assert_eq!(m.failed_invocations, 5);
}

#[test]
fn test_handler_idempotency() {
    let handler = IdempotentEventHandler::new();
    
    // First invocation
    handler.handle("event-1").unwrap();
    assert_eq!(handler.processed_count().unwrap(), 1);
    
    // Second invocation with same event ID
    handler.handle("event-1").unwrap();
    assert_eq!(handler.processed_count().unwrap(), 1); // Still 1, not 2
    
    // Third invocation with same event ID
    handler.handle("event-1").unwrap();
    assert_eq!(handler.processed_count().unwrap(), 1); // Still 1, not 3
}

#[test]
fn test_handler_idempotency_with_different_events() {
    let handler = IdempotentEventHandler::new();
    
    // Process different events
    handler.handle("event-1").unwrap();
    handler.handle("event-2").unwrap();
    handler.handle("event-3").unwrap();
    
    // Verify all are processed
    assert_eq!(handler.processed_count().unwrap(), 3);
    
    // Reprocess same events
    handler.handle("event-1").unwrap();
    handler.handle("event-2").unwrap();
    handler.handle("event-3").unwrap();
    
    // Verify count didn't increase
    assert_eq!(handler.processed_count().unwrap(), 3);
}

#[test]
fn test_handler_state_management() {
    let handler = ExternalServiceCalledHandler::new();
    
    // Initial state
    assert_eq!(handler.get_invocation_count(), 0);
    assert_eq!(handler.get_failure_count(), 0);
    
    // Successful calls
    handler.handle("Service1", "endpoint1").unwrap();
    handler.handle("Service2", "endpoint2").unwrap();
    
    // Verify state
    assert_eq!(handler.get_invocation_count(), 2);
    assert_eq!(handler.get_failure_count(), 0);
    
    // Failed calls
    handler.handle_failure("Service1", "error1").unwrap();
    handler.handle_failure("Service2", "error2").unwrap();
    
    // Verify state updated
    assert_eq!(handler.get_invocation_count(), 2); // Unchanged
    assert_eq!(handler.get_failure_count(), 2);
}

#[test]
fn test_handler_execution_order_by_priority() {
    let registry = HandlerRegistry::new();
    
    // Register handlers with different priorities
    let metadata1 = HandlerMetadata::new("Handler1", "UserCreated", 1);
    let metadata2 = HandlerMetadata::new("Handler2", "UserCreated", 3);
    let metadata3 = HandlerMetadata::new("Handler3", "UserCreated", 2);
    
    registry.register_handler(metadata1, "handler-1").unwrap();
    registry.register_handler(metadata2, "handler-2").unwrap();
    registry.register_handler(metadata3, "handler-3").unwrap();
    
    // Get handlers for event type
    let handlers = registry.get_handlers_for_event("UserCreated").unwrap();
    
    // Verify sorted by priority (highest first)
    assert_eq!(handlers.len(), 3);
    assert_eq!(handlers[0].metadata.priority, 3); // Handler2
    assert_eq!(handlers[1].metadata.priority, 2); // Handler3
    assert_eq!(handlers[2].metadata.priority, 1); // Handler1
}

#[test]
fn test_handler_registry_tracks_metadata() {
    let registry = HandlerRegistry::new();
    
    let metadata = HandlerMetadata::new("TestHandler", "UserCreated", 5);
    registry.register_handler(metadata.clone(), "handler-1").unwrap();
    
    // Retrieve metadata
    let retrieved = registry.get_handler_metadata("handler-1").unwrap();
    assert!(retrieved.is_some());
    
    let m = retrieved.unwrap();
    assert_eq!(m.name, "TestHandler");
    assert_eq!(m.event_type, "UserCreated");
    assert_eq!(m.priority, 5);
}

#[test]
fn test_handler_registry_lookup_by_event_type() {
    let registry = HandlerRegistry::new();
    
    // Register handlers for different event types
    let metadata1 = HandlerMetadata::new("Handler1", "UserCreated", 0);
    let metadata2 = HandlerMetadata::new("Handler2", "UserCreated", 0);
    let metadata3 = HandlerMetadata::new("Handler3", "ProjectCreated", 0);
    
    registry.register_handler(metadata1, "handler-1").unwrap();
    registry.register_handler(metadata2, "handler-2").unwrap();
    registry.register_handler(metadata3, "handler-3").unwrap();
    
    // Lookup by event type
    let user_created_handlers = registry.get_handlers_for_event("UserCreated").unwrap();
    assert_eq!(user_created_handlers.len(), 2);
    
    let project_created_handlers = registry.get_handlers_for_event("ProjectCreated").unwrap();
    assert_eq!(project_created_handlers.len(), 1);
}

#[test]
fn test_handler_validation_empty_event_type() {
    let registry = HandlerRegistry::new();
    
    let metadata = HandlerMetadata::new("TestHandler", "", 0);
    let result = registry.register_handler(metadata, "handler-1");
    
    // Should fail validation
    assert!(result.is_err());
}

#[test]
fn test_handler_validation_duplicate_registration() {
    let registry = HandlerRegistry::new();
    
    let metadata = HandlerMetadata::new("TestHandler", "UserCreated", 0);
    
    // First registration should succeed
    assert!(registry.register_handler(metadata.clone(), "handler-1").is_ok());
    
    // Second registration with same ID should fail
    assert!(registry.register_handler(metadata, "handler-1").is_err());
}

#[test]
fn test_handler_error_tracking_with_metrics() {
    let error_tracker = HandlerErrorTracker::new();
    
    // Record successes and failures
    error_tracker.record_success("Handler1").unwrap();
    error_tracker.record_success("Handler1").unwrap();
    
    let error = HandlerError::new("Handler1", "Event", "Failed");
    error_tracker.record_error(error).unwrap();
    
    // Check metrics
    let metrics = error_tracker.get_handler_metrics("Handler1").unwrap();
    assert!(metrics.is_some());
    
    let m = metrics.unwrap();
    assert_eq!(m.total_invocations, 3);
    assert_eq!(m.successful_invocations, 2);
    assert_eq!(m.failed_invocations, 1);
    assert!((m.failure_rate() - 33.33).abs() < 0.1);
}

#[test]
fn test_handler_error_context_preservation() {
    let error_tracker = HandlerErrorTracker::new();
    
    let error = HandlerError::new("Handler1", "UserCreated", "Connection failed")
        .with_context("user_id", "123")
        .with_context("retry_count", "3")
        .with_context("timeout_ms", "5000");
    
    error_tracker.record_error(error).unwrap();
    
    let errors = error_tracker.get_errors().unwrap();
    assert_eq!(errors.len(), 1);
    
    let e = &errors[0];
    assert_eq!(e.context.len(), 3);
    assert_eq!(e.context.get("user_id"), Some(&"123".to_string()));
    assert_eq!(e.context.get("retry_count"), Some(&"3".to_string()));
    assert_eq!(e.context.get("timeout_ms"), Some(&"5000".to_string()));
}

#[test]
fn test_handler_concurrent_invocations() {
    use std::thread;
    
    let handler = Arc::new(WorkspaceCreatedHandler::new());
    let mut handles = vec![];
    
    // Spawn multiple threads invoking the handler
    for i in 0..10 {
        let handler_clone = handler.clone();
        let handle = thread::spawn(move || {
            handler_clone.handle(&format!("workspace-{}", i), &format!("Workspace {}", i)).unwrap();
        });
        handles.push(handle);
    }
    
    // Wait for all threads
    for handle in handles {
        handle.join().unwrap();
    }
    
    // Verify all invocations were recorded
    assert_eq!(handler.get_invocation_count(), 10);
}

#[test]
fn test_handler_system_started_multiple_invocations() {
    let handler = SystemStartedHandler::new();
    
    // Invoke multiple times
    handler.handle().unwrap();
    handler.handle().unwrap();
    handler.handle().unwrap();
    
    // Verify all invocations recorded
    assert_eq!(handler.get_invocation_count(), 3);
}

#[test]
fn test_handler_external_service_mixed_operations() {
    let handler = ExternalServiceCalledHandler::new();
    
    // Mix of successful and failed calls
    handler.handle("Service1", "endpoint1").unwrap();
    handler.handle("Service2", "endpoint2").unwrap();
    handler.handle_failure("Service1", "timeout").unwrap();
    handler.handle("Service3", "endpoint3").unwrap();
    handler.handle_failure("Service2", "connection error").unwrap();
    handler.handle_failure("Service3", "invalid response").unwrap();
    
    // Verify counts
    assert_eq!(handler.get_invocation_count(), 3); // 3 successful calls
    assert_eq!(handler.get_failure_count(), 3);   // 3 failures
}

#[test]
fn test_handler_registry_unregister() {
    let registry = HandlerRegistry::new();
    
    let metadata = HandlerMetadata::new("TestHandler", "UserCreated", 0);
    registry.register_handler(metadata, "handler-1").unwrap();
    
    assert_eq!(registry.total_handler_count().unwrap(), 1);
    
    // Unregister
    registry.unregister_handler("handler-1").unwrap();
    
    assert_eq!(registry.total_handler_count().unwrap(), 0);
}

#[test]
fn test_handler_error_tracker_capacity_limit() {
    let tracker = HandlerErrorTracker::with_capacity(5);
    
    // Record more errors than capacity
    for i in 0..10 {
        let error = HandlerError::new("Handler", "Event", format!("Error {}", i));
        tracker.record_error(error).unwrap();
    }
    
    // Should only keep the last 5
    assert_eq!(tracker.error_count().unwrap(), 5);
}

#[test]
fn test_handler_idempotent_concurrent_access() {
    use std::thread;
    
    let handler = Arc::new(IdempotentEventHandler::new());
    let mut handles = vec![];
    
    // Spawn multiple threads processing the same event
    for _ in 0..5 {
        let handler_clone = handler.clone();
        let handle = thread::spawn(move || {
            handler_clone.handle("event-1").unwrap();
        });
        handles.push(handle);
    }
    
    // Wait for all threads
    for handle in handles {
        handle.join().unwrap();
    }
    
    // Should only be processed once due to idempotency
    assert_eq!(handler.processed_count().unwrap(), 1);
}

#[test]
fn test_handler_registry_list_event_types() {
    let registry = HandlerRegistry::new();
    
    let metadata1 = HandlerMetadata::new("Handler1", "UserCreated", 0);
    let metadata2 = HandlerMetadata::new("Handler2", "ProjectCreated", 0);
    let metadata3 = HandlerMetadata::new("Handler3", "TemplateCreated", 0);
    
    registry.register_handler(metadata1, "handler-1").unwrap();
    registry.register_handler(metadata2, "handler-2").unwrap();
    registry.register_handler(metadata3, "handler-3").unwrap();
    
    let event_types = registry.list_event_types().unwrap();
    assert_eq!(event_types.len(), 3);
    assert!(event_types.contains(&"UserCreated".to_string()));
    assert!(event_types.contains(&"ProjectCreated".to_string()));
    assert!(event_types.contains(&"TemplateCreated".to_string()));
}

#[test]
fn test_handler_error_tracker_overall_failure_rate() {
    let tracker = HandlerErrorTracker::new();
    
    // Record mixed results
    tracker.record_success("Handler1").unwrap();
    tracker.record_success("Handler1").unwrap();
    tracker.record_success("Handler1").unwrap();
    
    let error = HandlerError::new("Handler1", "Event", "Failed");
    tracker.record_error(error).unwrap();
    
    let failure_rate = tracker.overall_failure_rate().unwrap();
    assert!((failure_rate - 25.0).abs() < 0.1); // 25% failure rate
}
