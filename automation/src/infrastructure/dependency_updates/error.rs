//! Error types for dependency update operations

use std::fmt;

/// Result type for dependency update operations
pub type Result<T> = std::result::Result<T, Error>;

/// Error types for dependency update operations
#[derive(Debug, Clone)]
pub enum Error {
    /// Dependency not found
    DependencyNotFound(String),

    /// Invalid version format
    InvalidVersion(String),

    /// Cargo.toml parsing error
    CargoTomlParseError(String),

    /// Cargo.lock parsing error
    CargoLockParseError(String),

    /// Crates.io API error
    CratesIoError(String),

    /// Build failure
    BuildFailure(String),

    /// Test failure
    TestFailure(String),

    /// Version conflict
    VersionConflict(String),

    /// Yanked version
    YankedVersion(String),

    /// IO error
    IoError(String),

    /// Report generation error
    ReportGeneration(String),

    /// Generic error
    Other(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::DependencyNotFound(name) => write!(f, "Dependency not found: {}", name),
            Error::InvalidVersion(version) => write!(f, "Invalid version format: {}", version),
            Error::CargoTomlParseError(msg) => write!(f, "Failed to parse Cargo.toml: {}", msg),
            Error::CargoLockParseError(msg) => write!(f, "Failed to parse Cargo.lock: {}", msg),
            Error::CratesIoError(msg) => write!(f, "Crates.io API error: {}", msg),
            Error::BuildFailure(msg) => write!(f, "Build failure: {}", msg),
            Error::TestFailure(msg) => write!(f, "Test failure: {}", msg),
            Error::VersionConflict(msg) => write!(f, "Version conflict: {}", msg),
            Error::YankedVersion(version) => write!(f, "Yanked version: {}", version),
            Error::IoError(msg) => write!(f, "IO error: {}", msg),
            Error::ReportGeneration(msg) => write!(f, "Report generation error: {}", msg),
            Error::Other(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::IoError(err.to_string())
    }
}

impl From<String> for Error {
    fn from(err: String) -> Self {
        Error::Other(err)
    }
}

impl From<&str> for Error {
    fn from(err: &str) -> Self {
        Error::Other(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = Error::DependencyNotFound("serde".to_string());
        assert_eq!(err.to_string(), "Dependency not found: serde");
    }

    #[test]
    fn test_error_from_string() {
        let err: Error = "test error".into();
        assert_eq!(err.to_string(), "Error: test error");
    }

    #[test]
    fn test_error_from_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err: Error = io_err.into();
        assert!(err.to_string().contains("IO error"));
    }
}
