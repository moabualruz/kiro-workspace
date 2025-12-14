use crate::cli::registry::CommandRegistry;
/// Help System Module
///
/// Provides comprehensive help formatting and documentation.
/// Implements Requirements REQ-F6-1-2.1, REQ-F6-1-2.2, REQ-F6-1-2.3
/// for the Complete CLI Commands feature.
use std::fmt;
use std::sync::Arc;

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
        let cmd = self
            .registry
            .get(command_name)
            .ok_or_else(|| format!("Command '{}' not found", command_name))?;

        let mut options = Vec::new();

        // Separate required and optional options
        let required_opts = self
            .registry
            .get_required_options(command_name)
            .unwrap_or_default();
        let optional_opts = self
            .registry
            .get_optional_options(command_name)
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
