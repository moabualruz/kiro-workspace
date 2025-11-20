/// CLI Error Handling Module
///
/// Provides standardized error codes and messages for CLI operations.
/// Implements Requirement 64 (CLI Command Specification) with standardized error codes.
/// Implements Requirements REQ-F6-1-3.1, REQ-F6-1-3.2, REQ-F6-1-3.3 for error handling.
use std::fmt;
use std::process;
use std::sync::Arc;
use crate::cli::registry::CommandRegistry;

/// CLI error codes
///
/// Standardized exit codes for different error scenarios.
/// Follows Unix conventions and provides machine-readable error classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliErrorCode {
    /// Success (exit code 0)
    Success = 0,

    /// General error (exit code 1)
    GeneralError = 1,

    /// Invalid arguments (exit code 2)
    InvalidArguments = 2,

    /// Command not found (exit code 3)
    CommandNotFound = 3,

    /// Permission denied (exit code 4)
    PermissionDenied = 4,

    /// Resource not found (exit code 5)
    NotFound = 5,

    /// Invalid state (exit code 6)
    InvalidState = 6,

    /// Validation failed (exit code 7)
    ValidationFailed = 7,

    /// Approval required (exit code 8)
    ApprovalRequired = 8,

    /// Conflict detected (exit code 9)
    Conflict = 9,

    /// Timeout (exit code 10)
    Timeout = 10,

    /// IO error (exit code 11)
    IoError = 11,

    /// Configuration error (exit code 12)
    ConfigError = 12,

    /// Workspace error (exit code 13)
    WorkspaceError = 13,

    /// Project error (exit code 14)
    ProjectError = 14,

    /// Generation error (exit code 15)
    GenerationError = 15,

    /// Governance error (exit code 16)
    GovernanceError = 16,
}

impl CliErrorCode {
    /// Get the numeric exit code
    pub fn code(&self) -> i32 {
        *self as i32
    }

    /// Get a human-readable description
    pub fn description(&self) -> &'static str {
        match self {
            CliErrorCode::Success => "Success",
            CliErrorCode::GeneralError => "General error",
            CliErrorCode::InvalidArguments => "Invalid arguments",
            CliErrorCode::CommandNotFound => "Command not found",
            CliErrorCode::PermissionDenied => "Permission denied",
            CliErrorCode::NotFound => "Resource not found",
            CliErrorCode::InvalidState => "Invalid state",
            CliErrorCode::ValidationFailed => "Validation failed",
            CliErrorCode::ApprovalRequired => "Approval required",
            CliErrorCode::Conflict => "Conflict detected",
            CliErrorCode::Timeout => "Timeout",
            CliErrorCode::IoError => "IO error",
            CliErrorCode::ConfigError => "Configuration error",
            CliErrorCode::WorkspaceError => "Workspace error",
            CliErrorCode::ProjectError => "Project error",
            CliErrorCode::GenerationError => "Generation error",
            CliErrorCode::GovernanceError => "Governance error",
        }
    }
}

impl fmt::Display for CliErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.description())
    }
}

/// CLI error types for different failure scenarios
/// 
/// Implements REQ-F6-1-3.1: Create enum for different error categories
/// with InvalidArgument, MissingRequired, UnknownCommand variants,
/// and InvalidOptionValue and MissingValue variants.
#[derive(Debug, Clone)]
pub enum CliErrorType {
    /// Invalid argument provided
    InvalidArgument {
        arg: String,
        reason: String,
    },
    /// Missing required option(s)
    MissingRequired {
        options: Vec<String>,
    },
    /// Unknown command
    UnknownCommand {
        command: String,
    },
    /// Invalid option value
    InvalidOptionValue {
        option: String,
        value: String,
        expected: String,
    },
    /// Missing value for option
    MissingValue {
        option: String,
    },
}

/// CLI error with context and suggestions
#[derive(Debug)]
pub struct CliError {
    /// Error code
    pub code: CliErrorCode,

    /// Error message
    pub message: String,

    /// Detailed context
    pub context: Option<String>,

    /// Suggestion for resolution
    pub suggestion: Option<String>,
}

impl CliError {
    /// Create a new CLI error
    pub fn new(code: CliErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            context: None,
            suggestion: None,
        }
    }

    /// Add context to the error
    pub fn with_context(mut self, context: impl Into<String>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// Add a suggestion for resolution
    pub fn with_suggestion(mut self, suggestion: impl Into<String>) -> Self {
        self.suggestion = Some(suggestion.into());
        self
    }

    /// Print error to stderr and exit
    pub fn exit(&self) -> ! {
        eprintln!("Error: {}", self.message);

        if let Some(context) = &self.context {
            eprintln!("Context: {}", context);
        }

        if let Some(suggestion) = &self.suggestion {
            eprintln!("Suggestion: {}", suggestion);
        }

        eprintln!("Error code: {} ({})", self.code.code(), self.code);
        process::exit(self.code.code());
    }

    /// Get the exit code
    pub fn exit_code(&self) -> i32 {
        self.code.code()
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)?;

        if let Some(context) = &self.context {
            write!(f, "\nContext: {}", context)?;
        }

        if let Some(suggestion) = &self.suggestion {
            write!(f, "\nSuggestion: {}", suggestion)?;
        }

        Ok(())
    }
}

impl std::error::Error for CliError {}

/// Convert anyhow::Error to CliError
impl From<anyhow::Error> for CliError {
    fn from(err: anyhow::Error) -> Self {
        CliError::new(CliErrorCode::GeneralError, err.to_string())
    }
}

/// Convert std::io::Error to CliError
impl From<std::io::Error> for CliError {
    fn from(err: std::io::Error) -> Self {
        CliError::new(CliErrorCode::IoError, err.to_string())
    }
}

/// Formatted error output for display
/// 
/// Implements REQ-F6-1-3.1: Generate specific error messages for each error type
/// Implements REQ-F6-1-3.2: Add help command reference to all error messages
/// Implements REQ-F6-1-3.3: List all missing required options in error message
#[derive(Debug, Clone)]
pub struct ErrorOutput {
    /// Type of error
    pub error_type: String,
    /// Main error message
    pub message: String,
    /// Suggestion for fixing the error
    pub suggestion: String,
    /// Reference to help command
    pub help_reference: String,
    /// List of missing options (if applicable)
    pub missing_options: Option<Vec<String>>,
}

impl ErrorOutput {
    /// Display the error output to stderr
    pub fn display(&self) {
        eprintln!("Error: {}", self.message);
        
        if let Some(missing) = &self.missing_options {
            if !missing.is_empty() {
                eprintln!("\nMissing required options:");
                for option in missing {
                    eprintln!("  - {}", option);
                }
            }
        }
        
        eprintln!("\nSuggestion: {}", self.suggestion);
        eprintln!("\n{}", self.help_reference);
    }
}

impl fmt::Display for ErrorOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Error: {}\n", self.message)?;
        
        if let Some(missing) = &self.missing_options {
            if !missing.is_empty() {
                write!(f, "\nMissing required options:\n")?;
                for option in missing {
                    write!(f, "  - {}\n", option)?;
                }
            }
        }
        
        write!(f, "\nSuggestion: {}\n", self.suggestion)?;
        write!(f, "\n{}", self.help_reference)?;
        
        Ok(())
    }
}

/// Error formatter for CLI errors
/// 
/// Implements REQ-F6-1-3.1: Create ErrorFormatter with registry reference
/// Implements REQ-F6-1-3.2: Implement suggestion generation for invalid arguments
/// Implements REQ-F6-1-3.3: Detect missing required options and list them
pub struct ErrorFormatter {
    registry: Arc<CommandRegistry>,
}

impl ErrorFormatter {
    /// Create a new ErrorFormatter with a command registry reference
    pub fn new(registry: Arc<CommandRegistry>) -> Self {
        ErrorFormatter { registry }
    }

    /// Format an error with context
    /// 
    /// Implements REQ-F6-1-3.1: Generate specific error messages for each error type
    /// Implements REQ-F6-1-3.2: Add help command reference to all error messages
    pub fn format_error(&self, error: CliErrorType, command: Option<&str>) -> ErrorOutput {
        match error {
            CliErrorType::InvalidArgument { arg, reason } => {
                self.format_invalid_argument(&arg, &reason, command)
            }
            CliErrorType::MissingRequired { options } => {
                self.format_missing_required(&options, command)
            }
            CliErrorType::UnknownCommand { command: cmd } => {
                self.format_unknown_command(&cmd)
            }
            CliErrorType::InvalidOptionValue { option, value, expected } => {
                self.format_invalid_option_value(&option, &value, &expected, command)
            }
            CliErrorType::MissingValue { option } => {
                self.format_missing_value(&option, command)
            }
        }
    }

    /// Format invalid argument error
    fn format_invalid_argument(&self, arg: &str, reason: &str, command: Option<&str>) -> ErrorOutput {
        let message = format!("Invalid argument '{}': {}", arg, reason);
        
        let suggestion = if let Some(cmd) = command {
            format!("Check the command syntax. Use 'wst {} --help' for correct usage.", cmd)
        } else {
            "Check the command syntax. Use 'wst --help' for more information.".to_string()
        };
        
        let help_reference = if let Some(cmd) = command {
            format!("Run 'wst {} --help' for more information.", cmd)
        } else {
            "Run 'wst --help' for more information.".to_string()
        };
        
        ErrorOutput {
            error_type: "InvalidArgument".to_string(),
            message,
            suggestion,
            help_reference,
            missing_options: None,
        }
    }

    /// Format missing required options error
    /// 
    /// Implements REQ-F6-1-3.3: List all missing required options in error message
    fn format_missing_required(&self, options: &[String], command: Option<&str>) -> ErrorOutput {
        let message = if options.len() == 1 {
            format!("Missing required option: {}", options[0])
        } else {
            format!("Missing {} required options", options.len())
        };
        
        let suggestion = if let Some(cmd) = command {
            format!("Provide all required options. Use 'wst {} --help' to see which options are required.", cmd)
        } else {
            "Provide all required options. Use 'wst --help' for more information.".to_string()
        };
        
        let help_reference = if let Some(cmd) = command {
            format!("Run 'wst {} --help' for more information.", cmd)
        } else {
            "Run 'wst --help' for more information.".to_string()
        };
        
        ErrorOutput {
            error_type: "MissingRequired".to_string(),
            message,
            suggestion,
            help_reference,
            missing_options: Some(options.to_vec()),
        }
    }

    /// Format unknown command error
    /// 
    /// Implements REQ-F6-1-3.2: Implement fuzzy matching for command suggestions
    fn format_unknown_command(&self, command: &str) -> ErrorOutput {
        let message = format!("Unknown command: '{}'", command);
        
        // Try to find similar commands using fuzzy matching
        let suggestion = self.find_similar_commands(command)
            .map(|cmds| {
                if cmds.len() == 1 {
                    format!("Did you mean '{}'?", cmds[0])
                } else {
                    format!("Did you mean one of: {}?", cmds.join(", "))
                }
            })
            .unwrap_or_else(|| "Use 'wst --help' to see available commands.".to_string());
        
        let help_reference = "Run 'wst --help' to see all available commands.".to_string();
        
        ErrorOutput {
            error_type: "UnknownCommand".to_string(),
            message,
            suggestion,
            help_reference,
            missing_options: None,
        }
    }

    /// Format invalid option value error
    fn format_invalid_option_value(&self, option: &str, value: &str, expected: &str, command: Option<&str>) -> ErrorOutput {
        let message = format!("Invalid value '{}' for option '{}': expected {}", value, option, expected);
        
        let suggestion = if let Some(cmd) = command {
            format!("Provide a valid value for '{}'. Use 'wst {} --help' for valid options.", option, cmd)
        } else {
            format!("Provide a valid value for '{}'.", option)
        };
        
        let help_reference = if let Some(cmd) = command {
            format!("Run 'wst {} --help' for more information.", cmd)
        } else {
            "Run 'wst --help' for more information.".to_string()
        };
        
        ErrorOutput {
            error_type: "InvalidOptionValue".to_string(),
            message,
            suggestion,
            help_reference,
            missing_options: None,
        }
    }

    /// Format missing value error
    fn format_missing_value(&self, option: &str, command: Option<&str>) -> ErrorOutput {
        let message = format!("Option '{}' requires a value", option);
        
        let suggestion = if let Some(cmd) = command {
            format!("Provide a value for '{}'. Use 'wst {} --help' for details.", option, cmd)
        } else {
            format!("Provide a value for '{}'.", option)
        };
        
        let help_reference = if let Some(cmd) = command {
            format!("Run 'wst {} --help' for more information.", cmd)
        } else {
            "Run 'wst --help' for more information.".to_string()
        };
        
        ErrorOutput {
            error_type: "MissingValue".to_string(),
            message,
            suggestion,
            help_reference,
            missing_options: None,
        }
    }

    /// Find similar commands using simple fuzzy matching
    /// 
    /// Implements REQ-F6-1-3.2: Implement fuzzy matching for command suggestions
    fn find_similar_commands(&self, input: &str) -> Option<Vec<String>> {
        let all_commands = self.registry.list_all();
        
        let mut similar: Vec<_> = all_commands
            .iter()
            .filter_map(|cmd| {
                let distance = levenshtein_distance(&cmd.name, input);
                // Consider it similar if distance is <= 2 or if it starts with the input
                if distance <= 2 || cmd.name.starts_with(input) {
                    Some((cmd.name.clone(), distance))
                } else {
                    None
                }
            })
            .collect();
        
        if similar.is_empty() {
            return None;
        }
        
        // Sort by distance (ascending) and take top 3
        similar.sort_by_key(|a| a.1);
        let result: Vec<String> = similar
            .into_iter()
            .take(3)
            .map(|(name, _)| name)
            .collect();
        
        Some(result)
    }
}

/// Calculate Levenshtein distance between two strings
/// Used for fuzzy command matching
fn levenshtein_distance(s1: &str, s2: &str) -> usize {
    let len1 = s1.len();
    let len2 = s2.len();
    
    if len1 == 0 {
        return len2;
    }
    if len2 == 0 {
        return len1;
    }
    
    let mut matrix = vec![vec![0; len2 + 1]; len1 + 1];
    
    for i in 0..=len1 {
        matrix[i][0] = i;
    }
    for j in 0..=len2 {
        matrix[0][j] = j;
    }
    
    let s1_chars: Vec<char> = s1.chars().collect();
    let s2_chars: Vec<char> = s2.chars().collect();
    
    for i in 1..=len1 {
        for j in 1..=len2 {
            let cost = if s1_chars[i - 1] == s2_chars[j - 1] { 0 } else { 1 };
            matrix[i][j] = std::cmp::min(
                std::cmp::min(
                    matrix[i - 1][j] + 1,      // deletion
                    matrix[i][j - 1] + 1       // insertion
                ),
                matrix[i - 1][j - 1] + cost    // substitution
            );
        }
    }
    
    matrix[len1][len2]
}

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
