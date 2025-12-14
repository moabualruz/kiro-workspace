//! Service for creating and managing Git release tags.
//!
//! This service handles:
//! - Creating semantic version tags
//! - Validating tag format and commit consistency
//! - Pushing tags to remote repository

use std::path::PathBuf;
use std::process::Command;

use crate::domain::entities::{ReleaseError, ReleaseResult, ReleaseTag};

/// Service for creating and managing Git release tags.
pub struct TagCreator {
    /// Path to the Git repository
    repo_path: PathBuf,
}

impl TagCreator {
    /// Create a new TagCreator instance.
    ///
    /// # Arguments
    ///
    /// * `repo_path` - Path to the Git repository
    ///
    /// # Returns
    ///
    /// A new TagCreator instance
    pub fn new(repo_path: PathBuf) -> Self {
        Self { repo_path }
    }

    /// Create a semantic version tag.
    ///
    /// Creates an annotated Git tag with the given version in format vX.Y.Z.
    /// The tag is created locally but not pushed to remote.
    ///
    /// # Arguments
    ///
    /// * `version` - Version string in format X.Y.Z (without 'v' prefix)
    ///
    /// # Returns
    ///
    /// A ReleaseTag representing the created tag
    ///
    /// # Errors
    ///
    /// Returns error if:
    /// - Version format is invalid
    /// - Tag already exists
    /// - Git operation fails
    pub fn create_tag(&self, version: &str) -> ReleaseResult<ReleaseTag> {
        // Validate semantic version format
        self.validate_semantic_version(version)?;

        let tag_name = format!("v{}", version);

        // Check if tag already exists
        if self.tag_exists(&tag_name)? {
            return Err(ReleaseError::TagAlreadyExists(tag_name));
        }

        // Get current commit hash
        let commit_hash = self.get_current_commit()?;

        // Create annotated tag
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("tag")
            .arg("-a")
            .arg(&tag_name)
            .arg("-m")
            .arg(format!("Release {}", version))
            .arg(&commit_hash)
            .output()
            .map_err(|e| ReleaseError::GitOperationFailed(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(ReleaseError::GitOperationFailed(format!(
                "Failed to create tag: {}",
                stderr
            )));
        }

        Ok(ReleaseTag::new(tag_name, commit_hash))
    }

    /// Verify that a tag points to the correct commit.
    ///
    /// # Arguments
    ///
    /// * `tag` - The ReleaseTag to verify
    ///
    /// # Returns
    ///
    /// Ok(()) if tag is valid, error otherwise
    ///
    /// # Errors
    ///
    /// Returns error if:
    /// - Tag doesn't exist
    /// - Tag doesn't point to the expected commit
    pub fn verify_tag(&self, tag: &ReleaseTag) -> ReleaseResult<()> {
        // Check if tag exists
        if !self.tag_exists(&tag.name)? {
            return Err(ReleaseError::TagVerificationFailed(format!(
                "Tag {} does not exist",
                tag.name
            )));
        }

        // Get commit that tag points to
        let tag_commit = self.get_tag_commit(&tag.name)?;

        // Verify tag points to expected commit
        if tag_commit != tag.commit_hash {
            return Err(ReleaseError::TagVerificationFailed(format!(
                "Tag {} points to {} but expected {}",
                tag.name, tag_commit, tag.commit_hash
            )));
        }

        Ok(())
    }

    /// Push a tag to the remote repository.
    ///
    /// # Arguments
    ///
    /// * `tag` - The ReleaseTag to push
    /// * `remote` - Remote name (default: "origin")
    ///
    /// # Returns
    ///
    /// Ok(()) if push succeeds, error otherwise
    ///
    /// # Errors
    ///
    /// Returns error if:
    /// - Tag doesn't exist locally
    /// - Push operation fails
    pub fn push_tag(&self, tag: &ReleaseTag, remote: &str) -> ReleaseResult<()> {
        // Verify tag exists locally
        if !self.tag_exists(&tag.name)? {
            return Err(ReleaseError::TagVerificationFailed(format!(
                "Tag {} does not exist locally",
                tag.name
            )));
        }

        // Push tag to remote
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("push")
            .arg(remote)
            .arg(&tag.name)
            .output()
            .map_err(|e| ReleaseError::RemotePushFailed(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(ReleaseError::RemotePushFailed(format!(
                "Failed to push tag: {}",
                stderr
            )));
        }

        Ok(())
    }

    /// Validate semantic version format (X.Y.Z).
    fn validate_semantic_version(&self, version: &str) -> ReleaseResult<()> {
        let parts: Vec<&str> = version.split('.').collect();

        if parts.len() != 3 {
            return Err(ReleaseError::InvalidVersionFormat(
                "Version must be in format X.Y.Z".to_string(),
            ));
        }

        for part in parts {
            if part.parse::<u32>().is_err() {
                return Err(ReleaseError::InvalidVersionFormat(format!(
                    "Invalid version component: {}",
                    part
                )));
            }
        }

        Ok(())
    }

    /// Check if a tag exists in the repository.
    fn tag_exists(&self, tag_name: &str) -> ReleaseResult<bool> {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("tag")
            .arg("-l")
            .arg(tag_name)
            .output()
            .map_err(|e| ReleaseError::GitOperationFailed(e.to_string()))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(!stdout.trim().is_empty())
    }

    /// Get the current commit hash.
    fn get_current_commit(&self) -> ReleaseResult<String> {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("rev-parse")
            .arg("HEAD")
            .output()
            .map_err(|e| ReleaseError::GitOperationFailed(e.to_string()))?;

        if !output.status.success() {
            return Err(ReleaseError::GitOperationFailed(
                "Failed to get current commit".to_string(),
            ));
        }

        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// Get the commit that a tag points to.
    fn get_tag_commit(&self, tag_name: &str) -> ReleaseResult<String> {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.repo_path)
            .arg("rev-list")
            .arg("-n")
            .arg("1")
            .arg(tag_name)
            .output()
            .map_err(|e| ReleaseError::GitOperationFailed(e.to_string()))?;

        if !output.status.success() {
            return Err(ReleaseError::CommitNotFound(tag_name.to_string()));
        }

        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn setup_test_repo() -> (TempDir, PathBuf) {
        let temp_dir = TempDir::new().unwrap();
        let repo_path = temp_dir.path().to_path_buf();

        // Initialize git repo
        Command::new("git")
            .arg("init")
            .arg(&repo_path)
            .output()
            .expect("Failed to init git repo");

        // Configure git
        Command::new("git")
            .arg("-C")
            .arg(&repo_path)
            .arg("config")
            .arg("user.email")
            .arg("test@example.com")
            .output()
            .expect("Failed to configure git");

        Command::new("git")
            .arg("-C")
            .arg(&repo_path)
            .arg("config")
            .arg("user.name")
            .arg("Test User")
            .output()
            .expect("Failed to configure git");

        // Create initial commit
        let test_file = repo_path.join("test.txt");
        fs::write(&test_file, "test content").expect("Failed to write test file");

        Command::new("git")
            .arg("-C")
            .arg(&repo_path)
            .arg("add")
            .arg("test.txt")
            .output()
            .expect("Failed to add file");

        Command::new("git")
            .arg("-C")
            .arg(&repo_path)
            .arg("commit")
            .arg("-m")
            .arg("Initial commit")
            .output()
            .expect("Failed to create commit");

        (temp_dir, repo_path)
    }

    #[test]
    fn test_validate_semantic_version_valid() {
        let creator = TagCreator::new(PathBuf::from("/tmp"));
        assert!(creator.validate_semantic_version("1.2.3").is_ok());
        assert!(creator.validate_semantic_version("0.0.1").is_ok());
        assert!(creator.validate_semantic_version("10.20.30").is_ok());
    }

    #[test]
    fn test_validate_semantic_version_invalid() {
        let creator = TagCreator::new(PathBuf::from("/tmp"));
        assert!(creator.validate_semantic_version("1.2").is_err());
        assert!(creator.validate_semantic_version("1.2.3.4").is_err());
        assert!(creator.validate_semantic_version("1.2.a").is_err());
    }

    #[test]
    #[ignore = "Requires git to be installed"]
    fn test_create_tag() {
        let (_temp_dir, repo_path) = setup_test_repo();
        let creator = TagCreator::new(repo_path.clone());

        let result = creator.create_tag("1.0.0");
        assert!(result.is_ok());

        let tag = result.unwrap();
        assert_eq!(tag.name, "v1.0.0");
        assert_eq!(tag.version(), "1.0.0");
        assert!(!tag.pushed);
    }

    #[test]
    #[ignore = "Requires git to be installed"]
    fn test_create_duplicate_tag() {
        let (_temp_dir, repo_path) = setup_test_repo();
        let creator = TagCreator::new(repo_path.clone());

        // Create first tag
        assert!(creator.create_tag("1.0.0").is_ok());

        // Try to create duplicate
        let result = creator.create_tag("1.0.0");
        assert!(result.is_err());
        assert!(matches!(result, Err(ReleaseError::TagAlreadyExists(_))));
    }

    #[test]
    #[ignore = "Requires git to be installed"]
    fn test_verify_tag() {
        let (_temp_dir, repo_path) = setup_test_repo();
        let creator = TagCreator::new(repo_path.clone());

        let tag = creator.create_tag("1.0.0").unwrap();
        let result = creator.verify_tag(&tag);
        assert!(result.is_ok());
    }

    #[test]
    #[ignore = "Requires git to be installed"]
    fn test_verify_nonexistent_tag() {
        let (_temp_dir, repo_path) = setup_test_repo();
        let creator = TagCreator::new(repo_path.clone());

        let tag = ReleaseTag::new("v1.0.0".to_string(), "abc123".to_string());
        let result = creator.verify_tag(&tag);
        assert!(result.is_err());
    }
}
