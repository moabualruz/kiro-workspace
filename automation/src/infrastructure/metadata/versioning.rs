//! Metadata versioning system
//!
//! Provides versioning and migration support for metadata.

use crate::infrastructure::metadata::error::MetadataResult;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Semantic version for metadata
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetadataVersion {
    /// Major version
    pub major: u32,
    /// Minor version
    pub minor: u32,
    /// Patch version
    pub patch: u32,
}

impl std::fmt::Display for MetadataVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl MetadataVersion {
    /// Create a new metadata version
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        MetadataVersion {
            major,
            minor,
            patch,
        }
    }

    /// Get the default version
    pub fn default() -> Self {
        MetadataVersion {
            major: 1,
            minor: 0,
            patch: 0,
        }
    }

    /// Parse version from string
    pub fn parse(version_str: &str) -> MetadataResult<Self> {
        let parts: Vec<&str> = version_str.split('.').collect();
        if parts.len() != 3 {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(format!(
                    "Invalid version format: {}",
                    version_str
                )),
            );
        }

        let major = parts[0].parse::<u32>().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::invalid("Invalid major version")
        })?;
        let minor = parts[1].parse::<u32>().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::invalid("Invalid minor version")
        })?;
        let patch = parts[2].parse::<u32>().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::invalid("Invalid patch version")
        })?;

        Ok(MetadataVersion {
            major,
            minor,
            patch,
        })
    }

    /// Check if this version is compatible with another
    pub fn is_compatible_with(&self, other: &MetadataVersion) -> bool {
        self.major == other.major
    }
}

/// Versioned metadata with audit trail
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionedMetadata {
    /// Metadata version
    pub version: MetadataVersion,
    /// Schema version for compatibility checking
    pub schema_version: String,
    /// Creation timestamp
    pub created: DateTime<Utc>,
    /// Last modification timestamp
    pub last_modified: DateTime<Utc>,
    /// User who last modified the metadata
    pub modified_by: Option<String>,
    /// Reason for the last modification
    pub change_reason: Option<String>,
    /// The actual metadata content
    pub content: HashMap<String, serde_json::Value>,
}

impl VersionedMetadata {
    /// Create new versioned metadata
    pub fn new(content: HashMap<String, serde_json::Value>) -> Self {
        let now = Utc::now();
        VersionedMetadata {
            version: MetadataVersion::default(),
            schema_version: "1.0".to_string(),
            created: now,
            last_modified: now,
            modified_by: None,
            change_reason: None,
            content,
        }
    }

    /// Update metadata with change tracking
    pub fn update(
        &mut self,
        key: &str,
        value: serde_json::Value,
        modified_by: Option<String>,
        change_reason: Option<String>,
    ) -> MetadataResult<()> {
        self.content.insert(key.to_string(), value);
        self.last_modified = Utc::now();
        self.modified_by = modified_by;
        self.change_reason = change_reason;
        Ok(())
    }

    /// Get a metadata value
    pub fn get(&self, key: &str) -> Option<&serde_json::Value> {
        self.content.get(key)
    }

    /// Check if metadata contains a key
    pub fn contains_key(&self, key: &str) -> bool {
        self.content.contains_key(key)
    }

    /// Validate metadata integrity
    pub fn validate(&self) -> MetadataResult<()> {
        if self.schema_version.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::corrupted(
                    "Schema version is empty",
                ),
            );
        }

        if self.created > self.last_modified {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::corrupted(
                    "Creation time is after last modification time",
                ),
            );
        }

        Ok(())
    }
}

/// Metadata migration trait for version upgrades
pub trait MetadataMigration: Send + Sync {
    /// Get the source version this migration handles
    fn from_version(&self) -> MetadataVersion;

    /// Get the target version this migration produces
    fn to_version(&self) -> MetadataVersion;

    /// Perform the migration
    fn migrate(&self, metadata: &mut VersionedMetadata) -> MetadataResult<()>;
}
