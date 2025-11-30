use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur during legal compliance checks
#[derive(Error, Debug)]
pub enum LegalError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("License file not found at {path}")]
    LicenseFileNotFound { path: PathBuf },

    #[error("Invalid license file format: {reason}")]
    InvalidLicenseFormat { reason: String },

    #[error("Unrecognized license type: {license}")]
    UnrecognizedLicense { license: String },

    #[error("File encoding error: {path} - {reason}")]
    EncodingError { path: PathBuf, reason: String },

    #[error("Failed to parse dependency manifest {path}: {reason}")]
    ManifestParseError { path: PathBuf, reason: String },

    #[error("License compatibility error: {reason}")]
    CompatibilityError { reason: String },

    #[error("Pattern compilation error: {reason}")]
    PatternError { reason: String },

    #[error("File modification error: {path} - {reason}")]
    FileModificationError { path: PathBuf, reason: String },

    #[error("Report generation error: {reason}")]
    ReportError { reason: String },

    #[error("Permission denied: {path}")]
    PermissionDenied { path: PathBuf },

    #[error("Timeout while processing {operation}")]
    Timeout { operation: String },

    #[error("File read error: {0} - {1}")]
    FileReadError(PathBuf, String),

    #[error("File write error: {0} - {1}")]
    FileWriteError(PathBuf, String),

    #[error("Unknown error: {0}")]
    Unknown(String),
}

pub type LegalResult<T> = Result<T, LegalError>;
