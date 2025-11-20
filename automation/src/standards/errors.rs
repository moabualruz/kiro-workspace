use std::fmt;

/// Error types for standards enforcement operations
#[derive(Debug, Clone)]
pub enum StandardsEnforcementError {
    /// Configuration file not found or cannot be read
    ConfigurationNotFound(String),
    /// Configuration parsing failed
    ConfigurationParseError(String),
    /// Invalid standard definition
    InvalidStandard(String),
    /// Invalid rule definition
    InvalidRule(String),
    /// Validation failed
    ValidationError(String),
    /// Enforcement policy violation
    EnforcementFailed(String),
    /// Audit logging failed
    AuditError(String),
    /// IO error during file operations
    IoError(String),
    /// Standard not found
    StandardNotFound(String),
    /// Rule not found
    RuleNotFound(String),
    /// Serialization/Deserialization error
    SerializationError(String),
}

impl fmt::Display for StandardsEnforcementError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StandardsEnforcementError::ConfigurationNotFound(msg) => {
                write!(f, "Configuration not found: {}", msg)
            }
            StandardsEnforcementError::ConfigurationParseError(msg) => {
                write!(f, "Configuration parse error: {}", msg)
            }
            StandardsEnforcementError::InvalidStandard(msg) => {
                write!(f, "Invalid standard: {}", msg)
            }
            StandardsEnforcementError::InvalidRule(msg) => {
                write!(f, "Invalid rule: {}", msg)
            }
            StandardsEnforcementError::ValidationError(msg) => {
                write!(f, "Validation error: {}", msg)
            }
            StandardsEnforcementError::EnforcementFailed(msg) => {
                write!(f, "Enforcement failed: {}", msg)
            }
            StandardsEnforcementError::AuditError(msg) => {
                write!(f, "Audit error: {}", msg)
            }
            StandardsEnforcementError::IoError(msg) => {
                write!(f, "IO error: {}", msg)
            }
            StandardsEnforcementError::StandardNotFound(msg) => {
                write!(f, "Standard not found: {}", msg)
            }
            StandardsEnforcementError::RuleNotFound(msg) => {
                write!(f, "Rule not found: {}", msg)
            }
            StandardsEnforcementError::SerializationError(msg) => {
                write!(f, "Serialization error: {}", msg)
            }
        }
    }
}

impl std::error::Error for StandardsEnforcementError {}

/// Result type for standards enforcement operations
pub type StandardsEnforcementResult<T> = Result<T, StandardsEnforcementError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let error = StandardsEnforcementError::ConfigurationNotFound("test.yaml".to_string());
        assert_eq!(
            error.to_string(),
            "Configuration not found: test.yaml"
        );
    }

    #[test]
    fn test_validation_error_display() {
        let error = StandardsEnforcementError::ValidationError("Invalid pattern".to_string());
        assert_eq!(error.to_string(), "Validation error: Invalid pattern");
    }

    #[test]
    fn test_enforcement_error_display() {
        let error = StandardsEnforcementError::EnforcementFailed("Critical violation".to_string());
        assert_eq!(error.to_string(), "Enforcement failed: Critical violation");
    }
}
