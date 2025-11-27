//! Code generation command handler implementations.

use async_trait::async_trait;
use crate::application::commands::{
    GenerateCodeCommand, ScaffoldProjectCommand, ValidateGeneratedCodeCommand,
};
use crate::application::handlers::CommandHandler;
use crate::application::event_bus::EventBus;
use crate::application::errors::CommandError;
use crate::application::validation::CommandValidator;
use std::sync::Arc;

/// Handler for GenerateCodeCommand.
pub struct GenerateCodeHandler {
    event_bus: Arc<EventBus>,
}

impl GenerateCodeHandler {
    /// Creates a new GenerateCodeHandler.
    pub fn new(event_bus: Arc<EventBus>) -> Self {
        Self { event_bus }
    }
}

#[async_trait]
impl CommandHandler<GenerateCodeCommand> for GenerateCodeHandler {
    async fn handle(&self, command: GenerateCodeCommand) -> Result<String, CommandError> {
        // Validate command
        command.validate()?;

        // Generate code (in real implementation, would use generation service)
        let output_path = command.output_path.to_string_lossy().to_string();

        // Publish domain events (in real implementation)
        // self.event_bus.publish(&CodeGeneratedEvent { ... })
        //     .map_err(|e| CommandError::ExecutionError {
        //         command_type: command.command_type().to_string(),
        //         reason: format!("Failed to publish event: {}", e),
        //     })?;

        Ok(output_path)
    }
}

/// Handler for ScaffoldProjectCommand.
pub struct ScaffoldProjectHandler {
    event_bus: Arc<EventBus>,
}

impl ScaffoldProjectHandler {
    /// Creates a new ScaffoldProjectHandler.
    pub fn new(event_bus: Arc<EventBus>) -> Self {
        Self { event_bus }
    }
}

#[async_trait]
impl CommandHandler<ScaffoldProjectCommand> for ScaffoldProjectHandler {
    async fn handle(&self, command: ScaffoldProjectCommand) -> Result<String, CommandError> {
        // Validate command
        command.validate()?;

        // Scaffold project (in real implementation, would use boilerplate service)
        let destination = command.destination.to_string_lossy().to_string();

        // Publish domain events (in real implementation)
        // self.event_bus.publish(&ProjectScaffoldedEvent { ... })
        //     .map_err(|e| CommandError::ExecutionError {
        //         command_type: command.command_type().to_string(),
        //         reason: format!("Failed to publish event: {}", e),
        //     })?;

        Ok(destination)
    }
}

/// Handler for ValidateGeneratedCodeCommand.
pub struct ValidateGeneratedCodeHandler;

impl ValidateGeneratedCodeHandler {
    /// Creates a new ValidateGeneratedCodeHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for ValidateGeneratedCodeHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl CommandHandler<ValidateGeneratedCodeCommand> for ValidateGeneratedCodeHandler {
    async fn handle(&self, command: ValidateGeneratedCodeCommand) -> Result<(), CommandError> {
        // Validate command
        command.validate()?;

        // Validate generated code (in real implementation, would use validation service)
        let _code_path = command.code_path;

        Ok(())
    }
}
