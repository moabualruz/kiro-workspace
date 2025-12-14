//! Example event handler implementations.
//!
//! This module provides concrete examples of event handlers for different
//! event types: domain events, system events, and integration events.
//!
//! These handlers demonstrate:
//! - Domain event handling (e.g., WorkspaceCreatedHandler)
//! - System event handling (e.g., SystemStartedHandler)
//! - Integration event handling (e.g., ExternalServiceCalledHandler)
//! - Error handling and recovery
//! - Idempotency and state management

use crate::domain::events::DomainEvent;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Example domain event handler for workspace creation events.
///
/// This handler demonstrates handling domain events by performing
/// side effects such as logging, notifications, and state updates.
#[derive(Clone)]
pub struct WorkspaceCreatedHandler {
    /// Track number of invocations for testing
    invocation_count: Arc<AtomicUsize>,
}

impl WorkspaceCreatedHandler {
    /// Creates a new workspace created handler
    pub fn new() -> Self {
        Self {
            invocation_count: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Handles a workspace created event
    pub fn handle(
        &self,
        workspace_id: &str,
        name: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.invocation_count.fetch_add(1, Ordering::SeqCst);

        // In a real implementation, this would:
        // - Send notification to workspace owner
        // - Create default project structure
        // - Initialize workspace metadata
        // - Log the event with structured logging
        println!("Workspace created: {} ({})", name, workspace_id);

        Ok(())
    }

    /// Gets the number of times this handler has been invoked
    pub fn get_invocation_count(&self) -> usize {
        self.invocation_count.load(Ordering::SeqCst)
    }
}

impl Default for WorkspaceCreatedHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Example system event handler for system startup events.
///
/// This handler demonstrates handling system-level events by performing
/// initialization and setup tasks.
#[derive(Clone)]
pub struct SystemStartedHandler {
    /// Track number of invocations for testing
    invocation_count: Arc<AtomicUsize>,
}

impl SystemStartedHandler {
    /// Creates a new system started handler
    pub fn new() -> Self {
        Self {
            invocation_count: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Handles a system started event
    pub fn handle(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.invocation_count.fetch_add(1, Ordering::SeqCst);

        // In a real implementation, this would:
        // - Initialize system services
        // - Load configuration
        // - Start background tasks
        // - Log system startup
        println!("System started");

        Ok(())
    }

    /// Gets the number of times this handler has been invoked
    pub fn get_invocation_count(&self) -> usize {
        self.invocation_count.load(Ordering::SeqCst)
    }
}

impl Default for SystemStartedHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Example integration event handler for external service calls.
///
/// This handler demonstrates handling integration events by performing
/// external service interactions and error recovery.
#[derive(Clone)]
pub struct ExternalServiceCalledHandler {
    /// Track number of invocations for testing
    invocation_count: Arc<AtomicUsize>,
    /// Track number of failures for testing
    failure_count: Arc<AtomicUsize>,
}

impl ExternalServiceCalledHandler {
    /// Creates a new external service called handler
    pub fn new() -> Self {
        Self {
            invocation_count: Arc::new(AtomicUsize::new(0)),
            failure_count: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Handles an external service called event
    pub fn handle(
        &self,
        service_name: &str,
        endpoint: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.invocation_count.fetch_add(1, Ordering::SeqCst);

        // In a real implementation, this would:
        // - Log the external service call
        // - Track metrics (latency, success rate)
        // - Implement retry logic
        // - Handle errors gracefully
        println!("External service called: {} ({})", service_name, endpoint);

        Ok(())
    }

    /// Handles an external service call failure
    pub fn handle_failure(
        &self,
        service_name: &str,
        error: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.failure_count.fetch_add(1, Ordering::SeqCst);

        // In a real implementation, this would:
        // - Log the failure with context
        // - Implement retry logic
        // - Send alerts if needed
        // - Update metrics
        println!("External service call failed: {} - {}", service_name, error);

        Ok(())
    }

    /// Gets the number of times this handler has been invoked
    pub fn get_invocation_count(&self) -> usize {
        self.invocation_count.load(Ordering::SeqCst)
    }

    /// Gets the number of failures
    pub fn get_failure_count(&self) -> usize {
        self.failure_count.load(Ordering::SeqCst)
    }
}

impl Default for ExternalServiceCalledHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Example idempotent handler that can be safely called multiple times.
///
/// This handler demonstrates idempotency - calling it multiple times
/// with the same input produces the same result.
#[derive(Clone)]
pub struct IdempotentEventHandler {
    /// Track processed events to ensure idempotency
    processed_events: Arc<std::sync::Mutex<std::collections::HashSet<String>>>,
}

impl IdempotentEventHandler {
    /// Creates a new idempotent event handler
    pub fn new() -> Self {
        Self {
            processed_events: Arc::new(std::sync::Mutex::new(std::collections::HashSet::new())),
        }
    }

    /// Handles an event idempotently
    pub fn handle(&self, event_id: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut processed = self.processed_events.lock().map_err(|e| e.to_string())?;

        // Check if we've already processed this event
        if processed.contains(event_id) {
            // Already processed, return success without doing anything
            return Ok(());
        }

        // Process the event
        println!("Processing event: {}", event_id);

        // Mark as processed
        processed.insert(event_id.to_string());

        Ok(())
    }

    /// Checks if an event has been processed
    pub fn is_processed(
        &self,
        event_id: &str,
    ) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
        let processed = self.processed_events.lock().map_err(|e| e.to_string())?;
        Ok(processed.contains(event_id))
    }

    /// Gets the count of processed events
    pub fn processed_count(&self) -> Result<usize, Box<dyn std::error::Error + Send + Sync>> {
        let processed = self.processed_events.lock().map_err(|e| e.to_string())?;
        Ok(processed.len())
    }
}

impl Default for IdempotentEventHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_created_handler_creation() {
        let handler = WorkspaceCreatedHandler::new();
        assert_eq!(handler.get_invocation_count(), 0);
    }

    #[test]
    fn test_workspace_created_handler_handle() {
        let handler = WorkspaceCreatedHandler::new();
        let result = handler.handle("workspace-1", "My Workspace");
        assert!(result.is_ok());
        assert_eq!(handler.get_invocation_count(), 1);
    }

    #[test]
    fn test_workspace_created_handler_multiple_invocations() {
        let handler = WorkspaceCreatedHandler::new();
        handler.handle("workspace-1", "Workspace 1").unwrap();
        handler.handle("workspace-2", "Workspace 2").unwrap();
        handler.handle("workspace-3", "Workspace 3").unwrap();
        assert_eq!(handler.get_invocation_count(), 3);
    }

    #[test]
    fn test_system_started_handler_creation() {
        let handler = SystemStartedHandler::new();
        assert_eq!(handler.get_invocation_count(), 0);
    }

    #[test]
    fn test_system_started_handler_handle() {
        let handler = SystemStartedHandler::new();
        let result = handler.handle();
        assert!(result.is_ok());
        assert_eq!(handler.get_invocation_count(), 1);
    }

    #[test]
    fn test_system_started_handler_multiple_invocations() {
        let handler = SystemStartedHandler::new();
        handler.handle().unwrap();
        handler.handle().unwrap();
        assert_eq!(handler.get_invocation_count(), 2);
    }

    #[test]
    fn test_external_service_called_handler_creation() {
        let handler = ExternalServiceCalledHandler::new();
        assert_eq!(handler.get_invocation_count(), 0);
        assert_eq!(handler.get_failure_count(), 0);
    }

    #[test]
    fn test_external_service_called_handler_handle() {
        let handler = ExternalServiceCalledHandler::new();
        let result = handler.handle("PaymentService", "https://api.payment.com/charge");
        assert!(result.is_ok());
        assert_eq!(handler.get_invocation_count(), 1);
        assert_eq!(handler.get_failure_count(), 0);
    }

    #[test]
    fn test_external_service_called_handler_failure() {
        let handler = ExternalServiceCalledHandler::new();
        let result = handler.handle_failure("PaymentService", "Connection timeout");
        assert!(result.is_ok());
        assert_eq!(handler.get_failure_count(), 1);
    }

    #[test]
    fn test_external_service_called_handler_mixed_calls() {
        let handler = ExternalServiceCalledHandler::new();
        handler.handle("Service1", "endpoint1").unwrap();
        handler.handle("Service2", "endpoint2").unwrap();
        handler.handle_failure("Service1", "error").unwrap();
        handler.handle("Service3", "endpoint3").unwrap();

        assert_eq!(handler.get_invocation_count(), 3);
        assert_eq!(handler.get_failure_count(), 1);
    }

    #[test]
    fn test_idempotent_handler_creation() {
        let handler = IdempotentEventHandler::new();
        assert_eq!(handler.processed_count().unwrap(), 0);
    }

    #[test]
    fn test_idempotent_handler_handle() {
        let handler = IdempotentEventHandler::new();
        let result = handler.handle("event-1");
        assert!(result.is_ok());
        assert_eq!(handler.processed_count().unwrap(), 1);
    }

    #[test]
    fn test_idempotent_handler_idempotency() {
        let handler = IdempotentEventHandler::new();

        // First call
        handler.handle("event-1").unwrap();
        assert_eq!(handler.processed_count().unwrap(), 1);

        // Second call with same event ID
        handler.handle("event-1").unwrap();
        assert_eq!(handler.processed_count().unwrap(), 1); // Still 1, not 2

        // Third call with different event ID
        handler.handle("event-2").unwrap();
        assert_eq!(handler.processed_count().unwrap(), 2);
    }

    #[test]
    fn test_idempotent_handler_is_processed() {
        let handler = IdempotentEventHandler::new();

        assert!(!handler.is_processed("event-1").unwrap());

        handler.handle("event-1").unwrap();

        assert!(handler.is_processed("event-1").unwrap());
        assert!(!handler.is_processed("event-2").unwrap());
    }

    #[test]
    fn test_workspace_created_handler_default() {
        let handler = WorkspaceCreatedHandler::default();
        assert_eq!(handler.get_invocation_count(), 0);
    }

    #[test]
    fn test_system_started_handler_default() {
        let handler = SystemStartedHandler::default();
        assert_eq!(handler.get_invocation_count(), 0);
    }

    #[test]
    fn test_external_service_called_handler_default() {
        let handler = ExternalServiceCalledHandler::default();
        assert_eq!(handler.get_invocation_count(), 0);
    }

    #[test]
    fn test_idempotent_handler_default() {
        let handler = IdempotentEventHandler::default();
        assert_eq!(handler.processed_count().unwrap(), 0);
    }

    #[test]
    fn test_handlers_are_cloneable() {
        let handler1 = WorkspaceCreatedHandler::new();
        let handler2 = handler1.clone();

        handler1.handle("workspace-1", "Workspace 1").unwrap();

        // Both clones share the same counter
        assert_eq!(handler1.get_invocation_count(), 1);
        assert_eq!(handler2.get_invocation_count(), 1);
    }

    #[test]
    fn test_handlers_are_thread_safe() {
        use std::thread;

        let handler = Arc::new(WorkspaceCreatedHandler::new());
        let mut handles = vec![];

        for i in 0..5 {
            let handler_clone = handler.clone();
            let handle = thread::spawn(move || {
                handler_clone
                    .handle(&format!("workspace-{}", i), &format!("Workspace {}", i))
                    .unwrap();
            });
            handles.push(handle);
        }

        for handle in handles {
            handle.join().unwrap();
        }

        assert_eq!(handler.get_invocation_count(), 5);
    }
}
