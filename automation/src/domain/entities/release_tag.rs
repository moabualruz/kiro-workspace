//! Release tag entity representing a semantic version tag in Git.
//!
//! A release tag marks a specific commit as a release point and follows
//! semantic versioning format (vX.Y.Z).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Represents a Git release tag with semantic versioning.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReleaseTag {
    /// Tag name in format vX.Y.Z (e.g., "v1.2.3")
    pub name: String,

    /// Full commit SHA that this tag points to
    pub commit_hash: String,

    /// Timestamp when the tag was created
    pub created_at: DateTime<Utc>,

    /// Whether the tag has been pushed to remote
    pub pushed: bool,
}

impl ReleaseTag {
    /// Create a new release tag.
    ///
    /// # Arguments
    ///
    /// * `name` - Tag name in format vX.Y.Z
    /// * `commit_hash` - Full commit SHA
    ///
    /// # Returns
    ///
    /// A new ReleaseTag with current timestamp and pushed=false
    pub fn new(name: String, commit_hash: String) -> Self {
        Self {
            name,
            commit_hash,
            created_at: Utc::now(),
            pushed: false,
        }
    }

    /// Extract version from tag name (e.g., "1.2.3" from "v1.2.3").
    pub fn version(&self) -> &str {
        self.name.strip_prefix('v').unwrap_or(&self.name)
    }

    /// Mark tag as pushed to remote.
    pub fn mark_pushed(&mut self) {
        self.pushed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_release_tag_creation() {
        let tag = ReleaseTag::new("v1.2.3".to_string(), "abc123def456".to_string());
        assert_eq!(tag.name, "v1.2.3");
        assert_eq!(tag.commit_hash, "abc123def456");
        assert!(!tag.pushed);
    }

    #[test]
    fn test_release_tag_version_extraction() {
        let tag = ReleaseTag::new("v1.2.3".to_string(), "abc123def456".to_string());
        assert_eq!(tag.version(), "1.2.3");
    }

    #[test]
    fn test_release_tag_mark_pushed() {
        let mut tag = ReleaseTag::new("v1.2.3".to_string(), "abc123def456".to_string());
        assert!(!tag.pushed);
        tag.mark_pushed();
        assert!(tag.pushed);
    }
}
