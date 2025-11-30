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
            },
            SnapshotError::MissingSnapshot { name } => {
                write!(
                    f,
                    "No approved snapshot found for '{}'.\n\nThis is a new test. Run `cargo insta review` to approve the initial snapshot.",
                    name
                )
            },
            SnapshotError::CaptureFailure(err) => {
                write!(f, "Failed to capture snapshot: {}", err)
            },
            SnapshotError::NormalizationFailure(err) => {
                write!(f, "Invalid normalization pattern: {}", err)
            },
            SnapshotError::ApprovalFailure(msg) => {
                write!(f, "Failed to approve snapshot: {}", msg)
            },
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
