#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_integration_creation() {
        let integration = CliIntegration::new();
        assert!(integration.registry.count() > 0);
    }

    #[test]
    fn test_registry_has_project_commands() {
        let integration = CliIntegration::new();
        assert!(integration.registry.get("project create").is_some());
        assert!(integration.registry.get("project list").is_some());
        assert!(integration.registry.get("project info").is_some());
        assert!(integration.registry.get("project archive").is_some());
    }

    #[test]
    fn test_registry_has_entity_commands() {
        let integration = CliIntegration::new();
        assert!(integration.registry.get("entity add").is_some());
        assert!(integration.registry.get("entity list").is_some());
        assert!(integration.registry.get("entity info").is_some());
    }

    #[test]
    fn test_registry_has_generate_commands() {
        let integration = CliIntegration::new();
        assert!(integration.registry.get("generate code").is_some());
        assert!(integration.registry.get("generate spec").is_some());
        assert!(integration.registry.get("generate cicd").is_some());
    }

    #[test]
    fn test_registry_has_workspace_commands() {
        let integration = CliIntegration::new();
        assert!(integration.registry.get("workspace init").is_some());
        assert!(integration.registry.get("workspace info").is_some());
        assert!(integration.registry.get("workspace validate").is_some());
    }

    #[test]
    fn test_registry_has_dev_commands() {
        let integration = CliIntegration::new();
        assert!(integration.registry.get("dev test").is_some());
        assert!(integration.registry.get("dev lint").is_some());
    }

    #[test]
    fn test_display_help_general() {
        let integration = CliIntegration::new();
        // Just verify it doesn't panic
        let result = integration.display_help(None);
        assert!(result.is_ok());
    }

    #[test]
    fn test_display_help_specific_command() {
        let integration = CliIntegration::new();
        let result = integration.display_help(Some("project create"));
        assert!(result.is_ok());
    }

    #[test]
    fn test_display_help_unknown_command() {
        let integration = CliIntegration::new();
        let result = integration.display_help(Some("unknown"));
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_command_all_provided() {
        let integration = CliIntegration::new();
        let result = integration.validate_command("project create", &["name", "architecture"]);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_option_value_string() {
        let integration = CliIntegration::new();
        let result = integration.validate_option_value("project create", "name", "my-api");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_option_value_choice_valid() {
        let integration = CliIntegration::new();
        let result = integration.validate_option_value("project create", "architecture", "microservices");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_option_value_choice_invalid() {
        let integration = CliIntegration::new();
        let result = integration.validate_option_value("project create", "architecture", "invalid");
        assert!(result.is_err());
    }

    #[test]
    fn test_generate_completion_script_bash() {
        let integration = CliIntegration::new();
        let script = integration.generate_completion_script(Shell::Bash);
        assert!(script.contains("#!/bin/bash"));
        assert!(script.contains("project create"));
    }

    #[test]
    fn test_generate_completion_script_zsh() {
        let integration = CliIntegration::new();
        let script = integration.generate_completion_script(Shell::Zsh);
        assert!(script.contains("#compdef wst"));
        assert!(script.contains("project create"));
    }

    #[test]
    fn test_generate_completion_script_fish() {
        let integration = CliIntegration::new();
        let script = integration.generate_completion_script(Shell::Fish);
        assert!(script.contains("complete -c wst"));
        assert!(script.contains("project create"));
    }

    #[test]
    fn test_get_completion_instructions_bash() {
        let integration = CliIntegration::new();
        let instructions = integration.get_completion_instructions(Shell::Bash);
        assert!(instructions.contains("Bash Completion Installation"));
    }

    #[test]
    fn test_get_completion_instructions_zsh() {
        let integration = CliIntegration::new();
        let instructions = integration.get_completion_instructions(Shell::Zsh);
        assert!(instructions.contains("Zsh Completion Installation"));
    }

    #[test]
    fn test_get_completion_instructions_fish() {
        let integration = CliIntegration::new();
        let instructions = integration.get_completion_instructions(Shell::Fish);
        assert!(instructions.contains("Fish Completion Installation"));
    }
}

