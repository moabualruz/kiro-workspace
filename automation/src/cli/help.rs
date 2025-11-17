/// Help System Module
/// 
/// Provides comprehensive help formatting and documentation.
/// Implements Requirement 64 (CLI Command Specification) with help system.

use std::fmt;

/// Help formatter for CLI commands
pub struct HelpFormatter;

impl HelpFormatter {
    /// Format help for a command
    pub fn format_command_help(command: &str, description: &str, options: &[(&str, &str)], examples: &[(&str, &str)]) -> String {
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
            help.push_str("\n");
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
"#.to_string()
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
            help.push_str("\n");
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
    pub fn add_example(mut self, command: impl Into<String>, explanation: impl Into<String>) -> Self {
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
        let doc = CommandDoc::new("project create", "Create a new project")
            .add_example("wst project create --name my-api", "Create a new project named my-api");
        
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
}
