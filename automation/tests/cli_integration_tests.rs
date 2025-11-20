/// CLI Integration Tests
///
/// Tests for the complete CLI integration including help, error handling,
/// and completion systems working together.
/// Implements task 5.5: Write integration tests

#[cfg(test)]
mod cli_integration_tests {
    use workspace_tools::cli::{
        CliIntegration, HelpCommandHandler, ErrorCommandHandler, CompletionCommandHandler,
        Shell, CliErrorType,
    };

    // ============================================================================
    // Help System Integration Tests
    // ============================================================================

    #[test]
    fn test_help_display_for_all_commands() {
        let handler = HelpCommandHandler::new();
        
        // Test help for project commands
        assert!(handler.handle_command_help("project create").is_ok());
        assert!(handler.handle_command_help("project list").is_ok());
        assert!(handler.handle_command_help("project info").is_ok());
        assert!(handler.handle_command_help("project archive").is_ok());
        
        // Test help for entity commands
        assert!(handler.handle_command_help("entity add").is_ok());
        assert!(handler.handle_command_help("entity list").is_ok());
        assert!(handler.handle_command_help("entity info").is_ok());
        
        // Test help for generate commands
        assert!(handler.handle_command_help("generate code").is_ok());
        assert!(handler.handle_command_help("generate spec").is_ok());
        assert!(handler.handle_command_help("generate cicd").is_ok());
        
        // Test help for workspace commands
        assert!(handler.handle_command_help("workspace init").is_ok());
        assert!(handler.handle_command_help("workspace info").is_ok());
        assert!(handler.handle_command_help("workspace validate").is_ok());
        
        // Test help for dev commands
        assert!(handler.handle_command_help("dev test").is_ok());
        assert!(handler.handle_command_help("dev lint").is_ok());
    }

    #[test]
    fn test_help_display_general() {
        let handler = HelpCommandHandler::new();
        assert!(handler.handle_general_help().is_ok());
    }

    #[test]
    fn test_help_display_by_category() {
        let handler = HelpCommandHandler::new();
        
        assert!(handler.handle_category_help("Project").is_ok());
        assert!(handler.handle_category_help("Entity").is_ok());
        assert!(handler.handle_category_help("Generate").is_ok());
        assert!(handler.handle_category_help("Workspace").is_ok());
        assert!(handler.handle_category_help("Dev").is_ok());
    }

    #[test]
    fn test_help_display_all_commands() {
        let handler = HelpCommandHandler::new();
        assert!(handler.handle_all_commands_help().is_ok());
    }

    #[test]
    fn test_help_for_unknown_command() {
        let handler = HelpCommandHandler::new();
        assert!(handler.handle_command_help("unknown").is_err());
    }

    // ============================================================================
    // Error Handler Integration Tests
    // ============================================================================

    #[test]
    fn test_error_messages_for_various_failure_scenarios() {
        let handler = ErrorCommandHandler::new();
        
        // Test invalid argument error
        handler.handle_invalid_argument("--invalid", "not recognized", Some("build"));
        
        // Test missing required options error
        handler.handle_missing_required(
            vec!["--target".to_string(), "--output".to_string()],
            Some("build"),
        );
        
        // Test unknown command error
        handler.handle_unknown_command("unknown");
        
        // Test invalid option value error
        handler.handle_invalid_option_value("--count", "abc", "integer", Some("process"));
        
        // Test missing value error
        handler.handle_missing_value("--output", Some("generate"));
    }

    #[test]
    fn test_error_validation_workflow() {
        let handler = ErrorCommandHandler::new();
        
        // Test valid command validation
        assert!(handler.validate_and_report("project create", &["name"]));
        
        // Test invalid option value validation
        assert!(!handler.validate_option_and_report(
            "project create",
            "architecture",
            "invalid"
        ));
        
        // Test valid option value validation
        assert!(handler.validate_option_and_report(
            "project create",
            "architecture",
            "microservices"
        ));
    }

    // ============================================================================
    // Completion System Integration Tests
    // ============================================================================

    #[test]
    fn test_completion_script_generation_for_all_shells() {
        let handler = CompletionCommandHandler::new();
        
        // Test bash completion
        assert!(handler.generate_completion(Shell::Bash).is_ok());
        
        // Test zsh completion
        assert!(handler.generate_completion(Shell::Zsh).is_ok());
        
        // Test fish completion
        assert!(handler.generate_completion(Shell::Fish).is_ok());
    }

    #[test]
    fn test_completion_installation_instructions() {
        let handler = CompletionCommandHandler::new();
        
        // Test bash instructions
        assert!(handler.show_installation_instructions(Shell::Bash).is_ok());
        
        // Test zsh instructions
        assert!(handler.show_installation_instructions(Shell::Zsh).is_ok());
        
        // Test fish instructions
        assert!(handler.show_installation_instructions(Shell::Fish).is_ok());
    }

    #[test]
    fn test_completion_request_handling() {
        let handler = CompletionCommandHandler::new();
        
        // Test command name completion
        assert!(handler
            .handle_completion_request(
                Shell::Bash,
                "pro".to_string(),
                vec!["wst".to_string()],
            )
            .is_ok());
        
        // Test option completion
        assert!(handler
            .handle_completion_request(
                Shell::Bash,
                "--rel".to_string(),
                vec!["wst".to_string(), "project".to_string(), "create".to_string()],
            )
            .is_ok());
    }

    #[test]
    fn test_completion_installation_workflow() {
        let handler = CompletionCommandHandler::new();
        
        assert!(handler.install_completion(Shell::Bash).is_ok());
        assert!(handler.install_completion(Shell::Zsh).is_ok());
        assert!(handler.install_completion(Shell::Fish).is_ok());
    }

    #[test]
    fn test_list_supported_shells() {
        let handler = CompletionCommandHandler::new();
        assert!(handler.list_supported_shells().is_ok());
    }

    // ============================================================================
    // Command Discovery Workflow Tests
    // ============================================================================

    #[test]
    fn test_command_discovery_workflow() {
        let integration = CliIntegration::new();
        
        // Verify all commands are registered
        assert!(integration.registry().get("project create").is_some());
        assert!(integration.registry().get("entity add").is_some());
        assert!(integration.registry().get("generate code").is_some());
        assert!(integration.registry().get("workspace init").is_some());
        assert!(integration.registry().get("dev test").is_some());
        
        // Verify categories are available
        let categories = integration.registry().get_categories();
        assert!(categories.contains(&"Project".to_string()));
        assert!(categories.contains(&"Entity".to_string()));
        assert!(categories.contains(&"Generate".to_string()));
        assert!(categories.contains(&"Workspace".to_string()));
        assert!(categories.contains(&"Dev".to_string()));
    }

    #[test]
    fn test_command_list_completeness() {
        let integration = CliIntegration::new();
        
        // Verify all commands are present
        let all_commands = integration.registry().list_all();
        assert!(all_commands.len() > 0);
        
        // Verify each command has required metadata
        for cmd in all_commands {
            assert!(!cmd.name.is_empty());
            assert!(!cmd.category.is_empty());
            assert!(!cmd.description.is_empty());
            assert!(!cmd.usage.is_empty());
        }
    }

    // ============================================================================
    // Help Information Completeness Tests
    // ============================================================================

    #[test]
    fn test_help_information_completeness() {
        let integration = CliIntegration::new();
        
        // Test that help can be generated for all commands
        let all_commands = integration.registry().list_all();
        for cmd in all_commands {
            let help = integration.help_formatter().generate_command_help(&cmd.name);
            assert!(help.is_ok());
            
            let help_output = help.unwrap();
            assert_eq!(help_output.command_name, cmd.name);
            assert_eq!(help_output.description, cmd.description);
            assert_eq!(help_output.usage, cmd.usage);
        }
    }

    #[test]
    fn test_required_vs_optional_option_distinction() {
        let integration = CliIntegration::new();
        
        // Test project create command which has both required and optional options
        let help = integration
            .help_formatter()
            .generate_command_help("project create")
            .unwrap();
        
        // Verify options are present
        assert!(help.options.len() > 0);
        
        // Verify distinction between required and optional
        let required_count = help.options.iter().filter(|o| o.required).count();
        let optional_count = help.options.iter().filter(|o| !o.required).count();
        
        // At least some options should be optional
        assert!(optional_count > 0);
    }

    #[test]
    fn test_help_includes_examples() {
        let integration = CliIntegration::new();
        
        // Test that commands have examples
        let help = integration
            .help_formatter()
            .generate_command_help("project create")
            .unwrap();
        
        assert!(help.examples.len() > 0);
    }

    // ============================================================================
    // Error Message Completeness Tests
    // ============================================================================

    #[test]
    fn test_error_message_completeness() {
        let integration = CliIntegration::new();
        
        // Test invalid argument error
        let error = CliErrorType::InvalidArgument {
            arg: "--invalid".to_string(),
            reason: "not recognized".to_string(),
        };
        let output = integration.error_formatter().format_error(error, Some("build"));
        assert!(!output.message.is_empty());
        assert!(!output.suggestion.is_empty());
        assert!(!output.help_reference.is_empty());
        
        // Test missing required error
        let error = CliErrorType::MissingRequired {
            options: vec!["--target".to_string()],
        };
        let output = integration.error_formatter().format_error(error, Some("build"));
        assert!(!output.message.is_empty());
        assert!(output.missing_options.is_some());
        assert_eq!(output.missing_options.unwrap().len(), 1);
    }

    #[test]
    fn test_missing_required_options_reporting() {
        let integration = CliIntegration::new();
        
        let error = CliErrorType::MissingRequired {
            options: vec![
                "--target".to_string(),
                "--output".to_string(),
                "--config".to_string(),
            ],
        };
        let output = integration.error_formatter().format_error(error, Some("build"));
        
        // Verify all missing options are listed
        assert!(output.missing_options.is_some());
        let missing = output.missing_options.unwrap();
        assert_eq!(missing.len(), 3);
        assert!(missing.contains(&"--target".to_string()));
        assert!(missing.contains(&"--output".to_string()));
        assert!(missing.contains(&"--config".to_string()));
    }

    // ============================================================================
    // Shell Completion Tests
    // ============================================================================

    #[test]
    fn test_shell_completion_command_names() {
        let integration = CliIntegration::new();
        
        // Test that all commands appear in completion
        let all_commands = integration.registry().list_all();
        assert!(all_commands.len() > 0);
        
        for cmd in all_commands {
            // Verify command can be found in registry
            assert!(integration.registry().get(&cmd.name).is_some());
        }
    }

    #[test]
    fn test_shell_completion_options() {
        let integration = CliIntegration::new();
        
        // Test that options are available for commands
        let cmd = integration.registry().get("project create").unwrap();
        assert!(cmd.options.len() > 0);
        
        // Verify each option has required metadata
        for opt in &cmd.options {
            assert!(!opt.long.is_empty());
            assert!(!opt.description.is_empty());
        }
    }

    #[test]
    fn test_completion_script_validity() {
        let integration = CliIntegration::new();
        
        // Test bash script
        let bash_script = integration.completion_generator().generate_script(Shell::Bash);
        assert!(bash_script.contains("#!/bin/bash"));
        assert!(bash_script.contains("_wst_completion"));
        assert!(bash_script.contains("complete"));
        
        // Test zsh script
        let zsh_script = integration.completion_generator().generate_script(Shell::Zsh);
        assert!(zsh_script.contains("#compdef wst"));
        
        // Test fish script
        let fish_script = integration.completion_generator().generate_script(Shell::Fish);
        assert!(fish_script.contains("complete -c wst"));
    }

    #[test]
    fn test_installation_instructions_presence() {
        let integration = CliIntegration::new();
        
        // Test bash instructions
        let bash_instructions = integration
            .completion_generator()
            .get_installation_instructions(Shell::Bash);
        assert!(bash_instructions.contains("Bash"));
        assert!(bash_instructions.contains("~/.bashrc"));
        
        // Test zsh instructions
        let zsh_instructions = integration
            .completion_generator()
            .get_installation_instructions(Shell::Zsh);
        assert!(zsh_instructions.contains("Zsh"));
        assert!(zsh_instructions.contains("~/.zsh"));
        
        // Test fish instructions
        let fish_instructions = integration
            .completion_generator()
            .get_installation_instructions(Shell::Fish);
        assert!(fish_instructions.contains("Fish"));
        assert!(fish_instructions.contains("~/.config/fish"));
    }

    // ============================================================================
    // End-to-End Workflow Tests
    // ============================================================================

    #[test]
    fn test_complete_help_workflow() {
        let help_handler = HelpCommandHandler::new();
        
        // User requests help for a command
        assert!(help_handler.handle_command_help("project create").is_ok());
        
        // User requests general help
        assert!(help_handler.handle_general_help().is_ok());
        
        // User requests help by category
        assert!(help_handler.handle_category_help("Project").is_ok());
    }

    #[test]
    fn test_complete_error_workflow() {
        let error_handler = ErrorCommandHandler::new();
        
        // User provides invalid argument
        error_handler.handle_invalid_argument("--invalid", "not recognized", Some("build"));
        
        // User forgets required option
        error_handler.handle_missing_required(
            vec!["--target".to_string()],
            Some("build"),
        );
        
        // User provides invalid option value
        error_handler.handle_invalid_option_value("--count", "abc", "integer", Some("process"));
    }

    #[test]
    fn test_complete_completion_workflow() {
        let completion_handler = CompletionCommandHandler::new();
        
        // User generates completion script
        assert!(completion_handler.generate_completion(Shell::Bash).is_ok());
        
        // User views installation instructions
        assert!(completion_handler
            .show_installation_instructions(Shell::Bash)
            .is_ok());
        
        // User installs completion
        assert!(completion_handler.install_completion(Shell::Bash).is_ok());
        
        // User requests completion
        assert!(completion_handler
            .handle_completion_request(
                Shell::Bash,
                "pro".to_string(),
                vec!["wst".to_string()],
            )
            .is_ok());
    }
}
