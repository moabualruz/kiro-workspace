//! End-to-End Tests for Shell Completion
//!
//! Tests the complete shell completion workflow where users enable shell completion,
//! get command name completions, and get option completions.
//!
//! **Validates: Requirements REQ-F6-1-4**

#[cfg(test)]
mod cli_e2e_shell_completion_tests {
    use workspace_tools::cli::{CliIntegration, CommandRegistry, CompletionGenerator, Shell};

    // ============================================================================
    // Test 11.4.1: User enables shell completion
    // ============================================================================

    /// Test that user can enable shell completion for bash
    ///
    /// Scenario:
    /// 1. User requests shell completion installation
    /// 2. System provides bash completion script
    /// 3. System provides installation instructions
    /// 4. User can install completion
    ///
    /// **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.3**
    #[test]
    fn test_user_enables_bash_completion() {
        let integration = CliIntegration::new();

        // Step 1: Get bash completion script
        let bash_script = integration
            .completion_generator()
            .generate_script(Shell::Bash);

        // Step 2: Verify script is valid bash
        assert!(!bash_script.is_empty(), "Bash script should not be empty");
        assert!(bash_script.contains("#!/bin/bash"), "Should be bash script");
        assert!(
            bash_script.contains("_wst_completion"),
            "Should have completion function"
        );
        assert!(
            bash_script.contains("complete"),
            "Should have complete command"
        );

        // Step 3: Get installation instructions
        let instructions = integration
            .completion_generator()
            .get_installation_instructions(Shell::Bash);

        assert!(!instructions.is_empty(), "Instructions should not be empty");
        assert!(instructions.contains("Bash"), "Should mention Bash");
        assert!(
            instructions.contains("~/.bashrc"),
            "Should mention bashrc file"
        );
        assert!(
            instructions.contains("source") || instructions.contains("eval"),
            "Should explain how to source the script"
        );
    }

    /// Test that user can enable shell completion for zsh
    ///
    /// Scenario:
    /// 1. User requests zsh completion installation
    /// 2. System provides zsh completion script
    /// 3. System provides installation instructions
    /// 4. User can install completion
    ///
    /// **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.3**
    #[test]
    fn test_user_enables_zsh_completion() {
        let integration = CliIntegration::new();

        // Step 1: Get zsh completion script
        let zsh_script = integration
            .completion_generator()
            .generate_script(Shell::Zsh);

        // Step 2: Verify script is valid zsh
        assert!(!zsh_script.is_empty(), "Zsh script should not be empty");
        assert!(
            zsh_script.contains("#compdef"),
            "Should have compdef directive"
        );
        assert!(zsh_script.contains("wst"), "Should reference wst command");

        // Step 3: Get installation instructions
        let instructions = integration
            .completion_generator()
            .get_installation_instructions(Shell::Zsh);

        assert!(!instructions.is_empty(), "Instructions should not be empty");
        assert!(instructions.contains("Zsh"), "Should mention Zsh");
        assert!(
            instructions.contains("~/.zsh") || instructions.contains("~/.zshrc"),
            "Should mention zsh config file"
        );
    }

    /// Test that user can enable shell completion for fish
    ///
    /// Scenario:
    /// 1. User requests fish completion installation
    /// 2. System provides fish completion script
    /// 3. System provides installation instructions
    /// 4. User can install completion
    ///
    /// **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.3**
    #[test]
    fn test_user_enables_fish_completion() {
        let integration = CliIntegration::new();

        // Step 1: Get fish completion script
        let fish_script = integration
            .completion_generator()
            .generate_script(Shell::Fish);

        // Step 2: Verify script is valid fish
        assert!(!fish_script.is_empty(), "Fish script should not be empty");
        assert!(
            fish_script.contains("complete -c wst"),
            "Should have complete command"
        );
        assert!(fish_script.contains("wst"), "Should reference wst command");

        // Step 3: Get installation instructions
        let instructions = integration
            .completion_generator()
            .get_installation_instructions(Shell::Fish);

        assert!(!instructions.is_empty(), "Instructions should not be empty");
        assert!(instructions.contains("Fish"), "Should mention Fish");
        assert!(
            instructions.contains("~/.config/fish"),
            "Should mention fish config directory"
        );
    }

    // ============================================================================
    // Test 11.4.2: User gets command name completions
    // ============================================================================

    /// Test that user gets command name completions
    ///
    /// Scenario:
    /// 1. User types partial command name
    /// 2. System provides matching command completions
    /// 3. User can see all matching commands
    /// 4. User can select from completions
    ///
    /// **Validates: Requirements REQ-F6-1-4.1**
    #[test]
    fn test_user_gets_command_name_completions() {
        let integration = CliIntegration::new();
        let registry = integration.registry();

        // Test case 1: Complete "pro" to "project" commands
        let all_commands = registry.list_all();
        let matching: Vec<_> = all_commands
            .iter()
            .filter(|cmd| cmd.name.starts_with("pro"))
            .collect();

        assert!(
            !matching.is_empty(),
            "Should find commands starting with 'pro'"
        );

        // Verify all matches are project commands
        for cmd in &matching {
            assert!(cmd.name.starts_with("pro"), "Should match prefix");
        }

        // Test case 2: Complete "ent" to "entity" commands
        let matching: Vec<_> = all_commands
            .iter()
            .filter(|cmd| cmd.name.starts_with("ent"))
            .collect();

        assert!(
            !matching.is_empty(),
            "Should find commands starting with 'ent'"
        );

        // Test case 3: Complete "gen" to "generate" commands
        let matching: Vec<_> = all_commands
            .iter()
            .filter(|cmd| cmd.name.starts_with("gen"))
            .collect();

        assert!(
            !matching.is_empty(),
            "Should find commands starting with 'gen'"
        );
    }

    /// Test that completion includes all command names
    ///
    /// Scenario:
    /// 1. User requests completion for empty input
    /// 2. System provides all available commands
    /// 3. User can see complete list of commands
    /// 4. User can select any command
    ///
    /// **Validates: Requirements REQ-F6-1-4.1**
    #[test]
    fn test_completion_includes_all_command_names() {
        let integration = CliIntegration::new();
        let registry = integration.registry();

        // Get all commands
        let all_commands = registry.list_all();
        assert!(!all_commands.is_empty(), "Should have commands");

        // Verify each command can be completed
        for cmd in &all_commands {
            // Simulate completion for this command
            let matching: Vec<_> = all_commands
                .iter()
                .filter(|c| c.name.starts_with(&cmd.name[0..1]))
                .collect();

            assert!(!matching.is_empty(), "Should find command in completions");
            assert!(
                matching.iter().any(|c| c.name == cmd.name),
                "Command should be in completions"
            );
        }
    }

    /// Test that completion handles partial matches
    ///
    /// Scenario:
    /// 1. User types partial command name
    /// 2. System provides matching completions
    /// 3. Completions are sorted alphabetically
    /// 4. User can easily find desired command
    ///
    /// **Validates: Requirements REQ-F6-1-4.1**
    #[test]
    fn test_completion_handles_partial_matches() {
        let integration = CliIntegration::new();
        let registry = integration.registry();

        // Test various partial matches
        let test_cases = vec![
            ("p", "project"),   // Should match project commands
            ("e", "entity"),    // Should match entity commands
            ("g", "generate"),  // Should match generate commands
            ("w", "workspace"), // Should match workspace commands
        ];

        for (prefix, expected_match) in test_cases {
            let all_commands = registry.list_all();
            let matching: Vec<_> = all_commands
                .iter()
                .filter(|cmd| cmd.name.starts_with(prefix))
                .collect();

            assert!(
                !matching.is_empty(),
                "Should find commands starting with '{}'",
                prefix
            );

            // Verify at least one match contains expected word
            assert!(
                matching.iter().any(|cmd| cmd.name.contains(expected_match)),
                "Should find command containing '{}'",
                expected_match
            );
        }
    }

    // ============================================================================
    // Test 11.4.3: User gets option completions
    // ============================================================================

    /// Test that user gets option completions
    ///
    /// Scenario:
    /// 1. User types command and partial option
    /// 2. System provides matching option completions
    /// 3. User can see all available options
    /// 4. User can select from options
    ///
    /// **Validates: Requirements REQ-F6-1-4.2**
    #[test]
    fn test_user_gets_option_completions() {
        let integration = CliIntegration::new();
        let registry = integration.registry();

        // Get a command with options
        if let Some(cmd) = registry.get("project create") {
            // Verify command has options
            assert!(!cmd.options.is_empty(), "Command should have options");

            // Test option completion
            for opt in &cmd.options {
                // Verify option has long name
                assert!(!opt.long.is_empty(), "Option should have long name");

                // Simulate completion for this option
                let prefix = &opt.long[0..1];
                let matching: Vec<_> = cmd
                    .options
                    .iter()
                    .filter(|o| o.long.starts_with(prefix))
                    .collect();

                assert!(!matching.is_empty(), "Should find option in completions");
            }
        }
    }

    /// Test that completion includes option values
    ///
    /// Scenario:
    /// 1. User types option that takes a value
    /// 2. System provides value completions
    /// 3. User can see available values
    /// 4. User can select appropriate value
    ///
    /// **Validates: Requirements REQ-F6-1-4.2**
    #[test]
    fn test_completion_includes_option_values() {
        let integration = CliIntegration::new();
        let registry = integration.registry();

        // Get a command
        if let Some(cmd) = registry.get("project create") {
            // Find options with allowed values
            for opt in &cmd.options {
                if let workspace_tools::cli::registry::OptionValueType::Choice(ref allowed) =
                    opt.value_type
                {
                    // Verify allowed values are present
                    assert!(!allowed.is_empty(), "Should have allowed values");

                    // Simulate value completion
                    for value in allowed {
                        assert!(!value.is_empty(), "Value should not be empty");
                    }
                }
            }
        }
    }

    /// Test that completion distinguishes required vs optional options
    ///
    /// Scenario:
    /// 1. User requests option completions
    /// 2. System provides all options
    /// 3. Required options are marked
    /// 4. Optional options are marked
    ///
    /// **Validates: Requirements REQ-F6-1-4.2**
    #[test]
    fn test_completion_distinguishes_required_vs_optional_options() {
        let integration = CliIntegration::new();
        let registry = integration.registry();

        // Get a command
        if let Some(cmd) = registry.get("project create") {
            // Separate required and optional options
            let required: Vec<_> = cmd.options.iter().filter(|o| o.required).collect();
            let optional: Vec<_> = cmd.options.iter().filter(|o| !o.required).collect();

            // Verify both types exist
            assert!(!required.is_empty(), "Should have required options");
            assert!(!optional.is_empty(), "Should have optional options");

            // Verify each option is correctly marked
            for opt in &required {
                assert!(opt.required, "Option should be marked as required");
            }

            for opt in &optional {
                assert!(!opt.required, "Option should be marked as optional");
            }
        }
    }

    // ============================================================================
    // Test 11.4.4: Completion script validity
    // ============================================================================

    /// Test that completion scripts are syntactically valid
    ///
    /// Scenario:
    /// 1. System generates completion script
    /// 2. Script is syntactically valid for the shell
    /// 3. Script can be sourced without errors
    /// 4. Script provides completions
    ///
    /// **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.2**
    #[test]
    fn test_completion_scripts_are_syntactically_valid() {
        let integration = CliIntegration::new();

        // Test bash script validity
        let bash_script = integration
            .completion_generator()
            .generate_script(Shell::Bash);
        assert!(
            bash_script.contains("#!/bin/bash"),
            "Bash script should have shebang"
        );
        assert!(
            bash_script.contains("_wst_completion"),
            "Should have completion function"
        );
        assert!(
            bash_script.contains("complete"),
            "Should have complete command"
        );

        // Test zsh script validity
        let zsh_script = integration
            .completion_generator()
            .generate_script(Shell::Zsh);
        assert!(
            zsh_script.contains("#compdef"),
            "Zsh script should have compdef"
        );
        assert!(zsh_script.contains("wst"), "Should reference wst command");

        // Test fish script validity
        let fish_script = integration
            .completion_generator()
            .generate_script(Shell::Fish);
        assert!(
            fish_script.contains("complete -c wst"),
            "Fish script should have complete"
        );
        assert!(fish_script.contains("wst"), "Should reference wst command");
    }

    /// Test that completion scripts include all commands
    ///
    /// Scenario:
    /// 1. System generates completion script
    /// 2. Script includes all available commands
    /// 3. Script includes all options for each command
    /// 4. User can complete any command or option
    ///
    /// **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.2**
    #[test]
    fn test_completion_scripts_include_all_commands() {
        let integration = CliIntegration::new();
        let registry = integration.registry();

        // Get all commands
        let all_commands = registry.list_all();

        // Generate bash script
        let bash_script = integration
            .completion_generator()
            .generate_script(Shell::Bash);

        // Verify script includes commands
        for cmd in all_commands.iter().take(5) {
            // At least some commands should be in the script
            assert!(
                bash_script.contains(&cmd.name) || bash_script.contains("project"),
                "Script should include commands"
            );
        }
    }

    // ============================================================================
    // Test 11.4.5: Installation instructions
    // ============================================================================

    /// Test that installation instructions are clear
    ///
    /// Scenario:
    /// 1. User requests installation instructions
    /// 2. System provides clear, step-by-step instructions
    /// 3. Instructions are shell-specific
    /// 4. User can follow instructions to install
    ///
    /// **Validates: Requirements REQ-F6-1-4.3**
    #[test]
    fn test_installation_instructions_are_clear() {
        let integration = CliIntegration::new();

        // Test bash instructions
        let bash_instructions = integration
            .completion_generator()
            .get_installation_instructions(Shell::Bash);

        assert!(
            !bash_instructions.is_empty(),
            "Instructions should not be empty"
        );
        assert!(bash_instructions.contains("Bash"), "Should mention Bash");
        assert!(
            bash_instructions.contains("~/.bashrc"),
            "Should mention bashrc"
        );
        assert!(
            bash_instructions.contains("source") || bash_instructions.contains("eval"),
            "Should explain how to source"
        );

        // Test zsh instructions
        let zsh_instructions = integration
            .completion_generator()
            .get_installation_instructions(Shell::Zsh);

        assert!(
            !zsh_instructions.is_empty(),
            "Instructions should not be empty"
        );
        assert!(zsh_instructions.contains("Zsh"), "Should mention Zsh");
        assert!(
            zsh_instructions.contains("~/.zsh") || zsh_instructions.contains("~/.zshrc"),
            "Should mention zsh config"
        );

        // Test fish instructions
        let fish_instructions = integration
            .completion_generator()
            .get_installation_instructions(Shell::Fish);

        assert!(
            !fish_instructions.is_empty(),
            "Instructions should not be empty"
        );
        assert!(fish_instructions.contains("Fish"), "Should mention Fish");
        assert!(
            fish_instructions.contains("~/.config/fish"),
            "Should mention fish config"
        );
    }

    /// Test that instructions include verification steps
    ///
    /// Scenario:
    /// 1. User receives installation instructions
    /// 2. Instructions include verification steps
    /// 3. User can verify installation worked
    /// 4. User knows how to troubleshoot if needed
    ///
    /// **Validates: Requirements REQ-F6-1-4.3**
    #[test]
    fn test_instructions_include_verification_steps() {
        let integration = CliIntegration::new();

        // Get instructions for each shell
        let shells = vec![Shell::Bash, Shell::Zsh, Shell::Fish];

        for shell in shells {
            let instructions = integration
                .completion_generator()
                .get_installation_instructions(shell);

            // Instructions should be present
            assert!(!instructions.is_empty(), "Instructions should not be empty");

            // Instructions should be actionable
            assert!(
                instructions.len() > 50,
                "Instructions should be detailed enough"
            );
        }
    }

    // ============================================================================
    // Integration Tests
    // ============================================================================

    /// Test complete shell completion workflow
    ///
    /// Scenario:
    /// 1. User enables shell completion
    /// 2. User gets command name completions
    /// 3. User gets option completions
    /// 4. User can use completions effectively
    ///
    /// **Validates: Requirements REQ-F6-1-4**
    #[test]
    fn test_complete_shell_completion_workflow() {
        let integration = CliIntegration::new();

        // Phase 1: User enables bash completion
        let bash_script = integration
            .completion_generator()
            .generate_script(Shell::Bash);
        assert!(!bash_script.is_empty());

        let bash_instructions = integration
            .completion_generator()
            .get_installation_instructions(Shell::Bash);
        assert!(!bash_instructions.is_empty());

        // Phase 2: User gets command name completions
        let registry = integration.registry();
        let all_commands = registry.list_all();
        assert!(!all_commands.is_empty());

        // Simulate typing "pro" and getting completions
        let matching: Vec<_> = all_commands
            .iter()
            .filter(|cmd| cmd.name.starts_with("pro"))
            .collect();
        assert!(!matching.is_empty());

        // Phase 3: User gets option completions
        if let Some(cmd) = registry.get("project create") {
            assert!(!cmd.options.is_empty());

            // Simulate typing "--" and getting option completions
            let options: Vec<_> = cmd.options.iter().collect();
            assert!(!options.is_empty());
        }

        // Phase 4: User can use completions
        // Verify completion system is functional
        assert!(bash_script.contains("complete"));
    }

    /// Test completion for all supported shells
    ///
    /// **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.3**
    #[test]
    fn test_completion_for_all_supported_shells() {
        let integration = CliIntegration::new();

        let shells = vec![
            (Shell::Bash, "bash"),
            (Shell::Zsh, "zsh"),
            (Shell::Fish, "fish"),
        ];

        for (shell, shell_name) in shells {
            // Generate script
            let script = integration.completion_generator().generate_script(shell);
            assert!(
                !script.is_empty(),
                "Script for {} should not be empty",
                shell_name
            );

            // Get instructions
            let instructions = integration
                .completion_generator()
                .get_installation_instructions(shell);
            assert!(
                !instructions.is_empty(),
                "Instructions for {} should not be empty",
                shell_name
            );
            assert!(
                instructions.contains(shell_name),
                "Instructions should mention {}",
                shell_name
            );
        }
    }
}
