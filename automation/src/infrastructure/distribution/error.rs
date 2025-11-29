//! Distribution pipeline error types

use thiserror::Error;

/// Distribution pipeline error type
#[derive(Error, Debug)]
pub enum DistributionError {
    /// Build failed
    #[error("Build failed: {0}")]
    BuildFailed(String),

    /// Packaging failed
    #[error("Packaging failed: {0}")]
    PackagingFailed(String),

    /// Documentation generation failed
    #[error("Documentation generation failed: {0}")]
    DocumentationFailed(String),

    /// Guide generation failed
    #[error("Guide generation failed: {0}")]
    GuideFailed(String),

    /// Verification failed
    #[error("Verification failed: {0}")]
    VerificationFailed(String),

    /// IO error
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    /// Configuration error
    #[error("Configuration error: {0}")]
    ConfigError(String),
}

/// Result type for distribution operations
pub type Result<T> = std::result::Result<T, DistributionError>;
