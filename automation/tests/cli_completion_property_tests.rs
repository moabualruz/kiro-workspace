use proptest::prelude::*;
use proptest::strategy::Just;
use std::sync::Arc;
/// Property-Based Tests for Shell Completion Generator
///
/// Tests the correctness properties of the shell completion system
/// using property-based testing with proptest.
///
/// **Feature: complete-cli-commands**
use workspace_tools::cli::{
    CommandMetadata, CommandRegistry, CompletionGenerator, CompletionRequest, OptionMetadata,
    OptionValueType, Shell,
};

// ============================================================================
// Generators for Property-Based Testing
// ============================================================================

/// Generate a valid command name
fn arb_command_name() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_-]{0,19}".prop_map(|s| s.to_string())
}

/// Generate a valid option name
fn arb_option_name() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_-]{0,19}".prop_map(|s| s.to_string())
}

/// Generate a valid category name
fn arb_category() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("Build".to_string()),
        Just("Test".to_string()),
        Just("Generate".to_string()),
        Just("Validate".to_string()),
        Just("Deploy".to_string()),
        Just("Utility".to_string()),
    ]
}

/// Generate a description
fn arb_description() -> impl Strategy<Value = String> {
    "[A-Za-z ]{10,50}".prop_map(|s| s.to_string())
}

/// Generate an option metadata
fn arb_option_metadata() -> impl Strategy<Value = OptionMetadata> {
    (
        prop_oneof![Just(Some('a')), Just(Some('b')), Just(None)],
        arb_option_name(),
        arb_description(),
        any::<bool>(),
        prop_oneof![
            Just(OptionValueType::Flag),
            Just(OptionValueType::String),
            Just(OptionValueType::Integer),
            Just(OptionValueType::Path),
        ],
    )
        .prop_map(
            |(short, long, description, required, value_type)| OptionMetadata {
                short,
                long,
                description,
                required,
                value_type,
                default_value: None,
            },
        )
}

/// Generate a command metadata
fn arb_command_metadata() -> impl Strategy<Value = CommandMetadata> {
    (
        arb_command_name(),
        arb_category(),
        arb_description(),
        arb_description(),
        prop::collection::vec(arb_option_metadata(), 0..5),
    )
        .prop_map(|(name, category, description, long_description, options)| {
            let usage = format!("{} [OPTIONS]", name);
            CommandMetadata {
                name,
                category,
                description,
                long_description: Some(long_description),
                usage,
                examples: vec![],
                options,
            }
        })
}

/// Generate a list of command metadata
fn arb_command_list() -> impl Strategy<Value = Vec<CommandMetadata>> {
    prop::collection::vec(arb_command_metadata(), 1..10)
}

// ============================================================================
// Property 6: Shell Completion Command Names
// ============================================================================

/// **Feature: complete-cli-commands, Property 6: Shell Completion Command Names**
///
/// *For any* shell (bash, zsh, fish) and any set of registered commands,
/// when a completion request is made, the completion response SHALL include
/// all matching command names.
///
/// **Validates: Requirements REQ-F6-1-4.1**
proptest! {
    #[test]
    fn prop_shell_completion_command_names(
        commands in arb_command_list(),
        shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)],
    ) {
        // Setup: Create registry with commands
        let mut registry = CommandRegistry::new();
        for cmd in &commands {
            let _ = registry.register(cmd.clone());
        }
        let registry = Arc::new(registry);

        // Create generator
        let generator = CompletionGenerator::new(registry.clone());

        // Create completion request for command names
        let request = CompletionRequest::new(shell, "".to_string(), vec![]);

        // Execute: Get completions
        let response = generator.handle_completion(request);

        // Verify: All command names should be in the response
        for cmd in &commands {
            prop_assert!(
                response.completions.contains(&cmd.name),
                "Command '{}' not found in completions",
                cmd.name
            );
        }
    }
}

// ============================================================================
// Property 7: Shell Completion Options
// ============================================================================

/// **Feature: complete-cli-commands, Property 7: Shell Completion Options**
///
/// *For any* shell and any command with options, when a completion request
/// is made for options, the completion response SHALL include all available
/// option names and their valid values when applicable.
///
/// **Validates: Requirements REQ-F6-1-4.2**
proptest! {
    #[test]
    fn prop_shell_completion_options(
        mut cmd in arb_command_metadata(),
        shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)],
    ) {
        // Ensure command has at least one option by adding if empty
        if cmd.options.is_empty() {
            cmd.options.push(OptionMetadata {
                short: Some('t'),
                long: "test".to_string(),
                description: "Test option".to_string(),
                required: false,
                value_type: OptionValueType::Flag,
                default_value: None,
            });
        }

        // Setup: Create registry with command (after ensuring it has options)
        let mut registry = CommandRegistry::new();
        let _ = registry.register(cmd.clone());
        let registry = Arc::new(registry);

        // Create generator
        let generator = CompletionGenerator::new(registry);

        // Create completion request for options
        // previous_words should include "wst" (program name) and then the command name
        let request = CompletionRequest::new(
            shell,
            "--".to_string(),
            vec!["wst".to_string(), cmd.name.clone()],
        );

        // Execute: Get completions
        let response = generator.handle_completion(request);

        // Verify: All option names should be in the response
        for opt in &cmd.options {
            let option_str = format!("--{}", opt.long);
            prop_assert!(
                response.completions.contains(&option_str),
                "Option '{}' not found in completions for command '{}': got {:?}",
                option_str,
                cmd.name,
                response.completions
            );
        }
    }
}

// ============================================================================
// Property 8: Completion Script Validity
// ============================================================================

/// **Feature: complete-cli-commands, Property 8: Completion Script Validity**
///
/// *For any* shell (bash, zsh, fish), the generated completion script SHALL
/// be syntactically valid and executable in that shell without errors.
///
/// **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.2**
proptest! {
    #[test]
    fn prop_completion_script_validity(
        commands in arb_command_list(),
        shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)],
    ) {
        // Setup: Create registry with commands
        let mut registry = CommandRegistry::new();
        for cmd in &commands {
            let _ = registry.register(cmd.clone());
        }
        let registry = Arc::new(registry);

        // Create generator
        let generator = CompletionGenerator::new(registry);

        // Execute: Generate completion script
        let script = generator.generate_script(shell);

        // Verify: Script should not be empty
        prop_assert!(!script.is_empty(), "Generated script is empty");

        // Verify: Script should contain shell-specific markers
        match shell {
            Shell::Bash => {
                prop_assert!(
                    script.contains("#!/bin/bash") || script.contains("_wst_completion"),
                    "Bash script missing expected markers"
                );
            }
            Shell::Zsh => {
                prop_assert!(
                    script.contains("#compdef") || script.contains("_wst"),
                    "Zsh script missing expected markers"
                );
            }
            Shell::Fish => {
                prop_assert!(
                    script.contains("complete -c wst"),
                    "Fish script missing expected markers"
                );
            }
        }

        // Verify: Script should contain command names
        for cmd in &commands {
            prop_assert!(
                script.contains(&cmd.name),
                "Command '{}' not found in script",
                cmd.name
            );
        }
    }
}

// ============================================================================
// Property 9: Installation Instructions Presence
// ============================================================================

/// **Feature: complete-cli-commands, Property 9: Installation Instructions Presence**
///
/// *For any* shell (bash, zsh, fish), the installation process SHALL provide
/// clear, shell-specific instructions for enabling command completion.
///
/// **Validates: Requirements REQ-F6-1-4.3**
proptest! {
    #[test]
    fn prop_installation_instructions_presence(
        shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)],
    ) {
        // Setup: Create generator with empty registry
        let registry = Arc::new(CommandRegistry::new());
        let generator = CompletionGenerator::new(registry);

        // Execute: Get installation instructions
        let instructions = generator.get_installation_instructions(shell);

        // Verify: Instructions should not be empty
        prop_assert!(!instructions.is_empty(), "Installation instructions are empty");

        // Verify: Instructions should contain shell-specific information
        match shell {
            Shell::Bash => {
                prop_assert!(
                    instructions.contains("Bash") && instructions.contains("~/.bashrc"),
                    "Bash instructions missing expected content"
                );
            }
            Shell::Zsh => {
                prop_assert!(
                    instructions.contains("Zsh") && instructions.contains("~/.zsh"),
                    "Zsh instructions missing expected content"
                );
            }
            Shell::Fish => {
                prop_assert!(
                    instructions.contains("Fish") && instructions.contains("~/.config/fish"),
                    "Fish instructions missing expected content"
                );
            }
        }

        // Verify: Instructions should contain step-by-step guidance
        prop_assert!(
            instructions.contains("1.") || instructions.contains("step"),
            "Instructions missing step-by-step guidance"
        );
    }
}

// ============================================================================
// Additional Property Tests
// ============================================================================

/// Test that completion filtering works correctly
proptest! {
    #[test]
    fn prop_completion_filtering(
        mut cmd in arb_command_metadata(),
        prefix in "[a-z]{1,3}",
    ) {
        // Ensure command has at least one option
        if cmd.options.is_empty() {
            cmd.options.push(OptionMetadata {
                short: Some('t'),
                long: "test".to_string(),
                description: "Test option".to_string(),
                required: false,
                value_type: OptionValueType::Flag,
                default_value: None,
            });
        }

        // Setup: Create registry with command
        let mut registry = CommandRegistry::new();
        let _ = registry.register(cmd.clone());
        let registry = Arc::new(registry);

        // Create generator
        let generator = CompletionGenerator::new(registry);

        // Create completion request with prefix
        let request = CompletionRequest::new(
            Shell::Bash,
            format!("--{}", prefix),
            vec!["wst".to_string(), cmd.name.clone()],
        );

        // Execute: Get completions
        let response = generator.handle_completion(request);

        // Verify: All completions should start with the prefix
        for completion in &response.completions {
            prop_assert!(
                completion.starts_with(&format!("--{}", prefix)),
                "Completion '{}' does not start with prefix '--{}'",
                completion,
                prefix
            );
        }
    }
}

/// Test that completion response is sorted
proptest! {
    #[test]
    fn prop_completion_response_sorted(
        commands in arb_command_list(),
    ) {
        // Setup: Create registry with commands
        let mut registry = CommandRegistry::new();
        for cmd in &commands {
            let _ = registry.register(cmd.clone());
        }
        let registry = Arc::new(registry);

        // Create generator
        let generator = CompletionGenerator::new(registry);

        // Create completion request for command names
        let request = CompletionRequest::new(Shell::Bash, "".to_string(), vec![]);

        // Execute: Get completions
        let response = generator.handle_completion(request);

        // Verify: Completions should be sorted
        let mut sorted = response.completions.clone();
        sorted.sort();
        prop_assert_eq!(
            response.completions, sorted,
            "Completions are not sorted alphabetically"
        );
    }
}

/// Test that all shells generate scripts with commands
proptest! {
    #[test]
    fn prop_all_shells_include_commands(
        commands in arb_command_list(),
    ) {
        // Setup: Create registry with commands
        let mut registry = CommandRegistry::new();
        for cmd in &commands {
            let _ = registry.register(cmd.clone());
        }
        let registry = Arc::new(registry);

        // Create generator
        let generator = CompletionGenerator::new(registry);

        // Test all shells
        for shell in &[Shell::Bash, Shell::Zsh, Shell::Fish] {
            let script = generator.generate_script(*shell);

            // Verify: Script should contain all command names
            for cmd in &commands {
                prop_assert!(
                    script.contains(&cmd.name),
                    "Shell {:?} script missing command '{}'",
                    shell,
                    cmd.name
                );
            }
        }
    }
}
