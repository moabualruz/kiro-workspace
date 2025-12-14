//! Error types for the profiling module
//!
//! This module defines all error types that can occur during profiling operations.

use std::fmt;

/// Errors that can occur during profiling operations
#[derive(Debug, Clone)]
pub enum ProfilingError {
    /// Profiling tools not installed or not available
    ToolsNotAvailable(String),

    /// Permission denied for profiling operation
    PermissionDenied,

    /// Profiling data collection failed
    CollectionFailed(String),

    /// Analysis of profiling data failed
    AnalysisFailed(String),

    /// Report generation failed
    ReportGenerationFailed(String),

    /// Baseline not found
    BaselineNotFound(String),

    /// Tool validation failed
    ValidationFailed(String),
}

impl fmt::Display for ProfilingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProfilingError::ToolsNotAvailable(msg) => {
                write!(f, "Profiling tools not available: {}", msg)
            },
            ProfilingError::PermissionDenied => {
                write!(f, "Permission denied for profiling operation")
            },
            ProfilingError::CollectionFailed(msg) => {
                write!(f, "Profiling data collection failed: {}", msg)
            },
            ProfilingError::AnalysisFailed(msg) => {
                write!(f, "Profiling analysis failed: {}", msg)
            },
            ProfilingError::ReportGenerationFailed(msg) => {
                write!(f, "Report generation failed: {}", msg)
            },
            ProfilingError::BaselineNotFound(msg) => {
                write!(f, "Baseline not found: {}", msg)
            },
            ProfilingError::ValidationFailed(msg) => {
                write!(f, "Tool validation failed: {}", msg)
            },
        }
    }
}

impl std::error::Error for ProfilingError {}

/// Result type for profiling operations
pub type Result<T> = std::result::Result<T, ProfilingError>;
