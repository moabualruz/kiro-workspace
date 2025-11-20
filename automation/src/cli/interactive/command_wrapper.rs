//! Interactive Command Wrapper
//!
//! Wraps existing CLI commands to provide interactive mode support.
//! Enables both interactive and non-interactive execution of commands.

use super::orchestrator::{InteractiveWorkflowDefinition, InteractiveWorkflowOrchestrator, WorkflowStep};
use super::models::InputPrompt;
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
            return Err(format!("Command '{}' does not support interactive mode", command_name).into());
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::interactive::models::{Constraints, InputType, ValidationRules};

    #[test]
    fn test_create_interactive_command() {
        let cmd = InteractiveCommand::new(
            "test-command".to_string(),
            "A test command".to_string(),
        );

        assert_eq!(cmd.name, "test-command");
        assert_eq!(cmd.description, "A test command");
        assert!(cmd.supports_interactive);
        assert!(cmd.input_prompts.is_empty());
        assert!(cmd.steps.is_empty());
    }

    #[test]
    fn test_register_command() {
        let mut wrapper = InteractiveCommandWrapper::new();
        let cmd = InteractiveCommand::new(
            "test-command".to_string(),
            "A test command".to_string(),
        );

        wrapper.register_command(cmd);

        assert!(wrapper.supports_interactive("test-command"));
        assert!(!wrapper.supports_interactive("unknown-command"));
    }

    #[test]
    fn test_list_commands() {
        let mut wrapper = InteractiveCommandWrapper::new();
        let cmd1 = InteractiveCommand::new(
            "command1".to_string(),
            "First command".to_string(),
        );
        let cmd2 = InteractiveCommand::new(
            "command2".to_string(),
            "Second command".to_string(),
        );

        wrapper.register_command(cmd1);
        wrapper.register_command(cmd2);

        let commands = wrapper.list_commands();
        assert_eq!(commands.len(), 2);
    }

    #[test]
    fn test_add_input_prompt() {
        let prompt = InputPrompt {
            field_name: "name".to_string(),
            description: "Enter your name".to_string(),
            format: "text".to_string(),
            is_optional: false,
            default_value: None,
            validation_rules: ValidationRules {
                input_type: InputType::Text,
                constraints: Constraints::default(),
                format_description: None,
            },
            help_text: None,
        };

        let cmd = InteractiveCommand::new(
            "test".to_string(),
            "Test".to_string(),
        )
        .add_input_prompt(prompt);

        assert_eq!(cmd.input_prompts.len(), 1);
    }

    #[test]
    fn test_add_workflow_step() {
        let step = WorkflowStep {
            name: "step1".to_string(),
            description: "First step".to_string(),
            action: "execute".to_string(),
            timeout: None,
        };

        let cmd = InteractiveCommand::new(
            "test".to_string(),
            "Test".to_string(),
        )
        .add_step(step);

        assert_eq!(cmd.steps.len(), 1);
    }
}
