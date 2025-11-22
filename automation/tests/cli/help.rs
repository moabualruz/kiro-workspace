#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::registry::{CommandMetadata, OptionMetadata, OptionValueType};

    #[test]
    fn test_command_doc_creation() {
        let doc = CommandDoc::new("project create", "Create a new project");
        assert_eq!(doc.name, "project create");
        assert_eq!(doc.description, "Create a new project");
    }

    #[test]
    fn test_command_doc_with_options() {
        let doc = CommandDoc::new("project create", "Create a new project")
            .add_option("--name <NAME>", "Project name")
            .add_option("--architecture <ARCH>", "Architecture type");

        assert_eq!(doc.options.len(), 2);
    }

    #[test]
    fn test_command_doc_with_examples() {
        let doc = CommandDoc::new("project create", "Create a new project").add_example(
            "wst project create --name my-api",
            "Create a new project named my-api",
        );

        assert_eq!(doc.examples.len(), 1);
    }

    #[test]
    fn test_command_doc_format() {
        let doc = CommandDoc::new("project create", "Create a new project")
            .add_option("--name <NAME>", "Project name")
            .add_example("wst project create --name my-api", "Create a new project");

        let formatted = doc.format();
        assert!(formatted.contains("COMMAND: project create"));
        assert!(formatted.contains("DESCRIPTION: Create a new project"));
        assert!(formatted.contains("OPTIONS:"));
        assert!(formatted.contains("EXAMPLES:"));
    }

    #[test]
    fn test_general_help() {
        let help = HelpFormatter::format_general_help();
        assert!(help.contains("AutoHelper"));
        assert!(help.contains("COMMANDS:"));
        assert!(help.contains("OPTIONS:"));
    }

    #[test]
    fn test_help_formatter_creation() {
        let registry = Arc::new(CommandRegistry::new());
        let _formatter = HelpFormatter::new(registry);
        // Just verify it can be created
        assert!(true);
    }

    #[test]
    fn test_generate_command_help() {
        let mut registry = CommandRegistry::new();
        let cmd = CommandMetadata {
            name: "build".to_string(),
            category: "Build".to_string(),
            description: "Build the project".to_string(),
            long_description: Some("Detailed build description".to_string()),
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

        assert_eq!(help.command_name, "build");
        assert_eq!(help.description, "Build the project");
        assert_eq!(help.long_description, Some("Detailed build description".to_string()));
        assert_eq!(help.usage, "build [OPTIONS]");
        assert_eq!(help.examples.len(), 1);
        assert_eq!(help.options.len(), 1);
    }

    #[test]
    fn test_format_command_list() {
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

        let formatter = HelpFormatter::new(Arc::new(registry));
        let list = formatter.format_command_list();

        assert!(list.contains("Available Commands:"));
        assert!(list.contains("Build:"));
        assert!(list.contains("Test:"));
        assert!(list.contains("build"));
        assert!(list.contains("test"));
    }

    #[test]
    fn test_format_help_output_with_required_and_optional() {
        let help = HelpOutput {
            command_name: "build".to_string(),
            description: "Build the project".to_string(),
            long_description: Some("Detailed build description".to_string()),
            usage: "build [OPTIONS]".to_string(),
            options: vec![
                OptionHelp {
                    short: Some("-r".to_string()),
                    long: "--release".to_string(),
                    description: "Build in release mode".to_string(),
                    required: false,
                    value_type: "flag".to_string(),
                    default: None,
                },
                OptionHelp {
                    short: Some("-t".to_string()),
                    long: "--target".to_string(),
                    description: "Build target".to_string(),
                    required: true,
                    value_type: "string".to_string(),
                    default: None,
                },
            ],
            examples: vec!["build --release".to_string()],
        };

        let registry = Arc::new(CommandRegistry::new());
        let formatter = HelpFormatter::new(registry);
        let formatted = formatter.format_help_output(&help);

        assert!(formatted.contains("COMMAND: build"));
        assert!(formatted.contains("DESCRIPTION: Build the project"));
        assert!(formatted.contains("Detailed build description"));
        assert!(formatted.contains("USAGE:"));
        assert!(formatted.contains("build [OPTIONS]"));
        assert!(formatted.contains("OPTIONS:"));
        assert!(formatted.contains("REQUIRED:"));
        assert!(formatted.contains("OPTIONAL:"));
        assert!(formatted.contains("--target"));
        assert!(formatted.contains("--release"));
        assert!(formatted.contains("(required)"));
        assert!(formatted.contains("EXAMPLES:"));
        assert!(formatted.contains("build --release"));
    }

    #[test]
    fn test_format_help_output_distinguishes_required_optional() {
        let help = HelpOutput {
            command_name: "test".to_string(),
            description: "Run tests".to_string(),
            long_description: None,
            usage: "test [OPTIONS]".to_string(),
            options: vec![
                OptionHelp {
                    short: Some("-a".to_string()),
                    long: "--all".to_string(),
                    description: "Run all tests".to_string(),
                    required: false,
                    value_type: "flag".to_string(),
                    default: None,
                },
                OptionHelp {
                    short: Some("-f".to_string()),
                    long: "--filter".to_string(),
                    description: "Filter tests".to_string(),
                    required: true,
                    value_type: "string".to_string(),
                    default: None,
                },
            ],
            examples: vec![],
        };

        let registry = Arc::new(CommandRegistry::new());
        let formatter = HelpFormatter::new(registry);
        let formatted = formatter.format_help_output(&help);

        // Check that required and optional are visually distinguished
        let required_pos = formatted.find("REQUIRED:").expect("REQUIRED section not found");
        let optional_pos = formatted.find("OPTIONAL:").expect("OPTIONAL section not found");
        let filter_pos = formatted.find("--filter").expect("--filter not found");
        let all_pos = formatted.find("--all").expect("--all not found");

        // --filter should be in REQUIRED section
        assert!(filter_pos > required_pos && filter_pos < optional_pos);
        // --all should be in OPTIONAL section
        assert!(all_pos > optional_pos);
    }

    #[test]
    fn test_format_examples_section() {
        let registry = Arc::new(CommandRegistry::new());
        let _formatter = HelpFormatter::new(registry);

        let examples = vec![
            "build --release".to_string(),
            "build --target x86_64".to_string(),
        ];

        let formatted = _formatter.format_examples_section(&examples);

        assert!(formatted.contains("EXAMPLES:"));
        assert!(formatted.contains("build --release"));
        assert!(formatted.contains("build --target x86_64"));
        assert!(formatted.contains("$"));
    }

    #[test]
    fn test_format_examples_section_empty() {
        let registry = Arc::new(CommandRegistry::new());
        let formatter = HelpFormatter::new(registry);

        let examples: Vec<String> = vec![];
        let formatted = formatter.format_examples_section(&examples);

        assert_eq!(formatted, "");
    }

    #[test]
    fn test_format_detailed_command_list() {
        let mut registry = CommandRegistry::new();
        
        let cmd1 = CommandMetadata {
            name: "build".to_string(),
            category: "Build".to_string(),
            description: "Build the project".to_string(),
            long_description: Some("Compile and link the project".to_string()),
            usage: "build [OPTIONS]".to_string(),
            examples: vec![],
            options: vec![],
        };

        let cmd2 = CommandMetadata {
            name: "test".to_string(),
            category: "Test".to_string(),
            description: "Run tests".to_string(),
            long_description: Some("Execute all test suites".to_string()),
            usage: "test [OPTIONS]".to_string(),
            examples: vec![],
            options: vec![],
        };

        registry.register(cmd1).unwrap();
        registry.register(cmd2).unwrap();

        let formatter = HelpFormatter::new(Arc::new(registry));
        let list = formatter.format_detailed_command_list();

        assert!(list.contains("Available Commands:"));
        assert!(list.contains("Build"));
        assert!(list.contains("Test"));
        assert!(list.contains("build"));
        assert!(list.contains("test"));
        assert!(list.contains("Compile and link the project"));
        assert!(list.contains("Execute all test suites"));
    }

    #[test]
    fn test_help_output_with_default_values() {
        let help = HelpOutput {
            command_name: "config".to_string(),
            description: "Configure settings".to_string(),
            long_description: None,
            usage: "config [OPTIONS]".to_string(),
            options: vec![
                OptionHelp {
                    short: Some("-m".to_string()),
                    long: "--mode".to_string(),
                    description: "Operation mode".to_string(),
                    required: false,
                    value_type: "string".to_string(),
                    default: Some("auto".to_string()),
                },
            ],
            examples: vec![],
        };

        let registry = Arc::new(CommandRegistry::new());
        let formatter = HelpFormatter::new(registry);
        let formatted = formatter.format_help_output(&help);

        assert!(formatted.contains("[default: auto]"));
    }

    #[test]
    fn test_help_output_with_value_types() {
        let help = HelpOutput {
            command_name: "process".to_string(),
            description: "Process data".to_string(),
            long_description: None,
            usage: "process [OPTIONS]".to_string(),
            options: vec![
                OptionHelp {
                    short: Some("-i".to_string()),
                    long: "--input".to_string(),
                    description: "Input file".to_string(),
                    required: true,
                    value_type: "path".to_string(),
                    default: None,
                },
                OptionHelp {
                    short: Some("-n".to_string()),
                    long: "--count".to_string(),
                    description: "Number of items".to_string(),
                    required: false,
                    value_type: "integer".to_string(),
                    default: None,
                },
                OptionHelp {
                    short: Some("-v".to_string()),
                    long: "--verbose".to_string(),
                    description: "Verbose output".to_string(),
                    required: false,
                    value_type: "flag".to_string(),
                    default: None,
                },
            ],
            examples: vec![],
        };

        let registry = Arc::new(CommandRegistry::new());
        let formatter = HelpFormatter::new(registry);
        let formatted = formatter.format_help_output(&help);

        assert!(formatted.contains("<path>"));
        assert!(formatted.contains("<integer>"));
        // Flag should not have a value type
        assert!(formatted.contains("--verbose") && !formatted.contains("--verbose <"));
    }

    #[test]
    fn test_help_output_with_short_flags() {
        let help = HelpOutput {
            command_name: "archive".to_string(),
            description: "Archive files".to_string(),
            long_description: None,
            usage: "archive [OPTIONS]".to_string(),
            options: vec![
                OptionHelp {
                    short: Some("-c".to_string()),
                    long: "--compress".to_string(),
                    description: "Compress archive".to_string(),
                    required: false,
                    value_type: "flag".to_string(),
                    default: None,
                },
            ],
            examples: vec![],
        };

        let registry = Arc::new(CommandRegistry::new());
        let formatter = HelpFormatter::new(registry);
        let formatted = formatter.format_help_output(&help);

        assert!(formatted.contains("-c"));
        assert!(formatted.contains("--compress"));
    }

    #[test]
    fn test_help_output_without_short_flags() {
        let help = HelpOutput {
            command_name: "deploy".to_string(),
            description: "Deploy application".to_string(),
            long_description: None,
            usage: "deploy [OPTIONS]".to_string(),
            options: vec![
                OptionHelp {
                    short: None,
                    long: "--environment".to_string(),
                    description: "Target environment".to_string(),
                    required: true,
                    value_type: "string".to_string(),
                    default: None,
                },
            ],
            examples: vec![],
        };

        let registry = Arc::new(CommandRegistry::new());
        let formatter = HelpFormatter::new(registry);
        let formatted = formatter.format_help_output(&help);

        assert!(formatted.contains("--environment"));
        // Should not have a short flag
        assert!(!formatted.contains("-,"));
    }

    #[test]
    fn test_generate_command_help_not_found() {
        let registry = Arc::new(CommandRegistry::new());
        let formatter = HelpFormatter::new(registry);
        let result = formatter.generate_command_help("nonexistent");

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not found"));
    }

    #[test]
    fn test_format_command_list_empty_registry() {
        let registry = Arc::new(CommandRegistry::new());
        let formatter = HelpFormatter::new(registry);
        let list = formatter.format_command_list();

        assert!(list.contains("Available Commands:"));
    }

    #[test]
    fn test_format_detailed_command_list_empty_registry() {
        let registry = Arc::new(CommandRegistry::new());
        let formatter = HelpFormatter::new(registry);
        let list = formatter.format_detailed_command_list();

        assert!(list.contains("Available Commands:"));
    }
}

