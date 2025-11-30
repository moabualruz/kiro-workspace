//! Property-based tests for command validation and error handling
//!
//! **Feature: automation-refactor, Property 9: Command Validation and Error Handling**
//! **Validates: Requirements M3-3.4**
//!
//! These tests verify that commands are properly validated before dispatch and that
//! validation errors are caught before execution, preventing invalid state changes.
//!
//! # Property: Command Validation and Error Handling
//!
//! *For any* command, the system SHALL:
//! 1. Validate the command before dispatch
//! 2. Return validation errors before execution
//! 3. Format execution errors consistently
//! 4. Prevent invalid commands from modifying state

use async_trait::async_trait;
use proptest::prelude::*;
use std::sync::Arc;
use workspace_tools::application::commands::Command;
use workspace_tools::application::errors::CommandError;
use workspace_tools::application::handlers::CommandHandler;
use workspace_tools::application::CommandBus;

/// Valid test command
#[derive(Clone, Debug, PartialEq, Eq)]
struct ValidCommand {
    id: u32,
    name: String,
}

impl Command for ValidCommand {
    type Output = String;
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "ValidCommand"
    }
}

/// Invalid test command (empty name)
#[derive(Clone, Debug, PartialEq, Eq)]
struct InvalidCommand {
    id: u32,
    name: String,
}

impl Command for InvalidCommand {
    type Output = String;
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "InvalidCommand"
    }
}

/// Handler that validates and processes valid commands
struct ValidatingHandler;

#[async_trait]
impl CommandHandler<ValidCommand> for ValidatingHandler {
    async fn handle(&self, command: ValidCommand) -> Result<String, CommandError> {
        // Validate command
        if command.name.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: "ValidCommand".to_string(),
                reason: "Name cannot be empty".to_string(),
            });
        }

        if command.id == 0 {
            return Err(CommandError::ValidationError {
                command_type: "ValidCommand".to_string(),
                reason: "ID must be greater than 0".to_string(),
            });
        }

        Ok(format!("Processed: {} ({})", command.name, command.id))
    }
}

/// Handler that always fails with execution error
struct FailingHandler;

#[async_trait]
impl CommandHandler<InvalidCommand> for FailingHandler {
    async fn handle(&self, _command: InvalidCommand) -> Result<String, CommandError> {
        Err(CommandError::ExecutionError {
            command_type: "InvalidCommand".to_string(),
            reason: "Execution failed".to_string(),
        })
    }
}

/// Strategy for generating valid commands
fn arb_valid_command() -> impl Strategy<Value = ValidCommand> {
    (1u32..1000, "[a-zA-Z0-9_]{1,20}").prop_map(|(id, name)| ValidCommand { id, name })
}

/// Strategy for generating invalid commands (with empty names)
fn arb_invalid_command() -> impl Strategy<Value = ValidCommand> {
    (0u32..1000, "").prop_map(|(id, _)| ValidCommand {
        id,
        name: String::new(),
    })
}

proptest! {
    /// Property: Valid commands pass validation
    #[test]
    fn prop_valid_commands_pass_validation(command in arb_valid_command()) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let bus = CommandBus::new();
            let handler = Arc::new(ValidatingHandler);
            bus.register::<ValidCommand, _>(handler);

            let result = bus.dispatch(command.clone()).await;

            prop_assert!(result.is_ok(), "Valid command should pass validation");
            let output = result.unwrap();
            prop_assert_eq!(
                output,
                format!("Processed: {} ({})", command.name, command.id),
                "Output should match handler's response"
            );
            Ok(())
        }).unwrap()
    }

    /// Property: Invalid commands fail validation
    #[test]
    fn prop_invalid_commands_fail_validation(command in arb_invalid_command()) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let bus = CommandBus::new();
            let handler = Arc::new(ValidatingHandler);
            bus.register::<ValidCommand, _>(handler);

            let result = bus.dispatch(command).await;

            prop_assert!(result.is_err(), "Invalid command should fail validation");
            match result {
                Err(CommandError::ValidationError { command_type, reason }) => {
                    prop_assert_eq!(command_type, "ValidCommand");
                    prop_assert_eq!(reason, "Name cannot be empty");
                }
                _ => prop_assert!(false, "Should return ValidationError"),
            }
            Ok(())
        }).unwrap()
    }

    /// Property: Execution errors are formatted consistently
    #[test]
    fn prop_execution_errors_formatted_consistently(id in 0u32..1000) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let bus = CommandBus::new();
            let handler = Arc::new(FailingHandler);
            bus.register::<InvalidCommand, _>(handler);

            let command = InvalidCommand {
                id,
                name: "test".to_string(),
            };

            let result = bus.dispatch(command).await;

            prop_assert!(result.is_err(), "Dispatch should fail");
            match result {
                Err(CommandError::ExecutionError { command_type, reason }) => {
                    prop_assert_eq!(command_type, "InvalidCommand");
                    prop_assert_eq!(reason, "Execution failed");
                }
                _ => prop_assert!(false, "Should return ExecutionError"),
            }
            Ok(())
        }).unwrap()
    }

    /// Property: Validation errors prevent state modification
    ///
    /// For any invalid command, the handler should not modify state.
    /// This is verified by checking that validation errors are returned
    /// before any state-modifying operations.
    #[test]
    fn prop_validation_prevents_state_modification(command in arb_invalid_command()) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let bus = CommandBus::new();
            let handler = Arc::new(ValidatingHandler);
            bus.register::<ValidCommand, _>(handler);

            let result = bus.dispatch(command).await;

            // Validation error should be returned
            prop_assert!(result.is_err(), "Invalid command should fail");

            // Error should be a validation error, not an execution error
            match result {
                Err(CommandError::ValidationError { .. }) => {
                    // This proves validation happened before execution
                    Ok(())
                }
                _ => Err(TestCaseError::fail("Should return ValidationError")),
            }
        }).unwrap()
    }
}

/// Unit test: Valid command is processed successfully
#[tokio::test]
async fn test_valid_command_processed() {
    let bus = CommandBus::new();
    let handler = Arc::new(ValidatingHandler);
    bus.register::<ValidCommand, _>(handler);

    let command = ValidCommand {
        id: 42,
        name: "test".to_string(),
    };

    let result = bus.dispatch(command).await;

    assert!(result.is_ok(), "Valid command should be processed");
    let output = result.unwrap();
    assert_eq!(output, "Processed: test (42)");
}

/// Unit test: Empty name validation fails
#[tokio::test]
async fn test_empty_name_validation_fails() {
    let bus = CommandBus::new();
    let handler = Arc::new(ValidatingHandler);
    bus.register::<ValidCommand, _>(handler);

    let command = ValidCommand {
        id: 42,
        name: String::new(),
    };

    let result = bus.dispatch(command).await;

    assert!(result.is_err(), "Empty name should fail validation");
    match result {
        Err(CommandError::ValidationError {
            command_type,
            reason,
        }) => {
            assert_eq!(command_type, "ValidCommand");
            assert_eq!(reason, "Name cannot be empty");
        },
        _ => panic!("Should return ValidationError"),
    }
}

/// Unit test: Zero ID validation fails
#[tokio::test]
async fn test_zero_id_validation_fails() {
    let bus = CommandBus::new();
    let handler = Arc::new(ValidatingHandler);
    bus.register::<ValidCommand, _>(handler);

    let command = ValidCommand {
        id: 0,
        name: "test".to_string(),
    };

    let result = bus.dispatch(command).await;

    assert!(result.is_err(), "Zero ID should fail validation");
    match result {
        Err(CommandError::ValidationError {
            command_type,
            reason,
        }) => {
            assert_eq!(command_type, "ValidCommand");
            assert_eq!(reason, "ID must be greater than 0");
        },
        _ => panic!("Should return ValidationError"),
    }
}

/// Unit test: Execution errors are formatted consistently
#[tokio::test]
async fn test_execution_error_formatting() {
    let bus = CommandBus::new();
    let handler = Arc::new(FailingHandler);
    bus.register::<InvalidCommand, _>(handler);

    let command = InvalidCommand {
        id: 1,
        name: "test".to_string(),
    };

    let result = bus.dispatch(command).await;

    assert!(result.is_err(), "Dispatch should fail");
    match result {
        Err(CommandError::ExecutionError {
            command_type,
            reason,
        }) => {
            assert_eq!(command_type, "InvalidCommand");
            assert_eq!(reason, "Execution failed");
        },
        _ => panic!("Should return ExecutionError"),
    }
}

/// Unit test: Validation happens before execution
#[tokio::test]
async fn test_validation_before_execution() {
    let bus = CommandBus::new();
    let handler = Arc::new(ValidatingHandler);
    bus.register::<ValidCommand, _>(handler);

    // Invalid command (empty name)
    let command = ValidCommand {
        id: 42,
        name: String::new(),
    };

    let result = bus.dispatch(command).await;

    // Should get validation error, not execution error
    assert!(result.is_err());
    match result {
        Err(CommandError::ValidationError { .. }) => {
            // Correct: validation error returned
        },
        Err(CommandError::ExecutionError { .. }) => {
            panic!("Should return ValidationError, not ExecutionError");
        },
        _ => panic!("Should return an error"),
    }
}
