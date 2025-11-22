//! Metadata store abstraction
//!
//! Defines the MetadataStore trait for managing metadata with atomic operations.

use crate::infrastructure::metadata::error::MetadataResult;
use crate::infrastructure::metadata::versioning::VersionedMetadata;
use serde_json::Value;

/// Metadata store trait for atomic metadata operations
pub trait MetadataStore: Send + Sync {
    /// Read metadata for a project
    fn read(&self, project_id: &str) -> MetadataResult<VersionedMetadata>;

    /// Write metadata for a project (atomic operation)
    fn write(&mut self, project_id: &str, metadata: VersionedMetadata) -> MetadataResult<()>;

    /// Get a specific metadata value
    fn get(&self, project_id: &str, key: &str) -> MetadataResult<Option<Value>>;

    /// Set a specific metadata value
    fn set(&mut self, project_id: &str, key: &str, value: Value) -> MetadataResult<()>;

    /// Check if metadata exists for a project
    fn exists(&self, project_id: &str) -> MetadataResult<bool>;

    /// Delete metadata for a project
    fn delete(&mut self, project_id: &str) -> MetadataResult<()>;

    /// List all projects with metadata
    fn list_projects(&self) -> MetadataResult<Vec<String>>;

    /// Create a backup of metadata
    fn backup(&self, project_id: &str) -> MetadataResult<Vec<u8>>;

    /// Restore metadata from a backup
    fn restore(&mut self, project_id: &str, backup: &[u8]) -> MetadataResult<()>;
}

