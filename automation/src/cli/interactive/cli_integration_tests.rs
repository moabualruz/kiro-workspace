//! Integration Tests for Interactive Workflows with CLI
//!
//! Tests the integration of interactive workflows with the CLI command system.
//! Verifies command invocation, workflow execution, and help display.

#[cfg(test)]
mod tests {
    use crate::cli::interactive::{
        InteractiveCommand, InteractiveCommandWrapper, WorkflowRegistry, InteractiveHelpFormatter,
    };
    use crate::cli::interactive::models::{Constraints, InputType, ValidationRules, InputPrompt};
    use crate::cli::interactive::orchestrator::WorkflowStep;

    /// Test interactive command invocation
    #[test]
    fn test_interactive_command_invocation() {
        let mut wrapper = InteractiveCommandWrapper::new();

        // Create a test command
        let cmd = InteractiveCommand::new(
            "test-command".to_string(),
            "A test command".to_string(),
        );

        wrapper.register_command(cmd);

        // Verify command is registered
        assert!(wrapper.supports_interactive("test-command"));
        assert!(wrapper.get_command("test-command").is_some());
    }

    /// Test workflow execution through CLI
    #[test]
    fn test_workflow_execution_through_cli() {
        let mut wrapper = InteractiveCommandWrapper::new();

        // Create a test command with steps
        let mut cmd = InteractiveCommand::new(
            "test-workflow".to_string(),
            "Test workflow".to_string(),
        );

        cmd = cmd.add_step(WorkflowStep {
            name: "Step 1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: None,
        });

        cmd = cmd.add_step(WorkflowStep {
            name: "Step 2".to_string(),
            description: "Second step".to_string(),
            action: "action2".to_string(),
            timeout: None,
        });

        wrapper.register_command(cmd);

        // Verify workflow has steps
        let workflow = wrapper.get_command("test-workflow").unwrap();
        assert_eq!(workflow.steps.len(), 2);
        assert_eq!(workflow.steps[0].name, "Step 1");
        assert_eq!(workflow.steps[1].name, "Step 2");
    }

    /// Test help display for interactive commands
    #[test]
    fn test_help_display_for_interactive_commands() {
        let cmd = InteractiveCommand::new(
            "help-test".to_string(),
            "Test command for help".to_string(),
        );

        let help = InteractiveHelpFormatter::format_command_help(&cmd);

        // Verify help contains expected sections
        assert!(help.contains("COMMAND: help-test"));
        assert!(help.contains("DESCRIPTION: Test command for help"));
        assert!(help.contains("INTERACTIVE MODE:"));
        assert!(help.contains("USAGE EXAMPLES:"));
    }

    /// Test workflow registry initialization
    #[test]
    fn test_workflow_registry_initialization() {
        let mut registry = WorkflowRegistry::new();
        registry.initialize_defaults();

        // Verify default workflows are registered
        assert!(registry.exists("project-create"));
        assert!(registry.exists("entity-create"));
        assert!(registry.exists("generate-code"));
        assert!(registry.exists("spec-create"));

        // Verify we can retrieve them
        assert!(registry.get("project-create").is_some());
        assert!(registry.get("entity-create").is_some());
        assert!(registry.get("generate-code").is_some());
        assert!(registry.get("spec-create").is_some());
    }

    /// Test command with input prompts
    #[test]
    fn test_command_with_input_prompts() {
        let prompt = InputPrompt {
            field_name: "project_name".to_string(),
            description: "Enter project name".to_string(),
            format: "text".to_string(),
            is_optional: false,
            default_value: None,
            validation_rules: ValidationRules {
                input_type: InputType::Text,
                constraints: Constraints {
                    min_length: Some(3),
                    max_length: Some(50),
                    pattern: None,
                    allowed_values: None,
                },
                format_description: None,
            },
            help_text: None,
        };

        let cmd = InteractiveCommand::new(
            "create-project".to_string(),
            "Create a new project".to_string(),
        )
        .add_input_prompt(prompt);

        // Verify prompts are stored
        assert_eq!(cmd.input_prompts.len(), 1);
        assert_eq!(cmd.input_prompts[0].field_name, "project_name");
        assert!(!cmd.input_prompts[0].is_optional);
    }

    /// Test command with optional inputs
    #[test]
    fn test_command_with_optional_inputs() {
        let optional_prompt = InputPrompt {
            field_name: "description".to_string(),
            description: "Enter description".to_string(),
            format: "text".to_string(),
            is_optional: true,
            default_value: Some("Default description".to_string()),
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
        .add_input_prompt(optional_prompt);

        // Verify optional field
        assert!(cmd.input_prompts[0].is_optional);
        assert_eq!(
            cmd.input_prompts[0].default_value,
            Some("Default description".to_string())
        );
    }

    /// Test command with choice inputs
    #[test]
    fn test_command_with_choice_inputs() {
        let choice_prompt = InputPrompt {
            field_name: "architecture".to_string(),
            description: "Select architecture".to_string(),
            format: "choice".to_string(),
            is_optional: false,
            default_value: None,
            validation_rules: ValidationRules {
                input_type: InputType::Choice(vec![
                    "monolith".to_string(),
                    "microservices".to_string(),
                    "serverless".to_string(),
                ]),
                constraints: Constraints::default(),
                format_description: None,
            },
            help_text: None,
        };

        let cmd = InteractiveCommand::new(
            "test".to_string(),
            "Test".to_string(),
        )
        .add_input_prompt(choice_prompt);

        // Verify choice input
        match &cmd.input_prompts[0].validation_rules.input_type {
            InputType::Choice(choices) => {
                assert_eq!(choices.len(), 3);
                assert!(choices.contains(&"monolith".to_string()));
                assert!(choices.contains(&"microservices".to_string()));
                assert!(choices.contains(&"serverless".to_string()));
            }
            _ => panic!("Expected Choice input type"),
        }
    }

    /// Test workflow to definition conversion
    #[test]
    fn test_workflow_to_definition_conversion() {
        let mut cmd = InteractiveCommand::new(
            "test-workflow".to_string(),
            "Test workflow".to_string(),
        );

        cmd = cmd.add_step(WorkflowStep {
            name: "Step 1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: None,
        });

        let def = cmd.to_workflow_definition();

        // Verify conversion
        assert_eq!(def.id, "test-workflow");
        assert_eq!(def.name, "test-workflow");
        assert_eq!(def.description, "Test workflow");
        assert_eq!(def.steps.len(), 1);
    }

    /// Test help formatter with multiple commands
    #[test]
    fn test_help_formatter_with_multiple_commands() {
        let mut registry = WorkflowRegistry::new();
        registry.initialize_defaults();

        let help = InteractiveHelpFormatter::format_all_commands_help(&registry);

        // Verify help contains all commands
        assert!(help.contains("INTERACTIVE WORKFLOWS"));
        assert!(help.contains("project-create"));
        assert!(help.contains("entity-create"));
        assert!(help.contains("generate-code"));
        assert!(help.contains("spec-create"));
    }

    /// Test quick reference help
    #[test]
    fn test_quick_reference_help() {
        let help = InteractiveHelpFormatter::format_quick_reference();

        // Verify quick reference contains expected sections
        assert!(help.contains("INTERACTIVE MODE QUICK REFERENCE"));
        assert!(help.contains("What is Interactive Mode?"));
        assert!(help.contains("How to Use:"));
        assert!(help.contains("Example:"));
        assert!(help.contains("Benefits:"));
    }

    /// Test workflow help formatting
    #[test]
    fn test_workflow_help_formatting() {
        let mut cmd = InteractiveCommand::new(
            "workflow".to_string(),
            "A workflow".to_string(),
        );

        cmd = cmd.add_step(WorkflowStep {
            name: "Step 1".to_string(),
            description: "First step".to_string(),
            action: "action1".to_string(),
            timeout: None,
        });

        let help = InteractiveHelpFormatter::format_workflow_help(&cmd);

        // Verify workflow help
        assert!(help.contains("WORKFLOW: workflow"));
        assert!(help.contains("INPUTS:"));
        assert!(help.contains("STEPS:"));
        assert!(help.contains("Step 1"));
    }

    /// Test command registration and retrieval
    #[test]
    fn test_command_registration_and_retrieval() {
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

        // Verify both commands are registered
        assert!(wrapper.supports_interactive("command1"));
        assert!(wrapper.supports_interactive("command2"));

        // Verify retrieval
        assert_eq!(
            wrapper.get_command("command1").unwrap().name,
            "command1"
        );
        assert_eq!(
            wrapper.get_command("command2").unwrap().name,
            "command2"
        );

        // Verify list
        let commands = wrapper.list_commands();
        assert_eq!(commands.len(), 2);
    }

    /// Test non-existent command handling
    #[test]
    fn test_nonexistent_command_handling() {
        let wrapper = InteractiveCommandWrapper::new();

        // Verify non-existent command is not supported
        assert!(!wrapper.supports_interactive("nonexistent"));
        assert!(wrapper.get_command("nonexistent").is_none());
    }

    /// Test command with multiple steps
    #[test]
    fn test_command_with_multiple_steps() {
        let mut cmd = InteractiveCommand::new(
            "multi-step".to_string(),
            "Multi-step workflow".to_string(),
        );

        for i in 1..=5 {
            cmd = cmd.add_step(WorkflowStep {
                name: format!("Step {}", i),
                description: format!("Step {} description", i),
                action: format!("action{}", i),
                timeout: None,
            });
        }

        // Verify all steps are added
        assert_eq!(cmd.steps.len(), 5);
        for i in 0..5 {
            assert_eq!(cmd.steps[i].name, format!("Step {}", i + 1));
        }
    }

    /// Test command with mixed input types
    #[test]
    fn test_command_with_mixed_input_types() {
        let mut cmd = InteractiveCommand::new(
            "mixed-inputs".to_string(),
            "Command with mixed inputs".to_string(),
        );

        // Add text input
        cmd = cmd.add_input_prompt(InputPrompt {
            field_name: "name".to_string(),
            description: "Enter name".to_string(),
            format: "text".to_string(),
            is_optional: false,
            default_value: None,
            validation_rules: ValidationRules {
                input_type: InputType::Text,
                constraints: Constraints::default(),
                format_description: None,
            },
            help_text: None,
        });

        // Add choice input
        cmd = cmd.add_input_prompt(InputPrompt {
            field_name: "type".to_string(),
            description: "Select type".to_string(),
            format: "choice".to_string(),
            is_optional: false,
            default_value: None,
            validation_rules: ValidationRules {
                input_type: InputType::Choice(vec!["A".to_string(), "B".to_string()]),
                constraints: Constraints::default(),
                format_description: None,
            },
            help_text: None,
        });

        // Verify both inputs are present
        assert_eq!(cmd.input_prompts.len(), 2);
        assert_eq!(cmd.input_prompts[0].field_name, "name");
        assert_eq!(cmd.input_prompts[1].field_name, "type");
    }
}
