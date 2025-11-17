//! File-based metadata store implementation
//!
//! Provides a file-based implementation of the MetadataStore trait using JSON files.

use crate::metadata::error::MetadataResult;
use crate::metadata::store::MetadataStore;
use crate::metadata::versioning::VersionedMetadata;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

/// File-based metadata store
pub struct FileMetadataStore {
    /// Base directory for metadata storage
    base_dir: PathBuf,
}

impl FileMetadataStore {
    /// Create a new file-based metadata store
    pub fn new(base_dir: impl AsRef<Path>) -> MetadataResult<Self> {
        let base_dir = base_dir.as_ref().to_path_buf();

        // Create base directory if it doesn't exist
        fs::create_dir_all(&base_dir).map_err(|e| {
            crate::metadata::error::MetadataError::Io(e)
        })?;

        // Create subdirectories
        fs::create_dir_all(base_dir.join("projects")).map_err(|e| {
            crate::metadata::error::MetadataError::Io(e)
        })?;

        Ok(FileMetadataStore { base_dir })
    }

    /// Get the path for a project metadata file
    fn project_path(&self, project_id: &str) -> PathBuf {
        self.base_dir.join("projects").join(format!("{}.json", project_id))
    }

    /// Get the path for workspace metadata file
    fn workspace_path(&self) -> PathBuf {
        self.base_dir.join("workspace.json")
    }

    /// Get the path for audit trail file
    fn audit_trail_path(&self) -> PathBuf {
        self.base_dir.join("audit-trail.jsonl")
    }

    /// Read metadata from file
    fn read_file(&self, path: &Path) -> MetadataResult<VersionedMetadata> {
        let content = fs::read_to_string(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                crate::metadata::error::MetadataError::not_found(
                    format!("Metadata file not found: {}", path.display()),
                )
            } else {
                crate::metadata::error::MetadataError::Io(e)
            }
        })?;

        let metadata: VersionedMetadata = serde_json::from_str(&content).map_err(|e| {
            crate::metadata::error::MetadataError::serialization(
                format!("Failed to deserialize metadata: {}", e),
            )
        })?;

        metadata.validate()?;
        Ok(metadata)
    }

    /// Write metadata to file
    fn write_file(&self, path: &Path, metadata: &VersionedMetadata) -> MetadataResult<()> {
        metadata.validate()?;

        let content = serde_json::to_string_pretty(metadata).map_err(|e| {
            crate::metadata::error::MetadataError::serialization(
                format!("Failed to serialize metadata: {}", e),
            )
        })?;

        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                crate::metadata::error::MetadataError::Io(e)
            })?;
        }

        // Write to temporary file first, then rename (atomic operation)
        let temp_path = path.with_extension("json.tmp");
        fs::write(&temp_path, &content).map_err(|e| {
            crate::metadata::error::MetadataError::Io(e)
        })?;

        fs::rename(&temp_path, path).map_err(|e| {
            crate::metadata::error::MetadataError::Io(e)
        })?;

        Ok(())
    }

    /// Create a backup of metadata
    fn backup_file(&self, path: &Path) -> MetadataResult<Vec<u8>> {
        fs::read(path).map_err(|e| {
            crate::metadata::error::MetadataError::Io(e)
        })
    }

    /// Restore metadata from backup
    fn restore_file(&self, path: &Path, backup: &[u8]) -> MetadataResult<()> {
        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                crate::metadata::error::MetadataError::Io(e)
            })?;
        }

        fs::write(path, backup).map_err(|e| {
            crate::metadata::error::MetadataError::Io(e)
        })?;

        Ok(())
    }
}

impl MetadataStore for FileMetadataStore {
    fn read(&self, project_id: &str) -> MetadataResult<VersionedMetadata> {
        let path = self.project_path(project_id);
        self.read_file(&path)
    }

    fn write(
        &mut self,
        project_id: &str,
        metadata: VersionedMetadata,
    ) -> MetadataResult<()> {
        let path = self.project_path(project_id);
        self.write_file(&path, &metadata)
    }

    fn get(&self, project_id: &str, key: &str) -> MetadataResult<Option<Value>> {
        let metadata = self.read(project_id)?;
        Ok(metadata.get(key).cloned())
    }

    fn set(&mut self, project_id: &str, key: &str, value: Value) -> MetadataResult<()> {
        let mut metadata = self.read(project_id)?;
        metadata.content.insert(key.to_string(), value);
        self.write(project_id, metadata)
    }

    fn exists(&self, project_id: &str) -> MetadataResult<bool> {
        let path = self.project_path(project_id);
        Ok(path.exists())
    }

    fn delete(&mut self, project_id: &str) -> MetadataResult<()> {
        let path = self.project_path(project_id);
        if path.exists() {
            fs::remove_file(&path).map_err(|e| {
                crate::metadata::error::MetadataError::Io(e)
            })?;
        }
        Ok(())
    }

    fn list_projects(&self) -> MetadataResult<Vec<String>> {
        let projects_dir = self.base_dir.join("projects");
        if !projects_dir.exists() {
            return Ok(Vec::new());
        }

        let mut projects = Vec::new();
        for entry in fs::read_dir(&projects_dir).map_err(|e| {
            crate::metadata::error::MetadataError::Io(e)
        })? {
            let entry = entry.map_err(|e| {
                crate::metadata::error::MetadataError::Io(e)
            })?;

            let path = entry.path();
            if path.extension().map_or(false, |ext| ext == "json") {
                if let Some(file_name) = path.file_stem() {
                    if let Some(project_id) = file_name.to_str() {
                        projects.push(project_id.to_string());
                    }
                }
            }
        }

        Ok(projects)
    }

    fn backup(&self, project_id: &str) -> MetadataResult<Vec<u8>> {
        let path = self.project_path(project_id);
        self.backup_file(&path)
    }

    fn restore(&mut self, project_id: &str, backup: &[u8]) -> MetadataResult<()> {
        let path = self.project_path(project_id);
        self.restore_file(&path, backup)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use tempfile::TempDir;

    #[test]
    fn test_file_store_creation() {
        let temp_dir = TempDir::new().unwrap();
        let store = FileMetadataStore::new(temp_dir.path()).unwrap();
        assert!(temp_dir.path().join("projects").exists());
    }

    #[test]
    fn test_write_and_read() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content = HashMap::new();
        content.insert("name".to_string(), Value::String("test".to_string()));

        let metadata = VersionedMetadata::new(content);
        store.write("project1", metadata.clone()).unwrap();

        let read_metadata = store.read("project1").unwrap();
        assert_eq!(read_metadata.version, metadata.version);
    }

    #[test]
    fn test_list_projects() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content = HashMap::new();
        content.insert("name".to_string(), Value::String("test".to_string()));

        let metadata = VersionedMetadata::new(content);
        store.write("project1", metadata.clone()).unwrap();
        store.write("project2", metadata.clone()).unwrap();

        let projects = store.list_projects().unwrap();
        assert_eq!(projects.len(), 2);
        assert!(projects.contains(&"project1".to_string()));
        assert!(projects.contains(&"project2".to_string()));
    }

    #[test]
    fn test_backup_and_restore() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content = HashMap::new();
        content.insert("name".to_string(), Value::String("test".to_string()));

        let metadata = VersionedMetadata::new(content);
        store.write("project1", metadata.clone()).unwrap();

        let backup = store.backup("project1").unwrap();
        store.delete("project1").unwrap();
        assert!(!store.exists("project1").unwrap());

        store.restore("project1", &backup).unwrap();
        assert!(store.exists("project1").unwrap());
    }
}
