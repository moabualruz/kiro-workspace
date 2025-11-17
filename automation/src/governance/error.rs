//! Governance error types

use thiserror::Error;

/// Result type for governance operations
pub type GovernanceResult<T> = Result<T, GovernanceError>;

/// Governance error types
#[derive(Error, Debug)]
pub enum GovernanceError {
    #[error("Rule violation: {0}")]
    RuleViolation(String),

    #[error("Compliance violation: {0}")]
    ComplianceViolation(String),

    #[error("Security violation: {0}")]
    SecurityViolation(String),

    #[error("Access denied: {0}")]
    AccessDenied(String),

    #[error("Invalid rule: {0}")]
    InvalidRule(String),

    #[error("Rule not found: {0}")]
    RuleNotFound(String),

    #[error("Rule validation failed: {0}")]
    RuleValidationFailed(String),

    #[error("Evaluation error: {0}")]
    EvaluationError(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl GovernanceError {
    /// Create a rule violation error
    pub fn rule_violation(msg: impl Into<String>) -> Self {
        GovernanceError::RuleViolation(msg.into())
    }

    /// Create a compliance violation error
    pub fn compliance_violation(msg: impl Into<String>) -> Self {
        GovernanceError::ComplianceViolation(msg.into())
    }

    /// Create a security violation error
    pub fn security_violation(msg: impl Into<String>) -> Self {
        GovernanceError::SecurityViolation(msg.into())
    }

    /// Create an access denied error
    pub fn access_denied(msg: impl Into<String>) -> Self {
        GovernanceError::AccessDenied(msg.into())
    }

    /// Create an invalid rule error
    pub fn invalid_rule(msg: impl Into<String>) -> Self {
        GovernanceError::InvalidRule(msg.into())
    }

    /// Create an internal error
    pub fn internal(msg: impl Into<String>) -> Self {
        GovernanceError::Internal(msg.into())
    }
}
