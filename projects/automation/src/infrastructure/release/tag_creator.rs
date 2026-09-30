//! Git tag creation and verification
//!
//! Handles creation, verification, and pushing of semantic version tags.
//!
//! Implements Requirements F32-1.1, F32-1.2, F32-1.3, F32-1.4
//!
//! # Examples
//!
//! ```no_run
//! use workspace_tools::infrastructure::release::TagCreator;
//! use std::path::PathBuf;
//!
//! let creator = TagCreator::new(PathBuf::from("."));
//! creator.create_tag("v1.2.3")?;
//! creator.verify_tag("v1.2.3")?;
//! creator.push_tag("v1.2.3")?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use crate::infrastructure::release::error::{ReleaseError, Result};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// Creates and manages Git release tags
///
/// This struct handles all operations related to Git tags:
/// - Creating semantic version tags (vX.Y.Z)
/// - Verifying tags point to the correct commit
/// - Pushing tags to remote repository
///
/// # Examples
///
/// ```no_run
/// use workspace_tools::infrastructure::release::TagCreator;
/// use std::path::PathBuf;
///
/// let creator = TagCreator::new(PathBuf::from("."));
///
/// // Create a tag
/// creator.create_tag("v1.2.3")?;
///
/// // Verify it points to the correct commit
/// creator.verify_tag("v1.2.3")?;
///
/// // Push to remote
/// creator.push_tag("v1.2.3")?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct TagCreator {
    repo_path: PathBuf,
}

impl TagCreator {
    /// Create a new TagCreator
    pub fn new(repo_path: PathBuf) -> Self {
        TagCreator { repo_path }
    }

    /// Create a semantic version tag
    ///
    /// Creates an annotated Git tag with the given name (e.g., "v1.2.3").
    /// Validates that the tag follows semantic versioning format.
    pub fn create_tag(&self, tag_name: &str) -> Result<()> {
        // Validate semantic version format
        self.validate_semantic_version(tag_name)?;

        // Create annotated tag
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("tag")
            .arg("-a")
            .arg(tag_name)
            .arg("-m")
            .arg(format!("Release {}", tag_name))
            .output()
            .map_err(|e| {
                ReleaseError::GitOperationFailed(format!("Failed to create tag: {}", e))
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);

            // Check if tag already exists
            if stderr.contains("already exists") {
                return Err(ReleaseError::TagAlreadyExists(tag_name.to_string()));
            }

            return Err(ReleaseError::GitOperationFailed(format!(
                "Failed to create tag: {}",
                stderr
            )));
        }

        Ok(())
    }

    /// Verify that a tag points to the correct commit
    ///
    /// Checks that the tag exists and points to the current HEAD commit.
    pub fn verify_tag(&self, tag_name: &str) -> Result<()> {
        // Get the commit hash for the tag
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("rev-list")
            .arg("-n")
            .arg("1")
            .arg(tag_name)
            .output()
            .map_err(|e| {
                ReleaseError::GitOperationFailed(format!("Failed to verify tag: {}", e))
            })?;

        if !output.status.success() {
            return Err(ReleaseError::CommitNotFound(tag_name.to_string()));
        }

        let tag_commit = String::from_utf8_lossy(&output.stdout).trim().to_string();

        // Get the current HEAD commit
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("rev-parse")
            .arg("HEAD")
            .output()
            .map_err(|e| {
                ReleaseError::GitOperationFailed(format!("Failed to get HEAD commit: {}", e))
            })?;

        if !output.status.success() {
            return Err(ReleaseError::GitOperationFailed(
                "Failed to get HEAD commit".to_string(),
            ));
        }

        let head_commit = String::from_utf8_lossy(&output.stdout).trim().to_string();

        // Verify they match
        if tag_commit != head_commit {
            return Err(ReleaseError::GitOperationFailed(format!(
                "Tag {} does not point to HEAD commit",
                tag_name
            )));
        }

        Ok(())
    }

    /// Push a tag to the remote repository
    ///
    /// Pushes the tag to the origin remote.
    pub fn push_tag(&self, tag_name: &str) -> Result<()> {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("push")
            .arg("origin")
            .arg(tag_name)
            .output()
            .map_err(|e| ReleaseError::GitOperationFailed(format!("Failed to push tag: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(ReleaseError::GitOperationFailed(format!(
                "Failed to push tag: {}",
                stderr
            )));
        }

        Ok(())
    }

    /// Verify that the tag version matches the Cargo.toml version
    ///
    /// Extracts the version from the tag name and compares it with Cargo.toml.
    pub fn verify_version_match(&self, tag_name: &str) -> Result<()> {
        // Extract version from tag (e.g., "v1.2.3" -> "1.2.3")
        let tag_version = tag_name.strip_prefix('v').unwrap_or(tag_name);

        // Get version from Cargo.toml
        let cargo_toml_path = self.repo_path.join("Cargo.toml");
        let content = fs::read_to_string(&cargo_toml_path)
            .map_err(|e| ReleaseError::IoError(format!("Failed to read Cargo.toml: {}", e)))?;

        // Look for version = "X.Y.Z"
        let mut cargo_version = None;
        for line in content.lines() {
            if line.starts_with("version") && line.contains('=') {
                if let Some(start) = line.find('"') {
                    if let Some(end) = line[start + 1..].find('"') {
                        cargo_version = Some(line[start + 1..start + 1 + end].to_string());
                        break;
                    }
                }
            }
        }

        let cargo_version = cargo_version.ok_or_else(|| {
            ReleaseError::InvalidVersionFormat("Could not find version in Cargo.toml".to_string())
        })?;

        if tag_version != cargo_version {
            return Err(ReleaseError::VersionMismatch {
                expected: cargo_version,
                found: tag_version.to_string(),
            });
        }

        Ok(())
    }

    /// Validate that a version string follows semantic versioning format
    fn validate_semantic_version(&self, version: &str) -> Result<()> {
        // Remove 'v' prefix if present
        let version_str = version.strip_prefix('v').unwrap_or(version);

        // Check format: X.Y.Z where X, Y, Z are non-negative integers
        let parts: Vec<&str> = version_str.split('.').collect();
        if parts.len() != 3 {
            return Err(ReleaseError::InvalidVersionFormat(format!(
                "Version must be in format X.Y.Z, got: {}",
                version
            )));
        }

        for part in parts {
            if part.parse::<u32>().is_err() {
                return Err(ReleaseError::InvalidVersionFormat(format!(
                    "Version parts must be non-negative integers, got: {}",
                    version
                )));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_semantic_version_valid() {
        let creator = TagCreator::new(PathBuf::from("."));
        assert!(creator.validate_semantic_version("v1.2.3").is_ok());
        assert!(creator.validate_semantic_version("1.2.3").is_ok());
        assert!(creator.validate_semantic_version("v0.0.0").is_ok());
        assert!(creator.validate_semantic_version("v10.20.30").is_ok());
    }

    #[test]
    fn test_validate_semantic_version_invalid() {
        let creator = TagCreator::new(PathBuf::from("."));
        assert!(creator.validate_semantic_version("v1.2").is_err());
        assert!(creator.validate_semantic_version("v1.2.3.4").is_err());
        assert!(creator.validate_semantic_version("v1.2.a").is_err());
        assert!(creator.validate_semantic_version("v1.2.-3").is_err());
    }
}
