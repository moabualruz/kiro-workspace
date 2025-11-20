use std::fmt;

/// Error types for exception management operations
#[derive(Debug, Clone)]
pub enum ExceptionManagementError {
    /// Exception request validation failed
    ValidationError(String),
    /// Exception not found
    NotFound(String),
    /// Invalid exception scope
    InvalidScope(String),
    /// Invalid exception duration
    InvalidDuration(String),
    /// Invalid status transition
    InvalidStatusTransition(String),
    /// Serialization/Deserialization error
    SerializationError(String),
    /// Storage error
    StorageError(String),
    /// Notification error
    NotificationError(String),
    /// Audit logging error
    AuditError(String),
    /// Unauthorized access
    Unauthorized(String),
}

impl fmt::Display for ExceptionManagementError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExceptionManagementError::ValidationError(msg) => {
                write!(f, "Validation error: {}", msg)
            }
            ExceptionManagementError::NotFound(msg) => {
                write!(f, "Not found: {}", msg)
            }
            ExceptionManagementError::InvalidScope(msg) => {
                write!(f, "Invalid scope: {}", msg)
            }
            ExceptionManagementError::InvalidDuration(msg) => {
                write!(f, "Invalid duration: {}", msg)
            }
            ExceptionManagementError::InvalidStatusTransition(msg) => {
                write!(f, "Invalid status transition: {}", msg)
            }
            ExceptionManagementError::SerializationError(msg) => {
                write!(f, "Serialization error: {}", msg)
            }
            ExceptionManagementError::StorageError(msg) => {
                write!(f, "Storage error: {}", msg)
            }
            ExceptionManagementError::NotificationError(msg) => {
                write!(f, "Notification error: {}", msg)
            }
            ExceptionManagementError::AuditError(msg) => {
                write!(f, "Audit error: {}", msg)
            }
            ExceptionManagementError::Unauthorized(msg) => {
                write!(f, "Unauthorized: {}", msg)
            }
        }
    }
}

impl std::error::Error for ExceptionManagementError {}

/// Result type for exception management operations
pub type ExceptionManagementResult<T> = Result<T, ExceptionManagementError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_error_display() {
        let error = ExceptionManagementError::ValidationError("Missing rationale".to_string());
        assert_eq!(error.to_string(), "Validation error: Missing rationale");
    }

    #[test]
    fn test_not_found_error_display() {
        let error = ExceptionManagementError::NotFound("Exception not found".to_string());
        assert_eq!(error.to_string(), "Not found: Exception not found");
    }

    #[test]
    fn test_invalid_scope_error_display() {
        let error = ExceptionManagementError::InvalidScope("Unknown scope type".to_string());
        assert_eq!(error.to_string(), "Invalid scope: Unknown scope type");
    }
}
