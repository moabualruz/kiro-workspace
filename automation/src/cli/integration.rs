/// CLI Integration Module
///
/// Wires together all CLI components (parser, registry, help, error, completion)
/// into a cohesive command-line interface.
/// Implements task 5: Integrate CLI components

use std::sync::Arc;
use crate::cli::{
    CommandRegistry, CommandMetadata, OptionMetadata, OptionValueType,
    HelpFormatter, ErrorFormatter, CompletionGenerator, Shell,
    CliErrorType,
};
use anyhow::Result;

/// CLI integration layer that coordinates all components
pub struct CliIntegration {
    registry: Arc<CommandRegistry>,
    help_formatter: HelpFormatter,
    error_formatter: ErrorFormatter,
    completion_generator: CompletionGenerator,
}

impl CliIntegration {
    /// Create a new CLI integration with a populated command registry
    pub fn new() -> Self {
        let registry = Arc::new(Self::build_registry());
        
        let help_formatter = HelpFormatter::new(registry.clone());
        let error_formatter = ErrorFormatter::new(registry.clone());
        let completion_generator = CompletionGenerator::new(registry.clone());

        CliIntegration {
            registry,
            help_formatter,
            error_formatter,
            completion_generator,
        }
    }

    /// Build the command registry with all available commands
    fn build_registry() -> CommandRegistry {
        let mut registry = CommandRegistry::new();

        // Project commands
        let project_create = CommandMetadata {
            name: "project create".to_string(),
            category: "Project".to_string(),
            description: "Create a new project".to_string(),
            long_description: Some("Create a new project with specified architecture and technology stack".to_string()),
            usage: "wst project create [OPTIONS]".to_string(),
            examples: vec![
                "wst project create --name my-api --architecture microservices --technology rust".to_string(),
                "wst project create --name my-web --technology typescript".to_string(),
            ],
            options: vec![
                OptionMetadata {
                    short: Some('n'),
                    long: "name".to_string(),
                    description: "Project name (kebab-case recommended)".to_string(),
                    required: false,
                    value_type: OptionValueType::String,
                    default_value: None,
                },
                OptionMetadata {
                    short: Some('a'),
                    long: "architecture".to_string(),
                    description: "Architecture type (microservices, monolith, serverless)".to_string(),
                    required: false,
                    value_type: OptionValueType::Choice(vec![
                        "microservices".to_string(),
                        "monolith".to_string(),
                        "serverless".to_string(),
                    ]),
                    default_value: None,
                },
                OptionMetadata {
                    short: Some('t'),
                    long: "technology".to_string(),
                    description: "Technology stack (rust, typescript, python, go)".to_string(),
                    required: false,
                    value_type: OptionValueType::Choice(vec![
                        "rust".to_string(),
                        "typescript".to_string(),
                        "python".to_string(),
                        "go".to_string(),
                    ]),
                    default_value: None,
                },
                OptionMetadata {
                    short: Some('w'),
                    long: "workspace-type".to_string(),
                    description: "Workspace type (personal, commercial, open-source)".to_string(),
                    required: false,
                    value_type: OptionValueType::Choice(vec![
                        "personal".to_string(),
                        "commercial".to_string(),
                        "open-source".to_string(),
                    ]),
                    default_value: None,
                },
            ],
        };
        registry.register(project_create).ok();

        let project_list = CommandMetadata {
            name: "project list".to_string(),
            category: "Project".to_string(),
            description: "List all projects".to_string(),
            long_description: Some("Display all projects in the workspace with optional filtering".to_string()),
            usage: "wst project list [OPTIONS]".to_string(),
            examples: vec![
                "wst project list".to_string(),
                "wst project list --filter my-".to_string(),
                "wst project list --detailed".to_string(),
            ],
            options: vec![
                OptionMetadata {
                    short: Some('f'),
                    long: "filter".to_string(),
                    description: "Filter by name pattern".to_string(),
                    required: false,
                    value_type: OptionValueType::String,
                    default_value: None,
                },
                OptionMetadata {
                    short: Some('d'),
                    long: "detailed".to_string(),
                    description: "Show detailed information".to_string(),
                    required: false,
                    value_type: OptionValueType::Flag,
                    default_value: None,
                },
            ],
        };
        registry.register(project_list).ok();

        let project_info = CommandMetadata {
            name: "project info".to_string(),
            category: "Project".to_string(),
            description: "Show project information".to_string(),
            long_description: Some("Display detailed information about a specific project".to_string()),
            usage: "wst project info <PROJECT>".to_string(),
            examples: vec![
                "wst project info my-api".to_string(),
            ],
            options: vec![],
        };
        registry.register(project_info).ok();

        let project_archive = CommandMetadata {
            name: "project archive".to_string(),
            category: "Project".to_string(),
            description: "Archive a project".to_string(),
            long_description: Some("Archive a project to remove it from active development".to_string()),
            usage: "wst project archive <PROJECT> [OPTIONS]".to_string(),
            examples: vec![
                "wst project archive my-api".to_string(),
                "wst project archive my-api --force".to_string(),
            ],
            options: vec![
                OptionMetadata {
                    short: None,
                    long: "force".to_string(),
                    description: "Skip confirmation".to_string(),
                    required: false,
                    value_type: OptionValueType::Flag,
                    default_value: None,
                },
            ],
        };
        registry.register(project_archive).ok();

        // Entity commands
        let entity_add = CommandMetadata {
            name: "entity add".to_string(),
            category: "Entity".to_string(),
            description: "Add a new entity to a project".to_string(),
            long_description: Some("Create a new entity (domain model) in a project".to_string()),
            usage: "wst entity add <PROJECT> [OPTIONS]".to_string(),
            examples: vec![
                "wst entity add my-api --name User".to_string(),
            ],
            options: vec![
                OptionMetadata {
                    short: Some('n'),
                    long: "name".to_string(),
                    description: "Entity name".to_string(),
                    required: false,
                    value_type: OptionValueType::String,
                    default_value: None,
                },
            ],
        };
        registry.register(entity_add).ok();

        let entity_list = CommandMetadata {
            name: "entity list".to_string(),
            category: "Entity".to_string(),
            description: "List entities in a project".to_string(),
            long_description: Some("Display all entities in a project".to_string()),
            usage: "wst entity list <PROJECT>".to_string(),
            examples: vec![
                "wst entity list my-api".to_string(),
            ],
            options: vec![],
        };
        registry.register(entity_list).ok();

        let entity_info = CommandMetadata {
            name: "entity info".to_string(),
            category: "Entity".to_string(),
            description: "Show entity information".to_string(),
            long_description: Some("Display detailed information about a specific entity".to_string()),
            usage: "wst entity info <PROJECT> <ENTITY>".to_string(),
            examples: vec![
                "wst entity info my-api User".to_string(),
            ],
            options: vec![],
        };
        registry.register(entity_info).ok();

        // Generate commands
        let generate_code = CommandMetadata {
            name: "generate code".to_string(),
            category: "Generate".to_string(),
            description: "Generate code for a project".to_string(),
            long_description: Some("Generate code based on project specifications".to_string()),
            usage: "wst generate code <PROJECT> [OPTIONS]".to_string(),
            examples: vec![
                "wst generate code my-api".to_string(),
                "wst generate code my-api --skip-validation".to_string(),
            ],
            options: vec![
                OptionMetadata {
                    short: None,
                    long: "skip-validation".to_string(),
                    description: "Skip validation".to_string(),
                    required: false,
                    value_type: OptionValueType::Flag,
                    default_value: None,
                },
                OptionMetadata {
                    short: None,
                    long: "skip-approval".to_string(),
                    description: "Skip approval".to_string(),
                    required: false,
                    value_type: OptionValueType::Flag,
                    default_value: None,
                },
            ],
        };
        registry.register(generate_code).ok();

        let generate_spec = CommandMetadata {
            name: "generate spec".to_string(),
            category: "Generate".to_string(),
            description: "Generate specifications".to_string(),
            long_description: Some("Generate specification documents for a project".to_string()),
            usage: "wst generate spec <PROJECT>".to_string(),
            examples: vec![
                "wst generate spec my-api".to_string(),
            ],
            options: vec![],
        };
        registry.register(generate_spec).ok();

        let generate_cicd = CommandMetadata {
            name: "generate cicd".to_string(),
            category: "Generate".to_string(),
            description: "Generate CI/CD configuration".to_string(),
            long_description: Some("Generate CI/CD pipeline configuration for a project".to_string()),
            usage: "wst generate cicd <PROJECT>".to_string(),
            examples: vec![
                "wst generate cicd my-api".to_string(),
            ],
            options: vec![],
        };
        registry.register(generate_cicd).ok();

        // Workspace commands
        let workspace_init = CommandMetadata {
            name: "workspace init".to_string(),
            category: "Workspace".to_string(),
            description: "Initialize a new workspace".to_string(),
            long_description: Some("Set up a new workspace for project management".to_string()),
            usage: "wst workspace init [OPTIONS]".to_string(),
            examples: vec![
                "wst workspace init --name my-workspace".to_string(),
            ],
            options: vec![
                OptionMetadata {
                    short: Some('n'),
                    long: "name".to_string(),
                    description: "Workspace name".to_string(),
                    required: false,
                    value_type: OptionValueType::String,
                    default_value: None,
                },
                OptionMetadata {
                    short: Some('t'),
                    long: "workspace-type".to_string(),
                    description: "Workspace type (personal, commercial, open-source)".to_string(),
                    required: false,
                    value_type: OptionValueType::Choice(vec![
                        "personal".to_string(),
                        "commercial".to_string(),
                        "open-source".to_string(),
                    ]),
                    default_value: None,
                },
            ],
        };
        registry.register(workspace_init).ok();

        let workspace_info = CommandMetadata {
            name: "workspace info".to_string(),
            category: "Workspace".to_string(),
            description: "Show workspace information".to_string(),
            long_description: Some("Display information about the current workspace".to_string()),
            usage: "wst workspace info".to_string(),
            examples: vec![
                "wst workspace info".to_string(),
            ],
            options: vec![],
        };
        registry.register(workspace_info).ok();

        let workspace_validate = CommandMetadata {
            name: "workspace validate".to_string(),
            category: "Workspace".to_string(),
            description: "Validate workspace integrity".to_string(),
            long_description: Some("Check workspace for consistency and integrity issues".to_string()),
            usage: "wst workspace validate [OPTIONS]".to_string(),
            examples: vec![
                "wst workspace validate".to_string(),
                "wst workspace validate --fix".to_string(),
            ],
            options: vec![
                OptionMetadata {
                    short: None,
                    long: "fix".to_string(),
                    description: "Fix issues automatically".to_string(),
                    required: false,
                    value_type: OptionValueType::Flag,
                    default_value: None,
                },
            ],
        };
        registry.register(workspace_validate).ok();

        // Dev commands
        let dev_test = CommandMetadata {
            name: "dev test".to_string(),
            category: "Dev".to_string(),
            description: "Run tests across projects".to_string(),
            long_description: Some("Execute tests for one or more projects".to_string()),
            usage: "wst dev test [OPTIONS]".to_string(),
            examples: vec![
                "wst dev test".to_string(),
                "wst dev test --filter my-api".to_string(),
            ],
            options: vec![
                OptionMetadata {
                    short: Some('f'),
                    long: "filter".to_string(),
                    description: "Filter projects by name".to_string(),
                    required: false,
                    value_type: OptionValueType::String,
                    default_value: None,
                },
                OptionMetadata {
                    short: None,
                    long: "stop-on-failure".to_string(),
                    description: "Stop on first failure".to_string(),
                    required: false,
                    value_type: OptionValueType::Flag,
                    default_value: None,
                },
            ],
        };
        registry.register(dev_test).ok();

        let dev_lint = CommandMetadata {
            name: "dev lint".to_string(),
            category: "Dev".to_string(),
            description: "Run linters across projects".to_string(),
            long_description: Some("Execute linters for one or more projects".to_string()),
            usage: "wst dev lint [OPTIONS]".to_string(),
            examples: vec![
                "wst dev lint".to_string(),
                "wst dev lint --fix".to_string(),
            ],
            options: vec![
                OptionMetadata {
                    short: Some('f'),
                    long: "filter".to_string(),
                    description: "Filter projects by name".to_string(),
                    required: false,
                    value_type: OptionValueType::String,
                    default_value: None,
                },
                OptionMetadata {
                    short: None,
                    long: "fix".to_string(),
                    description: "Auto-fix issues".to_string(),
                    required: false,
                    value_type: OptionValueType::Flag,
                    default_value: None,
                },
            ],
        };
        registry.register(dev_lint).ok();

        registry
    }

    /// Get the command registry
    pub fn registry(&self) -> &Arc<CommandRegistry> {
        &self.registry
    }

    /// Get the help formatter
    pub fn help_formatter(&self) -> &HelpFormatter {
        &self.help_formatter
    }

    /// Get the error formatter
    pub fn error_formatter(&self) -> &ErrorFormatter {
        &self.error_formatter
    }

    /// Get the completion generator
    pub fn completion_generator(&self) -> &CompletionGenerator {
        &self.completion_generator
    }

    /// Display help for a command
    /// 
    /// Implements REQ-F6-1-2.1: Display comprehensive help information
    pub fn display_help(&self, command: Option<&str>) -> Result<()> {
        if let Some(cmd) = command {
            let help = self.help_formatter.generate_command_help(cmd)
                .map_err(|e| anyhow::anyhow!(e))?;
            let formatted = self.help_formatter.format_help_output(&help);
            println!("{}", formatted);
        } else {
            // Display general help and command list
            println!("{}", HelpFormatter::format_general_help());
            println!("\n{}", self.help_formatter.format_command_list());
        }
        Ok(())
    }

    /// Display error with suggestions
    /// 
    /// Implements REQ-F6-1-3.1, REQ-F6-1-3.2, REQ-F6-1-3.3: Format and display errors
    pub fn display_error(&self, error: CliErrorType, command: Option<&str>) {
        let error_output = self.error_formatter.format_error(error, command);
        error_output.display();
    }

    /// Generate shell completion script
    /// 
    /// Implements REQ-F6-1-4.1, REQ-F6-1-4.2: Generate completion scripts
    pub fn generate_completion_script(&self, shell: Shell) -> String {
        self.completion_generator.generate_script(shell)
    }

    /// Get shell completion installation instructions
    /// 
    /// Implements REQ-F6-1-4.3: Provide installation instructions
    pub fn get_completion_instructions(&self, shell: Shell) -> String {
        self.completion_generator.get_installation_instructions(shell)
    }

    /// Validate command arguments
    /// 
    /// Implements REQ-F6-1-1.1: Validate arguments against command registry
    pub fn validate_command(&self, command: &str, provided_options: &[&str]) -> Result<(), Vec<String>> {
        self.registry.validate_required_options(command, provided_options)
    }

    /// Validate an option value
    pub fn validate_option_value(&self, command: &str, option: &str, value: &str) -> Result<(), String> {
        self.registry.validate_option_value(command, option, value)
    }
}

impl Default for CliIntegration {
    fn default() -> Self {
        Self::new()
    }
}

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
