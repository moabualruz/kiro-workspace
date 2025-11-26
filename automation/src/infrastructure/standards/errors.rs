/// Error types for standards enforcement operations
#[derive(thiserror::Error, Debug)]
pub enum StandardsEnforcementError {
    /// Configuration file not found or cannot be read
    #[error("Configuration not found: {0}")]
    ConfigurationNotFound(String),

    /// Configuration parsing failed
    #[error("Configuration parse error: {0}")]
    ConfigurationParseError(String),

    /// Invalid standard definition
    #[error("Invalid standard: {0}")]
    InvalidStandard(String),

    /// Invalid rule definition
    #[error("Invalid rule: {0}")]
    InvalidRule(String),

    /// Validation failed
    #[error("Validation error: {0}")]
    ValidationError(String),

    /// Enforcement policy violation
    #[error("Enforcement failed: {0}")]
    EnforcementFailed(String),

    /// Audit logging failed
    #[error("Audit error: {0}")]
    AuditError(String),

    /// IO error during file operations
    #[error("IO error: {0}")]
    IoError(String),

    /// Standard not found
    #[error("Standard not found: {0}")]
    StandardNotFound(String),

    /// Rule not found
    #[error("Rule not found: {0}")]
    RuleNotFound(String),

    /// Serialization/Deserialization error
    #[error("Serialization error: {0}")]
    SerializationError(String),
}

/// Result type for standards enforcement operations
pub type StandardsEnforcementResult<T> = Result<T, StandardsEnforcementError>;
