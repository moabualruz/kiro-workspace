#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::registry::CommandMetadata;

    #[test]
    fn test_error_code_values() {
        assert_eq!(CliErrorCode::Success.code(), 0);
        assert_eq!(CliErrorCode::GeneralError.code(), 1);
        assert_eq!(CliErrorCode::InvalidArguments.code(), 2);
        assert_eq!(CliErrorCode::PermissionDenied.code(), 4);
    }

    #[test]
    fn test_error_code_description() {
        assert_eq!(CliErrorCode::Success.description(), "Success");
        assert_eq!(
            CliErrorCode::InvalidArguments.description(),
            "Invalid arguments"
        );
    }

    #[test]
    fn test_cli_error_creation() {
        let err = CliError::new(CliErrorCode::InvalidArguments, "Missing required argument");
        assert_eq!(err.code, CliErrorCode::InvalidArguments);
        assert_eq!(err.message, "Missing required argument");
        assert!(err.context.is_none());
        assert!(err.suggestion.is_none());
    }

    #[test]
    fn test_cli_error_with_context() {
        let err = CliError::new(CliErrorCode::NotFound, "Project not found")
            .with_context("Project: my-api")
            .with_suggestion("Use 'wst project list' to see available projects");

        assert_eq!(err.context, Some("Project: my-api".to_string()));
        assert_eq!(
            err.suggestion,
            Some("Use 'wst project list' to see available projects".to_string())
        );
    }

    #[test]
    fn test_cli_error_display() {
        let err = CliError::new(CliErrorCode::InvalidArguments, "Missing argument")
            .with_context("Command: project create")
            .with_suggestion("Use --help for usage information");

        let display = format!("{}", err);
        assert!(display.contains("Invalid arguments"));
        assert!(display.contains("Missing argument"));
        assert!(display.contains("Command: project create"));
        assert!(display.contains("Use --help for usage information"));
    }

    #[test]
    fn test_error_formatter_creation() {
        let registry = Arc::new(CommandRegistry::new());
        let _formatter = ErrorFormatter::new(registry);
        assert!(true);
    }

    fn create_test_command() -> CommandMetadata {
        CommandMetadata {
            name: "build".to_string(),
            category: "Build".to_string(),
            description: "Build the project".to_string(),
            long_description: None,
            usage: "build [OPTIONS]".to_string(),
            examples: vec![],
            options: vec![],
        }
    }

    #[test]
    fn test_format_invalid_argument_error() {
        let registry = Arc::new(CommandRegistry::new());
        let formatter = ErrorFormatter::new(registry);
        
        let error = CliErrorType::InvalidArgument {
            arg: "invalid-arg".to_string(),
            reason: "not recognized".to_string(),
        };
        
        let output = formatter.format_error(error, Some("build"));
        
        assert_eq!(output.error_type, "InvalidArgument");
        assert!(output.message.contains("invalid-arg"));
        assert!(output.message.contains("not recognized"));
        assert!(output.suggestion.contains("build"));
        assert!(output.help_reference.contains("build --help"));
    }

    #[test]
    fn test_format_missing_required_error_single_option() {
        let registry = Arc::new(CommandRegistry::new());
        let formatter = ErrorFormatter::new(registry);
        
        let error = CliErrorType::MissingRequired {
            options: vec!["--target".to_string()],
        };
        
        let output = formatter.format_error(error, Some("build"));
        
        assert_eq!(output.error_type, "MissingRequired");
        assert!(output.message.contains("--target"));
        assert!(output.missing_options.is_some());
        assert_eq!(output.missing_options.unwrap(), vec!["--target".to_string()]);
        assert!(output.help_reference.contains("build --help"));
    }

    #[test]
    fn test_format_missing_required_error_multiple_options() {
        let registry = Arc::new(CommandRegistry::new());
        let formatter = ErrorFormatter::new(registry);
        
        let error = CliErrorType::MissingRequired {
            options: vec!["--target".to_string(), "--output".to_string()],
        };
        
        let output = formatter.format_error(error, Some("build"));
        
        assert_eq!(output.error_type, "MissingRequired");
        assert!(output.message.contains("2 required options"));
        assert!(output.missing_options.is_some());
        let missing = output.missing_options.unwrap();
        assert_eq!(missing.len(), 2);
        assert!(missing.contains(&"--target".to_string()));
        assert!(missing.contains(&"--output".to_string()));
    }

    #[test]
    fn test_format_unknown_command_error() {
        let registry = Arc::new(CommandRegistry::new());
        let formatter = ErrorFormatter::new(registry);
        
        let error = CliErrorType::UnknownCommand {
            command: "bild".to_string(),
        };
        
        let output = formatter.format_error(error, None);
        
        assert_eq!(output.error_type, "UnknownCommand");
        assert!(output.message.contains("bild"));
        assert!(output.help_reference.contains("--help"));
    }

    #[test]
    fn test_format_invalid_option_value_error() {
        let registry = Arc::new(CommandRegistry::new());
        let formatter = ErrorFormatter::new(registry);
        
        let error = CliErrorType::InvalidOptionValue {
            option: "--count".to_string(),
            value: "abc".to_string(),
            expected: "integer".to_string(),
        };
        
        let output = formatter.format_error(error, Some("process"));
        
        assert_eq!(output.error_type, "InvalidOptionValue");
        assert!(output.message.contains("abc"));
        assert!(output.message.contains("--count"));
        assert!(output.message.contains("integer"));
        assert!(output.help_reference.contains("process --help"));
    }

    #[test]
    fn test_format_missing_value_error() {
        let registry = Arc::new(CommandRegistry::new());
        let formatter = ErrorFormatter::new(registry);
        
        let error = CliErrorType::MissingValue {
            option: "--output".to_string(),
        };
        
        let output = formatter.format_error(error, Some("generate"));
        
        assert_eq!(output.error_type, "MissingValue");
        assert!(output.message.contains("--output"));
        assert!(output.help_reference.contains("generate --help"));
    }

    #[test]
    fn test_error_output_display() {
        let output = ErrorOutput {
            error_type: "InvalidArgument".to_string(),
            message: "Invalid argument".to_string(),
            suggestion: "Try this instead".to_string(),
            help_reference: "Run --help for more info".to_string(),
            missing_options: None,
        };
        
        let display = format!("{}", output);
        assert!(display.contains("Error: Invalid argument"));
        assert!(display.contains("Try this instead"));
        assert!(display.contains("Run --help for more info"));
    }

    #[test]
    fn test_error_output_display_with_missing_options() {
        let output = ErrorOutput {
            error_type: "MissingRequired".to_string(),
            message: "Missing required options".to_string(),
            suggestion: "Provide all required options".to_string(),
            help_reference: "Run --help for more info".to_string(),
            missing_options: Some(vec!["--target".to_string(), "--output".to_string()]),
        };
        
        let display = format!("{}", output);
        assert!(display.contains("Error: Missing required options"));
        assert!(display.contains("Missing required options:"));
        assert!(display.contains("--target"));
        assert!(display.contains("--output"));
    }

    #[test]
    fn test_levenshtein_distance_identical() {
        assert_eq!(levenshtein_distance("build", "build"), 0);
    }

    #[test]
    fn test_levenshtein_distance_one_char_diff() {
        assert_eq!(levenshtein_distance("build", "bild"), 1);
    }

    #[test]
    fn test_levenshtein_distance_empty_strings() {
        assert_eq!(levenshtein_distance("", ""), 0);
        assert_eq!(levenshtein_distance("build", ""), 5);
        assert_eq!(levenshtein_distance("", "build"), 5);
    }

    #[test]
    fn test_find_similar_commands_exact_match() {
        let mut registry = CommandRegistry::new();
        let cmd = CommandMetadata {
            name: "build".to_string(),
            category: "Build".to_string(),
            description: "Build the project".to_string(),
            long_description: None,
            usage: "build [OPTIONS]".to_string(),
            examples: vec![],
            options: vec![],
        };
        registry.register(cmd).unwrap();
        
        let formatter = ErrorFormatter::new(Arc::new(registry));
        let similar = formatter.find_similar_commands("build");
        
        assert!(similar.is_some());
        assert_eq!(similar.unwrap(), vec!["build".to_string()]);
    }

    #[test]
    fn test_find_similar_commands_fuzzy_match() {
        let mut registry = CommandRegistry::new();
        let cmd = CommandMetadata {
            name: "build".to_string(),
            category: "Build".to_string(),
            description: "Build the project".to_string(),
            long_description: None,
            usage: "build [OPTIONS]".to_string(),
            examples: vec![],
            options: vec![],
        };
        registry.register(cmd).unwrap();
        
        let formatter = ErrorFormatter::new(Arc::new(registry));
        let similar = formatter.find_similar_commands("bild");
        
        assert!(similar.is_some());
        assert_eq!(similar.unwrap(), vec!["build".to_string()]);
    }

    #[test]
    fn test_find_similar_commands_prefix_match() {
        let mut registry = CommandRegistry::new();
        let cmd = CommandMetadata {
            name: "build".to_string(),
            category: "Build".to_string(),
            description: "Build the project".to_string(),
            long_description: None,
            usage: "build [OPTIONS]".to_string(),
            examples: vec![],
            options: vec![],
        };
        registry.register(cmd).unwrap();
        
        let formatter = ErrorFormatter::new(Arc::new(registry));
        let similar = formatter.find_similar_commands("bui");
        
        assert!(similar.is_some());
        assert_eq!(similar.unwrap(), vec!["build".to_string()]);
    }

    #[test]
    fn test_find_similar_commands_no_match() {
        let registry = Arc::new(CommandRegistry::new());
        let formatter = ErrorFormatter::new(registry);
        let similar = formatter.find_similar_commands("xyz");
        
        assert!(similar.is_none());
    }

    #[test]
    fn test_find_similar_commands_multiple_matches() {
        let mut registry = CommandRegistry::new();
        
        let cmd1 = CommandMetadata {
            name: "build".to_string(),
            category: "Build".to_string(),
            description: "Build the project".to_string(),
            long_description: None,
            usage: "build [OPTIONS]".to_string(),
            examples: vec![],
            options: vec![],
        };
        
        let cmd2 = CommandMetadata {
            name: "test".to_string(),
            category: "Test".to_string(),
            description: "Run tests".to_string(),
            long_description: None,
            usage: "test [OPTIONS]".to_string(),
            examples: vec![],
            options: vec![],
        };
        
        registry.register(cmd1).unwrap();
        registry.register(cmd2).unwrap();
        
        let formatter = ErrorFormatter::new(Arc::new(registry));
        let similar = formatter.find_similar_commands("b");
        
        assert!(similar.is_some());
        let matches = similar.unwrap();
        assert!(matches.contains(&"build".to_string()));
    }
}

