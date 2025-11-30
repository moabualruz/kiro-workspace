//! CLI argument parsing and command execution security.
//!
//! This module provides secure CLI argument parsing and command execution to prevent
//! command injection attacks. It uses the `clap` crate for argument validation and
//! `std::process::Command` for safe command execution without string concatenation.
//!
//! # Key Features
//!
//! - **Clap-based validation**: Uses clap validators to enforce type and format constraints
//! - **Safe command execution**: Never constructs commands through string concatenation
//! - **Shell metacharacter detection**: Identifies dangerous characters in arguments
//! - **Argument validation**: Validates individual arguments against constraints
//!
//! # Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::CliArgumentSecurer;
//!
//! // Detect shell metacharacters
//! assert!(CliArgumentSecurer::has_shell_metacharacters("test; rm -rf /"));
//! assert!(!CliArgumentSecurer::has_shell_metacharacters("test_file.txt"));
//!
//! // Execute command safely (no string concatenation)
//! let output = CliArgumentSecurer::execute_command_safe("echo", &["hello", "world"])?;
//! ```

use crate::infrastructure::document_management::logging::{LogLevel, StructuredLogEntry};
use chrono::Utc;
use clap;
use regex::Regex;
use std::process::{Command, Output};

/// Shell metacharacters that can be used for command injection.
const SHELL_METACHARACTERS: &str = "$;|&><`(){}*?[]";

/// Error type for CLI argument security operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliArgumentSecurerError {
    /// Argument validation failed
    ValidationFailed { reason: String },
    /// Shell metacharacters detected
    ShellMetacharactersDetected { input: String },
    /// Command execution failed
    CommandExecutionFailed { reason: String },
    /// Invalid argument type
    InvalidArgumentType { expected: String, received: String },
    /// Argument out of range
    ArgumentOutOfRange {
        min: Option<usize>,
        max: Option<usize>,
        received: usize,
    },
    /// Argument not in allowlist
    ArgumentNotInAllowlist {
        allowed: Vec<String>,
        received: String,
    },
}

impl std::fmt::Display for CliArgumentSecurerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CliArgumentSecurerError::ValidationFailed { reason } => {
                write!(f, "Argument validation failed: {}", reason)
            },
            CliArgumentSecurerError::ShellMetacharactersDetected { input } => {
                write!(f, "Shell metacharacters detected in input: {}", input)
            },
            CliArgumentSecurerError::CommandExecutionFailed { reason } => {
                write!(f, "Command execution failed: {}", reason)
            },
            CliArgumentSecurerError::InvalidArgumentType { expected, received } => {
                write!(
                    f,
                    "Invalid argument type: expected {}, received {}",
                    expected, received
                )
            },
            CliArgumentSecurerError::ArgumentOutOfRange { min, max, received } => {
                write!(
                    f,
                    "Argument out of range: expected {}-{}, received {}",
                    min.map(|m| m.to_string())
                        .unwrap_or_else(|| "unbounded".to_string()),
                    max.map(|m| m.to_string())
                        .unwrap_or_else(|| "unbounded".to_string()),
                    received
                )
            },
            CliArgumentSecurerError::ArgumentNotInAllowlist { allowed, received } => {
                write!(
                    f,
                    "Argument not in allowlist: allowed {:?}, received {}",
                    allowed, received
                )
            },
        }
    }
}

impl std::error::Error for CliArgumentSecurerError {}

/// Type of argument for validation purposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgumentType {
    /// String argument
    String,
    /// Integer argument
    Integer,
    /// File path argument
    Path,
    /// Enumerated value argument
    Enum,
    /// Custom argument type
    Custom,
}

impl std::fmt::Display for ArgumentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArgumentType::String => write!(f, "String"),
            ArgumentType::Integer => write!(f, "Integer"),
            ArgumentType::Path => write!(f, "Path"),
            ArgumentType::Enum => write!(f, "Enum"),
            ArgumentType::Custom => write!(f, "Custom"),
        }
    }
}

/// Validator for CLI arguments with type and format constraints.
#[derive(Debug, Clone)]
pub struct ArgumentValidator {
    /// Type of argument
    pub value_type: ArgumentType,
    /// Optional regex pattern for format validation
    pub allowed_pattern: Option<Regex>,
    /// Optional list of allowed values (for Enum type)
    pub allowed_values: Option<Vec<String>>,
    /// Optional minimum length
    pub min_length: Option<usize>,
    /// Optional maximum length
    pub max_length: Option<usize>,
}

impl ArgumentValidator {
    /// Create a new string argument validator.
    pub fn string() -> Self {
        ArgumentValidator {
            value_type: ArgumentType::String,
            allowed_pattern: None,
            allowed_values: None,
            min_length: None,
            max_length: None,
        }
    }

    /// Create a new integer argument validator.
    pub fn integer() -> Self {
        ArgumentValidator {
            value_type: ArgumentType::Integer,
            allowed_pattern: None,
            allowed_values: None,
            min_length: None,
            max_length: None,
        }
    }

    /// Create a new path argument validator.
    pub fn path() -> Self {
        ArgumentValidator {
            value_type: ArgumentType::Path,
            allowed_pattern: None,
            allowed_values: None,
            min_length: None,
            max_length: None,
        }
    }

    /// Create a new enum argument validator.
    pub fn enumeration(allowed_values: Vec<String>) -> Self {
        ArgumentValidator {
            value_type: ArgumentType::Enum,
            allowed_pattern: None,
            allowed_values: Some(allowed_values),
            min_length: None,
            max_length: None,
        }
    }

    /// Set the allowed pattern (regex).
    pub fn with_pattern(mut self, pattern: Regex) -> Self {
        self.allowed_pattern = Some(pattern);
        self
    }

    /// Set the minimum length.
    pub fn with_min_length(mut self, min: usize) -> Self {
        self.min_length = Some(min);
        self
    }

    /// Set the maximum length.
    pub fn with_max_length(mut self, max: usize) -> Self {
        self.max_length = Some(max);
        self
    }
}

/// CLI argument securer for secure argument parsing and command execution.
pub struct CliArgumentSecurer;

impl CliArgumentSecurer {
    /// Build a secure CLI parser with validators.
    ///
    /// This method creates a clap Command builder that can be used to define
    /// CLI arguments with validators. The validators enforce type and format constraints.
    ///
    /// # Returns
    ///
    /// A clap Command builder ready for argument definition
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::CliArgumentSecurer;
    /// use clap::{Command, Arg};
    ///
    /// let mut cmd = CliArgumentSecurer::build_parser();
    /// cmd = cmd.arg(
    ///     Arg::new("project-name")
    ///         .long("project-name")
    ///         .value_name("NAME")
    ///         .help("Project name (alphanumeric and hyphens only)")
    ///         .value_parser(|s: &str| {
    ///             let validator = ArgumentValidator::string()
    ///                 .with_min_length(1)
    ///                 .with_max_length(255);
    ///             CliArgumentSecurer::validate_argument(s, &validator)
    ///         })
    /// );
    /// ```
    pub fn build_parser() -> clap::Command {
        clap::Command::new("secure-cli")
            .version("1.0")
            .author("Security Module")
            .about("Secure CLI argument parser")
    }

    /// Detect if a string contains shell metacharacters.
    ///
    /// Shell metacharacters are special characters that have meaning to the shell
    /// and can be used to inject commands. This function detects the presence of
    /// these characters: `$`, `;`, `|`, `&`, `>`, `<`, `` ` ``, `(`, `)`, `{`, `}`, `*`, `?`, `[`, `]`
    ///
    /// # Arguments
    ///
    /// * `input` - The string to check for shell metacharacters
    ///
    /// # Returns
    ///
    /// `true` if the input contains shell metacharacters, `false` otherwise
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::CliArgumentSecurer;
    ///
    /// assert!(CliArgumentSecurer::has_shell_metacharacters("test; rm -rf /"));
    /// assert!(CliArgumentSecurer::has_shell_metacharacters("$(whoami)"));
    /// assert!(!CliArgumentSecurer::has_shell_metacharacters("test_file.txt"));
    /// ```
    pub fn has_shell_metacharacters(input: &str) -> bool {
        let has_metacharacters = input.chars().any(|c| SHELL_METACHARACTERS.contains(c));

        if has_metacharacters {
            // Log shell metacharacter detection
            let metachar_log = StructuredLogEntry::new(
                "cli_argument_securer_shell_metacharacter_detected",
                "Shell metacharacter detected in CLI argument",
            )
            .with_level(LogLevel::Warn)
            .with_context("input_length".to_string(), serde_json::json!(input.len()))
            .with_context(
                "timestamp".to_string(),
                serde_json::json!(Utc::now().to_rfc3339()),
            );
            println!("{}", metachar_log.to_json_pretty().unwrap_or_default());
        }

        has_metacharacters
    }

    /// Escape shell metacharacters in a string.
    ///
    /// This function escapes shell metacharacters by prefixing them with a backslash.
    /// However, the preferred approach is to use argument arrays instead of escaping.
    ///
    /// # Arguments
    ///
    /// * `input` - The string to escape
    ///
    /// # Returns
    ///
    /// The escaped string with shell metacharacters prefixed with backslash
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::CliArgumentSecurer;
    ///
    /// let escaped = CliArgumentSecurer::escape_shell_metacharacters("test; rm -rf /");
    /// assert_eq!(escaped, "test\\; rm -rf /");
    /// ```
    pub fn escape_shell_metacharacters(input: &str) -> String {
        let mut result = String::new();
        for c in input.chars() {
            if SHELL_METACHARACTERS.contains(c) {
                result.push('\\');
            }
            result.push(c);
        }
        result
    }

    /// Validate an individual argument against validation rules.
    ///
    /// This function validates an argument value against the specified validator,
    /// checking type, format, length, and allowed values.
    ///
    /// # Arguments
    ///
    /// * `value` - The argument value to validate
    /// * `validator` - The validator with constraints
    ///
    /// # Returns
    ///
    /// `Ok(value)` if validation passes, `Err(CliArgumentSecurerError)` otherwise
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::{CliArgumentSecurer, ArgumentValidator};
    ///
    /// let validator = ArgumentValidator::string()
    ///     .with_min_length(1)
    ///     .with_max_length(255);
    /// let result = CliArgumentSecurer::validate_argument("test", &validator);
    /// assert!(result.is_ok());
    /// ```
    pub fn validate_argument(
        value: &str,
        validator: &ArgumentValidator,
    ) -> Result<String, CliArgumentSecurerError> {
        // Check length constraints
        if let Some(min) = validator.min_length {
            if value.len() < min {
                // Log validation failure
                let failure_log = StructuredLogEntry::new(
                    "cli_argument_securer_validation_failure",
                    "CLI argument validation failed: too short",
                )
                .with_level(LogLevel::Warn)
                .with_context(
                    "argument_type".to_string(),
                    serde_json::json!(validator.value_type.to_string()),
                )
                .with_context("min_length".to_string(), serde_json::json!(min))
                .with_context("actual_length".to_string(), serde_json::json!(value.len()))
                .with_context(
                    "timestamp".to_string(),
                    serde_json::json!(Utc::now().to_rfc3339()),
                );
                println!("{}", failure_log.to_json_pretty().unwrap_or_default());

                return Err(CliArgumentSecurerError::ArgumentOutOfRange {
                    min: validator.min_length,
                    max: validator.max_length,
                    received: value.len(),
                });
            }
        }

        if let Some(max) = validator.max_length {
            if value.len() > max {
                // Log validation failure
                let failure_log = StructuredLogEntry::new(
                    "cli_argument_securer_validation_failure",
                    "CLI argument validation failed: too long",
                )
                .with_level(LogLevel::Warn)
                .with_context(
                    "argument_type".to_string(),
                    serde_json::json!(validator.value_type.to_string()),
                )
                .with_context("max_length".to_string(), serde_json::json!(max))
                .with_context("actual_length".to_string(), serde_json::json!(value.len()))
                .with_context(
                    "timestamp".to_string(),
                    serde_json::json!(Utc::now().to_rfc3339()),
                );
                println!("{}", failure_log.to_json_pretty().unwrap_or_default());

                return Err(CliArgumentSecurerError::ArgumentOutOfRange {
                    min: validator.min_length,
                    max: validator.max_length,
                    received: value.len(),
                });
            }
        }

        // Check type constraints
        match validator.value_type {
            ArgumentType::Integer => {
                if value.parse::<i64>().is_err() {
                    // Log validation failure
                    let failure_log = StructuredLogEntry::new(
                        "cli_argument_securer_validation_failure",
                        "CLI argument validation failed: invalid integer",
                    )
                    .with_level(LogLevel::Warn)
                    .with_context("argument_type".to_string(), serde_json::json!("Integer"))
                    .with_context("received_value".to_string(), serde_json::json!(value))
                    .with_context(
                        "timestamp".to_string(),
                        serde_json::json!(Utc::now().to_rfc3339()),
                    );
                    println!("{}", failure_log.to_json_pretty().unwrap_or_default());

                    return Err(CliArgumentSecurerError::InvalidArgumentType {
                        expected: "Integer".to_string(),
                        received: value.to_string(),
                    });
                }
            },
            ArgumentType::Path => {
                // Basic path validation - ensure it's not empty and doesn't contain null bytes
                if value.is_empty() || value.contains('\0') {
                    // Log validation failure
                    let failure_log = StructuredLogEntry::new(
                        "cli_argument_securer_validation_failure",
                        "CLI argument validation failed: invalid path",
                    )
                    .with_level(LogLevel::Warn)
                    .with_context("argument_type".to_string(), serde_json::json!("Path"))
                    .with_context(
                        "reason".to_string(),
                        serde_json::json!(if value.is_empty() {
                            "empty"
                        } else {
                            "contains null bytes"
                        }),
                    )
                    .with_context(
                        "timestamp".to_string(),
                        serde_json::json!(Utc::now().to_rfc3339()),
                    );
                    println!("{}", failure_log.to_json_pretty().unwrap_or_default());

                    return Err(CliArgumentSecurerError::ValidationFailed {
                        reason: "Invalid path: empty or contains null bytes".to_string(),
                    });
                }
            },
            ArgumentType::Enum => {
                if let Some(ref allowed) = validator.allowed_values {
                    if !allowed.contains(&value.to_string()) {
                        // Log validation failure
                        let failure_log = StructuredLogEntry::new(
                            "cli_argument_securer_validation_failure",
                            "CLI argument validation failed: not in allowlist",
                        )
                        .with_level(LogLevel::Warn)
                        .with_context("argument_type".to_string(), serde_json::json!("Enum"))
                        .with_context("received_value".to_string(), serde_json::json!(value))
                        .with_context(
                            "allowed_count".to_string(),
                            serde_json::json!(allowed.len()),
                        )
                        .with_context(
                            "timestamp".to_string(),
                            serde_json::json!(Utc::now().to_rfc3339()),
                        );
                        println!("{}", failure_log.to_json_pretty().unwrap_or_default());

                        return Err(CliArgumentSecurerError::ArgumentNotInAllowlist {
                            allowed: allowed.clone(),
                            received: value.to_string(),
                        });
                    }
                }
            },
            ArgumentType::String | ArgumentType::Custom => {
                // String validation - check pattern if provided
                if let Some(ref pattern) = validator.allowed_pattern {
                    if !pattern.is_match(value) {
                        // Log validation failure
                        let failure_log = StructuredLogEntry::new(
                            "cli_argument_securer_validation_failure",
                            "CLI argument validation failed: pattern mismatch",
                        )
                        .with_level(LogLevel::Warn)
                        .with_context(
                            "argument_type".to_string(),
                            serde_json::json!(validator.value_type.to_string()),
                        )
                        .with_context("pattern".to_string(), serde_json::json!(pattern.as_str()))
                        .with_context(
                            "timestamp".to_string(),
                            serde_json::json!(Utc::now().to_rfc3339()),
                        );
                        println!("{}", failure_log.to_json_pretty().unwrap_or_default());

                        return Err(CliArgumentSecurerError::ValidationFailed {
                            reason: "Value does not match required pattern".to_string(),
                        });
                    }
                }
            },
        }

        // Log successful validation
        let success_log = StructuredLogEntry::new(
            "cli_argument_securer_validation_success",
            "CLI argument validation passed",
        )
        .with_level(LogLevel::Debug)
        .with_context(
            "argument_type".to_string(),
            serde_json::json!(validator.value_type.to_string()),
        )
        .with_context("value_length".to_string(), serde_json::json!(value.len()))
        .with_context(
            "timestamp".to_string(),
            serde_json::json!(Utc::now().to_rfc3339()),
        );
        println!("{}", success_log.to_json_pretty().unwrap_or_default());

        Ok(value.to_string())
    }

    /// Execute a system command safely without string concatenation.
    ///
    /// This function executes a system command using `std::process::Command` with
    /// arguments passed as separate parameters. This prevents shell interpretation
    /// and command injection attacks.
    ///
    /// # Arguments
    ///
    /// * `program` - The program to execute
    /// * `args` - Arguments to pass to the program (as separate parameters)
    ///
    /// # Returns
    ///
    /// `Ok(Output)` with the command output, `Err(CliArgumentSecurerError)` on failure
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::CliArgumentSecurer;
    ///
    /// let output = CliArgumentSecurer::execute_command_safe("echo", &["hello", "world"])?;
    /// assert!(output.status.success());
    /// ```
    pub fn execute_command_safe(
        program: &str,
        args: &[&str],
    ) -> Result<Output, CliArgumentSecurerError> {
        // Log command execution start
        let exec_start_log = StructuredLogEntry::new(
            "cli_argument_securer_command_execution",
            "Starting safe command execution",
        )
        .with_level(LogLevel::Debug)
        .with_context("program".to_string(), serde_json::json!(program))
        .with_context("args_count".to_string(), serde_json::json!(args.len()))
        .with_context(
            "timestamp".to_string(),
            serde_json::json!(Utc::now().to_rfc3339()),
        );
        println!("{}", exec_start_log.to_json_pretty().unwrap_or_default());

        let mut cmd = Command::new(program);

        for arg in args {
            cmd.arg(arg);
        }

        match cmd.output() {
            Ok(output) => {
                // Log successful command execution
                let exec_success_log = StructuredLogEntry::new(
                    "cli_argument_securer_command_execution",
                    "Command execution completed",
                )
                .with_level(LogLevel::Debug)
                .with_context("program".to_string(), serde_json::json!(program))
                .with_context(
                    "status_code".to_string(),
                    serde_json::json!(output.status.code().unwrap_or(-1)),
                )
                .with_context(
                    "success".to_string(),
                    serde_json::json!(output.status.success()),
                )
                .with_context(
                    "timestamp".to_string(),
                    serde_json::json!(Utc::now().to_rfc3339()),
                );
                println!("{}", exec_success_log.to_json_pretty().unwrap_or_default());

                Ok(output)
            },
            Err(e) => {
                // Log command execution failure
                let exec_failure_log = StructuredLogEntry::new(
                    "cli_argument_securer_command_execution_failure",
                    "Command execution failed",
                )
                .with_level(LogLevel::Warn)
                .with_context("program".to_string(), serde_json::json!(program))
                .with_context("error".to_string(), serde_json::json!(e.to_string()))
                .with_context(
                    "timestamp".to_string(),
                    serde_json::json!(Utc::now().to_rfc3339()),
                );
                println!("{}", exec_failure_log.to_json_pretty().unwrap_or_default());

                Err(CliArgumentSecurerError::CommandExecutionFailed {
                    reason: e.to_string(),
                })
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_shell_metacharacters_with_semicolon() {
        assert!(CliArgumentSecurer::has_shell_metacharacters(
            "test; rm -rf /"
        ));
    }

    #[test]
    fn test_has_shell_metacharacters_with_pipe() {
        assert!(CliArgumentSecurer::has_shell_metacharacters("test | cat"));
    }

    #[test]
    fn test_has_shell_metacharacters_with_dollar() {
        assert!(CliArgumentSecurer::has_shell_metacharacters("$(whoami)"));
    }

    #[test]
    fn test_has_shell_metacharacters_with_backtick() {
        assert!(CliArgumentSecurer::has_shell_metacharacters("`whoami`"));
    }

    #[test]
    fn test_has_shell_metacharacters_with_ampersand() {
        assert!(CliArgumentSecurer::has_shell_metacharacters(
            "test & background"
        ));
    }

    #[test]
    fn test_has_shell_metacharacters_with_redirect() {
        assert!(CliArgumentSecurer::has_shell_metacharacters(
            "test > output.txt"
        ));
        assert!(CliArgumentSecurer::has_shell_metacharacters(
            "test < input.txt"
        ));
    }

    #[test]
    fn test_has_shell_metacharacters_with_parentheses() {
        assert!(CliArgumentSecurer::has_shell_metacharacters("(test)"));
    }

    #[test]
    fn test_has_shell_metacharacters_with_braces() {
        assert!(CliArgumentSecurer::has_shell_metacharacters("{test}"));
    }

    #[test]
    fn test_has_shell_metacharacters_with_glob() {
        assert!(CliArgumentSecurer::has_shell_metacharacters("test*.txt"));
        assert!(CliArgumentSecurer::has_shell_metacharacters("test?.txt"));
        assert!(CliArgumentSecurer::has_shell_metacharacters(
            "test[abc].txt"
        ));
    }

    #[test]
    fn test_has_shell_metacharacters_safe_input() {
        assert!(!CliArgumentSecurer::has_shell_metacharacters(
            "test_file.txt"
        ));
        assert!(!CliArgumentSecurer::has_shell_metacharacters(
            "test-file.txt"
        ));
        assert!(!CliArgumentSecurer::has_shell_metacharacters(
            "test file.txt"
        ));
        assert!(!CliArgumentSecurer::has_shell_metacharacters("test123"));
    }

    #[test]
    fn test_escape_shell_metacharacters() {
        let escaped = CliArgumentSecurer::escape_shell_metacharacters("test; rm -rf /");
        assert_eq!(escaped, "test\\; rm -rf /");
    }

    #[test]
    fn test_escape_shell_metacharacters_multiple() {
        let escaped = CliArgumentSecurer::escape_shell_metacharacters("$(whoami)");
        assert_eq!(escaped, "\\$\\(whoami\\)");
    }

    #[test]
    fn test_escape_shell_metacharacters_safe_input() {
        let escaped = CliArgumentSecurer::escape_shell_metacharacters("test_file.txt");
        assert_eq!(escaped, "test_file.txt");
    }

    #[test]
    fn test_validate_argument_string_valid() {
        let validator = ArgumentValidator::string()
            .with_min_length(1)
            .with_max_length(255);
        let result = CliArgumentSecurer::validate_argument("test", &validator);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "test");
    }

    #[test]
    fn test_validate_argument_string_too_short() {
        let validator = ArgumentValidator::string()
            .with_min_length(5)
            .with_max_length(255);
        let result = CliArgumentSecurer::validate_argument("test", &validator);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_argument_string_too_long() {
        let validator = ArgumentValidator::string()
            .with_min_length(1)
            .with_max_length(5);
        let result = CliArgumentSecurer::validate_argument("test_string", &validator);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_argument_integer_valid() {
        let validator = ArgumentValidator::integer();
        let result = CliArgumentSecurer::validate_argument("42", &validator);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_argument_integer_invalid() {
        let validator = ArgumentValidator::integer();
        let result = CliArgumentSecurer::validate_argument("not_a_number", &validator);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_argument_path_valid() {
        let validator = ArgumentValidator::path();
        let result = CliArgumentSecurer::validate_argument("/path/to/file", &validator);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_argument_path_empty() {
        let validator = ArgumentValidator::path();
        let result = CliArgumentSecurer::validate_argument("", &validator);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_argument_enum_valid() {
        let validator = ArgumentValidator::enumeration(vec![
            "option1".to_string(),
            "option2".to_string(),
            "option3".to_string(),
        ]);
        let result = CliArgumentSecurer::validate_argument("option1", &validator);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_argument_enum_invalid() {
        let validator = ArgumentValidator::enumeration(vec![
            "option1".to_string(),
            "option2".to_string(),
            "option3".to_string(),
        ]);
        let result = CliArgumentSecurer::validate_argument("invalid_option", &validator);
        assert!(result.is_err());
    }

    #[test]
    fn test_execute_command_safe_echo() {
        let result = CliArgumentSecurer::execute_command_safe("echo", &["hello", "world"]);
        assert!(result.is_ok());
        let output = result.unwrap();
        assert!(output.status.success());
    }

    #[test]
    fn test_execute_command_safe_with_metacharacters() {
        // Even with metacharacters in the argument, they should be treated as literal
        let result = CliArgumentSecurer::execute_command_safe("echo", &["test; rm -rf /"]);
        assert!(result.is_ok());
        let output = result.unwrap();
        assert!(output.status.success());
        // The output should contain the literal string, not execute the command
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("test; rm -rf /"));
    }

    #[test]
    fn test_execute_command_safe_nonexistent_program() {
        let result = CliArgumentSecurer::execute_command_safe("nonexistent_program_xyz", &[]);
        assert!(result.is_err());
    }

    #[test]
    fn test_argument_validator_string() {
        let validator = ArgumentValidator::string();
        assert_eq!(validator.value_type, ArgumentType::String);
        assert!(validator.allowed_pattern.is_none());
        assert!(validator.allowed_values.is_none());
    }

    #[test]
    fn test_argument_validator_integer() {
        let validator = ArgumentValidator::integer();
        assert_eq!(validator.value_type, ArgumentType::Integer);
    }

    #[test]
    fn test_argument_validator_path() {
        let validator = ArgumentValidator::path();
        assert_eq!(validator.value_type, ArgumentType::Path);
    }

    #[test]
    fn test_argument_validator_enumeration() {
        let allowed = vec!["a".to_string(), "b".to_string()];
        let validator = ArgumentValidator::enumeration(allowed.clone());
        assert_eq!(validator.value_type, ArgumentType::Enum);
        assert_eq!(validator.allowed_values, Some(allowed));
    }

    #[test]
    fn test_argument_validator_with_min_length() {
        let validator = ArgumentValidator::string().with_min_length(5);
        assert_eq!(validator.min_length, Some(5));
    }

    #[test]
    fn test_argument_validator_with_max_length() {
        let validator = ArgumentValidator::string().with_max_length(10);
        assert_eq!(validator.max_length, Some(10));
    }

    #[test]
    fn test_argument_type_display() {
        assert_eq!(ArgumentType::String.to_string(), "String");
        assert_eq!(ArgumentType::Integer.to_string(), "Integer");
        assert_eq!(ArgumentType::Path.to_string(), "Path");
        assert_eq!(ArgumentType::Enum.to_string(), "Enum");
        assert_eq!(ArgumentType::Custom.to_string(), "Custom");
    }

    #[test]
    fn test_cli_argument_securer_error_display() {
        let err = CliArgumentSecurerError::ValidationFailed {
            reason: "test reason".to_string(),
        };
        assert!(err.to_string().contains("test reason"));

        let err = CliArgumentSecurerError::ShellMetacharactersDetected {
            input: "test; rm".to_string(),
        };
        assert!(err.to_string().contains("test; rm"));

        let err = CliArgumentSecurerError::CommandExecutionFailed {
            reason: "not found".to_string(),
        };
        assert!(err.to_string().contains("not found"));
    }
}
