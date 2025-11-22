#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::interactive::models::{Constraints, InputType, ValidationRules, InputPrompt};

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

