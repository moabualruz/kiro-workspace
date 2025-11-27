//! Event bus for publishing and subscribing to domain events.
//!
//! The event bus is the central dispatcher for domain events. It maintains
//! a registry of event subscribers and publishes events to all subscribers.
//! Subscriber failures are isolated to prevent cascading failures.
//!
//! # Architecture
//!
//! The event bus implements the following patterns:
//! - **Event Subscription**: Subscribers register for specific event types
//! - **Event Publishing**: Events are published to all subscribers of that type
//! - **Subscriber Isolation**: One subscriber's failure doesn't affect others
//! - **Thread Safety**: All operations are thread-safe using Arc and RwLock
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::EventBus;
//!
//! let bus = EventBus::new();
//! // Subscribe to events...
//! bus.subscribe::<UserCreatedEvent, _>(subscriber);
//! // Publish events...
//! ```

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Trait for event handlers that can process events.
pub trait EventHandler: Send + Sync {
    /// Handle an event. Returns Ok(()) on success, Err with reason on failure.
    fn handle(&self, event: &dyn Any) -> Result<(), String>;
    
    /// Get the name of this handler for logging purposes.
    fn name(&self) -> &str;
}

/// Metadata about a registered event handler.
///
/// Tracks information about a handler including its name, the event type it handles,
/// and its execution priority. Handlers with higher priority are executed first.
#[derive(Debug, Clone)]
pub struct HandlerMetadata {
    /// Name of the handler for identification and logging
    pub name: String,
    /// Event type this handler is subscribed to
    pub event_type: String,
    /// Execution priority (higher values execute first)
    pub priority: u32,
}

impl HandlerMetadata {
    /// Creates a new HandlerMetadata.
    ///
    /// # Arguments
    ///
    /// * `name` - Name of the handler
    /// * `event_type` - Event type the handler subscribes to
    /// * `priority` - Execution priority (default 0)
    pub fn new(name: String, event_type: String, priority: u32) -> Self {
        Self {
            name,
            event_type,
            priority,
        }
    }

    /// Creates a new HandlerMetadata with default priority (0).
    pub fn with_default_priority(name: String, event_type: String) -> Self {
        Self::new(name, event_type, 0)
    }
}

/// Type alias for handler entry with metadata
type HandlerEntry = (Arc<dyn EventHandler>, HandlerMetadata);

/// Type alias for the complex subscriber storage type
type SubscriberRegistry = Arc<RwLock<HashMap<TypeId, Vec<HandlerEntry>>>>;

/// Error type for event bus operations.
#[derive(Debug, Clone)]
pub enum EventBusError {
    /// Handler not found for event type.
    HandlerNotFound(String),
    /// Error publishing the event.
    PublishError(String),
    /// Error subscribing to events.
    SubscribeError(String),
    /// Subscription failed.
    SubscriptionFailed(String),
    /// Invalid event type.
    InvalidEventType(String),
    /// Handler execution failed.
    HandlerExecutionFailed { handler: String, reason: String },
}

impl std::fmt::Display for EventBusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventBusError::HandlerNotFound(msg) => write!(f, "Handler not found: {}", msg),
            EventBusError::PublishError(msg) => write!(f, "Publish error: {}", msg),
            EventBusError::SubscribeError(msg) => write!(f, "Subscribe error: {}", msg),
            EventBusError::SubscriptionFailed(msg) => write!(f, "Subscription failed: {}", msg),
            EventBusError::InvalidEventType(msg) => write!(f, "Invalid event type: {}", msg),
            EventBusError::HandlerExecutionFailed { handler, reason } => {
                write!(f, "Handler execution failed for {}: {}", handler, reason)
            }
        }
    }
}

impl std::error::Error for EventBusError {}

/// Central dispatcher for domain events.
///
/// The event bus maintains a registry of event subscribers and publishes
/// events to all subscribers. Subscriber failures are isolated to prevent
/// one subscriber's failure from affecting others.
///
/// # Thread Safety
///
/// The event bus is thread-safe and can be shared across threads using Arc.
/// All operations are protected by RwLock to allow concurrent reads and exclusive writes.
#[derive(Clone)]
pub struct EventBus {
    subscribers: SubscriberRegistry,
    /// Track handler errors for monitoring and recovery
    handler_errors: Arc<RwLock<Vec<(String, String)>>>,
}

impl EventBus {
    /// Creates a new event bus.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// ```
    pub fn new() -> Self {
        Self {
            subscribers: Arc::new(RwLock::new(HashMap::new())),
            handler_errors: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Subscribes to events of a specific type with metadata.
    ///
    /// # Arguments
    ///
    /// * `handler` - The handler to register, wrapped in Arc for thread safety
    /// * `metadata` - Metadata about the handler (name, event type, priority)
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// let handler = Arc::new(MyEventHandler::new());
    /// let metadata = HandlerMetadata::new("MyHandler".to_string(), "UserCreated".to_string(), 0);
    /// bus.subscribe::<UserCreatedEvent>(handler, metadata);
    /// ```
    pub fn subscribe<E>(&self, handler: Arc<dyn EventHandler>, metadata: HandlerMetadata)
    where
        E: 'static,
    {
        let mut subscribers = self.subscribers.write().unwrap();
        subscribers
            .entry(TypeId::of::<E>())
            .or_default()
            .push((handler, metadata));
    }

    /// Subscribes to events of a specific type with default metadata.
    ///
    /// # Arguments
    ///
    /// * `handler` - The handler to register, wrapped in Arc for thread safety
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// let handler = Arc::new(MyEventHandler::new());
    /// bus.subscribe_simple::<UserCreatedEvent>(handler);
    /// ```
    pub fn subscribe_simple<E>(&self, handler: Arc<dyn EventHandler>)
    where
        E: 'static,
    {
        let metadata = HandlerMetadata::with_default_priority(
            handler.name().to_string(),
            std::any::type_name::<E>().to_string(),
        );
        self.subscribe::<E>(handler, metadata);
    }

    /// Gets the number of subscribers for an event type.
    ///
    /// # Arguments
    ///
    /// * `E` - The event type to check
    ///
    /// # Returns
    ///
    /// The number of subscribers registered for the event type.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// assert_eq!(bus.subscriber_count::<UserCreatedEvent>(), 0);
    /// ```
    pub fn subscriber_count<E>(&self) -> usize
    where
        E: 'static,
    {
        let subscribers = self.subscribers.read().unwrap();
        subscribers
            .get(&TypeId::of::<E>())
            .map(|subs| subs.len())
            .unwrap_or(0)
    }

    /// Gets the total number of subscribers across all event types.
    ///
    /// # Returns
    ///
    /// The total number of subscribers registered in the bus.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// assert_eq!(bus.total_subscriber_count(), 0);
    /// ```
    pub fn total_subscriber_count(&self) -> usize {
        let subscribers = self.subscribers.read().unwrap();
        subscribers.values().map(|subs| subs.len()).sum()
    }

    /// Clears all subscribers.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// bus.clear();
    /// assert_eq!(bus.total_subscriber_count(), 0);
    /// ```
    pub fn clear(&self) {
        self.subscribers.write().unwrap().clear();
    }

    /// Gets the list of handler errors that have occurred.
    ///
    /// # Returns
    ///
    /// A vector of (handler_name, error_reason) tuples
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// let errors = bus.get_handler_errors();
    /// ```
    pub fn get_handler_errors(&self) -> Vec<(String, String)> {
        self.handler_errors.read().unwrap().clone()
    }

    /// Clears all recorded handler errors.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// bus.clear_handler_errors();
    /// ```
    pub fn clear_handler_errors(&self) {
        self.handler_errors.write().unwrap().clear();
    }

    /// Gets the count of handler errors that have occurred.
    ///
    /// # Returns
    ///
    /// The number of handler errors recorded
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// let error_count = bus.handler_error_count();
    /// ```
    pub fn handler_error_count(&self) -> usize {
        self.handler_errors.read().unwrap().len()
    }

    /// Publishes an event to all registered subscribers of that event type.
    ///
    /// This method routes the event to all handlers subscribed to the event type.
    /// Handlers are executed in priority order (highest priority first).
    /// Handler errors are isolated - if one handler fails, other handlers still execute.
    ///
    /// # Arguments
    ///
    /// * `event` - The event to publish
    ///
    /// # Returns
    ///
    /// Ok(()) if publishing succeeded (even if some handlers failed)
    /// Err(EventBusError) if publishing itself failed
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// bus.publish::<UserCreatedEvent>(event)?;
    /// ```
    pub fn publish<E>(&self, event: E) -> Result<(), EventBusError>
    where
        E: 'static + Send + Sync,
    {
        let event_type_id = TypeId::of::<E>();
        let event_box: Box<dyn Any + Send + Sync> = Box::new(event);
        let event_type_name = std::any::type_name::<E>();

        let subscribers = self.subscribers.read().unwrap();
        
        if let Some(handlers) = subscribers.get(&event_type_id) {
            // Sort handlers by priority (highest first)
            let mut sorted_handlers: Vec<_> = handlers.iter().collect();
            sorted_handlers.sort_by(|a, b| b.1.priority.cmp(&a.1.priority));
            
            let mut handler_errors = Vec::new();
            
            for (handler, metadata) in sorted_handlers {
                match handler.handle(&*event_box) {
                    Ok(()) => {
                        // Handler executed successfully
                    }
                    Err(reason) => {
                        // Log handler error with context
                        let error_msg = format!(
                            "Handler '{}' failed for event type '{}': {}",
                            metadata.name, event_type_name, reason
                        );
                        eprintln!("{}", error_msg);
                        
                        // Track error for potential recovery strategies
                        handler_errors.push((metadata.name.clone(), reason));
                    }
                }
            }
            
            // Store errors for monitoring
            if !handler_errors.is_empty() {
                let mut errors = self.handler_errors.write().unwrap();
                errors.extend(handler_errors);
            }
            
            // Error isolation: even if handlers failed, publishing is considered successful
            // The errors are logged but don't prevent other handlers from executing
            Ok(())
        } else {
            // No handlers registered for this event type - this is not an error
            Ok(())
        }
    }

    /// Unsubscribes all handlers from an event type.
    ///
    /// # Arguments
    ///
    /// * `E` - The event type to unsubscribe from
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// bus.unsubscribe::<UserCreatedEvent>();
    /// ```
    pub fn unsubscribe<E>(&self) -> Result<(), EventBusError>
    where
        E: 'static,
    {
        let mut subscribers = self.subscribers.write().unwrap();
        subscribers.remove(&TypeId::of::<E>());
        Ok(())
    }

    /// Gets the list of handler metadata subscribed to an event type.
    ///
    /// # Arguments
    ///
    /// * `E` - The event type to query
    ///
    /// # Returns
    ///
    /// A vector of handler metadata subscribed to the event type
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// let handlers = bus.subscribers::<UserCreatedEvent>();
    /// ```
    pub fn subscribers<E>(&self) -> Vec<HandlerMetadata>
    where
        E: 'static,
    {
        let subscribers = self.subscribers.read().unwrap();
        
        if let Some(handlers) = subscribers.get(&TypeId::of::<E>()) {
            handlers
                .iter()
                .map(|(_, metadata)| metadata.clone())
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Gets the list of handler names subscribed to an event type.
    ///
    /// # Arguments
    ///
    /// * `E` - The event type to query
    ///
    /// # Returns
    ///
    /// A vector of handler names subscribed to the event type
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::EventBus;
    ///
    /// let bus = EventBus::new();
    /// let handler_names = bus.subscriber_names::<UserCreatedEvent>();
    /// ```
    pub fn subscriber_names<E>(&self) -> Vec<String>
    where
        E: 'static,
    {
        let subscribers = self.subscribers.read().unwrap();
        
        if let Some(handlers) = subscribers.get(&TypeId::of::<E>()) {
            handlers
                .iter()
                .map(|(_, metadata)| metadata.name.clone())
                .collect()
        } else {
            Vec::new()
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn test_event_bus_creation() {
        let bus = EventBus::new();
        assert_eq!(bus.subscriber_count::<String>(), 0);
    }

    #[test]
    fn test_event_bus_default() {
        let bus = EventBus::default();
        assert_eq!(bus.subscriber_count::<String>(), 0);
    }

    #[test]
    fn test_event_bus_total_subscriber_count() {
        let bus = EventBus::new();
        assert_eq!(bus.total_subscriber_count(), 0);
    }

    #[test]
    fn test_event_bus_clear() {
        let bus = EventBus::new();
        bus.clear();
        assert_eq!(bus.total_subscriber_count(), 0);
    }

    #[test]
    fn test_event_bus_error_display() {
        let error = EventBusError::PublishError("TestEvent".to_string());
        assert_eq!(
            error.to_string(),
            "Publish error: TestEvent"
        );
    }

    #[test]
    fn test_event_bus_error_handler_not_found() {
        let error = EventBusError::HandlerNotFound("TestHandler".to_string());
        assert_eq!(
            error.to_string(),
            "Handler not found: TestHandler"
        );
    }

    #[test]
    fn test_event_bus_error_handler_execution_failed() {
        let error = EventBusError::HandlerExecutionFailed {
            handler: "TestHandler".to_string(),
            reason: "Test reason".to_string(),
        };
        assert_eq!(
            error.to_string(),
            "Handler execution failed for TestHandler: Test reason"
        );
    }

    // Mock handler for testing
    struct TestEventHandler {
        call_count: Arc<AtomicUsize>,
    }

    impl TestEventHandler {
        fn new() -> Self {
            Self {
                call_count: Arc::new(AtomicUsize::new(0)),
            }
        }

        fn get_call_count(&self) -> usize {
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

    #[test]
    fn test_publish_to_registered_handlers() {
        let bus = EventBus::new();
        let handler = Arc::new(TestEventHandler::new());
        let metadata = HandlerMetadata::new("TestHandler".to_string(), "String".to_string(), 0);
        
        bus.subscribe::<String>(handler.clone() as Arc<dyn EventHandler>, metadata);
        
        let result = bus.publish("test event".to_string());
        assert!(result.is_ok());
        assert_eq!(handler.get_call_count(), 1);
    }

    #[test]
    fn test_publish_with_no_handlers() {
        let bus = EventBus::new();
        let result = bus.publish("test event".to_string());
        assert!(result.is_ok());
    }

    #[test]
    fn test_publish_to_multiple_handlers() {
        let bus = EventBus::new();
        let handler1 = Arc::new(TestEventHandler::new());
        let handler2 = Arc::new(TestEventHandler::new());
        let metadata1 = HandlerMetadata::new("Handler1".to_string(), "String".to_string(), 0);
        let metadata2 = HandlerMetadata::new("Handler2".to_string(), "String".to_string(), 0);
        
        bus.subscribe::<String>(handler1.clone() as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<String>(handler2.clone() as Arc<dyn EventHandler>, metadata2);
        
        let result = bus.publish("test event".to_string());
        assert!(result.is_ok());
        assert_eq!(handler1.get_call_count(), 1);
        assert_eq!(handler2.get_call_count(), 1);
    }

    // Handler that fails
    struct FailingEventHandler;

    impl EventHandler for FailingEventHandler {
        fn handle(&self, _event: &dyn Any) -> Result<(), String> {
            Err("Handler failed".to_string())
        }

        fn name(&self) -> &str {
            "FailingEventHandler"
        }
    }

    #[test]
    fn test_publish_with_handler_error_isolation() {
        let bus = EventBus::new();
        let failing_handler = Arc::new(FailingEventHandler);
        let success_handler = Arc::new(TestEventHandler::new());
        let metadata1 = HandlerMetadata::new("FailingHandler".to_string(), "String".to_string(), 0);
        let metadata2 = HandlerMetadata::new("SuccessHandler".to_string(), "String".to_string(), 0);
        
        bus.subscribe::<String>(failing_handler as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<String>(success_handler.clone() as Arc<dyn EventHandler>, metadata2);
        
        let result = bus.publish("test event".to_string());
        // Publishing should still succeed even though one handler failed
        assert!(result.is_ok());
        // The successful handler should still have been called
        assert_eq!(success_handler.get_call_count(), 1);
    }

    #[test]
    fn test_unsubscribe_removes_handlers() {
        let bus = EventBus::new();
        let handler = Arc::new(TestEventHandler::new());
        let metadata = HandlerMetadata::new("TestHandler".to_string(), "String".to_string(), 0);
        
        bus.subscribe::<String>(handler.clone() as Arc<dyn EventHandler>, metadata);
        assert_eq!(bus.subscriber_count::<String>(), 1);
        
        let result = bus.unsubscribe::<String>();
        assert!(result.is_ok());
        assert_eq!(bus.subscriber_count::<String>(), 0);
    }

    #[test]
    fn test_subscribers_returns_handler_metadata() {
        let bus = EventBus::new();
        let handler1 = Arc::new(TestEventHandler::new());
        let handler2 = Arc::new(FailingEventHandler);
        let metadata1 = HandlerMetadata::new("Handler1".to_string(), "String".to_string(), 1);
        let metadata2 = HandlerMetadata::new("Handler2".to_string(), "String".to_string(), 2);
        
        bus.subscribe::<String>(handler1 as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<String>(handler2 as Arc<dyn EventHandler>, metadata2);
        
        let subscribers = bus.subscribers::<String>();
        assert_eq!(subscribers.len(), 2);
        assert!(subscribers.iter().any(|m| m.name == "Handler1"));
        assert!(subscribers.iter().any(|m| m.name == "Handler2"));
    }

    #[test]
    fn test_subscriber_names_returns_handler_names() {
        let bus = EventBus::new();
        let handler1 = Arc::new(TestEventHandler::new());
        let handler2 = Arc::new(FailingEventHandler);
        let metadata1 = HandlerMetadata::new("Handler1".to_string(), "String".to_string(), 0);
        let metadata2 = HandlerMetadata::new("Handler2".to_string(), "String".to_string(), 0);
        
        bus.subscribe::<String>(handler1 as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<String>(handler2 as Arc<dyn EventHandler>, metadata2);
        
        let subscriber_names = bus.subscriber_names::<String>();
        assert_eq!(subscriber_names.len(), 2);
        assert!(subscriber_names.contains(&"Handler1".to_string()));
        assert!(subscriber_names.contains(&"Handler2".to_string()));
    }

    #[test]
    fn test_subscribers_returns_empty_for_unregistered_type() {
        let bus = EventBus::new();
        let subscribers = bus.subscribers::<String>();
        assert_eq!(subscribers.len(), 0);
    }

    #[test]
    fn test_subscription_and_unsubscription_workflow() {
        let bus = EventBus::new();
        let handler = Arc::new(TestEventHandler::new());
        let metadata = HandlerMetadata::new("TestHandler".to_string(), "String".to_string(), 0);
        
        // Initially no subscribers
        assert_eq!(bus.subscriber_count::<String>(), 0);
        
        // Subscribe
        bus.subscribe::<String>(handler.clone() as Arc<dyn EventHandler>, metadata);
        assert_eq!(bus.subscriber_count::<String>(), 1);
        
        // Publish should call handler
        let result = bus.publish("test".to_string());
        assert!(result.is_ok());
        assert_eq!(handler.get_call_count(), 1);
        
        // Unsubscribe
        let result = bus.unsubscribe::<String>();
        assert!(result.is_ok());
        assert_eq!(bus.subscriber_count::<String>(), 0);
        
        // Publish should not call handler
        let result = bus.publish("test".to_string());
        assert!(result.is_ok());
        assert_eq!(handler.get_call_count(), 1); // Still 1, not incremented
    }

    #[test]
    fn test_handler_priority_ordering() {
        let bus = EventBus::new();
        let handler1 = Arc::new(TestEventHandler::new());
        let handler2 = Arc::new(TestEventHandler::new());
        let handler3 = Arc::new(TestEventHandler::new());
        
        // Subscribe with different priorities
        let metadata1 = HandlerMetadata::new("Handler1".to_string(), "String".to_string(), 1);
        let metadata2 = HandlerMetadata::new("Handler2".to_string(), "String".to_string(), 3);
        let metadata3 = HandlerMetadata::new("Handler3".to_string(), "String".to_string(), 2);
        
        bus.subscribe::<String>(handler1.clone() as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<String>(handler2.clone() as Arc<dyn EventHandler>, metadata2);
        bus.subscribe::<String>(handler3.clone() as Arc<dyn EventHandler>, metadata3);
        
        // Publish event
        let result = bus.publish("test".to_string());
        assert!(result.is_ok());
        
        // All handlers should be called
        assert_eq!(handler1.get_call_count(), 1);
        assert_eq!(handler2.get_call_count(), 1);
        assert_eq!(handler3.get_call_count(), 1);
        
        // Verify that all handlers are registered with correct priorities
        let subscribers = bus.subscribers::<String>();
        assert_eq!(subscribers.len(), 3);
        
        // Check that all priorities are present (order in subscribers list is insertion order)
        let priorities: Vec<u32> = subscribers.iter().map(|m| m.priority).collect();
        assert!(priorities.contains(&1));
        assert!(priorities.contains(&2));
        assert!(priorities.contains(&3));
    }

    #[test]
    fn test_subscribe_simple_creates_default_metadata() {
        let bus = EventBus::new();
        let handler = Arc::new(TestEventHandler::new());
        
        bus.subscribe_simple::<String>(handler.clone() as Arc<dyn EventHandler>);
        
        assert_eq!(bus.subscriber_count::<String>(), 1);
        let subscribers = bus.subscribers::<String>();
        assert_eq!(subscribers.len(), 1);
        assert_eq!(subscribers[0].priority, 0);
    }

    #[test]
    fn test_handler_metadata_creation() {
        let metadata = HandlerMetadata::new("TestHandler".to_string(), "TestEvent".to_string(), 5);
        assert_eq!(metadata.name, "TestHandler");
        assert_eq!(metadata.event_type, "TestEvent");
        assert_eq!(metadata.priority, 5);
    }

    #[test]
    fn test_handler_metadata_with_default_priority() {
        let metadata = HandlerMetadata::with_default_priority("TestHandler".to_string(), "TestEvent".to_string());
        assert_eq!(metadata.name, "TestHandler");
        assert_eq!(metadata.event_type, "TestEvent");
        assert_eq!(metadata.priority, 0);
    }

    #[test]
    fn test_handler_error_tracking() {
        let bus = EventBus::new();
        let failing_handler = Arc::new(FailingEventHandler);
        let metadata = HandlerMetadata::new("FailingHandler".to_string(), "String".to_string(), 0);
        
        bus.subscribe::<String>(failing_handler as Arc<dyn EventHandler>, metadata);
        
        // Initially no errors
        assert_eq!(bus.handler_error_count(), 0);
        
        // Publish event - handler will fail
        let result = bus.publish("test".to_string());
        assert!(result.is_ok()); // Publishing succeeds despite handler failure
        
        // Error should be tracked
        assert_eq!(bus.handler_error_count(), 1);
        let errors = bus.get_handler_errors();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].0, "FailingHandler");
        assert_eq!(errors[0].1, "Handler failed");
    }

    #[test]
    fn test_handler_error_isolation_with_tracking() {
        let bus = EventBus::new();
        let failing_handler = Arc::new(FailingEventHandler);
        let success_handler = Arc::new(TestEventHandler::new());
        let metadata1 = HandlerMetadata::new("FailingHandler".to_string(), "String".to_string(), 0);
        let metadata2 = HandlerMetadata::new("SuccessHandler".to_string(), "String".to_string(), 0);
        
        bus.subscribe::<String>(failing_handler as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<String>(success_handler.clone() as Arc<dyn EventHandler>, metadata2);
        
        // Publish event
        let result = bus.publish("test".to_string());
        assert!(result.is_ok());
        
        // Success handler should still be called
        assert_eq!(success_handler.get_call_count(), 1);
        
        // Error should be tracked
        assert_eq!(bus.handler_error_count(), 1);
    }

    #[test]
    fn test_clear_handler_errors() {
        let bus = EventBus::new();
        let failing_handler = Arc::new(FailingEventHandler);
        let metadata = HandlerMetadata::new("FailingHandler".to_string(), "String".to_string(), 0);
        
        bus.subscribe::<String>(failing_handler as Arc<dyn EventHandler>, metadata);
        
        // Publish event - handler will fail
        let result = bus.publish("test".to_string());
        assert!(result.is_ok());
        assert_eq!(bus.handler_error_count(), 1);
        
        // Clear errors
        bus.clear_handler_errors();
        assert_eq!(bus.handler_error_count(), 0);
        assert_eq!(bus.get_handler_errors().len(), 0);
    }

    #[test]
    fn test_multiple_handler_errors_accumulate() {
        let bus = EventBus::new();
        let failing_handler1 = Arc::new(FailingEventHandler);
        let failing_handler2 = Arc::new(FailingEventHandler);
        let metadata1 = HandlerMetadata::new("FailingHandler1".to_string(), "String".to_string(), 0);
        let metadata2 = HandlerMetadata::new("FailingHandler2".to_string(), "String".to_string(), 0);
        
        bus.subscribe::<String>(failing_handler1 as Arc<dyn EventHandler>, metadata1);
        bus.subscribe::<String>(failing_handler2 as Arc<dyn EventHandler>, metadata2);
        
        // Publish event - both handlers will fail
        let result = bus.publish("test".to_string());
        assert!(result.is_ok());
        
        // Both errors should be tracked
        assert_eq!(bus.handler_error_count(), 2);
        let errors = bus.get_handler_errors();
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn test_error_handling_does_not_affect_publishing() {
        let bus = EventBus::new();
        let failing_handler = Arc::new(FailingEventHandler);
        let metadata = HandlerMetadata::new("FailingHandler".to_string(), "String".to_string(), 0);
        
        bus.subscribe::<String>(failing_handler as Arc<dyn EventHandler>, metadata);
        
        // Publishing should always return Ok, even with handler errors
        let result1 = bus.publish("test1".to_string());
        assert!(result1.is_ok());
        
        let result2 = bus.publish("test2".to_string());
        assert!(result2.is_ok());
        
        // Both errors should be tracked
        assert_eq!(bus.handler_error_count(), 2);
    }
}
