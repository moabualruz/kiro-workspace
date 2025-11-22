//! Learning error types

use thiserror::Error;

/// Result type for learning operations
pub type LearningResult<T> = Result<T, LearningError>;

/// Learning error types
#[derive(Error, Debug)]
pub enum LearningError {
    #[error("Analysis failed: {0}")]
    AnalysisFailed(String),

    #[error("Pattern extraction failed: {0}")]
    PatternExtractionFailed(String),

    #[error("Invalid pattern: {0}")]
    InvalidPattern(String),

    #[error("Learning boundary violation: {0}")]
    BoundaryViolation(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl LearningError {
    /// Create an analysis failed error
    pub fn analysis_failed(msg: impl Into<String>) -> Self {
        LearningError::AnalysisFailed(msg.into())
    }

    /// Create a pattern extraction failed error
    pub fn pattern_extraction_failed(msg: impl Into<String>) -> Self {
        LearningError::PatternExtractionFailed(msg.into())
    }

    /// Create an invalid pattern error
    pub fn invalid_pattern(msg: impl Into<String>) -> Self {
        LearningError::InvalidPattern(msg.into())
    }

    /// Create a boundary violation error
    pub fn boundary_violation(msg: impl Into<String>) -> Self {
        LearningError::BoundaryViolation(msg.into())
    }

    /// Create an internal error
    pub fn internal(msg: impl Into<String>) -> Self {
        LearningError::Internal(msg.into())
    }
}
