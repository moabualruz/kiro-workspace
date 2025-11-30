use crate::cli::registry::CommandRegistry;
/// CLI Error Handling Module
///
/// Provides standardized error codes and messages for CLI operations.
/// Implements Requirement 64 (CLI Command Specification) with standardized error codes.
/// Implements Requirements REQ-F6-1-3.1, REQ-F6-1-3.2, REQ-F6-1-3.3 for error handling.
use std::fmt;
use std::process;
use std::sync::Arc;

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
    InvalidArgument { arg: String, reason: String },
    /// Missing required option(s)
    MissingRequired { options: Vec<String> },
    /// Unknown command
    UnknownCommand { command: String },
    /// Invalid option value
    InvalidOptionValue {
        option: String,
        value: String,
        expected: String,
    },
    /// Missing value for option
    MissingValue { option: String },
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
        writeln!(f, "Error: {}", self.message)?;

        if let Some(missing) = &self.missing_options {
            if !missing.is_empty() {
                writeln!(f, "\nMissing required options:")?;
                for option in missing {
                    writeln!(f, "  - {}", option)?;
                }
            }
        }

        writeln!(f, "\nSuggestion: {}", self.suggestion)?;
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
            },
            CliErrorType::MissingRequired { options } => {
                self.format_missing_required(&options, command)
            },
            CliErrorType::UnknownCommand { command: cmd } => self.format_unknown_command(&cmd),
            CliErrorType::InvalidOptionValue {
                option,
                value,
                expected,
            } => self.format_invalid_option_value(&option, &value, &expected, command),
            CliErrorType::MissingValue { option } => self.format_missing_value(&option, command),
        }
    }

    /// Format invalid argument error
    fn format_invalid_argument(
        &self,
        arg: &str,
        reason: &str,
        command: Option<&str>,
    ) -> ErrorOutput {
        let message = format!("Invalid argument '{}': {}", arg, reason);

        // Try to find similar options/commands for the invalid argument
        let suggestion = if arg.starts_with("--") {
            // This looks like an option, try to find similar options
            self.find_similar_options(arg, command)
                .map(|opts| {
                    if opts.len() == 1 {
                        format!("Did you mean '{}'?", opts[0])
                    } else {
                        format!("Similar options: {}", opts.join(", "))
                    }
                })
                .unwrap_or_else(|| {
                    if let Some(cmd) = command {
                        format!(
                            "Check the command syntax. Use 'wst {} --help' for correct usage.",
                            cmd
                        )
                    } else {
                        "Check the command syntax. Use 'wst --help' for more information."
                            .to_string()
                    }
                })
        } else if let Some(cmd) = command {
            format!(
                "Check the command syntax. Use 'wst {} --help' for correct usage.",
                cmd
            )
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
        let suggestion = self
            .find_similar_commands(command)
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
    fn format_invalid_option_value(
        &self,
        option: &str,
        value: &str,
        expected: &str,
        command: Option<&str>,
    ) -> ErrorOutput {
        let message = format!(
            "Invalid value '{}' for option '{}': expected {}",
            value, option, expected
        );

        let suggestion = if let Some(cmd) = command {
            format!(
                "Provide a valid value for '{}'. Use 'wst {} --help' for valid options.",
                option, cmd
            )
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
            format!(
                "Provide a value for '{}'. Use 'wst {} --help' for details.",
                option, cmd
            )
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

    /// Find similar options for a given command
    ///
    /// Implements REQ-F6-1-3.2: Implement fuzzy matching for option suggestions
    fn find_similar_options(&self, input: &str, command: Option<&str>) -> Option<Vec<String>> {
        if let Some(cmd) = command {
            if let Some(metadata) = self.registry.as_ref().get(cmd) {
                let mut similar: Vec<_> = metadata
                    .options
                    .iter()
                    .filter_map(|opt| {
                        let option_name = format!("--{}", opt.long);
                        let distance = levenshtein_distance(&option_name, input);
                        // Consider it similar if distance is <= 2 or if it starts with the input
                        if distance <= 2 || option_name.starts_with(input) {
                            Some((option_name, distance))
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
                let result: Vec<String> =
                    similar.into_iter().take(3).map(|(name, _)| name).collect();

                return Some(result);
            }
        }
        None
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
        let result: Vec<String> = similar.into_iter().take(3).map(|(name, _)| name).collect();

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

    // Initialize first column
    for (i, row) in matrix.iter_mut().enumerate() {
        row[0] = i;
    }
    // Initialize first row
    for (j, cell) in matrix[0].iter_mut().enumerate() {
        *cell = j;
    }

    let s1_chars: Vec<char> = s1.chars().collect();
    let s2_chars: Vec<char> = s2.chars().collect();

    // Fill the matrix using iterator-based approach
    for (i, s1_char) in s1_chars.iter().enumerate() {
        for (j, s2_char) in s2_chars.iter().enumerate() {
            let cost = if s1_char == s2_char { 0 } else { 1 };
            matrix[i + 1][j + 1] = std::cmp::min(
                std::cmp::min(
                    matrix[i][j + 1] + 1, // deletion
                    matrix[i + 1][j] + 1, // insertion
                ),
                matrix[i][j] + cost, // substitution
            );
        }
    }

    matrix[len1][len2]
}
