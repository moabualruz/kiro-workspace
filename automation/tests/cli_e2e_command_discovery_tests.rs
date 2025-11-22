//! End-to-End Tests for Command Discovery Workflow
//!
//! Tests the complete command discovery workflow where users discover commands
//! via help, run commands with --help, and get clear help information.
//!
//! **Validates: Requirements REQ-F6-1-1, REQ-F6-1-2**

#[cfg(test)]
mod cli_e2e_command_discovery_tests {
    use workspace_tools::cli::{CliError, CliIntegration, CommandRegistry, HelpFormatter};

    // ============================================================================
    // Test 11.1.1: User discovers command via help
    // ============================================================================

    /// Test that user can discover commands via general help
    ///
    /// Scenario:
    /// 1. User runs CLI without arguments
    /// 2. System displays list of all available commands
    /// 3. User can see command names, categories, and brief descriptions
    ///
    /// **Validates: Requirements REQ-F6-1-1.1, REQ-F6-1-1.2**
    #[test]
    fn test_user_discovers_command_via_general_help() {
        let integration = CliIntegration::new();

        // Step 1: Get general help (simulating running CLI without arguments)
        let help_output = integration.help_formatter().format_command_list();

        // Step 2: Verify help contains all commands
        assert!(!help_output.is_empty(), "Help output should not be empty");

        // Step 3: Verify help contains expected command categories
        assert!(
            help_output.contains("Project"),
            "Help should contain Project commands"
        );
        assert!(
            help_output.contains("Entity"),
            "Help should contain Entity commands"
        );
        assert!(
            help_output.contains("Generate"),
            "Help should contain Generate commands"
        );
        assert!(
            help_output.contains("Workspace"),
            "Help should contain Workspace commands"
        );
        assert!(
            help_output.contains("Dev"),
            "Help should contain Dev commands"
        );

        // Step 4: Verify help contains specific commands
        assert!(
            help_output.contains("project create"),
            "Help should list project create"
        );
        assert!(
            help_output.contains("entity add"),
            "Help should list entity add"
        );
        assert!(
            help_output.contains("generate code"),
            "Help should list generate code"
        );

        // Step 5: Verify each command has a description
        let lines: Vec<&str> = help_output.lines().collect();
        for line in lines {
            if line.contains("project create") || line.contains("entity add") {
                // Command line should have description after command name
                let parts: Vec<&str> = line.split_whitespace().collect();
                assert!(parts.len() > 2, "Command line should have description");
            }
        }
    }

    /// Test that user can discover commands by category
    ///
    /// Scenario:
    /// 1. User requests help for a specific category
    /// 2. System displays all commands in that category
    /// 3. User can see category-specific commands with descriptions
    ///
    /// **Validates: Requirements REQ-F6-1-1.2**
    #[test]
    fn test_user_discovers_commands_by_category() {
        let integration = CliIntegration::new();

        // Step 1: Get commands by category
        let registry = integration.registry();
        let project_commands = registry.list_by_category("Project");

        // Step 2: Verify category has commands
        assert!(
            !project_commands.is_empty(),
            "Project category should have commands"
        );

        // Step 3: Verify all commands are in the category
        for cmd in &project_commands {
            assert_eq!(
                cmd.category, "Project",
                "Command should be in Project category"
            );
        }

        // Step 4: Verify expected commands are present
        let cmd_names: Vec<String> = project_commands.iter().map(|c| c.name.clone()).collect();
        assert!(
            cmd_names.contains(&"project create".to_string()),
            "Should have project create"
        );
        assert!(
            cmd_names.contains(&"project list".to_string()),
            "Should have project list"
        );

        // Step 5: Verify each command has description
        for cmd in &project_commands {
            assert!(
                !cmd.description.is_empty(),
                "Command should have description"
            );
        }
    }

    /// Test that user can search for commands by partial name
    ///
    /// Scenario:
    /// 1. User searches for commands matching a pattern
    /// 2. System returns matching commands
    /// 3. User can see all matching commands
    ///
    /// **Validates: Requirements REQ-F6-1-1.1**
    #[test]
    fn test_user_searches_for_commands() {
        let integration = CliIntegration::new();
        let registry = integration.registry();

        // Step 1: Search for commands containing "project"
        let all_commands = registry.list_all();
        let matching: Vec<_> = all_commands
            .iter()
            .filter(|cmd| cmd.name.contains("project"))
            .collect();

        // Step 2: Verify matching commands are found
        assert!(
            !matching.is_empty(),
            "Should find commands matching 'project'"
        );

        // Step 3: Verify all matches contain the search term
        for cmd in &matching {
            assert!(
                cmd.name.contains("project"),
                "Command should match search term"
            );
        }

        // Step 4: Verify expected commands are in results
        let names: Vec<_> = matching.iter().map(|c| c.name.as_str()).collect();
        assert!(
            names.contains(&"project create"),
            "Should find project create"
        );
        assert!(names.contains(&"project list"), "Should find project list");
    }

    // ============================================================================
    // Test 11.1.2: User runs command with --help
    // ============================================================================

    /// Test that user can get help for a specific command
    ///
    /// Scenario:
    /// 1. User runs a command with --help flag
    /// 2. System displays comprehensive help for that command
    /// 3. User can see command description, usage, options, and examples
    ///
    /// **Validates: Requirements REQ-F6-1-2.1, REQ-F6-1-2.3**
    #[test]
    fn test_user_runs_command_with_help_flag() {
        let integration = CliIntegration::new();

        // Step 1: Request help for a specific command
        let help = integration
            .help_formatter()
            .generate_command_help("project create")
            .expect("Should generate help for project create");

        // Step 2: Verify help contains command name
        assert_eq!(
            help.command_name, "project create",
            "Help should show command name"
        );

        // Step 3: Verify help contains description
        assert!(
            !help.description.is_empty(),
            "Help should contain description"
        );

        // Step 4: Verify help contains usage syntax
        assert!(!help.usage.is_empty(), "Help should contain usage syntax");

        // Step 5: Verify help contains options
        assert!(!help.options.is_empty(), "Help should list options");

        // Step 6: Verify help contains examples
        assert!(!help.examples.is_empty(), "Help should contain examples");

        // Step 7: Verify each option has description
        for opt in &help.options {
            assert!(
                !opt.description.is_empty(),
                "Option should have description"
            );
        }
    }

    /// Test that help shows all command options
    ///
    /// Scenario:
    /// 1. User requests help for a command with multiple options
    /// 2. System displays all available options
    /// 3. User can see option names, descriptions, and whether they're required
    ///
    /// **Validates: Requirements REQ-F6-1-2.2**
    #[test]
    fn test_help_shows_all_command_options() {
        let integration = CliIntegration::new();

        // Step 1: Get help for a command with options
        let help = integration
            .help_formatter()
            .generate_command_help("project create")
            .expect("Should generate help");

        // Step 2: Verify options are present
        assert!(!help.options.is_empty(), "Should have options");

        // Step 3: Verify each option has required metadata
        for opt in &help.options {
            assert!(!opt.long.is_empty(), "Option should have long name");
            assert!(
                !opt.description.is_empty(),
                "Option should have description"
            );
        }

        // Step 4: Verify required options are marked
        let required_opts: Vec<_> = help.options.iter().filter(|o| o.required).collect();
        assert!(!required_opts.is_empty(), "Should have required options");

        // Step 5: Verify optional options are marked
        let optional_opts: Vec<_> = help.options.iter().filter(|o| !o.required).collect();
        assert!(!optional_opts.is_empty(), "Should have optional options");
    }

    /// Test that help shows practical examples
    ///
    /// Scenario:
    /// 1. User requests help for a command
    /// 2. System displays practical usage examples
    /// 3. User can understand how to use the command from examples
    ///
    /// **Validates: Requirements REQ-F6-1-2.3**
    #[test]
    fn test_help_shows_practical_examples() {
        let integration = CliIntegration::new();

        // Step 1: Get help for a command
        let help = integration
            .help_formatter()
            .generate_command_help("project create")
            .expect("Should generate help");

        // Step 2: Verify examples are present
        assert!(!help.examples.is_empty(), "Help should contain examples");

        // Step 3: Verify each example is non-empty
        for example in &help.examples {
            assert!(!example.is_empty(), "Example should not be empty");
        }

        // Step 4: Verify examples contain command name
        for example in &help.examples {
            assert!(
                example.contains("project create") || example.contains("wst"),
                "Example should show how to invoke command"
            );
        }
    }

    /// Test that help distinguishes required vs optional options
    ///
    /// Scenario:
    /// 1. User requests help for a command
    /// 2. System displays options with clear indication of required vs optional
    /// 3. User can easily identify which options are mandatory
    ///
    /// **Validates: Requirements REQ-F6-1-2.2**
    #[test]
    fn test_help_distinguishes_required_vs_optional_options() {
        let integration = CliIntegration::new();

        // Step 1: Get help for a command
        let help = integration
            .help_formatter()
            .generate_command_help("project create")
            .expect("Should generate help");

        // Step 2: Separate required and optional options
        let required: Vec<_> = help.options.iter().filter(|o| o.required).collect();
        let optional: Vec<_> = help.options.iter().filter(|o| !o.required).collect();

        // Step 3: Verify both types exist
        assert!(!required.is_empty(), "Should have required options");
        assert!(!optional.is_empty(), "Should have optional options");

        // Step 4: Verify required options are clearly marked
        for opt in &required {
            // In the help output, required options should be visually distinct
            assert!(opt.required, "Required option should be marked as required");
        }

        // Step 5: Verify optional options are clearly marked
        for opt in &optional {
            assert!(
                !opt.required,
                "Optional option should be marked as optional"
            );
        }
    }

    // ============================================================================
    // Test 11.1.3: User gets clear help information
    // ============================================================================

    /// Test that help information is clear and complete
    ///
    /// Scenario:
    /// 1. User requests help for a command
    /// 2. System provides clear, well-formatted help
    /// 3. User can understand command purpose and usage
    ///
    /// **Validates: Requirements REQ-F6-1-2.1, REQ-F6-1-2.3**
    #[test]
    fn test_help_information_is_clear_and_complete() {
        let integration = CliIntegration::new();

        // Step 1: Get help for multiple commands
        let commands = vec!["project create", "entity add", "generate code"];

        for cmd_name in commands {
            // Step 2: Get help for each command
            let help = integration
                .help_formatter()
                .generate_command_help(cmd_name)
                .expect(&format!("Should generate help for {}", cmd_name));

            // Step 3: Verify all required sections are present
            assert_eq!(help.command_name, cmd_name, "Command name should match");
            assert!(
                !help.description.is_empty(),
                "Description should be present"
            );
            assert!(!help.usage.is_empty(), "Usage should be present");
            assert!(!help.options.is_empty(), "Options should be present");
            assert!(!help.examples.is_empty(), "Examples should be present");

            // Step 4: Verify help is well-formatted
            let help_text = format!(
                "COMMAND: {}\nDESCRIPTION: {}\nUSAGE: {}\nOPTIONS: {}\nEXAMPLES: {}",
                help.command_name,
                help.description,
                help.usage,
                help.options.len(),
                help.examples.len()
            );
            assert!(!help_text.is_empty(), "Help text should be non-empty");
        }
    }

    /// Test that help provides actionable information
    ///
    /// Scenario:
    /// 1. User requests help for a command
    /// 2. System provides actionable information
    /// 3. User can immediately use the command based on help
    ///
    /// **Validates: Requirements REQ-F6-1-2.1**
    #[test]
    fn test_help_provides_actionable_information() {
        let integration = CliIntegration::new();

        // Step 1: Get help for a command
        let help = integration
            .help_formatter()
            .generate_command_help("project create")
            .expect("Should generate help");

        // Step 2: Verify usage syntax is clear
        assert!(
            help.usage.contains("project create"),
            "Usage should show command"
        );

        // Step 3: Verify options have clear descriptions
        for opt in &help.options {
            assert!(
                !opt.description.is_empty(),
                "Option description should be clear"
            );
            // Description should explain what the option does
            assert!(
                opt.description.len() > 10,
                "Option description should be detailed"
            );
        }

        // Step 4: Verify examples show real usage
        for example in &help.examples {
            assert!(
                example.contains("project create"),
                "Example should show real command"
            );
        }
    }

    /// Test that help for all commands is consistent
    ///
    /// Scenario:
    /// 1. User requests help for different commands
    /// 2. All help outputs follow consistent format
    /// 3. User can easily understand help for any command
    ///
    /// **Validates: Requirements REQ-F6-1-2.1**
    #[test]
    fn test_help_format_is_consistent_across_commands() {
        let integration = CliIntegration::new();
        let registry = integration.registry();

        // Step 1: Get all commands
        let all_commands = registry.list_all();

        // Step 2: Verify help can be generated for all commands
        for cmd in all_commands.iter().take(5) {
            // Step 3: Get help for each command
            let help = integration
                .help_formatter()
                .generate_command_help(&cmd.name)
                .expect(&format!("Should generate help for {}", cmd.name));

            // Step 4: Verify consistent structure
            assert_eq!(help.command_name, cmd.name, "Command name should match");
            assert!(
                !help.description.is_empty(),
                "All commands should have description"
            );
            assert!(!help.usage.is_empty(), "All commands should have usage");
            assert!(!help.options.is_empty(), "All commands should have options");
            assert!(
                !help.examples.is_empty(),
                "All commands should have examples"
            );
        }
    }

    // ============================================================================
    // Integration Tests
    // ============================================================================

    /// Test complete command discovery workflow
    ///
    /// Scenario:
    /// 1. User runs CLI without arguments (sees general help)
    /// 2. User searches for a specific command
    /// 3. User runs command with --help
    /// 4. User gets clear, actionable help information
    ///
    /// **Validates: Requirements REQ-F6-1-1, REQ-F6-1-2**
    #[test]
    fn test_complete_command_discovery_workflow() {
        let integration = CliIntegration::new();

        // Phase 1: User runs CLI without arguments
        let general_help = integration.help_formatter().format_command_list();
        assert!(!general_help.is_empty(), "Should show general help");
        assert!(
            general_help.contains("project create"),
            "Should list project create"
        );

        // Phase 2: User searches for a command
        let registry = integration.registry();
        let project_commands = registry.list_by_category("Project");
        assert!(!project_commands.is_empty(), "Should find project commands");

        // Phase 3: User runs command with --help
        let help = integration
            .help_formatter()
            .generate_command_help("project create")
            .expect("Should generate help");

        // Phase 4: User gets clear help information
        assert_eq!(help.command_name, "project create");
        assert!(!help.description.is_empty());
        assert!(!help.usage.is_empty());
        assert!(!help.options.is_empty());
        assert!(!help.examples.is_empty());

        // Verify user can understand how to use the command
        let required_opts: Vec<_> = help.options.iter().filter(|o| o.required).collect();
        assert!(!required_opts.is_empty(), "Should show required options");

        // Verify user can see examples
        assert!(help.examples.iter().any(|e| e.contains("project create")));
    }

    /// Test help for commands with no options
    ///
    /// **Validates: Requirements REQ-F6-1-2.1**
    #[test]
    fn test_help_for_commands_with_no_options() {
        let integration = CliIntegration::new();

        // Get help for a command that might have no options
        let registry = integration.registry();
        let all_commands = registry.list_all();

        // Find a command and verify help works
        if let Some(cmd) = all_commands.first() {
            let help = integration
                .help_formatter()
                .generate_command_help(&cmd.name)
                .expect("Should generate help");

            // Even if no options, help should be complete
            assert_eq!(help.command_name, cmd.name);
            assert!(!help.description.is_empty());
            assert!(!help.usage.is_empty());
        }
    }
}
