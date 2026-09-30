//! Error types for release operations
//!
//! This module defines all error types that can occur during release operations.
//! All release operations return `Result<T>` which is an alias for `std::result::Result<T, ReleaseError>`.
//!
//! # Examples
//!
//! ```no_run
//! use workspace_tools::infrastructure::release::{ReleaseManager, ReleaseError};
//! use std::path::PathBuf;
//!
//! # async fn example() {
//! match ReleaseManager::new(PathBuf::from(".")) {
//!     Ok(manager) => println!("Manager created"),
//!     Err(ReleaseError::IoError(msg)) => eprintln!("IO error: {}", msg),
//!     Err(e) => eprintln!("Error: {}", e),
//! }
//! # }
//! ```

use std::fmt;

/// Result type for release operations
///
/// All release operations return this type. It's an alias for `std::result::Result<T, ReleaseError>`.
///
/// # Examples
///
/// ```no_run
/// use workspace_tools::infrastructure::release::{ReleaseManager, Result};
/// use std::path::PathBuf;
///
/// fn create_release() -> Result<String> {
///     let manager = ReleaseManager::new(PathBuf::from("."))?;
///     manager.create_release_tag()
/// }
/// ```
pub type Result<T> = std::result::Result<T, ReleaseError>;

/// Errors that can occur during release operations
///
/// This enum represents all possible errors that can occur during release operations.
/// Each variant includes relevant context information to help diagnose the issue.
///
/// # Examples
///
/// ```no_run
/// use workspace_tools::infrastructure::release::{ReleaseManager, ReleaseError};
/// use std::path::PathBuf;
///
/// # async fn example() {
/// let manager = ReleaseManager::new(PathBuf::from("."));
/// match manager {
///     Ok(m) => println!("Manager created"),
///     Err(ReleaseError::VersionMismatch { expected, found }) => {
///         eprintln!("Version mismatch: expected {}, found {}", expected, found);
///     }
///     Err(ReleaseError::TagAlreadyExists(tag)) => {
///         eprintln!("Tag {} already exists", tag);
///     }
///     Err(e) => eprintln!("Error: {}", e),
/// }
/// # }
/// ```
#[derive(Debug, Clone)]
pub enum ReleaseError {
    /// Version mismatch between tag and Cargo.toml
    ///
    /// This error occurs when the version in Cargo.toml doesn't match the expected version
    /// for the tag being created.
    ///
    /// # Solution
    ///
    /// Update Cargo.toml to the correct version:
    /// ```toml
    /// [package]
    /// version = "1.2.3"
    /// ```
    VersionMismatch { expected: String, found: String },

    /// Tag already exists
    ///
    /// This error occurs when attempting to create a tag that already exists in the repository.
    ///
    /// # Solution
    ///
    /// Delete the existing tag:
    /// ```bash
    /// git tag -d v1.2.3
    /// git push origin :refs/tags/v1.2.3
    /// ```
    TagAlreadyExists(String),

    /// Commit not found
    ///
    /// This error occurs when a referenced commit cannot be found in the repository.
    CommitNotFound(String),

    /// Binary build failed
    ///
    /// This error occurs when building a binary for a specific target platform fails.
    ///
    /// # Solution
    ///
    /// Check the reason for the build failure and fix the underlying issue:
    /// - Ensure code compiles: `cargo build --release`
    /// - Install missing targets: `rustup target add <target>`
    /// - Fix compilation errors
    BinaryBuildFailed { target: String, reason: String },

    /// Verification failed
    ///
    /// This error occurs when one or more verification checks fail.
    ///
    /// # Solution
    ///
    /// Review the verification report and fix the failing checks:
    /// - Binary version output doesn't match release version
    /// - Help text is missing or incomplete
    /// - Tests are failing
    /// - Checksums don't match
    VerificationFailed { check: String, reason: String },

    /// Git operation failed
    ///
    /// This error occurs when a Git command fails.
    ///
    /// # Solution
    ///
    /// Check Git status and ensure the repository is in a valid state:
    /// ```bash
    /// git status
    /// git log --oneline -5
    /// ```
    GitOperationFailed(String),

    /// IO error
    ///
    /// This error occurs when a file system operation fails.
    ///
    /// # Solution
    ///
    /// Check disk space and file permissions:
    /// ```bash
    /// df -h
    /// ls -la
    /// ```
    IoError(String),

    /// Invalid version format
    ///
    /// This error occurs when the version string doesn't follow semantic versioning (X.Y.Z).
    ///
    /// # Solution
    ///
    /// Update Cargo.toml with a valid semantic version:
    /// ```toml
    /// [package]
    /// version = "1.2.3"
    /// ```
    InvalidVersionFormat(String),

    /// No commits found in range
    ///
    /// This error occurs when no commits exist between two tags.
    ///
    /// # Solution
    ///
    /// Make commits before creating a release:
    /// ```bash
    /// git log --oneline <from>..<to>
    /// ```
    NoCommitsInRange { from: String, to: String },
}

impl fmt::Display for ReleaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReleaseError::VersionMismatch { expected, found } => {
                write!(
                    f,
                    "Version mismatch: expected {}, found {}",
                    expected, found
                )
            },
            ReleaseError::TagAlreadyExists(tag) => {
                write!(f, "Tag already exists: {}", tag)
            },
            ReleaseError::CommitNotFound(commit) => {
                write!(f, "Commit not found: {}", commit)
            },
            ReleaseError::BinaryBuildFailed { target, reason } => {
                write!(f, "Binary build failed for {}: {}", target, reason)
            },
            ReleaseError::VerificationFailed { check, reason } => {
                write!(f, "Verification failed for {}: {}", check, reason)
            },
            ReleaseError::GitOperationFailed(reason) => {
                write!(f, "Git operation failed: {}", reason)
            },
            ReleaseError::IoError(reason) => {
                write!(f, "IO error: {}", reason)
            },
            ReleaseError::InvalidVersionFormat(version) => {
                write!(f, "Invalid version format: {}", version)
            },
            ReleaseError::NoCommitsInRange { from, to } => {
                write!(f, "No commits found between {} and {}", from, to)
            },
        }
    }
}

impl std::error::Error for ReleaseError {}
