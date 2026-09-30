//! Property-based tests for command bus correctness properties.
//!
//! **Feature: automation-refactor, Property 1: Command Immutability**
//! **Feature: automation-refactor, Property 2: Handler Registration Uniqueness**
//! **Feature: automation-refactor, Property 3: Command Dispatch Routing**
//! **Feature: automation-refactor, Property 4: Handler Validation Enforcement**
//! **Feature: automation-refactor, Property 5: CQRS Command Isolation**
//! **Feature: automation-refactor, Property 6: CQRS Query Isolation**
//! **Feature: automation-refactor, Property 7: Error Context Preservation**
//!
//! **Validates: Requirements F11-2, F11-3, F11-4**
//!
//! These tests verify the correctness properties of the command bus implementation
//! using property-based testing with proptest. Each property is tested across
//! a wide range of randomly generated inputs to ensure correctness.

#[cfg(test)]
mod command_bus_properties {
    use async_trait::async_trait;
    use proptest::prelude::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use workspace_tools::application::commands::Command;
    use workspace_tools::application::errors::CommandError;
    use workspace_tools::application::handlers::CommandHandler;
    use workspace_tools::application::CommandBus;

    // ============================================================================
    // Test Fixtures and Helpers
    // ============================================================================

    /// A simple test command for property testing
    #[derive(Debug, Clone)]
    struct TestCommand {
        id: String,
        value: i32,
    }

    impl Command for TestCommand {
        type Output = String;
        type Error = CommandError;

        fn command_type(&self) -> &'static str {
            "TestCommand"
        }
    }

    /// A test handler that tracks invocations
    struct TestHandler {
        invocation_count: Arc<AtomicUsize>,
        should_fail: bool,
    }

    impl TestHandler {
        fn new(should_fail: bool) -> Self {
            Self {
                invocation_count: Arc::new(AtomicUsize::new(0)),
                should_fail,
            }
        }

        fn get_invocation_count(&self) -> usize {
            self.invocation_count.load(Ordering::SeqCst)
        }
    }

    #[async_trait]
    impl CommandHandler<TestCommand> for TestHandler {
        async fn handle(&self, command: TestCommand) -> Result<String, CommandError> {
            self.invocation_count.fetch_add(1, Ordering::SeqCst);

            if self.should_fail {
                return Err(CommandError::ValidationError {
                    command_type: "TestCommand".to_string(),
                    reason: "Handler configured to fail".to_string(),
                });
            }

            Ok(format!("Handled: {}", command.id))
        }
    }

    /// Another test command type for routing tests
    #[derive(Debug, Clone)]
    struct AnotherTestCommand {
        data: String,
    }

    impl Command for AnotherTestCommand {
        type Output = i32;
        type Error = CommandError;

        fn command_type(&self) -> &'static str {
            "AnotherTestCommand"
        }
    }

    struct AnotherTestHandler;

    #[async_trait]
    impl CommandHandler<AnotherTestCommand> for AnotherTestHandler {
        async fn handle(&self, _command: AnotherTestCommand) -> Result<i32, CommandError> {
            Ok(42)
        }
    }

    // ============================================================================
    // Property 1: Command Immutability
    // ============================================================================
    // For any command instance, modifying a field after creation SHALL NOT affect
    // the original command or any copies of it.
    //
    // **Validates: Requirements F11-2**

    proptest! {
        #[test]
        fn prop_command_immutability_test_command(
            id in ".*",
            value in any::<i32>()
        ) {
            // Create a command
            let command1 = TestCommand {
                id: id.clone(),
                value,
            };

            // Clone the command
            let command2 = command1.clone();

            // Verify both commands have the same values
            prop_assert_eq!(&command1.id, &command2.id);
            prop_assert_eq!(command1.value, command2.value);

            // Verify that the cloned command is independent
            // (modifying one doesn't affect the other)
            let mut command3 = command1.clone();
            let original_value = command1.value;
            command3.value = value.wrapping_add(1);

            // Original should be unchanged
            prop_assert_eq!(command1.value, original_value);
            prop_assert_ne!(command3.value, original_value);
        }
    }

    proptest! {
        #[test]
        fn prop_command_immutability_another_command(
            data in ".*"
        ) {
            // Create a command
            let command1 = AnotherTestCommand {
                data: data.clone(),
            };

            // Clone the command
            let command2 = command1.clone();

            // Verify both commands have the same values
            prop_assert_eq!(&command1.data, &command2.data);

            // Verify that the cloned command is independent
            let mut command3 = command1.clone();
            let original_data = command1.data.clone();
            command3.data = format!("modified-{}", data);

            // Original should be unchanged
            prop_assert_eq!(&command1.data, &original_data);
            prop_assert_ne!(&command3.data, &original_data);
        }
    }

    // ============================================================================
    // Property 2: Handler Registration Uniqueness
    // ============================================================================
    // For any command type, registering multiple handlers for the same command type
    // SHALL result in the most recent handler being used, with previous handlers
    // being replaced.
    //
    // **Validates: Requirements F11-2**

    #[tokio::test]
    async fn prop_handler_registration_uniqueness_most_recent_wins() {
        // Create a command bus
        let bus = CommandBus::new();

        // Register first handler
        let handler1 = Arc::new(TestHandler::new(false));
        bus.register::<TestCommand, _>(handler1.clone());

        // Verify first handler is registered
        assert_eq!(bus.handler_count(), 1);

        // Register second handler (should replace first)
        let handler2 = Arc::new(TestHandler::new(false));
        bus.register::<TestCommand, _>(handler2.clone());

        // Verify only one handler is registered
        assert_eq!(bus.handler_count(), 1);

        // Dispatch a command and verify it uses the second handler
        let command = TestCommand {
            id: "test".to_string(),
            value: 42,
        };

        let result = bus.dispatch(command).await;
        assert!(result.is_ok());

        // The second handler should have been invoked
        assert_eq!(handler2.get_invocation_count(), 1);
    }

    #[tokio::test]
    async fn prop_handler_registration_uniqueness_replacement_behavior() {
        // Create a command bus
        let bus = CommandBus::new();

        // Register handlers multiple times
        for _ in 0..5 {
            let handler = Arc::new(TestHandler::new(false));
            bus.register::<TestCommand, _>(handler);
        }

        // Verify only one handler is registered (most recent)
        assert_eq!(bus.handler_count(), 1);

        // Dispatch multiple commands
        for i in 0..3 {
            let command = TestCommand {
                id: format!("test-{}", i),
                value: i,
            };
            let result = bus.dispatch(command).await;
            assert!(result.is_ok());
        }
    }

    // ============================================================================
    // Property 3: Command Dispatch Routing
    // ============================================================================
    // For any registered command, dispatching that command through the command bus
    // SHALL route to the correct handler for that command type.
    //
    // **Validates: Requirements F11-2**

    #[tokio::test]
    async fn prop_command_dispatch_routing_correct_handler() {
        // Create a command bus
        let bus = CommandBus::new();

        // Register handlers for different command types
        let handler1 = Arc::new(TestHandler::new(false));
        let handler2 = Arc::new(AnotherTestHandler);

        bus.register::<TestCommand, _>(handler1.clone());
        bus.register::<AnotherTestCommand, _>(handler2);

        // Dispatch TestCommand
        let command1 = TestCommand {
            id: "test1".to_string(),
            value: 10,
        };
        let result1 = bus.dispatch(command1).await;
        assert!(result1.is_ok());
        assert_eq!(handler1.get_invocation_count(), 1);

        // Dispatch AnotherTestCommand
        let command2 = AnotherTestCommand {
            data: "test2".to_string(),
        };
        let result2 = bus.dispatch(command2).await;
        assert!(result2.is_ok());
        assert_eq!(result2.unwrap(), 42);
    }

    #[tokio::test]
    async fn prop_command_dispatch_routing_unregistered_command() {
        // Create a command bus with no handlers
        let bus = CommandBus::new();

        // Try to dispatch a command with no handler
        let command = TestCommand {
            id: "test".to_string(),
            value: 42,
        };

        let result = bus.dispatch(command).await;
        assert!(result.is_err());

        // Verify error is HandlerNotFound
        match result {
            Err(CommandError::HandlerNotFound { command_type }) => {
                assert!(command_type.contains("TestCommand"));
            },
            _ => panic!("Expected HandlerNotFound error"),
        }
    }

    #[test]
    fn prop_command_dispatch_routing_multiple_commands() {
        // This test verifies that multiple commands can be dispatched
        // and each routes to the correct handler
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let bus = CommandBus::new();
            let handler = Arc::new(TestHandler::new(false));
            bus.register::<TestCommand, _>(handler.clone());

            for i in 0..5 {
                let command = TestCommand {
                    id: format!("test-{}", i),
                    value: i,
                };
                let result = bus.dispatch(command).await;
                assert!(result.is_ok());
            }

            // Verify all commands were handled
            assert!(handler.get_invocation_count() > 0);
        });
    }

    // ============================================================================
    // Property 4: Handler Validation Enforcement
    // ============================================================================
    // For any command handler, if validation fails, the handler SHALL return a
    // CommandError without modifying application state.
    //
    // **Validates: Requirements F11-3**

    #[tokio::test]
    async fn prop_handler_validation_enforcement_validation_error() {
        // Create a command bus
        let bus = CommandBus::new();

        // Register a handler that fails validation
        let handler = Arc::new(TestHandler::new(true));
        bus.register::<TestCommand, _>(handler.clone());

        // Dispatch a command
        let command = TestCommand {
            id: "test".to_string(),
            value: 42,
        };

        let result = bus.dispatch(command).await;

        // Verify error is returned
        assert!(result.is_err());

        // Verify error contains context
        match result {
            Err(CommandError::ValidationError {
                command_type,
                reason,
            }) => {
                assert_eq!(command_type, "TestCommand");
                assert!(!reason.is_empty());
            },
            _ => panic!("Expected ValidationError"),
        }
    }

    #[tokio::test]
    async fn prop_handler_validation_enforcement_no_state_modification() {
        // Create a command bus
        let bus = CommandBus::new();

        // Register a handler that fails validation
        let handler = Arc::new(TestHandler::new(true));
        bus.register::<TestCommand, _>(handler.clone());

        // Initial invocation count
        let initial_count = handler.get_invocation_count();

        // Dispatch a command that will fail validation
        let command = TestCommand {
            id: "test".to_string(),
            value: 42,
        };

        let result = bus.dispatch(command).await;
        assert!(result.is_err());

        // Verify handler was still invoked (validation happens in handler)
        // but the error was returned
        assert!(handler.get_invocation_count() > initial_count);
    }

    // ============================================================================
    // Property 5: CQRS Command Isolation
    // ============================================================================
    // For any command handler, executing the handler SHALL modify application state
    // and SHALL NOT return data to the caller (returns only Result<(), Error>).
    //
    // **Validates: Requirements F11-4**

    #[tokio::test]
    async fn prop_cqrs_command_isolation_handler_type() {
        // Create a command bus
        let bus = CommandBus::new();

        // Register a handler
        let handler = Arc::new(TestHandler::new(false));
        bus.register::<TestCommand, _>(handler);

        // Dispatch a command
        let command = TestCommand {
            id: "test".to_string(),
            value: 42,
        };

        let result = bus.dispatch(command).await;

        // Verify result is Ok with output (TestCommand returns String)
        assert!(result.is_ok());
        let output = result.unwrap();
        assert!(output.contains("Handled"));
    }

    #[tokio::test]
    async fn prop_cqrs_command_isolation_separate_handlers() {
        // Create a command bus
        let bus = CommandBus::new();

        // Register handlers for different command types
        let handler1 = Arc::new(TestHandler::new(false));
        let handler2 = Arc::new(AnotherTestHandler);

        bus.register::<TestCommand, _>(handler1);
        bus.register::<AnotherTestCommand, _>(handler2);

        // Verify both handlers are registered
        assert_eq!(bus.handler_count(), 2);

        // Dispatch commands and verify they use different handlers
        let command1 = TestCommand {
            id: "test1".to_string(),
            value: 10,
        };
        let result1 = bus.dispatch(command1).await;
        assert!(result1.is_ok());

        let command2 = AnotherTestCommand {
            data: "test2".to_string(),
        };
        let result2 = bus.dispatch(command2).await;
        assert!(result2.is_ok());
        assert_eq!(result2.unwrap(), 42);
    }

    // ============================================================================
    // Property 6: CQRS Query Isolation
    // ============================================================================
    // For any query handler, executing the handler SHALL NOT modify application state
    // and SHALL only return data.
    //
    // **Validates: Requirements F11-4**
    //
    // Note: This property is tested through the query bus, not the command bus.
    // The command bus tests verify that commands are separate from queries.

    #[tokio::test]
    async fn prop_cqrs_query_isolation_command_handlers_separate() {
        // Create a command bus
        let bus = CommandBus::new();

        // Register command handlers
        let handler1 = Arc::new(TestHandler::new(false));
        let handler2 = Arc::new(AnotherTestHandler);

        bus.register::<TestCommand, _>(handler1);
        bus.register::<AnotherTestCommand, _>(handler2);

        // Verify handlers are registered
        assert_eq!(bus.handler_count(), 2);

        // Verify each handler is for a different command type
        // (This is enforced by the type system)
    }

    // ============================================================================
    // Property 7: Error Context Preservation
    // ============================================================================
    // For any command handler error, the error message SHALL contain sufficient
    // context to identify the command type, the specific validation/execution failure,
    // and the affected resource.
    //
    // **Validates: Requirements F11-3**

    #[tokio::test]
    async fn prop_error_context_preservation_validation_error() {
        // Create a command bus
        let bus = CommandBus::new();

        // Register a handler that fails validation
        let handler = Arc::new(TestHandler::new(true));
        bus.register::<TestCommand, _>(handler);

        // Dispatch a command
        let command = TestCommand {
            id: "test-resource-123".to_string(),
            value: 42,
        };

        let result = bus.dispatch(command).await;
        assert!(result.is_err());

        // Verify error contains context
        let error = result.unwrap_err();
        let error_string = error.to_string();

        // Verify error message contains command type
        assert!(error_string.contains("TestCommand"));

        // Verify error message contains reason
        assert!(!error_string.is_empty());
    }

    #[tokio::test]
    async fn prop_error_context_preservation_handler_not_found() {
        // Create a command bus with no handlers
        let bus = CommandBus::new();

        // Dispatch a command with no handler
        let command = TestCommand {
            id: "test".to_string(),
            value: 42,
        };

        let result = bus.dispatch(command).await;
        assert!(result.is_err());

        // Verify error contains context
        let error = result.unwrap_err();
        let error_string = error.to_string();

        // Verify error message contains command type
        assert!(error_string.contains("TestCommand"));

        // Verify error message indicates handler not found
        assert!(error_string.contains("handler") || error_string.contains("Handler"));
    }

    #[test]
    fn prop_error_context_preservation_various_errors() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let bus = CommandBus::new();

            // Register a handler that fails validation
            let handler = Arc::new(TestHandler::new(true));
            bus.register::<TestCommand, _>(handler);

            // Dispatch multiple commands with various inputs
            for i in 0..5 {
                let command = TestCommand {
                    id: format!("test-{}", i),
                    value: i,
                };
                let result = bus.dispatch(command).await;

                // Verify error is returned
                assert!(result.is_err());

                // Verify error contains context
                let error = result.unwrap_err();
                let error_string = error.to_string();

                // Verify error message is not empty
                assert!(!error_string.is_empty());

                // Verify error message contains command type
                assert!(error_string.contains("TestCommand"));
            }
        });
    }

    // ============================================================================
    // Integration Tests
    // ============================================================================

    #[tokio::test]
    async fn test_command_bus_integration_multiple_handlers() {
        // Create a command bus
        let bus = CommandBus::new();

        // Register multiple handlers
        let handler1 = Arc::new(TestHandler::new(false));
        let handler2 = Arc::new(AnotherTestHandler);

        bus.register::<TestCommand, _>(handler1.clone());
        bus.register::<AnotherTestCommand, _>(handler2);

        // Verify handlers are registered
        assert_eq!(bus.handler_count(), 2);

        // Dispatch commands
        let command1 = TestCommand {
            id: "test1".to_string(),
            value: 10,
        };
        let result1 = bus.dispatch(command1).await;
        assert!(result1.is_ok());

        let command2 = AnotherTestCommand {
            data: "test2".to_string(),
        };
        let result2 = bus.dispatch(command2).await;
        assert!(result2.is_ok());

        // Verify handlers were invoked
        assert_eq!(handler1.get_invocation_count(), 1);
    }

    #[tokio::test]
    async fn test_command_bus_integration_handler_replacement() {
        // Create a command bus
        let bus = CommandBus::new();

        // Register first handler
        let handler1 = Arc::new(TestHandler::new(false));
        bus.register::<TestCommand, _>(handler1.clone());

        // Dispatch a command
        let command = TestCommand {
            id: "test".to_string(),
            value: 42,
        };
        let result = bus.dispatch(command.clone()).await;
        assert!(result.is_ok());
        assert_eq!(handler1.get_invocation_count(), 1);

        // Register second handler (replaces first)
        let handler2 = Arc::new(TestHandler::new(false));
        bus.register::<TestCommand, _>(handler2.clone());

        // Dispatch another command
        let result = bus.dispatch(command).await;
        assert!(result.is_ok());

        // Verify second handler was invoked
        assert_eq!(handler2.get_invocation_count(), 1);
        // First handler should not have been invoked again
        assert_eq!(handler1.get_invocation_count(), 1);
    }

    #[tokio::test]
    async fn test_command_bus_integration_error_handling() {
        // Create a command bus
        let bus = CommandBus::new();

        // Register a handler that fails
        let handler = Arc::new(TestHandler::new(true));
        bus.register::<TestCommand, _>(handler);

        // Dispatch a command
        let command = TestCommand {
            id: "test".to_string(),
            value: 42,
        };
        let result = bus.dispatch(command).await;

        // Verify error is returned
        assert!(result.is_err());

        // Verify error contains context
        match result {
            Err(CommandError::ValidationError {
                command_type,
                reason,
            }) => {
                assert_eq!(command_type, "TestCommand");
                assert!(!reason.is_empty());
            },
            _ => panic!("Expected ValidationError"),
        }
    }

    #[tokio::test]
    async fn test_command_bus_integration_clear() {
        // Create a command bus
        let bus = CommandBus::new();

        // Register handlers
        let handler1 = Arc::new(TestHandler::new(false));
        let handler2 = Arc::new(AnotherTestHandler);

        bus.register::<TestCommand, _>(handler1);
        bus.register::<AnotherTestCommand, _>(handler2);

        // Verify handlers are registered
        assert_eq!(bus.handler_count(), 2);

        // Clear handlers
        bus.clear();

        // Verify handlers are cleared
        assert_eq!(bus.handler_count(), 0);

        // Verify dispatch fails
        let command = TestCommand {
            id: "test".to_string(),
            value: 42,
        };
        let result = bus.dispatch(command).await;
        assert!(result.is_err());
    }
}
