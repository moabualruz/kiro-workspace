/// Property-Based Tests for CLI Help System
///
/// Tests the Help Information Completeness and Required vs Optional Option Distinction properties:
/// 
/// Property 2: Help Information Completeness
/// For any command with options and examples, when help is requested with --help or -h,
/// the displayed help output SHALL include the command description, usage syntax,
/// all available options, and at least one example.
///
/// Property 3: Required vs Optional Option Distinction
/// For any command with mixed required and optional options, when help is displayed,
/// required options SHALL be visually or textually distinguished from optional options.
///
/// **Feature: complete-cli-commands, Property 2: Help Information Completeness**
/// **Feature: complete-cli-commands, Property 3: Required vs Optional Option Distinction**
/// **Validates: Requirements REQ-F6-1-2.1, REQ-F6-1-2.2, REQ-F6-1-2.3**

use workspace_tools::cli::{
    CommandMetadata, CommandRegistry, HelpFormatter, OptionMetadata, OptionValueType,
};
use std::sync::Arc;

/// Property 2: Help Information Completeness
///
/// For any command with options and examples, when help is requested,
/// the displayed help output SHALL include all required sections.
///
/// **Feature: complete-cli-commands, Property 2: Help Information Completeness**
/// **Validates: Requirements REQ-F6-1-2.1, REQ-F6-1-2.3**
#[test]
fn property_help_information_completeness_basic() {
    let mut registry = CommandRegistry::new();

    let cmd = CommandMetadata {
        name: "build".to_string(),
        category: "Build".to_string(),
        description: "Build the project".to_string(),
        long_description: Some("Compile and link the project".to_string()),
        usage: "build [OPTIONS]".to_string(),
        examples: vec!["build --release".to_string()],
        options: vec![
            OptionMetadata {
                short: Some('r'),
                long: "release".to_string(),
                description: "Build in release mode".to_string(),
                required: false,
                value_type: OptionValueType::Flag,
                default_value: None,
            },
        ],
    };

    registry.register(cmd).unwrap();

    let formatter = HelpFormatter::new(Arc::new(registry));
    let help = formatter.generate_command_help("build").unwrap();
    let formatted = formatter.format_help_output(&help);

    // Property: Help output includes command description
    assert!(
        formatted.contains("Build the project"),
        "Help output must include command description"
    );

    // Property: Help output includes usage syntax
    assert!(
        formatted.contains("build [OPTIONS]"),
        "Help output must include usage syntax"
    );

    // Property: Help output includes all options
    assert!(
        formatted.contains("--release"),
        "Help output must include all options"
    );

    // Property: Help output includes examples
    assert!(
        formatted.contains("build --release"),
        "Help output must include examples"
    );

    // Property: Help output includes long description
    assert!(
        formatted.contains("Compile and link the project"),
        "Help output must include long description"
    );
}

/// Property 2: Help Information Completeness - Multiple Options
///
/// For any command with multiple options and examples, help output SHALL include all sections.
///
/// **Feature: complete-cli-commands, Property 2: Help Information Completeness**
/// **Validates: Requirements REQ-F6-1-2.1, REQ-F6-1-2.3**
#[test]
fn property_help_information_completeness_multiple_options() {
    let mut registry = CommandRegistry::new();

    let cmd = CommandMetadata {
        name: "test".to_string(),
        category: "Test".to_string(),
        description: "Run tests".to_string(),
        long_description: Some("Execute all test suites in the project".to_string()),
        usage: "test [OPTIONS]".to_string(),
        examples: vec![
            "test --all".to_string(),
            "test --filter unit".to_string(),
        ],
        options: vec![
            OptionMetadata {
                short: Some('a'),
                long: "all".to_string(),
                description: "Run all tests".to_string(),
                required: false,
                value_type: OptionValueType::Flag,
                default_value: None,
            },
            OptionMetadata {
                short: Some('f'),
                long: "filter".to_string(),
                description: "Filter tests by name".to_string(),
                required: false,
                value_type: OptionValueType::String,
                default_value: None,
            },
        ],
    };

    registry.register(cmd).unwrap();

    let formatter = HelpFormatter::new(Arc::new(registry));
    let help = formatter.generate_command_help("test").unwrap();
    let formatted = formatter.format_help_output(&help);

    // Property: All options are present
    assert!(formatted.contains("--all"), "Help must include --all option");
    assert!(formatted.contains("--filter"), "Help must include --filter option");

    // Property: All examples are present
    assert!(
        formatted.contains("test --all"),
        "Help must include first example"
    );
    assert!(
        formatted.contains("test --filter unit"),
        "Help must include second example"
    );

    // Property: Description and usage are present
    assert!(formatted.contains("Run tests"), "Help must include description");
    assert!(formatted.contains("test [OPTIONS]"), "Help must include usage");
}

/// Property 3: Required vs Optional Option Distinction
///
/// For any command with mixed required and optional options, when help is displayed,
/// required options SHALL be visually or textually distinguished from optional options.
///
/// **Feature: complete-cli-commands, Property 3: Required vs Optional Option Distinction**
/// **Validates: Requirements REQ-F6-1-2.2**
#[test]
fn property_required_vs_optional_distinction() {
    let mut registry = CommandRegistry::new();

    let cmd = CommandMetadata {
        name: "deploy".to_string(),
        category: "Deploy".to_string(),
        description: "Deploy the application".to_string(),
        long_description: None,
        usage: "deploy [OPTIONS]".to_string(),
        examples: vec![],
        options: vec![
            OptionMetadata {
                short: Some('e'),
                long: "environment".to_string(),
                description: "Target environment".to_string(),
                required: true,
                value_type: OptionValueType::String,
                default_value: None,
            },
            OptionMetadata {
                short: Some('v'),
                long: "version".to_string(),
                description: "Version to deploy".to_string(),
                required: false,
                value_type: OptionValueType::String,
                default_value: Some("latest".to_string()),
            },
        ],
    };

    registry.register(cmd).unwrap();

    let formatter = HelpFormatter::new(Arc::new(registry));
    let help = formatter.generate_command_help("deploy").unwrap();
    let formatted = formatter.format_help_output(&help);

    // Property: Required and optional sections are distinguished
    assert!(
        formatted.contains("REQUIRED:"),
        "Help must have REQUIRED section"
    );
    assert!(
        formatted.contains("OPTIONAL:"),
        "Help must have OPTIONAL section"
    );

    // Property: Required option is marked as required
    assert!(
        formatted.contains("--environment") && formatted.contains("(required)"),
        "Required option must be marked as required"
    );

    // Property: Optional option is not marked as required
    let version_section = formatted
        .split("--version")
        .next()
        .unwrap_or("")
        .split("OPTIONAL:")
        .last()
        .unwrap_or("");
    assert!(
        !version_section.contains("(required)"),
        "Optional option must not be marked as required"
    );

    // Property: Required option appears before optional in output
    let required_pos = formatted.find("REQUIRED:").unwrap();
    let optional_pos = formatted.find("OPTIONAL:").unwrap();
    assert!(
        required_pos < optional_pos,
        "Required section must appear before optional section"
    );
}

/// Property 3: Required vs Optional Option Distinction - All Required
///
/// For a command with only required options, all options SHALL be marked as required.
///
/// **Feature: complete-cli-commands, Property 3: Required vs Optional Option Distinction**
/// **Validates: Requirements REQ-F6-1-2.2**
#[test]
fn property_all_required_options() {
    let mut registry = CommandRegistry::new();

    let cmd = CommandMetadata {
        name: "configure".to_string(),
        category: "Configuration".to_string(),
        description: "Configure the system".to_string(),
        long_description: None,
        usage: "configure [OPTIONS]".to_string(),
        examples: vec![],
        options: vec![
            OptionMetadata {
                short: Some('h'),
                long: "host".to_string(),
                description: "Server host".to_string(),
                required: true,
                value_type: OptionValueType::String,
                default_value: None,
            },
            OptionMetadata {
                short: Some('p'),
                long: "port".to_string(),
                description: "Server port".to_string(),
                required: true,
                value_type: OptionValueType::Integer,
                default_value: None,
            },
        ],
    };

    registry.register(cmd).unwrap();

    let formatter = HelpFormatter::new(Arc::new(registry));
    let help = formatter.generate_command_help("configure").unwrap();
    let formatted = formatter.format_help_output(&help);

    // Property: All options are marked as required
    assert!(
        formatted.contains("--host") && formatted.contains("(required)"),
        "All required options must be marked"
    );
    assert!(
        formatted.contains("--port") && formatted.contains("(required)"),
        "All required options must be marked"
    );

    // Property: REQUIRED section exists
    assert!(
        formatted.contains("REQUIRED:"),
        "REQUIRED section must exist when there are required options"
    );
}

/// Property 3: Required vs Optional Option Distinction - All Optional
///
/// For a command with only optional options, all options SHALL be in the optional section.
///
/// **Feature: complete-cli-commands, Property 3: Required vs Optional Option Distinction**
/// **Validates: Requirements REQ-F6-1-2.2**
#[test]
fn property_all_optional_options() {
    let mut registry = CommandRegistry::new();

    let cmd = CommandMetadata {
        name: "list".to_string(),
        category: "Utility".to_string(),
        description: "List items".to_string(),
        long_description: None,
        usage: "list [OPTIONS]".to_string(),
        examples: vec![],
        options: vec![
            OptionMetadata {
                short: Some('a'),
                long: "all".to_string(),
                description: "Show all items".to_string(),
                required: false,
                value_type: OptionValueType::Flag,
                default_value: None,
            },
            OptionMetadata {
                short: Some('f'),
                long: "format".to_string(),
                description: "Output format".to_string(),
                required: false,
                value_type: OptionValueType::String,
                default_value: Some("text".to_string()),
            },
        ],
    };

    registry.register(cmd).unwrap();

    let formatter = HelpFormatter::new(Arc::new(registry));
    let help = formatter.generate_command_help("list").unwrap();
    let formatted = formatter.format_help_output(&help);

    // Property: OPTIONAL section exists
    assert!(
        formatted.contains("OPTIONAL:"),
        "OPTIONAL section must exist when there are optional options"
    );

    // Property: No options are marked as required
    let optional_section = formatted
        .split("OPTIONAL:")
        .last()
        .unwrap_or("");
    assert!(
        !optional_section.contains("(required)"),
        "Optional options must not be marked as required"
    );
}

/// Property 2: Help Information Completeness - No Examples
///
/// For a command without examples, help output SHALL still include all other sections.
///
/// **Feature: complete-cli-commands, Property 2: Help Information Completeness**
/// **Validates: Requirements REQ-F6-1-2.1**
#[test]
fn property_help_completeness_no_examples() {
    let mut registry = CommandRegistry::new();

    let cmd = CommandMetadata {
        name: "validate".to_string(),
        category: "Validation".to_string(),
        description: "Validate configuration".to_string(),
        long_description: None,
        usage: "validate [OPTIONS]".to_string(),
        examples: vec![], // No examples
        options: vec![
            OptionMetadata {
                short: Some('s'),
                long: "strict".to_string(),
                description: "Use strict validation".to_string(),
                required: false,
                value_type: OptionValueType::Flag,
                default_value: None,
            },
        ],
    };

    registry.register(cmd).unwrap();

    let formatter = HelpFormatter::new(Arc::new(registry));
    let help = formatter.generate_command_help("validate").unwrap();
    let formatted = formatter.format_help_output(&help);

    // Property: Description is present
    assert!(
        formatted.contains("Validate configuration"),
        "Help must include description even without examples"
    );

    // Property: Usage is present
    assert!(
        formatted.contains("validate [OPTIONS]"),
        "Help must include usage even without examples"
    );

    // Property: Options are present
    assert!(
        formatted.contains("--strict"),
        "Help must include options even without examples"
    );
}
