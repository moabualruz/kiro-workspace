//! Error types for snapshot testing
//!
//! This module defines error types used throughout the snapshot testing system.

use std::fmt;

/// Result type for snapshot operations
pub type SnapshotResult<T> = Result<T, SnapshotError>;

/// Errors that can occur during snapshot testing
#[derive(Debug)]
pub enum SnapshotError {
    /// Snapshot mismatch between expected and actual
    Mismatch {
        /// Name of the snapshot that mismatched
        name: String,
        /// Diff showing the differences
        diff: String,
    },

    /// No approved snapshot found for comparison
    MissingSnapshot {
        /// Name of the missing snapshot
        name: String,
    },

    /// Failed to capture snapshot data
    CaptureFailure(std::io::Error),

    /// Invalid normalization pattern
    NormalizationFailure(regex::Error),

    /// Failed to approve or update snapshot
    ApprovalFailure(String),
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SnapshotError::Mismatch { name, diff } => {
                write!(
                    f,
                    "Snapshot mismatch for '{}':\n\n{}\n\nRun `cargo insta review` to review and approve changes.",
                    name, diff
                )
            }
            SnapshotError::MissingSnapshot { name } => {
                write!(
                    f,
                    "No approved snapshot found for '{}'.\n\nThis is a new test. Run `cargo insta review` to approve the initial snapshot.",
                    name
                )
            }
            SnapshotError::CaptureFailure(err) => {
                write!(f, "Failed to capture snapshot: {}", err)
            }
            SnapshotError::NormalizationFailure(err) => {
                write!(f, "Invalid normalization pattern: {}", err)
            }
            SnapshotError::ApprovalFailure(msg) => {
                write!(f, "Failed to approve snapshot: {}", msg)
            }
        }
    }
}

impl std::error::Error for SnapshotError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SnapshotError::CaptureFailure(err) => Some(err),
            SnapshotError::NormalizationFailure(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for SnapshotError {
    fn from(err: std::io::Error) -> Self {
        SnapshotError::CaptureFailure(err)
    }
}

impl From<regex::Error> for SnapshotError {
    fn from(err: regex::Error) -> Self {
        SnapshotError::NormalizationFailure(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn test_mismatch_error_display() {
        let error = SnapshotError::Mismatch {
            name: "test_snapshot".to_string(),
            diff: "- expected\n+ actual".to_string(),
        };

        let display = format!("{}", error);
        assert!(display.contains("Snapshot mismatch for 'test_snapshot'"));
        assert!(display.contains("- expected"));
        assert!(display.contains("+ actual"));
        assert!(display.contains("cargo insta review"));
    }

    #[test]
    fn test_missing_snapshot_error_display() {
        let error = SnapshotError::MissingSnapshot {
            name: "new_test".to_string(),
        };

        let display = format!("{}", error);
        assert!(display.contains("No approved snapshot found for 'new_test'"));
        assert!(display.contains("new test"));
        assert!(display.contains("cargo insta review"));
    }

    #[test]
    fn test_capture_failure_error_display() {
        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let error = SnapshotError::CaptureFailure(io_error);

        let display = format!("{}", error);
        assert!(display.contains("Failed to capture snapshot"));
        assert!(display.contains("file not found"));
    }

    #[test]
    fn test_normalization_failure_error_display() {
        let regex_error = regex::Error::Syntax("invalid pattern".to_string());
        let error = SnapshotError::NormalizationFailure(regex_error);

        let display = format!("{}", error);
        assert!(display.contains("Invalid normalization pattern"));
    }

    #[test]
    fn test_approval_failure_error_display() {
        let error = SnapshotError::ApprovalFailure("permission denied".to_string());

        let display = format!("{}", error);
        assert!(display.contains("Failed to approve snapshot"));
        assert!(display.contains("permission denied"));
    }

    #[test]
    fn test_io_error_conversion() {
        let io_error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "access denied");
        let snapshot_error: SnapshotError = io_error.into();

        match snapshot_error {
            SnapshotError::CaptureFailure(_) => (),
            _ => panic!("Expected CaptureFailure variant"),
        }
    }

    #[test]
    fn test_regex_error_conversion() {
        let regex_error = regex::Error::Syntax("bad regex".to_string());
        let snapshot_error: SnapshotError = regex_error.into();

        match snapshot_error {
            SnapshotError::NormalizationFailure(_) => (),
            _ => panic!("Expected NormalizationFailure variant"),
        }
    }

    #[test]
    fn test_error_source() {
        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "not found");
        let error = SnapshotError::CaptureFailure(io_error);

        assert!(error.source().is_some());
    }

    #[test]
    fn test_mismatch_error_source() {
        let error = SnapshotError::Mismatch {
            name: "test".to_string(),
            diff: "diff".to_string(),
        };

        assert!(error.source().is_none());
    }
}
