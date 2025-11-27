//! Error types for command and query execution.
//!
//! This module defines comprehensive error types for command and query operations,
//! providing detailed context information for debugging and logging.
//!
//! # Error Types
//!
//! ## CommandError
//!
//! Represents failures during command execution:
//! - `ValidationError`: Command fields failed validation
//! - `ExecutionError`: Business logic failed during execution
//! - `NotFound`: Referenced entity doesn't exist
//! - `Conflict`: State conflict prevents operation
//! - `HandlerNotFound`: No handler registered for command type
//!
//! ## QueryError
//!
//! Represents failures during query execution:
//! - `ValidationError`: Query fields failed validation
//! - `ExecutionError`: Query execution failed
//! - `NotFound`: Requested data doesn't exist
//! - `HandlerNotFound`: No handler registered for query type
//!
//! # Error Context
//!
//! All errors include context information for debugging:
//! - Command/query type name
//! - Failure reason
//! - Resource information (for NotFound errors)
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::errors::CommandError;
//!
//! // Validation error
//! let error = CommandError::ValidationError {
//!     command_type: "CreateUserCommand".to_string(),
//!     reason: "Email is invalid".to_string(),
//! };
//! println!("Error: {}", error);
//!
//! // Not found error
//! let error = CommandError::NotFound {
//!     command_type: "UpdateUserCommand".to_string(),
//!     resource_type: "User".to_string(),
//!     resource_id: "user-123".to_string(),
//! };
//! println!("Error: {}", error);
//! ```

use std::fmt;
use serde::{Deserialize, Serialize};

/// Error type for command execution failures.
///
/// CommandError provides detailed context about what went wrong during command execution,
/// including the command type, affected resource, and failure reason.
///
/// # Variants
///
/// - `ValidationError`: Command fields failed validation before execution
/// - `ExecutionError`: Business logic failed during execution
/// - `NotFound`: Referenced entity doesn't exist
/// - `Conflict`: State conflict prevents operation (e.g., duplicate key)
/// - `HandlerNotFound`: No handler registered for command type
///
/// # Error Context
///
/// Each error variant includes:
/// - `command_type`: The name of the command that failed
/// - `reason`: A descriptive message explaining the failure
/// - `resource_type` and `resource_id`: For NotFound errors, identifies the missing resource
///
/// # Examples
///
/// ```ignore
/// use crate::application::errors::CommandError;
///
/// // Validation error
/// let error = CommandError::ValidationError {
///     command_type: "CreateUserCommand".to_string(),
///     reason: "Email cannot be empty".to_string(),
/// };
///
/// // Not found error
/// let error = CommandError::NotFound {
///     command_type: "UpdateUserCommand".to_string(),
///     resource_type: "User".to_string(),
///     resource_id: "user-123".to_string(),
/// };
///
/// // Conflict error
/// let error = CommandError::Conflict {
///     command_type: "CreateUserCommand".to_string(),
///     reason: "Email already exists".to_string(),
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommandError {
    /// Validation error - command fields failed validation
    ValidationError {
        /// The command type that failed validation
        command_type: String,
        /// The reason for validation failure
        reason: String,
    },
    /// Execution error - command failed during execution
    ExecutionError {
        /// The command type that failed
        command_type: String,
        /// The reason for execution failure
        reason: String,
    },
    /// Not found error - referenced entity doesn't exist
    NotFound {
        /// The command type that failed
        command_type: String,
        /// The resource type that wasn't found
        resource_type: String,
        /// The resource identifier
        resource_id: String,
    },
    /// Conflict error - state conflict prevents operation
    Conflict {
        /// The command type that failed
        command_type: String,
        /// The reason for the conflict
        reason: String,
    },
    /// Handler not found - no handler registered for command type
    HandlerNotFound {
        /// The command type that has no handler
        command_type: String,
    },
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandError::ValidationError {
                command_type,
                reason,
            } => {
                write!(
                    f,
                    "Validation error for {}: {}",
                    command_type, reason
                )
            }
            CommandError::ExecutionError {
                command_type,
                reason,
            } => {
                write!(
                    f,
                    "Execution error for {}: {}",
                    command_type, reason
                )
            }
            CommandError::NotFound {
                command_type,
                resource_type,
                resource_id,
            } => {
                write!(
                    f,
                    "{} not found for {}: {}",
                    resource_type, command_type, resource_id
                )
            }
            CommandError::Conflict {
                command_type,
                reason,
            } => {
                write!(
                    f,
                    "Conflict error for {}: {}",
                    command_type, reason
                )
            }
            CommandError::HandlerNotFound { command_type } => {
                write!(f, "No handler registered for command: {}", command_type)
            }
        }
    }
}

impl std::error::Error for CommandError {}

/// Error type for query execution failures.
///
/// QueryError provides detailed context about what went wrong during query execution,
/// including the query type and failure reason.
///
/// # Variants
///
/// - `ValidationError`: Query fields failed validation before execution
/// - `ExecutionError`: Query execution failed (e.g., database error)
/// - `NotFound`: Requested data doesn't exist
/// - `HandlerNotFound`: No handler registered for query type
///
/// # Error Context
///
/// Each error variant includes:
/// - `query_type`: The name of the query that failed
/// - `reason`: A descriptive message explaining the failure
///
/// # Examples
///
/// ```ignore
/// use crate::application::errors::QueryError;
///
/// // Validation error
/// let error = QueryError::ValidationError {
///     query_type: "GetUserQuery".to_string(),
///     reason: "User ID cannot be empty".to_string(),
/// };
///
/// // Not found error
/// let error = QueryError::NotFound {
///     query_type: "GetUserQuery".to_string(),
///     reason: "User not found".to_string(),
/// };
///
/// // Execution error
/// let error = QueryError::ExecutionError {
///     query_type: "ListUsersQuery".to_string(),
///     reason: "Database connection failed".to_string(),
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QueryError {
    /// Validation error - query fields failed validation
    ValidationError {
        /// The query type that failed validation
        query_type: String,
        /// The reason for validation failure
        reason: String,
    },
    /// Execution error - query failed during execution
    ExecutionError {
        /// The query type that failed
        query_type: String,
        /// The reason for execution failure
        reason: String,
    },
    /// Not found error - requested data doesn't exist
    NotFound {
        /// The query type that failed
        query_type: String,
        /// The reason for not found
        reason: String,
    },
    /// Handler not found - no handler registered for query type
    HandlerNotFound {
        /// The query type that has no handler
        query_type: String,
    },
}

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QueryError::ValidationError {
                query_type,
                reason,
            } => {
                write!(
                    f,
                    "Validation error for {}: {}",
                    query_type, reason
                )
            }
            QueryError::ExecutionError {
                query_type,
                reason,
            } => {
                write!(
                    f,
                    "Execution error for {}: {}",
                    query_type, reason
                )
            }
            QueryError::NotFound { query_type, reason } => {
                write!(f, "{} not found for {}", reason, query_type)
            }
            QueryError::HandlerNotFound { query_type } => {
                write!(f, "No handler registered for query: {}", query_type)
            }
        }
    }
}

impl std::error::Error for QueryError {}

// Note: From implementations for CommandError and QueryError would need to be
// implemented for each specific command/query error type. This is typically done
// in the handlers or command/query implementations themselves.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_error_validation_display() {
        let error = CommandError::ValidationError {
            command_type: "CreateUserCommand".to_string(),
            reason: "Email is invalid".to_string(),
        };
        assert_eq!(
            error.to_string(),
            "Validation error for CreateUserCommand: Email is invalid"
        );
    }

    #[test]
    fn test_command_error_not_found_display() {
        let error = CommandError::NotFound {
            command_type: "UpdateUserCommand".to_string(),
            resource_type: "User".to_string(),
            resource_id: "user-123".to_string(),
        };
        assert_eq!(
            error.to_string(),
            "User not found for UpdateUserCommand: user-123"
        );
    }

    #[test]
    fn test_query_error_validation_display() {
        let error = QueryError::ValidationError {
            query_type: "GetUserQuery".to_string(),
            reason: "User ID is required".to_string(),
        };
        assert_eq!(
            error.to_string(),
            "Validation error for GetUserQuery: User ID is required"
        );
    }

    #[test]
    fn test_query_error_not_found_display() {
        let error = QueryError::NotFound {
            query_type: "GetUserQuery".to_string(),
            reason: "User".to_string(),
        };
        assert_eq!(
            error.to_string(),
            "User not found for GetUserQuery"
        );
    }

    #[test]
    fn test_query_error_serialization() {
        let error = QueryError::ValidationError {
            query_type: "GetUserQuery".to_string(),
            reason: "User ID is required".to_string(),
        };
        
        // Test JSON serialization
        let json = serde_json::to_string(&error).expect("Failed to serialize");
        assert!(json.contains("GetUserQuery"));
        assert!(json.contains("User ID is required"));
        
        // Test JSON deserialization
        let deserialized: QueryError = serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(error.to_string(), deserialized.to_string());
    }

    #[test]
    fn test_query_error_handler_not_found_serialization() {
        let error = QueryError::HandlerNotFound {
            query_type: "GetProjectQuery".to_string(),
        };
        
        let json = serde_json::to_string(&error).expect("Failed to serialize");
        assert!(json.contains("GetProjectQuery"));
        
        let deserialized: QueryError = serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(error.to_string(), deserialized.to_string());
    }

    #[test]
    fn test_command_error_serialization() {
        let error = CommandError::ValidationError {
            command_type: "CreateUserCommand".to_string(),
            reason: "Email is invalid".to_string(),
        };
        
        // Test JSON serialization
        let json = serde_json::to_string(&error).expect("Failed to serialize");
        assert!(json.contains("CreateUserCommand"));
        assert!(json.contains("Email is invalid"));
        
        // Test JSON deserialization
        let deserialized: CommandError = serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(error.to_string(), deserialized.to_string());
    }
}
