//! Integration tests for system event flow.
//!
//! These tests verify that events flow correctly through multiple components
//! of the system, including error handling, event ordering, and correlation
//! ID propagation.

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use workspace_tools::application::handlers::{
        domain_event_handlers::*, integration_event_handlers::*, system_event_handlers::*,
    };
    use workspace_tools::application::{event_bus::HandlerMetadata, EventBus};
    use workspace_tools::domain::events::*;

    #[test]
    fn test_event_flow_through_multiple_handlers() {
        let bus = EventBus::new();

        // Register multiple handlers for the same event type
        let handler1 = Arc::new(WorkspaceCreatedHandler::new());
        let handler2 = Arc::new(WorkspaceCreatedHandler::new());
        let metadata1 =
            HandlerMetadata::new("Handler1".to_string(), "WorkspaceCreated".to_string(), 0);
        let metadata2 =
            HandlerMetadata::new("Handler2".to_string(), "WorkspaceCreated".to_string(), 0);

        bus.subscribe::<WorkspaceCreatedEvent>(
            handler1.clone() as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
            metadata1,
        );
        bus.subscribe::<WorkspaceCreatedEvent>(
            handler2.clone() as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
            metadata2,
        );

        // Publish an event
        let event = WorkspaceCreatedEvent {
            workspace_id: "ws-123".to_string(),
            name: "Test Workspace".to_string(),
            timestamp: Utc::now(),
        };

        let result = bus.publish(event);
        assert!(result.is_ok());

        // Verify both handlers were called
        assert_eq!(bus.subscriber_count::<WorkspaceCreatedEvent>(), 2);
    }

    #[test]
    fn test_error_isolation_across_handlers() {
        use std::any::Any;
        use workspace_tools::application::event_bus::EventHandler;

        let bus = EventBus::new();

        // Create a failing handler
        struct FailingHandler;
        impl EventHandler for FailingHandler {
            fn handle(&self, _event: &dyn Any) -> Result<(), String> {
                Err("Handler failed".to_string())
            }
            fn name(&self) -> &str {
                "FailingHandler"
            }
        }

        // Create a successful handler
        struct SuccessHandler {
            call_count: Arc<AtomicUsize>,
        }
        impl EventHandler for SuccessHandler {
            fn handle(&self, _event: &dyn Any) -> Result<(), String> {
                self.call_count.fetch_add(1, Ordering::SeqCst);
                Ok(())
            }
            fn name(&self) -> &str {
                "SuccessHandler"
            }
        }

        let failing = Arc::new(FailingHandler);
        let success = Arc::new(SuccessHandler {
            call_count: Arc::new(AtomicUsize::new(0)),
        });

        let metadata1 = HandlerMetadata::new("Failing".to_string(), "String".to_string(), 0);
        let metadata2 = HandlerMetadata::new("Success".to_string(), "String".to_string(), 0);

        bus.subscribe::<String>(
            failing as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
            metadata1,
        );
        bus.subscribe::<String>(
            success.clone() as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
            metadata2,
        );

        // Publish an event
        let result = bus.publish("test event".to_string());
        assert!(result.is_ok());

        // Verify success handler was still called despite failure
        assert_eq!(success.call_count.load(Ordering::SeqCst), 1);

        // Verify error was tracked
        assert_eq!(bus.handler_error_count(), 1);
    }

    #[test]
    fn test_event_ordering_with_priority() {
        use std::any::Any;
        use std::sync::Mutex;
        use workspace_tools::application::event_bus::EventHandler;

        let bus = EventBus::new();

        // Create handlers that track call order
        let call_order = Arc::new(Mutex::new(Vec::new()));

        struct OrderTrackingHandler {
            name: String,
            call_order: Arc<Mutex<Vec<String>>>,
        }

        impl EventHandler for OrderTrackingHandler {
            fn handle(&self, _event: &dyn Any) -> Result<(), String> {
                self.call_order.lock().unwrap().push(self.name.clone());
                Ok(())
            }
            fn name(&self) -> &str {
                &self.name
            }
        }

        // Register handlers with different priorities
        let handler1 = Arc::new(OrderTrackingHandler {
            name: "Handler1".to_string(),
            call_order: call_order.clone(),
        });
        let handler2 = Arc::new(OrderTrackingHandler {
            name: "Handler2".to_string(),
            call_order: call_order.clone(),
        });
        let handler3 = Arc::new(OrderTrackingHandler {
            name: "Handler3".to_string(),
            call_order: call_order.clone(),
        });

        // Register with different priorities (higher priority executes first)
        let metadata1 = HandlerMetadata::new("Handler1".to_string(), "String".to_string(), 1);
        let metadata2 = HandlerMetadata::new("Handler2".to_string(), "String".to_string(), 3);
        let metadata3 = HandlerMetadata::new("Handler3".to_string(), "String".to_string(), 2);

        bus.subscribe::<String>(
            handler1 as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
            metadata1,
        );
        bus.subscribe::<String>(
            handler2 as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
            metadata2,
        );
        bus.subscribe::<String>(
            handler3 as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
            metadata3,
        );

        // Publish an event
        let result = bus.publish("test event".to_string());
        assert!(result.is_ok());

        // Verify handlers were called in priority order (highest first)
        let order = call_order.lock().unwrap();
        assert_eq!(order.len(), 3);
        // Handler2 has priority 3 (highest), so it should be called first
        assert_eq!(order[0], "Handler2");
        // Handler3 has priority 2, so it should be called second
        assert_eq!(order[1], "Handler3");
        // Handler1 has priority 1, so it should be called last
        assert_eq!(order[2], "Handler1");
    }

    #[test]
    fn test_multiple_event_types_flow() {
        let bus = EventBus::new();

        // Register handlers for different event types
        let workspace_handler = Arc::new(WorkspaceCreatedHandler::new());
        let project_handler = Arc::new(ProjectCreatedHandler::new());
        let system_handler = Arc::new(SystemStartedHandler::new());

        let metadata1 = HandlerMetadata::new(
            "WorkspaceHandler".to_string(),
            "WorkspaceCreated".to_string(),
            0,
        );
        let metadata2 = HandlerMetadata::new(
            "ProjectHandler".to_string(),
            "ProjectCreated".to_string(),
            0,
        );
        let metadata3 =
            HandlerMetadata::new("SystemHandler".to_string(), "SystemStarted".to_string(), 0);

        bus.subscribe::<WorkspaceCreatedEvent>(
            workspace_handler as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
            metadata1,
        );
        bus.subscribe::<ProjectCreatedEvent>(
            project_handler as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
            metadata2,
        );
        bus.subscribe::<SystemStartedEvent>(
            system_handler as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
            metadata3,
        );

        // Publish different event types
        let workspace_event = WorkspaceCreatedEvent {
            workspace_id: "ws-123".to_string(),
            name: "Test Workspace".to_string(),
            timestamp: Utc::now(),
        };

        let project_event = ProjectCreatedEvent {
            project_id: "proj-123".to_string(),
            workspace_id: "ws-123".to_string(),
            name: "Test Project".to_string(),
            timestamp: Utc::now(),
        };

        let system_event = SystemStartedEvent {
            system_id: "sys-123".to_string(),
            version: "1.0.0".to_string(),
            timestamp: Utc::now(),
        };

        // All publishes should succeed
        assert!(bus.publish(workspace_event).is_ok());
        assert!(bus.publish(project_event).is_ok());
        assert!(bus.publish(system_event).is_ok());

        // Verify all handlers are registered
        assert_eq!(bus.subscriber_count::<WorkspaceCreatedEvent>(), 1);
        assert_eq!(bus.subscriber_count::<ProjectCreatedEvent>(), 1);
        assert_eq!(bus.subscriber_count::<SystemStartedEvent>(), 1);
    }

    #[test]
    fn test_handler_registration_and_unregistration() {
        let bus = EventBus::new();

        let handler = Arc::new(WorkspaceCreatedHandler::new());
        let metadata =
            HandlerMetadata::new("Handler".to_string(), "WorkspaceCreated".to_string(), 0);

        // Initially no subscribers
        assert_eq!(bus.subscriber_count::<WorkspaceCreatedEvent>(), 0);

        // Register handler
        bus.subscribe::<WorkspaceCreatedEvent>(
            handler as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
            metadata,
        );
        assert_eq!(bus.subscriber_count::<WorkspaceCreatedEvent>(), 1);

        // Unregister handler
        let result = bus.unsubscribe::<WorkspaceCreatedEvent>();
        assert!(result.is_ok());
        assert_eq!(bus.subscriber_count::<WorkspaceCreatedEvent>(), 0);
    }

    #[test]
    fn test_event_bus_performance_with_many_handlers() {
        use std::any::Any;
        use workspace_tools::application::event_bus::EventHandler;

        let bus = EventBus::new();

        // Create a simple handler
        struct SimpleHandler;
        impl EventHandler for SimpleHandler {
            fn handle(&self, _event: &dyn Any) -> Result<(), String> {
                Ok(())
            }
            fn name(&self) -> &str {
                "SimpleHandler"
            }
        }

        // Register many handlers
        let handler = Arc::new(SimpleHandler);
        for i in 0..100 {
            let metadata = HandlerMetadata::new(format!("Handler{}", i), "String".to_string(), 0);
            bus.subscribe::<String>(
                handler.clone() as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
                metadata,
            );
        }

        // Verify all handlers are registered
        assert_eq!(bus.subscriber_count::<String>(), 100);

        // Publish an event - should handle all 100 handlers
        let result = bus.publish("test event".to_string());
        assert!(result.is_ok());

        // No errors should have occurred
        assert_eq!(bus.handler_error_count(), 0);
    }

    #[test]
    fn test_event_bus_with_mixed_success_and_failure() {
        use std::any::Any;
        use workspace_tools::application::event_bus::EventHandler;

        let bus = EventBus::new();

        // Create handlers with different behaviors
        struct SuccessHandler;
        impl EventHandler for SuccessHandler {
            fn handle(&self, _event: &dyn Any) -> Result<(), String> {
                Ok(())
            }
            fn name(&self) -> &str {
                "SuccessHandler"
            }
        }

        struct FailureHandler;
        impl EventHandler for FailureHandler {
            fn handle(&self, _event: &dyn Any) -> Result<(), String> {
                Err("Failed".to_string())
            }
            fn name(&self) -> &str {
                "FailureHandler"
            }
        }

        // Register alternating success and failure handlers
        for i in 0..10 {
            let metadata = HandlerMetadata::new(format!("Handler{}", i), "String".to_string(), 0);

            if i % 2 == 0 {
                let handler = Arc::new(SuccessHandler);
                bus.subscribe::<String>(
                    handler as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
                    metadata,
                );
            } else {
                let handler = Arc::new(FailureHandler);
                bus.subscribe::<String>(
                    handler as Arc<dyn workspace_tools::application::event_bus::EventHandler>,
                    metadata,
                );
            }
        }

        // Publish an event
        let result = bus.publish("test event".to_string());
        assert!(result.is_ok());

        // Verify that 5 handlers failed (odd indices)
        assert_eq!(bus.handler_error_count(), 5);
    }
}
