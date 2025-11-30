//! Property-based tests for command bus routing
//!
//! **Feature: automation-refactor, Property 8: Command Bus Routing**
//! **Validates: Requirements M3-3.2, M3-3.3**
//!
//! These tests verify that the command bus correctly routes commands to their
//! registered handlers and enforces one-to-one command-to-handler mapping.
//!
//! # Property: Command Bus Routing
//!
//! *For any* command type and registered handler, the command bus SHALL:
//! 1. Route the command to exactly one handler
//! 2. Return the handler's output type correctly
//! 3. Return an error if no handler is registered
//! 4. Maintain handler registration across multiple dispatches

use async_trait::async_trait;
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use std::sync::Arc;
use workspace_tools::application::commands::Command;
use workspace_tools::application::errors::CommandError;
use workspace_tools::application::handlers::CommandHandler;
use workspace_tools::application::CommandBus;

/// Test command for property testing
#[derive(Clone, Debug, PartialEq, Eq)]
struct TestCommand {
    id: u32,
    name: String,
}

impl Command for TestCommand {
    type Output = String;
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "TestCommand"
    }
}

/// Test handler that echoes the command
struct EchoHandler;

#[async_trait]
impl CommandHandler<TestCommand> for EchoHandler {
    async fn handle(&self, command: TestCommand) -> Result<String, CommandError> {
        Ok(format!("Handled: {} ({})", command.name, command.id))
    }
}

/// Test handler that returns an error
struct ErrorHandler;

#[async_trait]
impl CommandHandler<TestCommand> for ErrorHandler {
    async fn handle(&self, _command: TestCommand) -> Result<String, CommandError> {
        Err(CommandError::ExecutionError {
            command_type: "TestCommand".to_string(),
            reason: "Intentional error".to_string(),
        })
    }
}

/// Strategy for generating test commands
fn arb_test_command() -> impl Strategy<Value = TestCommand> {
    (0u32..1000, "[a-zA-Z0-9_]{1,20}").prop_map(|(id, name)| TestCommand { id, name })
}

/// Property test: Command bus routes to registered handler
#[test]
fn prop_command_bus_routes_to_handler() {
    proptest!(|(command in arb_test_command())| {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let bus = CommandBus::new();
            let handler = Arc::new(EchoHandler);
            bus.register::<TestCommand, _>(handler);

            let result = bus.dispatch(command.clone()).await;

            prop_assert!(result.is_ok(), "Command dispatch should succeed");
            let output = result.unwrap();
            prop_assert_eq!(
                output,
                format!("Handled: {} ({})", command.name, command.id),
                "Output should match handler's response"
            );
            Ok(())
        }).unwrap()
    });
}

/// Property test: Command bus returns error for unregistered handler
#[test]
fn prop_command_bus_error_for_unregistered_handler() {
    proptest!(|(command in arb_test_command())| {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let bus = CommandBus::new();

            let result = bus.dispatch(command).await;

            prop_assert!(result.is_err(), "Dispatch should fail for unregistered handler");
            match result {
                Err(CommandError::HandlerNotFound { command_type }) => {
                    prop_assert!(command_type.contains("TestCommand"), "Should contain TestCommand in type name");
                }
                _ => prop_assert!(false, "Should return HandlerNotFound error"),
            }
            Ok(())
        }).unwrap()
    });
}

/// Property test: Handler registration is idempotent
#[test]
fn prop_handler_registration_idempotent() {
    proptest!(|(command in arb_test_command())| {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let bus = CommandBus::new();
            let handler1 = Arc::new(EchoHandler);
            let handler2 = Arc::new(EchoHandler);

            bus.register::<TestCommand, _>(handler1);
            bus.register::<TestCommand, _>(handler2);

            let result = bus.dispatch(command.clone()).await;

            prop_assert!(result.is_ok(), "Command dispatch should succeed");
            let output = result.unwrap();
            prop_assert_eq!(
                output,
                format!("Handled: {} ({})", command.name, command.id),
                "Should use the registered handler"
            );
            Ok(())
        }).unwrap()
    });
}

/// Property test: Handler count reflects registrations
#[test]
fn prop_handler_count_reflects_registrations() {
    proptest!(|(count in 0usize..10)| {
        let bus = CommandBus::new();

        prop_assert_eq!(bus.handler_count(), 0, "Initial count should be 0");

        // Register the same handler multiple times (should replace, not add)
        let handler = Arc::new(EchoHandler);
        for _ in 0..count {
            bus.register::<TestCommand, _>(handler.clone());
        }

        // Since we're registering the same command type, count should be 0 or 1
        prop_assert!(
            bus.handler_count() <= 1,
            "Handler count should be at most 1 for same command type"
        );
    });
}

/// Property test: Multiple dispatches use same handler
#[test]
fn prop_multiple_dispatches_use_same_handler() {
    proptest!(|(commands in prop::collection::vec(arb_test_command(), 1..5))| {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let bus = CommandBus::new();
            let handler = Arc::new(EchoHandler);
            bus.register::<TestCommand, _>(handler);

            for command in commands {
                let result = bus.dispatch(command.clone()).await;
                prop_assert!(result.is_ok(), "Each dispatch should succeed");
                let output = result.unwrap();
                prop_assert_eq!(
                    output,
                    format!("Handled: {} ({})", command.name, command.id),
                    "Each dispatch should use the same handler"
                );
            }
            Ok(())
        }).unwrap()
    });
}

/// Property test: Handler error is propagated
#[test]
fn prop_handler_error_propagated() {
    proptest!(|(command in arb_test_command())| {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let bus = CommandBus::new();
            let handler = Arc::new(ErrorHandler);
            bus.register::<TestCommand, _>(handler);

            let result = bus.dispatch(command).await;

            prop_assert!(result.is_err(), "Dispatch should fail when handler returns error");
            match result {
                Err(CommandError::ExecutionError { reason, .. }) => {
                    prop_assert_eq!(reason, "Intentional error");
                    Ok(())
                }
                _ => Err(TestCaseError::fail("Should return ExecutionError")),
            }
        }).unwrap()
    });
}

/// Property test: Handler validation works correctly
#[test]
fn prop_handler_validation() {
    proptest!(|(should_register in any::<bool>())| {
        let bus = CommandBus::new();

        if should_register {
            let handler = Arc::new(EchoHandler);
            bus.register::<TestCommand, _>(handler);
        }

        let validation_result = bus.validate_handler::<TestCommand>();

        if should_register {
            prop_assert!(validation_result.is_ok(), "Validation should succeed for registered handler");
        } else {
            prop_assert!(validation_result.is_err(), "Validation should fail for unregistered handler");
        }
    });
}

/// Unit test: Command bus maps command types to exactly one handler
#[tokio::test]
async fn test_command_bus_one_to_one_mapping() {
    let bus = CommandBus::new();
    let handler = Arc::new(EchoHandler);

    // Register handler
    bus.register::<TestCommand, _>(handler);

    // Verify handler count is 1
    assert_eq!(bus.handler_count(), 1, "Should have exactly one handler");

    // Register again (should replace, not add)
    let handler2 = Arc::new(EchoHandler);
    bus.register::<TestCommand, _>(handler2);

    // Verify handler count is still 1
    assert_eq!(
        bus.handler_count(),
        1,
        "Should still have exactly one handler"
    );
}

/// Unit test: Command dispatch returns correct output type
#[tokio::test]
async fn test_command_dispatch_output_type() {
    let bus = CommandBus::new();
    let handler = Arc::new(EchoHandler);
    bus.register::<TestCommand, _>(handler);

    let command = TestCommand {
        id: 42,
        name: "test".to_string(),
    };

    let result = bus.dispatch(command).await;

    assert!(result.is_ok(), "Dispatch should succeed");
    let output = result.unwrap();
    assert_eq!(
        output, "Handled: test (42)",
        "Output should be correct type and value"
    );
}

/// Unit test: Missing handler returns appropriate error
#[tokio::test]
async fn test_missing_handler_error() {
    let bus = CommandBus::new();

    let command = TestCommand {
        id: 1,
        name: "test".to_string(),
    };

    let result = bus.dispatch(command).await;

    assert!(result.is_err(), "Dispatch should fail");
    match result {
        Err(CommandError::HandlerNotFound { command_type }) => {
            assert!(
                command_type.contains("TestCommand"),
                "Should contain TestCommand in type name"
            );
        },
        _ => panic!("Should return HandlerNotFound error"),
    }
}

/// Unit test: Handler registration works correctly
#[test]
fn test_handler_registration() {
    let bus = CommandBus::new();

    assert_eq!(bus.handler_count(), 0, "Initial count should be 0");

    let handler = Arc::new(EchoHandler);
    bus.register::<TestCommand, _>(handler);

    assert_eq!(
        bus.handler_count(),
        1,
        "Count should be 1 after registration"
    );
}

/// Unit test: Handler validation works correctly
#[test]
fn test_handler_validation() {
    let bus = CommandBus::new();

    // Validation should fail before registration
    let result = bus.validate_handler::<TestCommand>();
    assert!(
        result.is_err(),
        "Validation should fail before registration"
    );

    // Register handler
    let handler = Arc::new(EchoHandler);
    bus.register::<TestCommand, _>(handler);

    // Validation should succeed after registration
    let result = bus.validate_handler::<TestCommand>();
    assert!(
        result.is_ok(),
        "Validation should succeed after registration"
    );
}

/// Unit test: Clear removes all handlers
#[test]
fn test_clear_handlers() {
    let bus = CommandBus::new();

    let handler = Arc::new(EchoHandler);
    bus.register::<TestCommand, _>(handler);

    assert_eq!(bus.handler_count(), 1, "Should have one handler");

    bus.clear();

    assert_eq!(
        bus.handler_count(),
        0,
        "Should have no handlers after clear"
    );
}
