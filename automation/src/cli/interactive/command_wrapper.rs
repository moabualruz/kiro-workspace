//! Interactive Command Wrapper
//!
//! Wraps existing CLI commands to provide interactive mode support.
//! Enables both interactive and non-interactive execution of commands.

use super::models::InputPrompt;
use super::orchestrator::{
    InteractiveWorkflowDefinition, InteractiveWorkflowOrchestrator, WorkflowStep,
};
use std::collections::HashMap;

/// Represents a command that can be executed interactively
#[derive(Debug, Clone)]
pub struct InteractiveCommand {
    /// Command name
    pub name: String,
    /// Command description
    pub description: String,
    /// Whether this command supports interactive mode
    pub supports_interactive: bool,
    /// Input prompts for interactive mode
    pub input_prompts: Vec<InputPrompt>,
    /// Workflow steps for this command
    pub steps: Vec<WorkflowStep>,
}

impl InteractiveCommand {
    /// Create a new interactive command
    pub fn new(name: String, description: String) -> Self {
        InteractiveCommand {
            name,
            description,
            supports_interactive: true,
            input_prompts: Vec::new(),
            steps: Vec::new(),
        }
    }

    /// Add an input prompt
    pub fn add_input_prompt(mut self, prompt: InputPrompt) -> Self {
        self.input_prompts.push(prompt);
        self
    }

    /// Add a workflow step
    pub fn add_step(mut self, step: WorkflowStep) -> Self {
        self.steps.push(step);
        self
    }

    /// Convert to workflow definition
    pub fn to_workflow_definition(&self) -> InteractiveWorkflowDefinition {
        InteractiveWorkflowDefinition {
            id: self.name.clone(),
            name: self.name.clone(),
            description: self.description.clone(),
            input_prompts: self.input_prompts.clone(),
            steps: self.steps.clone(),
        }
    }
}

/// Wraps existing commands to support interactive mode
pub struct InteractiveCommandWrapper {
    /// Registered interactive commands
    commands: HashMap<String, InteractiveCommand>,
}

impl InteractiveCommandWrapper {
    /// Create a new command wrapper
    pub fn new() -> Self {
        InteractiveCommandWrapper {
            commands: HashMap::new(),
        }
    }

    /// Register an interactive command
    pub fn register_command(&mut self, command: InteractiveCommand) {
        self.commands.insert(command.name.clone(), command);
    }

    /// Check if a command supports interactive mode
    pub fn supports_interactive(&self, command_name: &str) -> bool {
        self.commands
            .get(command_name)
            .map(|cmd| cmd.supports_interactive)
            .unwrap_or(false)
    }

    /// Get a registered command
    pub fn get_command(&self, command_name: &str) -> Option<&InteractiveCommand> {
        self.commands.get(command_name)
    }

    /// Get all registered commands
    pub fn list_commands(&self) -> Vec<&InteractiveCommand> {
        self.commands.values().collect()
    }

    /// Execute a command in interactive mode
    pub async fn execute_interactive(
        &self,
        command_name: &str,
        step_executor: impl Fn(&WorkflowStep, &HashMap<String, String>) -> Result<String, String>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let command = self
            .get_command(command_name)
            .ok_or(format!("Command '{}' not found", command_name))?;

        if !command.supports_interactive {
            return Err(format!(
                "Command '{}' does not support interactive mode",
                command_name
            )
            .into());
        }

        // Create workflow definition from command
        let workflow_def = command.to_workflow_definition();

        // Create orchestrator
        let mut orchestrator = InteractiveWorkflowOrchestrator::new(workflow_def)?;

        // Collect inputs
        orchestrator.collect_inputs()?;

        // Execute workflow
        orchestrator.execute_workflow(step_executor)?;

        // Display summary
        orchestrator.display_summary()?;

        Ok(())
    }

    /// Execute a command in non-interactive mode
    pub async fn execute_non_interactive(
        &self,
        command_name: &str,
        args: HashMap<String, String>,
        step_executor: impl Fn(&WorkflowStep, &HashMap<String, String>) -> Result<String, String>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let command = self
            .get_command(command_name)
            .ok_or(format!("Command '{}' not found", command_name))?;

        // Create workflow definition from command
        let workflow_def = command.to_workflow_definition();

        // Create orchestrator
        let mut orchestrator = InteractiveWorkflowOrchestrator::new(workflow_def)?;

        // Use provided arguments instead of prompting
        for (key, value) in args {
            orchestrator.user_inputs_mut().insert(key, value);
        }

        // Execute workflow
        orchestrator.execute_workflow(step_executor)?;

        // Display summary
        orchestrator.display_summary()?;

        Ok(())
    }
}

impl Default for InteractiveCommandWrapper {
    fn default() -> Self {
        Self::new()
    }
}
