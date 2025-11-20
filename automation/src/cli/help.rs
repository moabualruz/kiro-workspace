/// Help System Module
///
/// Provides comprehensive help formatting and documentation.
/// Implements Requirements REQ-F6-1-2.1, REQ-F6-1-2.2, REQ-F6-1-2.3
/// for the Complete CLI Commands feature.
use std::fmt;
use std::sync::Arc;
use crate::cli::registry::CommandRegistry;

/// Output structure for formatted help information
#[derive(Debug, Clone)]
pub struct HelpOutput {
    pub command_name: String,
    pub description: String,
    pub long_description: Option<String>,
    pub usage: String,
    pub options: Vec<OptionHelp>,
    pub examples: Vec<String>,
}

/// Formatted option information for help display
#[derive(Debug, Clone)]
pub struct OptionHelp {
    pub short: Option<String>,
    pub long: String,
    pub description: String,
    pub required: bool,
    pub value_type: String,
    pub default: Option<String>,
}

/// Help formatter for CLI commands
/// 
/// Implements REQ-F6-1-2.1: Comprehensive help information including
/// command description, usage syntax, available options, and examples.
pub struct HelpFormatter {
    registry: Arc<CommandRegistry>,
}

impl HelpFormatter {
    /// Create a new HelpFormatter with a command registry reference
    /// 
    /// Implements REQ-F6-1-2.1: HelpFormatter with registry reference
    pub fn new(registry: Arc<CommandRegistry>) -> Self {
        HelpFormatter { registry }
    }

    /// Format help for a command
    pub fn format_command_help(
        command: &str,
        description: &str,
        options: &[(&str, &str)],
        examples: &[(&str, &str)],
    ) -> String {
        let mut help = String::new();

        // Command name and description
        help.push_str(&format!("COMMAND: {}\n", command));
        help.push_str(&format!("DESCRIPTION: {}\n\n", description));

        // Options
        if !options.is_empty() {
            help.push_str("OPTIONS:\n");
            for (option, desc) in options {
                help.push_str(&format!("  {}  {}\n", option, desc));
            }
            help.push('\n');
        }

        // Examples
        if !examples.is_empty() {
            help.push_str("EXAMPLES:\n");
            for (example, explanation) in examples {
                help.push_str(&format!("  $ {}\n", example));
                help.push_str(&format!("    {}\n\n", explanation));
            }
        }

        help
    }

    /// Generate help output for a command from the registry
    /// 
    /// Implements REQ-F6-1-2.1: Generate command description section,
    /// usage syntax section, and options section with descriptions
    pub fn generate_command_help(&self, command_name: &str) -> Result<HelpOutput, String> {
        let cmd = self.registry.get(command_name)
            .ok_or_else(|| format!("Command '{}' not found", command_name))?;

        let mut options = Vec::new();

        // Separate required and optional options
        let required_opts = self.registry.get_required_options(command_name)
            .unwrap_or_default();
        let optional_opts = self.registry.get_optional_options(command_name)
            .unwrap_or_default();

        // Add required options first
        for opt in required_opts {
            options.push(OptionHelp {
                short: opt.short.map(|c| format!("-{}", c)),
                long: format!("--{}", opt.long),
                description: opt.description.clone(),
                required: true,
                value_type: opt.value_type.as_str().to_string(),
                default: opt.default_value.clone(),
            });
        }

        // Add optional options
        for opt in optional_opts {
            options.push(OptionHelp {
                short: opt.short.map(|c| format!("-{}", c)),
                long: format!("--{}", opt.long),
                description: opt.description.clone(),
                required: false,
                value_type: opt.value_type.as_str().to_string(),
                default: opt.default_value.clone(),
            });
        }

        Ok(HelpOutput {
            command_name: cmd.name.clone(),
            description: cmd.description.clone(),
            long_description: cmd.long_description.clone(),
            usage: cmd.usage.clone(),
            options,
            examples: cmd.examples.clone(),
        })
    }

    /// Format help output as a displayable string
    /// 
    /// Implements REQ-F6-1-2.1: Generate command description section,
    /// usage syntax section, and options section with descriptions
    /// Implements REQ-F6-1-2.2: Distinguish required vs optional options visually
    pub fn format_help_output(&self, help: &HelpOutput) -> String {
        let mut output = String::new();

        // Command name and description
        output.push_str(&format!("COMMAND: {}\n", help.command_name));
        output.push_str(&format!("DESCRIPTION: {}\n", help.description));

        // Long description if available
        if let Some(long_desc) = &help.long_description {
            output.push_str(&format!("\n{}\n", long_desc));
        }

        // Usage section
        output.push_str(&format!("\nUSAGE:\n  {}\n", help.usage));

        // Options section
        if !help.options.is_empty() {
            output.push_str("\nOPTIONS:\n");

            // Separate required and optional for display
            let required: Vec<_> = help.options.iter().filter(|o| o.required).collect();
            let optional: Vec<_> = help.options.iter().filter(|o| !o.required).collect();

            // Display required options first with visual distinction
            if !required.is_empty() {
                output.push_str("  REQUIRED:\n");
                for opt in required {
                    output.push_str(&self.format_option(opt, true));
                }
            }

            // Display optional options
            if !optional.is_empty() {
                output.push_str("  OPTIONAL:\n");
                for opt in optional {
                    output.push_str(&self.format_option(opt, false));
                }
            }
        }

        // Examples section
        if !help.examples.is_empty() {
            output.push_str("\nEXAMPLES:\n");
            for example in &help.examples {
                output.push_str(&format!("  $ {}\n", example));
            }
        }

        output
    }

    /// Format a single option for display
    fn format_option(&self, opt: &OptionHelp, required: bool) -> String {
        let mut line = String::from("    ");

        // Add short flag if present
        if let Some(short) = &opt.short {
            line.push_str(&format!("{}, ", short));
        }

        // Add long flag
        line.push_str(&opt.long);

        // Add value type if not a flag
        if opt.value_type != "flag" {
            line.push_str(&format!(" <{}>", opt.value_type));
        }

        // Add description
        line.push_str(&format!("  {}", opt.description));

        // Add default value if present
        if let Some(default) = &opt.default {
            line.push_str(&format!(" [default: {}]", default));
        }

        // Add required indicator
        if required {
            line.push_str(" (required)");
        }

        line.push('\n');
        line
    }

    /// Format examples section for display
    /// 
    /// Implements REQ-F6-1-2.3: Add examples section to help output,
    /// format examples with descriptions, include expected output when available
    pub fn format_examples_section(&self, examples: &[String]) -> String {
        if examples.is_empty() {
            return String::new();
        }

        let mut output = String::from("EXAMPLES:\n");
        for example in examples {
            output.push_str(&format!("  $ {}\n", example));
        }
        output.push('\n');
        output
    }

    /// Format the command list for display
    /// 
    /// Implements REQ-F6-1-1.1 and REQ-F6-1-1.2: Display all commands
    /// with categories and descriptions, organized by category
    pub fn format_command_list(&self) -> String {
        let mut output = String::new();
        output.push_str("Available Commands:\n\n");

        let categories = self.registry.get_categories();

        for category in categories {
            output.push_str(&format!("{}:\n", category));
            let commands = self.registry.list_by_category(&category);

            for cmd in commands {
                output.push_str(&format!("  {:<20} {}\n", cmd.name, cmd.description));
            }
            output.push('\n');
        }

        output
    }

    /// Format command list with detailed information
    /// 
    /// Implements REQ-F6-1-1.1 and REQ-F6-1-1.2: Display all commands
    /// organized by category with name, category, and description
    pub fn format_detailed_command_list(&self) -> String {
        let mut output = String::new();
        output.push_str("Available Commands:\n");
        output.push_str("===================\n\n");

        let categories = self.registry.get_categories();

        for category in categories {
            output.push_str(&format!("{}\n", category));
            output.push_str(&"-".repeat(category.len()));
            output.push('\n');

            let commands = self.registry.list_by_category(&category);

            for cmd in commands {
                output.push_str(&format!("  {:<20} {}\n", cmd.name, cmd.description));
                if let Some(long_desc) = &cmd.long_description {
                    output.push_str(&format!("                     {}\n", long_desc));
                }
            }
            output.push('\n');
        }

        output
    }

    /// Format general help
    pub fn format_general_help() -> String {
        r#"AutoHelper - Workspace Automation Workflows

USAGE:
  wst [OPTIONS] <COMMAND> [ARGS]

COMMANDS:
  project     Project management (create, list, info, archive)
  entity      Entity management (add, list, info)
  generate    Code generation (code, spec, cicd)
  workspace   Workspace management (init, info, validate)
  dev         Development tools (test, lint, diff)
  spec        Specification management (review, approve)

OPTIONS:
  -v, --verbose              Enable verbose output
  --format <FORMAT>          Output format: text (default) or json
  -h, --help                 Print help information
  -V, --version              Print version information

EXAMPLES:
  # Create a new project
  wst project create --name my-api --architecture microservices

  # Add an entity to a project
  wst entity add my-api --name User

  # Generate code for a project
  wst generate code my-api

  # Run tests across all projects
  wst dev test

  # Show help for a specific command
  wst project create --help

For more information, visit: https://github.com/autohelper/workspace-automation
"#
        .to_string()
    }

    /// Format error help with suggestions
    pub fn format_error_help(error: &str, suggestions: &[&str]) -> String {
        let mut help = String::new();

        help.push_str(&format!("Error: {}\n\n", error));

        if !suggestions.is_empty() {
            help.push_str("Suggestions:\n");
            for (i, suggestion) in suggestions.iter().enumerate() {
                help.push_str(&format!("  {}. {}\n", i + 1, suggestion));
            }
            help.push('\n');
        }

        help.push_str("Use --help for more information.\n");
        help
    }
}

/// Command documentation
pub struct CommandDoc {
    pub name: String,
    pub description: String,
    pub long_description: Option<String>,
    pub options: Vec<(String, String)>,
    pub examples: Vec<(String, String)>,
}

impl CommandDoc {
    /// Create a new command documentation
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            long_description: None,
            options: Vec::new(),
            examples: Vec::new(),
        }
    }

    /// Add long description
    pub fn with_long_description(mut self, desc: impl Into<String>) -> Self {
        self.long_description = Some(desc.into());
        self
    }

    /// Add an option
    pub fn add_option(mut self, flag: impl Into<String>, description: impl Into<String>) -> Self {
        self.options.push((flag.into(), description.into()));
        self
    }

    /// Add an example
    pub fn add_example(
        mut self,
        command: impl Into<String>,
        explanation: impl Into<String>,
    ) -> Self {
        self.examples.push((command.into(), explanation.into()));
        self
    }

    /// Format as help text
    pub fn format(&self) -> String {
        let mut help = String::new();

        help.push_str(&format!("COMMAND: {}\n", self.name));
        help.push_str(&format!("DESCRIPTION: {}\n", self.description));

        if let Some(long_desc) = &self.long_description {
            help.push_str(&format!("\n{}\n", long_desc));
        }

        if !self.options.is_empty() {
            help.push_str("\nOPTIONS:\n");
            for (flag, desc) in &self.options {
                help.push_str(&format!("  {}  {}\n", flag, desc));
            }
        }

        if !self.examples.is_empty() {
            help.push_str("\nEXAMPLES:\n");
            for (cmd, explanation) in &self.examples {
                help.push_str(&format!("  $ {}\n", cmd));
                help.push_str(&format!("    {}\n\n", explanation));
            }
        }

        help
    }
}

impl fmt::Display for CommandDoc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.format())
    }
}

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
