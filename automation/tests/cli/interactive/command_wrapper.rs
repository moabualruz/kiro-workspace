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

