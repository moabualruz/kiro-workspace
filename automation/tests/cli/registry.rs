#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_command() -> CommandMetadata {
        CommandMetadata {
            name: "test".to_string(),
            category: "Testing".to_string(),
            description: "Run tests".to_string(),
            long_description: Some("Run all tests in the project".to_string()),
            usage: "test [OPTIONS]".to_string(),
            examples: vec!["test --all".to_string()],
            options: vec![OptionMetadata {
                short: Some('a'),
                long: "all".to_string(),
                description: "Run all tests".to_string(),
                required: false,
                value_type: OptionValueType::Flag,
                default_value: None,
            }],
        }
    }

    #[test]
    fn test_register_command() {
        let mut registry = CommandRegistry::new();
        let cmd = create_test_command();
        assert!(registry.register(cmd).is_ok());
        assert_eq!(registry.count(), 1);
    }

    #[test]
    fn test_register_duplicate_command() {
        let mut registry = CommandRegistry::new();
        let cmd = create_test_command();
        assert!(registry.register(cmd.clone()).is_ok());
        assert!(registry.register(cmd).is_err());
    }

    #[test]
    fn test_get_command() {
        let mut registry = CommandRegistry::new();
        let cmd = create_test_command();
        registry.register(cmd.clone()).unwrap();
        assert!(registry.get("test").is_some());
        assert!(registry.get("nonexistent").is_none());
    }

    #[test]
    fn test_list_all_commands() {
        let mut registry = CommandRegistry::new();
        registry.register(create_test_command()).unwrap();

        let mut cmd2 = create_test_command();
        cmd2.name = "build".to_string();
        registry.register(cmd2).unwrap();

        let all = registry.list_all();
        assert_eq!(all.len(), 2);
    }

    #[test]
    fn test_list_by_category() {
        let mut registry = CommandRegistry::new();
        registry.register(create_test_command()).unwrap();

        let mut cmd2 = create_test_command();
        cmd2.name = "build".to_string();
        cmd2.category = "Building".to_string();
        registry.register(cmd2).unwrap();

        let testing = registry.list_by_category("Testing");
        assert_eq!(testing.len(), 1);
        assert_eq!(testing[0].name, "test");
    }

    #[test]
    fn test_find_option() {
        let mut registry = CommandRegistry::new();
        registry.register(create_test_command()).unwrap();

        let opt = registry.find_option("test", "all");
        assert!(opt.is_some());
        assert_eq!(opt.unwrap().long, "all");
    }

    #[test]
    fn test_validate_command_empty_name() {
        let cmd = CommandMetadata {
            name: "".to_string(),
            category: "Test".to_string(),
            description: "Test".to_string(),
            long_description: None,
            usage: "test".to_string(),
            examples: vec![],
            options: vec![],
        };
        assert!(cmd.validate().is_err());
    }

    #[test]
    fn test_validate_command_empty_category() {
        let cmd = CommandMetadata {
            name: "test".to_string(),
            category: "".to_string(),
            description: "Test".to_string(),
            long_description: None,
            usage: "test".to_string(),
            examples: vec![],
            options: vec![],
        };
        assert!(cmd.validate().is_err());
    }

    #[test]
    fn test_validate_command_empty_description() {
        let cmd = CommandMetadata {
            name: "test".to_string(),
            category: "Test".to_string(),
            description: "".to_string(),
            long_description: None,
            usage: "test".to_string(),
            examples: vec![],
            options: vec![],
        };
        assert!(cmd.validate().is_err());
    }

    #[test]
    fn test_validate_command_empty_usage() {
        let cmd = CommandMetadata {
            name: "test".to_string(),
            category: "Test".to_string(),
            description: "Test".to_string(),
            long_description: None,
            usage: "".to_string(),
            examples: vec![],
            options: vec![],
        };
        assert!(cmd.validate().is_err());
    }

    #[test]
    fn test_validate_option_empty_long() {
        let cmd = CommandMetadata {
            name: "test".to_string(),
            category: "Test".to_string(),
            description: "Test".to_string(),
            long_description: None,
            usage: "test".to_string(),
            examples: vec![],
            options: vec![OptionMetadata {
                short: None,
                long: "".to_string(),
                description: "Test".to_string(),
                required: false,
                value_type: OptionValueType::Flag,
                default_value: None,
            }],
        };
        assert!(cmd.validate().is_err());
    }

    #[test]
    fn test_validate_option_empty_description() {
        let cmd = CommandMetadata {
            name: "test".to_string(),
            category: "Test".to_string(),
            description: "Test".to_string(),
            long_description: None,
            usage: "test".to_string(),
            examples: vec![],
            options: vec![OptionMetadata {
                short: None,
                long: "all".to_string(),
                description: "".to_string(),
                required: false,
                value_type: OptionValueType::Flag,
                default_value: None,
            }],
        };
        assert!(cmd.validate().is_err());
    }

    #[test]
    fn test_get_categories() {
        let mut registry = CommandRegistry::new();
        registry.register(create_test_command()).unwrap();

        let mut cmd2 = create_test_command();
        cmd2.name = "build".to_string();
        cmd2.category = "Building".to_string();
        registry.register(cmd2).unwrap();

        let categories = registry.get_categories();
        assert_eq!(categories.len(), 2);
        assert!(categories.contains(&"Testing".to_string()));
        assert!(categories.contains(&"Building".to_string()));
    }

    #[test]
    fn test_validate_required_options_all_provided() {
        let mut registry = CommandRegistry::new();
        let mut cmd = create_test_command();
        cmd.options.push(OptionMetadata {
            short: Some('r'),
            long: "required".to_string(),
            description: "Required option".to_string(),
            required: true,
            value_type: OptionValueType::String,
            default_value: None,
        });
        registry.register(cmd).unwrap();

        let result = registry.validate_required_options("test", &["required", "all"]);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_required_options_missing() {
        let mut registry = CommandRegistry::new();
        let mut cmd = create_test_command();
        cmd.options.push(OptionMetadata {
            short: Some('r'),
            long: "required".to_string(),
            description: "Required option".to_string(),
            required: true,
            value_type: OptionValueType::String,
            default_value: None,
        });
        registry.register(cmd).unwrap();

        let result = registry.validate_required_options("test", &["all"]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), vec!["required".to_string()]);
    }

    #[test]
    fn test_validate_option_value_integer_valid() {
        let mut registry = CommandRegistry::new();
        let mut cmd = create_test_command();
        cmd.options.push(OptionMetadata {
            short: Some('n'),
            long: "number".to_string(),
            description: "A number".to_string(),
            required: false,
            value_type: OptionValueType::Integer,
            default_value: None,
        });
        registry.register(cmd).unwrap();

        let result = registry.validate_option_value("test", "number", "42");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_option_value_integer_invalid() {
        let mut registry = CommandRegistry::new();
        let mut cmd = create_test_command();
        cmd.options.push(OptionMetadata {
            short: Some('n'),
            long: "number".to_string(),
            description: "A number".to_string(),
            required: false,
            value_type: OptionValueType::Integer,
            default_value: None,
        });
        registry.register(cmd).unwrap();

        let result = registry.validate_option_value("test", "number", "not_a_number");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_option_value_choice_valid() {
        let mut registry = CommandRegistry::new();
        let mut cmd = create_test_command();
        cmd.options.push(OptionMetadata {
            short: Some('m'),
            long: "mode".to_string(),
            description: "Mode".to_string(),
            required: false,
            value_type: OptionValueType::Choice(vec![
                "debug".to_string(),
                "release".to_string(),
            ]),
            default_value: None,
        });
        registry.register(cmd).unwrap();

        let result = registry.validate_option_value("test", "mode", "debug");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_option_value_choice_invalid() {
        let mut registry = CommandRegistry::new();
        let mut cmd = create_test_command();
        cmd.options.push(OptionMetadata {
            short: Some('m'),
            long: "mode".to_string(),
            description: "Mode".to_string(),
            required: false,
            value_type: OptionValueType::Choice(vec![
                "debug".to_string(),
                "release".to_string(),
            ]),
            default_value: None,
        });
        registry.register(cmd).unwrap();

        let result = registry.validate_option_value("test", "mode", "invalid");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_required_options() {
        let mut registry = CommandRegistry::new();
        let mut cmd = create_test_command();
        cmd.options.push(OptionMetadata {
            short: Some('r'),
            long: "required".to_string(),
            description: "Required option".to_string(),
            required: true,
            value_type: OptionValueType::String,
            default_value: None,
        });
        registry.register(cmd).unwrap();

        let required = registry.get_required_options("test");
        assert!(required.is_some());
        assert_eq!(required.unwrap().len(), 1);
    }

    #[test]
    fn test_get_optional_options() {
        let mut registry = CommandRegistry::new();
        registry.register(create_test_command()).unwrap();

        let optional = registry.get_optional_options("test");
        assert!(optional.is_some());
        assert_eq!(optional.unwrap().len(), 1);
    }
}

