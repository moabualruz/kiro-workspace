//! Code generation command handler implementations.

use crate::application::commands::{
    GenerateCodeCommand, ScaffoldProjectCommand, ValidateGeneratedCodeCommand,
};
use crate::application::event_bus::EventBus;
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

    /// Handles the GenerateCodeCommand.
    pub fn handle(&self, command: GenerateCodeCommand) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Validate command
        if command.project_id.is_empty() {
            return Err("Project ID cannot be empty".into());
        }
        if command.template_name.is_empty() {
            return Err("Template name cannot be empty".into());
        }

        // Generate code (in real implementation, would use generation service)
        let output_path = command.output_path.to_string_lossy().to_string();

        // Publish domain events (in real implementation)
        // self.event_bus.publish(&CodeGeneratedEvent { ... })?;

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

    /// Handles the ScaffoldProjectCommand.
    pub fn handle(&self, command: ScaffoldProjectCommand) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Validate command
        if command.project_name.is_empty() {
            return Err("Project name cannot be empty".into());
        }
        if command.boilerplate_name.is_empty() {
            return Err("Boilerplate name cannot be empty".into());
        }

        // Scaffold project (in real implementation, would use boilerplate service)
        let destination = command.destination.to_string_lossy().to_string();

        // Publish domain events (in real implementation)
        // self.event_bus.publish(&ProjectScaffoldedEvent { ... })?;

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

    /// Handles the ValidateGeneratedCodeCommand.
    pub fn handle(&self, command: ValidateGeneratedCodeCommand) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
        // Validate command
        if command.project_id.is_empty() {
            return Err("Project ID cannot be empty".into());
        }

        // Validate generated code (in real implementation, would use validation service)
        let _code_path = command.code_path;

        Ok(true)
    }
}

impl Default for ValidateGeneratedCodeHandler {
    fn default() -> Self {
        Self::new()
    }
}
