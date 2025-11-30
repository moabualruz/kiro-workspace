//! Error types for quality checks

use thiserror::Error;

/// Result type for quality check operations
pub type Result<T> = std::result::Result<T, Error>;

/// Error type for quality check operations
#[derive(Error, Debug)]
#[allow(clippy::enum_variant_names)]
pub enum Error {
    /// IO error during check execution
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    /// Tool not found (rustfmt, clippy, cargo, cargo audit)
    #[error("Tool not found: {0}. Please ensure it is installed and in PATH")]
    ToolNotFound(String),

    /// Check execution failed
    #[error("Check execution failed: {0}")]
    ExecutionFailed(String),

    /// Check timed out
    #[error("Check timed out after {0} seconds")]
    Timeout(u64),

    /// Failed to parse check output
    #[error("Failed to parse check output: {0}")]
    ParseError(String),

    /// Invalid configuration
    #[error("Invalid configuration: {0}")]
    ConfigError(String),

    /// Serialization error
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    /// Generic error
    #[error("{0}")]
    Other(String),
}

impl Error {
    /// Create a tool not found error
    pub fn tool_not_found(tool: impl Into<String>) -> Self {
        Error::ToolNotFound(tool.into())
    }

    /// Create an execution failed error
    pub fn execution_failed(reason: impl Into<String>) -> Self {
        Error::ExecutionFailed(reason.into())
    }

    /// Create a parse error
    pub fn parse_error(reason: impl Into<String>) -> Self {
        Error::ParseError(reason.into())
    }

    /// Create a config error
    pub fn config_error(reason: impl Into<String>) -> Self {
        Error::ConfigError(reason.into())
    }

    /// Create a generic error
    pub fn other(reason: impl Into<String>) -> Self {
        Error::Other(reason.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_not_found_error() {
        let err = Error::tool_not_found("rustfmt");
        assert!(err.to_string().contains("rustfmt"));
    }

    #[test]
    fn test_execution_failed_error() {
        let err = Error::execution_failed("command failed");
        assert!(err.to_string().contains("command failed"));
    }

    #[test]
    fn test_parse_error() {
        let err = Error::parse_error("invalid output");
        assert!(err.to_string().contains("invalid output"));
    }
}
