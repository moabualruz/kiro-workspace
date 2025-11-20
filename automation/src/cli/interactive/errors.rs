//! Error types for interactive workflows
//!
//! Defines all error types used throughout the interactive workflows system,
//! including prompt errors, validation errors, progress errors, and summary errors.

use std::fmt;

/// Errors that can occur during input prompting
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptError {
    /// Failed to read input from stdin
    InputReadFailed(String),
    /// Failed to display prompt
    DisplayFailed(String),
    /// User cancelled the prompt
    UserCancelled,
    /// Invalid prompt configuration
    InvalidConfiguration(String),
}

impl fmt::Display for PromptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PromptError::InputReadFailed(msg) => write!(f, "Failed to read input: {}", msg),
            PromptError::DisplayFailed(msg) => write!(f, "Failed to display prompt: {}", msg),
            PromptError::UserCancelled => write!(f, "User cancelled the prompt"),
            PromptError::InvalidConfiguration(msg) => {
                write!(f, "Invalid prompt configuration: {}", msg)
            }
        }
    }
}

impl std::error::Error for PromptError {}

/// Errors that can occur during input validation
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    /// Input type doesn't match expected type
    InvalidType {
        field: String,
        expected: String,
        received: String,
    },
    /// Input violates length constraints
    LengthConstraintViolation {
        field: String,
        min: Option<usize>,
        max: Option<usize>,
        actual: usize,
    },
    /// Input doesn't match required pattern
    PatternMismatch {
        field: String,
        pattern: String,
        value: String,
    },
    /// Input not in allowed values
    NotInAllowedValues {
        field: String,
        allowed: Vec<String>,
        value: String,
    },
    /// Required field is missing
    RequiredFieldMissing(String),
    /// Custom validation error
    Custom {
        field: String,
        message: String,
    },
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::InvalidType {
                field,
                expected,
                received,
            } => {
                write!(
                    f,
                    "Field '{}': expected type {}, got {}",
                    field, expected, received
                )
            }
            ValidationError::LengthConstraintViolation {
                field,
                min,
                max,
                actual,
            } => {
                let constraint = match (min, max) {
                    (Some(m), Some(max_val)) => format!("between {} and {}", m, max_val),
                    (Some(m), None) => format!("at least {}", m),
                    (None, Some(max_val)) => format!("at most {}", max_val),
                    (None, None) => "valid length".to_string(),
                };
                write!(
                    f,
                    "Field '{}': length must be {}, got {}",
                    field, constraint, actual
                )
            }
            ValidationError::PatternMismatch {
                field,
                pattern,
                value,
            } => {
                write!(
                    f,
                    "Field '{}': value '{}' doesn't match pattern '{}'",
                    field, value, pattern
                )
            }
            ValidationError::NotInAllowedValues {
                field,
                allowed,
                value,
            } => {
                write!(
                    f,
                    "Field '{}': '{}' is not in allowed values: {}",
                    field,
                    value,
                    allowed.join(", ")
                )
            }
            ValidationError::RequiredFieldMissing(field) => {
                write!(f, "Required field '{}' is missing", field)
            }
            ValidationError::Custom { field, message } => {
                write!(f, "Field '{}': {}", field, message)
            }
        }
    }
}

impl std::error::Error for ValidationError {}

/// Errors that can occur during progress tracking
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgressError {
    /// Failed to update progress state
    StateUpdateFailed(String),
    /// Failed to render progress display
    RenderFailed(String),
    /// Invalid progress state transition
    InvalidStateTransition {
        current: String,
        attempted: String,
    },
    /// Step number out of range
    StepOutOfRange {
        total_steps: usize,
        attempted_step: usize,
    },
}

impl fmt::Display for ProgressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProgressError::StateUpdateFailed(msg) => {
                write!(f, "Failed to update progress state: {}", msg)
            }
            ProgressError::RenderFailed(msg) => {
                write!(f, "Failed to render progress: {}", msg)
            }
            ProgressError::InvalidStateTransition { current, attempted } => {
                write!(
                    f,
                    "Invalid state transition from '{}' to '{}'",
                    current, attempted
                )
            }
            ProgressError::StepOutOfRange {
                total_steps,
                attempted_step,
            } => {
                write!(
                    f,
                    "Step {} out of range (total steps: {})",
                    attempted_step, total_steps
                )
            }
        }
    }
}

impl std::error::Error for ProgressError {}

/// Errors that can occur during summary generation
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SummaryError {
    /// Failed to collect step results
    CollectionFailed(String),
    /// Failed to format summary
    FormatFailed(String),
    /// No results to summarize
    NoResults,
    /// Invalid summary state
    InvalidState(String),
}

impl fmt::Display for SummaryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SummaryError::CollectionFailed(msg) => {
                write!(f, "Failed to collect step results: {}", msg)
            }
            SummaryError::FormatFailed(msg) => {
                write!(f, "Failed to format summary: {}", msg)
            }
            SummaryError::NoResults => {
                write!(f, "No results to summarize")
            }
            SummaryError::InvalidState(msg) => {
                write!(f, "Invalid summary state: {}", msg)
            }
        }
    }
}

impl std::error::Error for SummaryError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prompt_error_display() {
        let err = PromptError::InputReadFailed("EOF reached".to_string());
        assert_eq!(err.to_string(), "Failed to read input: EOF reached");
    }

    #[test]
    fn test_validation_error_display() {
        let err = ValidationError::InvalidType {
            field: "age".to_string(),
            expected: "number".to_string(),
            received: "string".to_string(),
        };
        assert_eq!(
            err.to_string(),
            "Field 'age': expected type number, got string"
        );
    }

    #[test]
    fn test_progress_error_display() {
        let err = ProgressError::StepOutOfRange {
            total_steps: 5,
            attempted_step: 10,
        };
        assert_eq!(
            err.to_string(),
            "Step 10 out of range (total steps: 5)"
        );
    }

    #[test]
    fn test_summary_error_display() {
        let err = SummaryError::NoResults;
        assert_eq!(err.to_string(), "No results to summarize");
    }
}
