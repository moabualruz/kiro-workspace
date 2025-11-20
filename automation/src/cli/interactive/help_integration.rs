//! Interactive Help Integration
//!
//! Integrates interactive mode documentation into the CLI help system.
//! Provides help for interactive commands and usage examples.

use super::command_wrapper::InteractiveCommand;
use super::workflow_registry::WorkflowRegistry;

/// Interactive help formatter
pub struct InteractiveHelpFormatter;

impl InteractiveHelpFormatter {
    /// Format help for an interactive command
    pub fn format_command_help(command: &InteractiveCommand) -> String {
        let mut help = String::new();

        help.push_str(&format!("COMMAND: {}\n", command.name));
        help.push_str(&format!("DESCRIPTION: {}\n\n", command.description));

        // Interactive mode section
        help.push_str("INTERACTIVE MODE:\n");
        help.push_str("  This command supports interactive mode, which guides you through\n");
        help.push_str("  the process step-by-step with prompts for each required input.\n\n");

        // Input prompts section
        if !command.input_prompts.is_empty() {
            help.push_str("INPUT PROMPTS:\n");
            for prompt in &command.input_prompts {
                let optional = if prompt.is_optional { " (optional)" } else { "" };
                help.push_str(&format!("  - {}{}\n", prompt.field_name, optional));
                help.push_str(&format!("    Description: {}\n", prompt.description));
                help.push_str(&format!("    Format: {}\n", prompt.format));
                if let Some(ref default) = prompt.default_value {
                    help.push_str(&format!("    Default: {}\n", default));
                }
                help.push('\n');
            }
        }

        // Workflow steps section
        if !command.steps.is_empty() {
            help.push_str("WORKFLOW STEPS:\n");
            for (i, step) in command.steps.iter().enumerate() {
                help.push_str(&format!("  {}. {}\n", i + 1, step.name));
                help.push_str(&format!("     {}\n", step.description));
            }
            help.push('\n');
        }

        // Usage examples
        help.push_str("USAGE EXAMPLES:\n\n");
        help.push_str("  Interactive mode (recommended):\n");
        help.push_str(&format!("    $ wst {} --interactive\n", command.name));
        help.push_str("    This will prompt you for each required input.\n\n");

        help.push_str("  Non-interactive mode:\n");
        help.push_str(&format!("    $ wst {} --name value --other-param value\n", command.name));
        help.push_str("    Provide all parameters as command-line arguments.\n\n");

        help
    }

    /// Format help for all interactive commands
    pub fn format_all_commands_help(registry: &WorkflowRegistry) -> String {
        let mut help = String::new();

        help.push_str("INTERACTIVE WORKFLOWS\n");
        help.push_str("====================\n\n");
        help.push_str("The following commands support interactive mode:\n\n");

        for cmd in registry.list_all() {
            help.push_str(&format!("  {}\n", cmd.name));
            help.push_str(&format!("    {}\n\n", cmd.description));
        }

        help.push_str("To use interactive mode, add the --interactive flag:\n");
        help.push_str("  $ wst <command> --interactive\n\n");

        help
    }

    /// Format help for a specific workflow
    pub fn format_workflow_help(command: &InteractiveCommand) -> String {
        let mut help = String::new();

        help.push_str(&format!("WORKFLOW: {}\n", command.name));
        help.push_str(&format!("DESCRIPTION: {}\n\n", command.description));

        // Input section
        help.push_str("INPUTS:\n");
        if command.input_prompts.is_empty() {
            help.push_str("  No inputs required.\n\n");
        } else {
            for prompt in &command.input_prompts {
                let optional = if prompt.is_optional { " (optional)" } else { " (required)" };
                help.push_str(&format!("  - {}{}\n", prompt.field_name, optional));
                help.push_str(&format!("    {}\n", prompt.description));
            }
            help.push('\n');
        }

        // Steps section
        help.push_str("STEPS:\n");
        if command.steps.is_empty() {
            help.push_str("  No steps defined.\n\n");
        } else {
            for (i, step) in command.steps.iter().enumerate() {
                help.push_str(&format!("  {}. {}\n", i + 1, step.name));
                help.push_str(&format!("     {}\n", step.description));
            }
            help.push('\n');
        }

        help
    }

    /// Generate quick reference for interactive mode
    pub fn format_quick_reference() -> String {
        let mut help = String::new();

        help.push_str("INTERACTIVE MODE QUICK REFERENCE\n");
        help.push_str("================================\n\n");

        help.push_str("What is Interactive Mode?\n");
        help.push_str("  Interactive mode guides you through a workflow step-by-step,\n");
        help.push_str("  prompting you for each required input and validating your responses.\n\n");

        help.push_str("How to Use:\n");
        help.push_str("  1. Run a command with the --interactive flag\n");
        help.push_str("  2. Follow the prompts and provide the requested information\n");
        help.push_str("  3. The system will validate your input and show any errors\n");
        help.push_str("  4. After all inputs are collected, the workflow executes\n");
        help.push_str("  5. A summary is displayed showing what was done\n\n");

        help.push_str("Example:\n");
        help.push_str("  $ wst project create --interactive\n");
        help.push_str("  ? Project name: my-project\n");
        help.push_str("  ? Architecture: modular-monolith\n");
        help.push_str("  ? Technology: typescript\n");
        help.push_str("  [Progress feedback...]\n");
        help.push_str("  [Summary of completed steps...]\n\n");

        help.push_str("Benefits:\n");
        help.push_str("  - No need to remember all command-line flags\n");
        help.push_str("  - Input validation with helpful error messages\n");
        help.push_str("  - Real-time progress feedback\n");
        help.push_str("  - Comprehensive summary of actions taken\n");
        help.push_str("  - Better user experience for complex workflows\n\n");

        help
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::interactive::models::{Constraints, InputType, ValidationRules};

    #[test]
    fn test_format_command_help() {
        let cmd = InteractiveCommand::new(
            "test-command".to_string(),
            "A test command".to_string(),
        );

        let help = InteractiveHelpFormatter::format_command_help(&cmd);
        assert!(help.contains("COMMAND: test-command"));
        assert!(help.contains("DESCRIPTION: A test command"));
        assert!(help.contains("INTERACTIVE MODE:"));
        assert!(help.contains("USAGE EXAMPLES:"));
    }

    #[test]
    fn test_format_command_help_with_prompts() {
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

        let help = InteractiveHelpFormatter::format_command_help(&cmd);
        assert!(help.contains("INPUT PROMPTS:"));
        assert!(help.contains("name"));
        assert!(help.contains("Enter your name"));
    }

    #[test]
    fn test_format_quick_reference() {
        let help = InteractiveHelpFormatter::format_quick_reference();
        assert!(help.contains("INTERACTIVE MODE QUICK REFERENCE"));
        assert!(help.contains("What is Interactive Mode?"));
        assert!(help.contains("How to Use:"));
        assert!(help.contains("Benefits:"));
    }

    #[test]
    fn test_format_workflow_help() {
        let cmd = InteractiveCommand::new(
            "workflow".to_string(),
            "A workflow".to_string(),
        );

        let help = InteractiveHelpFormatter::format_workflow_help(&cmd);
        assert!(help.contains("WORKFLOW: workflow"));
        assert!(help.contains("INPUTS:"));
        assert!(help.contains("STEPS:"));
    }
}

// Re-export InputPrompt for use in tests
use super::models::InputPrompt;
