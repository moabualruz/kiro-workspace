/// Migration error types

use std::io;
use std::path::PathBuf;

pub type MigrationResult<T> = Result<T, MigrationError>;

#[derive(Debug)]
pub enum MigrationError {
    /// IO error during codebase analysis
    IoError(io::Error),
    /// Invalid codebase path
    InvalidCodebasePath(PathBuf),
    /// Failed to detect technology stack
    TechnologyDetectionFailed(String),
    /// Failed to extract domain models
    DomainExtractionFailed(String),
    /// Failed to extract APIs
    APIExtractionFailed(String),
    /// Invalid migration options
    InvalidMigrationOptions(String),
    /// Failed to create workspace project
    ProjectCreationFailed(String),
    /// Metadata error
    MetadataError(String),
    /// Serialization error
    SerializationError(String),
    /// Analysis confidence too low
    LowConfidence {
        confidence: f64,
        threshold: f64,
    },
    /// Unsupported language
    UnsupportedLanguage(String),
    /// Generic error
    Other(String),
}

impl std::fmt::Display for MigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MigrationError::IoError(e) => write!(f, "IO error: {}", e),
            MigrationError::InvalidCodebasePath(p) => {
                write!(f, "Invalid codebase path: {}", p.display())
            }
            MigrationError::TechnologyDetectionFailed(msg) => {
                write!(f, "Failed to detect technology stack: {}", msg)
            }
            MigrationError::DomainExtractionFailed(msg) => {
                write!(f, "Failed to extract domain models: {}", msg)
            }
            MigrationError::APIExtractionFailed(msg) => {
                write!(f, "Failed to extract APIs: {}", msg)
            }
            MigrationError::InvalidMigrationOptions(msg) => {
                write!(f, "Invalid migration options: {}", msg)
            }
            MigrationError::ProjectCreationFailed(msg) => {
                write!(f, "Failed to create workspace project: {}", msg)
            }
            MigrationError::MetadataError(msg) => write!(f, "Metadata error: {}", msg),
            MigrationError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            MigrationError::LowConfidence {
                confidence,
                threshold,
            } => {
                write!(
                    f,
                    "Analysis confidence too low: {:.2}% (threshold: {:.2}%)",
                    confidence * 100.0,
                    threshold * 100.0
                )
            }
            MigrationError::UnsupportedLanguage(lang) => {
                write!(f, "Unsupported language: {}", lang)
            }
            MigrationError::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for MigrationError {}

impl From<io::Error> for MigrationError {
    fn from(err: io::Error) -> Self {
        MigrationError::IoError(err)
    }
}

impl From<serde_json::Error> for MigrationError {
    fn from(err: serde_json::Error) -> Self {
        MigrationError::SerializationError(err.to_string())
    }
}
