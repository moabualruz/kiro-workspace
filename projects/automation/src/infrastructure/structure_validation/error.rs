//! Error types for structure validation

use std::fmt;
use std::io;
use std::path::PathBuf;

/// Result type for structure validation operations
pub type StructureValidationResult<T> = Result<T, StructureValidationError>;

/// Errors that can occur during structure validation
#[derive(Debug, Clone)]
#[allow(clippy::enum_variant_names)]
pub enum StructureValidationError {
    /// Configuration error
    ConfigurationError {
        message: String,
        suggestion: Option<String>,
    },

    /// File system error
    FileSystemError {
        path: PathBuf,
        message: String,
        suggestion: Option<String>,
    },

    /// Parse error
    ParseError {
        file: PathBuf,
        line: usize,
        message: String,
        suggestion: Option<String>,
    },

    /// Validation error
    ValidationError {
        message: String,
        suggestion: Option<String>,
    },

    /// IO error
    IoError {
        message: String,
        suggestion: Option<String>,
    },
}

impl StructureValidationError {
    /// Create a configuration error
    pub fn configuration(message: impl Into<String>) -> Self {
        Self::ConfigurationError {
            message: message.into(),
            suggestion: None,
        }
    }

    /// Create a configuration error with suggestion
    pub fn configuration_with_suggestion(
        message: impl Into<String>,
        suggestion: impl Into<String>,
    ) -> Self {
        Self::ConfigurationError {
            message: message.into(),
            suggestion: Some(suggestion.into()),
        }
    }

    /// Create a file system error
    pub fn file_system(path: impl Into<PathBuf>, message: impl Into<String>) -> Self {
        Self::FileSystemError {
            path: path.into(),
            message: message.into(),
            suggestion: None,
        }
    }

    /// Create a file system error with suggestion
    pub fn file_system_with_suggestion(
        path: impl Into<PathBuf>,
        message: impl Into<String>,
        suggestion: impl Into<String>,
    ) -> Self {
        Self::FileSystemError {
            path: path.into(),
            message: message.into(),
            suggestion: Some(suggestion.into()),
        }
    }

    /// Create a parse error
    pub fn parse(file: impl Into<PathBuf>, line: usize, message: impl Into<String>) -> Self {
        Self::ParseError {
            file: file.into(),
            line,
            message: message.into(),
            suggestion: None,
        }
    }

    /// Create a parse error with suggestion
    pub fn parse_with_suggestion(
        file: impl Into<PathBuf>,
        line: usize,
        message: impl Into<String>,
        suggestion: impl Into<String>,
    ) -> Self {
        Self::ParseError {
            file: file.into(),
            line,
            message: message.into(),
            suggestion: Some(suggestion.into()),
        }
    }

    /// Create a validation error
    pub fn validation(message: impl Into<String>) -> Self {
        Self::ValidationError {
            message: message.into(),
            suggestion: None,
        }
    }

    /// Create a validation error with suggestion
    pub fn validation_with_suggestion(
        message: impl Into<String>,
        suggestion: impl Into<String>,
    ) -> Self {
        Self::ValidationError {
            message: message.into(),
            suggestion: Some(suggestion.into()),
        }
    }

    /// Create an IO error
    pub fn io(message: impl Into<String>) -> Self {
        Self::IoError {
            message: message.into(),
            suggestion: None,
        }
    }

    /// Create an IO error with suggestion
    pub fn io_with_suggestion(message: impl Into<String>, suggestion: impl Into<String>) -> Self {
        Self::IoError {
            message: message.into(),
            suggestion: Some(suggestion.into()),
        }
    }

    /// Get the exit code for this error
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::ConfigurationError { .. } => 2,
            Self::FileSystemError { .. } => 3,
            Self::ParseError { .. } => 4,
            Self::ValidationError { .. } => 1,
            Self::IoError { .. } => 3,
        }
    }

    /// Get the suggestion for this error
    pub fn suggestion(&self) -> Option<&str> {
        match self {
            Self::ConfigurationError { suggestion, .. }
            | Self::FileSystemError { suggestion, .. }
            | Self::ParseError { suggestion, .. }
            | Self::ValidationError { suggestion, .. }
            | Self::IoError { suggestion, .. } => suggestion.as_deref(),
        }
    }
}

impl fmt::Display for StructureValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConfigurationError {
                message,
                suggestion,
            } => {
                write!(f, "Configuration error: {}", message)?;
                if let Some(s) = suggestion {
                    write!(f, "\nSuggestion: {}", s)?;
                }
                Ok(())
            },
            Self::FileSystemError {
                path,
                message,
                suggestion,
            } => {
                write!(f, "File system error at {}: {}", path.display(), message)?;
                if let Some(s) = suggestion {
                    write!(f, "\nSuggestion: {}", s)?;
                }
                Ok(())
            },
            Self::ParseError {
                file,
                line,
                message,
                suggestion,
            } => {
                write!(
                    f,
                    "Parse error in {} at line {}: {}",
                    file.display(),
                    line,
                    message
                )?;
                if let Some(s) = suggestion {
                    write!(f, "\nSuggestion: {}", s)?;
                }
                Ok(())
            },
            Self::ValidationError {
                message,
                suggestion,
            } => {
                write!(f, "Validation error: {}", message)?;
                if let Some(s) = suggestion {
                    write!(f, "\nSuggestion: {}", s)?;
                }
                Ok(())
            },
            Self::IoError {
                message,
                suggestion,
            } => {
                write!(f, "IO error: {}", message)?;
                if let Some(s) = suggestion {
                    write!(f, "\nSuggestion: {}", s)?;
                }
                Ok(())
            },
        }
    }
}

impl std::error::Error for StructureValidationError {}

impl From<io::Error> for StructureValidationError {
    fn from(err: io::Error) -> Self {
        Self::io(err.to_string())
    }
}
