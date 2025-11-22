use std::sync::Arc;
/// Property-Based Tests for CLI Error Handler
///
/// Tests the Error Message Completeness and Missing Required Options Reporting properties:
///
/// Property 4: Error Message Completeness
/// For any CLI error (invalid arguments, missing required options, unknown command),
/// the error message SHALL include both a specific problem identification and a suggestion
/// for correct usage, plus a reference to the help command.
///
/// Property 5: Missing Required Options Reporting
/// For any command invocation missing one or more required options,
/// the error message SHALL explicitly list which required options are missing.
///
/// **Feature: complete-cli-commands, Property 4: Error Message Completeness**
/// **Feature: complete-cli-commands, Property 5: Missing Required Options Reporting**
/// **Validates: Requirements REQ-F6-1-3.1, REQ-F6-1-3.2, REQ-F6-1-3.3**
use workspace_tools::cli::{
    CliErrorType, CommandMetadata, CommandRegistry, ErrorFormatter, OptionMetadata, OptionValueType,
};

/// Property 4: Error Message Completeness - Invalid Argument
///
/// For any invalid argument error, the error message SHALL include:
/// - Specific problem identification
/// - Suggestion for correct usage
/// - Reference to help command
///
/// **Feature: complete-cli-commands, Property 4: Error Message Completeness**
/// **Validates: Requirements REQ-F6-1-3.1, REQ-F6-1-3.2**
#[test]
fn property_error_message_completeness_invalid_argument() {
    let registry = Arc::new(CommandRegistry::new());
    let formatter = ErrorFormatter::new(registry);

    let error = CliErrorType::InvalidArgument {
        arg: "invalid-arg".to_string(),
        reason: "not recognized".to_string(),
    };

    let output = formatter.format_error(error, Some("build"));

    // Property: Error message includes specific problem
    assert!(
        output.message.contains("invalid-arg"),
        "Error message must identify the specific problem"
    );

    // Property: Error message includes suggestion
    assert!(
        !output.suggestion.is_empty(),
        "Error message must include a suggestion"
    );

    // Property: Error message includes help reference
    assert!(
        output.help_reference.contains("--help"),
        "Error message must reference help command"
    );
}

/// Property 4: Error Message Completeness - Unknown Command
///
/// For any unknown command error, the error message SHALL include:
/// - Specific problem identification
/// - Suggestion (possibly with similar commands)
/// - Reference to help command
///
/// **Feature: complete-cli-commands, Property 4: Error Message Completeness**
/// **Validates: Requirements REQ-F6-1-3.1, REQ-F6-1-3.2**
#[test]
fn property_error_message_completeness_unknown_command() {
    let registry = Arc::new(CommandRegistry::new());
    let formatter = ErrorFormatter::new(registry);

    let error = CliErrorType::UnknownCommand {
        command: "bild".to_string(),
    };

    let output = formatter.format_error(error, None);

    // Property: Error message includes specific problem
    assert!(
        output.message.contains("bild"),
        "Error message must identify the unknown command"
    );

    // Property: Error message includes suggestion
    assert!(
        !output.suggestion.is_empty(),
        "Error message must include a suggestion"
    );

    // Property: Error message includes help reference
    assert!(
        output.help_reference.contains("--help"),
        "Error message must reference help command"
    );
}

/// Property 4: Error Message Completeness - Invalid Option Value
///
/// For any invalid option value error, the error message SHALL include:
/// - Specific problem identification
/// - Suggestion for correct usage
/// - Reference to help command
///
/// **Feature: complete-cli-commands, Property 4: Error Message Completeness**
/// **Validates: Requirements REQ-F6-1-3.1, REQ-F6-1-3.2**
#[test]
fn property_error_message_completeness_invalid_option_value() {
    let registry = Arc::new(CommandRegistry::new());
    let formatter = ErrorFormatter::new(registry);

    let error = CliErrorType::InvalidOptionValue {
        option: "--count".to_string(),
        value: "abc".to_string(),
        expected: "integer".to_string(),
    };

    let output = formatter.format_error(error, Some("process"));

    // Property: Error message includes specific problem
    assert!(
        output.message.contains("abc") && output.message.contains("--count"),
        "Error message must identify the specific problem"
    );

    // Property: Error message includes suggestion
    assert!(
        !output.suggestion.is_empty(),
        "Error message must include a suggestion"
    );

    // Property: Error message includes help reference
    assert!(
        output.help_reference.contains("--help"),
        "Error message must reference help command"
    );
}

/// Property 4: Error Message Completeness - Missing Value
///
/// For any missing value error, the error message SHALL include:
/// - Specific problem identification
/// - Suggestion for correct usage
/// - Reference to help command
///
/// **Feature: complete-cli-commands, Property 4: Error Message Completeness**
/// **Validates: Requirements REQ-F6-1-3.1, REQ-F6-1-3.2**
#[test]
fn property_error_message_completeness_missing_value() {
    let registry = Arc::new(CommandRegistry::new());
    let formatter = ErrorFormatter::new(registry);

    let error = CliErrorType::MissingValue {
        option: "--output".to_string(),
    };

    let output = formatter.format_error(error, Some("generate"));

    // Property: Error message includes specific problem
    assert!(
        output.message.contains("--output"),
        "Error message must identify the missing value"
    );

    // Property: Error message includes suggestion
    assert!(
        !output.suggestion.is_empty(),
        "Error message must include a suggestion"
    );

    // Property: Error message includes help reference
    assert!(
        output.help_reference.contains("--help"),
        "Error message must reference help command"
    );
}

/// Property 5: Missing Required Options Reporting - Single Option
///
/// For any command invocation missing a single required option,
/// the error message SHALL explicitly list the missing option.
///
/// **Feature: complete-cli-commands, Property 5: Missing Required Options Reporting**
/// **Validates: Requirements REQ-F6-1-3.3**
#[test]
fn property_missing_required_options_single() {
    let registry = Arc::new(CommandRegistry::new());
    let formatter = ErrorFormatter::new(registry);

    let error = CliErrorType::MissingRequired {
        options: vec!["--target".to_string()],
    };

    let output = formatter.format_error(error, Some("build"));

    // Property: Error message lists missing options
    assert!(
        output.missing_options.is_some(),
        "Error output must include missing_options field"
    );

    let missing = output.missing_options.unwrap();
    assert!(
        missing.contains(&"--target".to_string()),
        "Missing options list must include --target"
    );

    // Property: Error message includes the missing option in the message
    assert!(
        output.message.contains("--target"),
        "Error message must mention the missing option"
    );
}

/// Property 5: Missing Required Options Reporting - Multiple Options
///
/// For any command invocation missing multiple required options,
/// the error message SHALL explicitly list all missing options.
///
/// **Feature: complete-cli-commands, Property 5: Missing Required Options Reporting**
/// **Validates: Requirements REQ-F6-1-3.3**
#[test]
fn property_missing_required_options_multiple() {
    let registry = Arc::new(CommandRegistry::new());
    let formatter = ErrorFormatter::new(registry);

    let error = CliErrorType::MissingRequired {
        options: vec![
            "--target".to_string(),
            "--output".to_string(),
            "--mode".to_string(),
        ],
    };

    let output = formatter.format_error(error, Some("build"));

    // Property: Error message lists all missing options
    assert!(
        output.missing_options.is_some(),
        "Error output must include missing_options field"
    );

    let missing = output.missing_options.unwrap();
    assert_eq!(
        missing.len(),
        3,
        "Missing options list must include all 3 options"
    );

    assert!(
        missing.contains(&"--target".to_string()),
        "Missing options list must include --target"
    );
    assert!(
        missing.contains(&"--output".to_string()),
        "Missing options list must include --output"
    );
    assert!(
        missing.contains(&"--mode".to_string()),
        "Missing options list must include --mode"
    );

    // Property: Error message indicates multiple missing options
    assert!(
        output.message.contains("3 required options"),
        "Error message must indicate the number of missing options"
    );
}

/// Property 5: Missing Required Options Reporting - With Help Reference
///
/// For any command invocation missing required options,
/// the error message SHALL include a help reference.
///
/// **Feature: complete-cli-commands, Property 5: Missing Required Options Reporting**
/// **Validates: Requirements REQ-F6-1-3.3**
#[test]
fn property_missing_required_options_with_help_reference() {
    let registry = Arc::new(CommandRegistry::new());
    let formatter = ErrorFormatter::new(registry);

    let error = CliErrorType::MissingRequired {
        options: vec!["--input".to_string(), "--output".to_string()],
    };

    let output = formatter.format_error(error, Some("transform"));

    // Property: Error includes help reference
    assert!(
        output.help_reference.contains("transform --help"),
        "Error must reference the specific command's help"
    );

    // Property: Error includes suggestion
    assert!(
        !output.suggestion.is_empty(),
        "Error must include a suggestion"
    );
}

/// Property 4 & 5: Error Output Display Format
///
/// For any error output, the display format SHALL include all required information.
///
/// **Feature: complete-cli-commands, Property 4: Error Message Completeness**
/// **Feature: complete-cli-commands, Property 5: Missing Required Options Reporting**
/// **Validates: Requirements REQ-F6-1-3.1, REQ-F6-1-3.2, REQ-F6-1-3.3**
#[test]
fn property_error_output_display_format() {
    let registry = Arc::new(CommandRegistry::new());
    let formatter = ErrorFormatter::new(registry);

    let error = CliErrorType::MissingRequired {
        options: vec!["--target".to_string(), "--output".to_string()],
    };

    let output = formatter.format_error(error, Some("build"));

    // Property: Display format includes error message
    let display = format!("{}", output);
    assert!(
        display.contains("Error:"),
        "Display format must include 'Error:' prefix"
    );

    // Property: Display format includes missing options section
    assert!(
        display.contains("Missing required options:"),
        "Display format must include missing options section"
    );

    // Property: Display format includes suggestion
    assert!(
        display.contains("Suggestion:"),
        "Display format must include suggestion section"
    );

    // Property: Display format includes help reference
    assert!(
        display.contains("--help"),
        "Display format must include help reference"
    );
}

/// Property 4: Error Message Completeness - All Error Types
///
/// For any error type, the error message SHALL include problem, suggestion, and help reference.
///
/// **Feature: complete-cli-commands, Property 4: Error Message Completeness**
/// **Validates: Requirements REQ-F6-1-3.1, REQ-F6-1-3.2**
#[test]
fn property_error_message_completeness_all_types() {
    let registry = Arc::new(CommandRegistry::new());
    let formatter = ErrorFormatter::new(registry);

    let error_types = vec![
        CliErrorType::InvalidArgument {
            arg: "test".to_string(),
            reason: "invalid".to_string(),
        },
        CliErrorType::UnknownCommand {
            command: "test".to_string(),
        },
        CliErrorType::InvalidOptionValue {
            option: "--test".to_string(),
            value: "bad".to_string(),
            expected: "good".to_string(),
        },
        CliErrorType::MissingValue {
            option: "--test".to_string(),
        },
    ];

    for error in error_types {
        let output = formatter.format_error(error, Some("test"));

        // Property: Every error type includes a message
        assert!(
            !output.message.is_empty(),
            "Error message must not be empty"
        );

        // Property: Every error type includes a suggestion
        assert!(
            !output.suggestion.is_empty(),
            "Error suggestion must not be empty"
        );

        // Property: Every error type includes a help reference
        assert!(
            !output.help_reference.is_empty(),
            "Error help reference must not be empty"
        );

        // Property: Every error type includes a help command reference
        assert!(
            output.help_reference.contains("--help"),
            "Error help reference must mention --help"
        );
    }
}
