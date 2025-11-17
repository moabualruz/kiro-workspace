/// CLI Error Handling Module
/// 
/// Provides standardized error codes and messages for CLI operations.
/// Implements Requirement 64 (CLI Command Specification) with standardized error codes.

use std::fmt;
use std::process;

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

#[cfg(test)]
mod tests {
    use super::*;
    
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
        assert_eq!(CliErrorCode::InvalidArguments.description(), "Invalid arguments");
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
        assert_eq!(err.suggestion, Some("Use 'wst project list' to see available projects".to_string()));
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
}
