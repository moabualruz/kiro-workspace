//! Improvement Proposals error types

use thiserror::Error;

/// Result type for improvement proposal operations
pub type ImprovementProposalResult<T> = Result<T, ImprovementProposalError>;

/// Improvement Proposals error types
#[derive(Error, Debug)]
pub enum ImprovementProposalError {
    #[error("Analysis failed: {0}")]
    AnalysisFailed(String),

    #[error("Generation failed: {0}")]
    GenerationFailed(String),

    #[error("Storage failed: {0}")]
    StorageFailed(String),

    #[error("Workflow error: {0}")]
    WorkflowError(String),

    #[error("Application error: {0}")]
    ApplicationError(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Logging error: {0}")]
    LoggingError(String),

    #[error("Proposal not found: {0}")]
    ProposalNotFound(String),

    #[error("Invalid state transition: {0}")]
    InvalidStateTransition(String),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl ImprovementProposalError {
    /// Create an analysis failed error
    pub fn analysis_failed(msg: impl Into<String>) -> Self {
        ImprovementProposalError::AnalysisFailed(msg.into())
    }

    /// Create a generation failed error
    pub fn generation_failed(msg: impl Into<String>) -> Self {
        ImprovementProposalError::GenerationFailed(msg.into())
    }

    /// Create a storage failed error
    pub fn storage_failed(msg: impl Into<String>) -> Self {
        ImprovementProposalError::StorageFailed(msg.into())
    }

    /// Create a workflow error
    pub fn workflow_error(msg: impl Into<String>) -> Self {
        ImprovementProposalError::WorkflowError(msg.into())
    }

    /// Create an application error
    pub fn application_error(msg: impl Into<String>) -> Self {
        ImprovementProposalError::ApplicationError(msg.into())
    }

    /// Create a validation error
    pub fn validation_error(msg: impl Into<String>) -> Self {
        ImprovementProposalError::ValidationError(msg.into())
    }

    /// Create a logging error
    pub fn logging_error(msg: impl Into<String>) -> Self {
        ImprovementProposalError::LoggingError(msg.into())
    }

    /// Create a proposal not found error
    pub fn proposal_not_found(msg: impl Into<String>) -> Self {
        ImprovementProposalError::ProposalNotFound(msg.into())
    }

    /// Create an invalid state transition error
    pub fn invalid_state_transition(msg: impl Into<String>) -> Self {
        ImprovementProposalError::InvalidStateTransition(msg.into())
    }

    /// Create an unauthorized error
    pub fn unauthorized(msg: impl Into<String>) -> Self {
        ImprovementProposalError::Unauthorized(msg.into())
    }

    /// Create an internal error
    pub fn internal(msg: impl Into<String>) -> Self {
        ImprovementProposalError::Internal(msg.into())
    }
}
