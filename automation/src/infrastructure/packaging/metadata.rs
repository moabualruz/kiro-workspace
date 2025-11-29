//! Package metadata recording and management

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use super::error::PackagingResult;
use super::models::Platform;
use super::package::Package;

/// Metadata for a package
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageMetadata {
    /// Package filename
    pub filename: String,
    /// Platform
    pub platform: String,
    /// Package size in bytes
    pub size: u64,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// SHA256 checksum (optional)
    pub checksum: Option<String>,
}

impl PackageMetadata {
    /// Create metadata from a package
    pub fn from_package(package: &Package) -> Self {
        PackageMetadata {
            filename: package.filename.clone(),
            platform: package.platform.to_string(),
            size: package.size,
            created_at: package.created_at,
            checksum: package.checksum.clone(),
        }
    }

    /// Convert to JSON string
    pub fn to_json(&self) -> PackagingResult<String> {
        serde_json::to_string_pretty(self).map_err(|e| {
            super::error::PackagingError::serialization(format!(
                "Failed to serialize metadata: {}",
                e
            ))
        })
    }

    /// Parse from JSON string
    pub fn from_json(json: &str) -> PackagingResult<Self> {
        serde_json::from_str(json).map_err(|e| {
            super::error::PackagingError::serialization(format!(
                "Failed to deserialize metadata: {}",
                e
            ))
        })
    }
}

/// Manages package metadata storage and retrieval
#[derive(Debug, Clone)]
pub struct MetadataManager {
    /// Metadata directory
    metadata_dir: PathBuf,
}

impl MetadataManager {
    /// Create a new metadata manager
    pub fn new(metadata_dir: impl AsRef<Path>) -> Self {
        MetadataManager {
            metadata_dir: metadata_dir.as_ref().to_path_buf(),
        }
    }

    /// Record metadata for a package
    pub fn record_metadata(&self, package: &Package) -> PackagingResult<PathBuf> {
        // Ensure metadata directory exists
        fs::create_dir_all(&self.metadata_dir).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to create metadata directory: {}",
                e
            ))
        })?;

        // Create metadata from package
        let metadata = PackageMetadata::from_package(package);

        // Generate filename: {platform}-{filename}.json
        let metadata_filename = format!(
            "{}-{}.json",
            package.platform.as_str(),
            package.filename.replace('.', "_")
        );
        let metadata_path = self.metadata_dir.join(&metadata_filename);

        // Write metadata to file
        let json = metadata.to_json()?;
        fs::write(&metadata_path, json).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to write metadata file: {}",
                e
            ))
        })?;

        Ok(metadata_path)
    }

    /// Record metadata for multiple packages
    pub fn record_all_metadata(&self, packages: &[Package]) -> PackagingResult<Vec<PathBuf>> {
        let mut paths = Vec::new();

        for package in packages {
            let path = self.record_metadata(package)?;
            paths.push(path);
        }

        Ok(paths)
    }

    /// Retrieve metadata for a package
    pub fn retrieve_metadata(&self, filename: &str, platform: Platform) -> PackagingResult<PackageMetadata> {
        let metadata_filename = format!(
            "{}-{}.json",
            platform.as_str(),
            filename.replace('.', "_")
        );
        let metadata_path = self.metadata_dir.join(&metadata_filename);

        if !metadata_path.exists() {
            return Err(super::error::PackagingError::file_not_found(metadata_path));
        }

        let json = fs::read_to_string(&metadata_path).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to read metadata file: {}",
                e
            ))
        })?;

        PackageMetadata::from_json(&json)
    }

    /// List all metadata files
    pub fn list_metadata(&self) -> PackagingResult<Vec<PackageMetadata>> {
        if !self.metadata_dir.exists() {
            return Ok(Vec::new());
        }

        let mut metadata_list = Vec::new();

        let entries = fs::read_dir(&self.metadata_dir).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to read metadata directory: {}",
                e
            ))
        })?;

        for entry in entries {
            let entry = entry.map_err(|e| {
                super::error::PackagingError::directory(format!(
                    "Failed to read directory entry: {}",
                    e
                ))
            })?;

            let path = entry.path();

            if path.is_file() && path.extension().is_some_and(|ext| ext == "json") {
                let json = fs::read_to_string(&path).map_err(|e| {
                    super::error::PackagingError::directory(format!(
                        "Failed to read metadata file: {}",
                        e
                    ))
                })?;

                match PackageMetadata::from_json(&json) {
                    Ok(metadata) => metadata_list.push(metadata),
                    Err(_) => {
                        // Skip invalid metadata files
                        continue;
                    }
                }
            }
        }

        Ok(metadata_list)
    }

    /// Create a release manifest with all metadata
    pub fn create_release_manifest(&self, release_id: &str) -> PackagingResult<String> {
        let metadata_list = self.list_metadata()?;

        let manifest = serde_json::json!({
            "release_id": release_id,
            "created_at": Utc::now(),
            "packages": metadata_list,
            "total_packages": metadata_list.len(),
            "total_size": metadata_list.iter().map(|m| m.size).sum::<u64>(),
        });

        serde_json::to_string_pretty(&manifest).map_err(|e| {
            super::error::PackagingError::serialization(format!(
                "Failed to create release manifest: {}",
                e
            ))
        })
    }

    /// Write release manifest to file
    pub fn write_release_manifest(
        &self,
        release_id: &str,
        filename: &str,
    ) -> PackagingResult<PathBuf> {
        let manifest = self.create_release_manifest(release_id)?;
        let manifest_path = self.metadata_dir.join(filename);

        fs::write(&manifest_path, manifest).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to write release manifest: {}",
                e
            ))
        })?;

        Ok(manifest_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_package_metadata_creation() {
        let package = Package::new(
            Platform::LinuxX86_64,
            "automation-linux-x86_64.tar.gz".to_string(),
            PathBuf::from("/tmp/automation-linux-x86_64.tar.gz"),
            1024,
        );

        let metadata = PackageMetadata::from_package(&package);

        assert_eq!(metadata.filename, "automation-linux-x86_64.tar.gz");
        assert_eq!(metadata.platform, "linux-x86_64");
        assert_eq!(metadata.size, 1024);
    }

    #[test]
    fn test_package_metadata_to_json() {
        let package = Package::new(
            Platform::LinuxX86_64,
            "automation-linux-x86_64.tar.gz".to_string(),
            PathBuf::from("/tmp/automation-linux-x86_64.tar.gz"),
            1024,
        );

        let metadata = PackageMetadata::from_package(&package);
        let json = metadata.to_json().unwrap();

        assert!(json.contains("automation-linux-x86_64.tar.gz"));
        assert!(json.contains("linux-x86_64"));
        assert!(json.contains("1024"));
    }

    #[test]
    fn test_package_metadata_from_json() {
        let json = r#"{
            "filename": "test.tar.gz",
            "platform": "linux-x86_64",
            "size": 2048,
            "created_at": "2025-01-15T10:30:00Z",
            "checksum": null
        }"#;

        let metadata = PackageMetadata::from_json(json).unwrap();

        assert_eq!(metadata.filename, "test.tar.gz");
        assert_eq!(metadata.platform, "linux-x86_64");
        assert_eq!(metadata.size, 2048);
    }

    #[test]
    fn test_metadata_manager_creation() {
        let manager = MetadataManager::new("/tmp/metadata");
        assert_eq!(manager.metadata_dir, PathBuf::from("/tmp/metadata"));
    }

    #[test]
    fn test_record_metadata() {
        let temp_dir = TempDir::new().unwrap();
        let manager = MetadataManager::new(temp_dir.path());

        let package = Package::new(
            Platform::LinuxX86_64,
            "automation-linux-x86_64.tar.gz".to_string(),
            PathBuf::from("/tmp/automation-linux-x86_64.tar.gz"),
            1024,
        );

        let path = manager.record_metadata(&package).unwrap();

        assert!(path.exists());
        assert!(path.to_string_lossy().contains("linux-x86_64"));
    }

    #[test]
    fn test_record_all_metadata() {
        let temp_dir = TempDir::new().unwrap();
        let manager = MetadataManager::new(temp_dir.path());

        let packages = vec![
            Package::new(
                Platform::LinuxX86_64,
                "automation-linux-x86_64.tar.gz".to_string(),
                PathBuf::from("/tmp/automation-linux-x86_64.tar.gz"),
                1024,
            ),
            Package::new(
                Platform::WindowsX86_64,
                "automation-windows-x86_64.zip".to_string(),
                PathBuf::from("/tmp/automation-windows-x86_64.zip"),
                2048,
            ),
        ];

        let paths = manager.record_all_metadata(&packages).unwrap();

        assert_eq!(paths.len(), 2);
        assert!(paths[0].exists());
        assert!(paths[1].exists());
    }

    #[test]
    fn test_retrieve_metadata() {
        let temp_dir = TempDir::new().unwrap();
        let manager = MetadataManager::new(temp_dir.path());

        let package = Package::new(
            Platform::LinuxX86_64,
            "automation-linux-x86_64.tar.gz".to_string(),
            PathBuf::from("/tmp/automation-linux-x86_64.tar.gz"),
            1024,
        );

        manager.record_metadata(&package).unwrap();

        let retrieved = manager
            .retrieve_metadata("automation-linux-x86_64.tar.gz", Platform::LinuxX86_64)
            .unwrap();

        assert_eq!(retrieved.filename, "automation-linux-x86_64.tar.gz");
        assert_eq!(retrieved.size, 1024);
    }

    #[test]
    fn test_list_metadata() {
        let temp_dir = TempDir::new().unwrap();
        let manager = MetadataManager::new(temp_dir.path());

        let packages = vec![
            Package::new(
                Platform::LinuxX86_64,
                "automation-linux-x86_64.tar.gz".to_string(),
                PathBuf::from("/tmp/automation-linux-x86_64.tar.gz"),
                1024,
            ),
            Package::new(
                Platform::WindowsX86_64,
                "automation-windows-x86_64.zip".to_string(),
                PathBuf::from("/tmp/automation-windows-x86_64.zip"),
                2048,
            ),
        ];

        manager.record_all_metadata(&packages).unwrap();

        let list = manager.list_metadata().unwrap();

        assert_eq!(list.len(), 2);
    }

    #[test]
    fn test_create_release_manifest() {
        let temp_dir = TempDir::new().unwrap();
        let manager = MetadataManager::new(temp_dir.path());

        let packages = vec![
            Package::new(
                Platform::LinuxX86_64,
                "automation-linux-x86_64.tar.gz".to_string(),
                PathBuf::from("/tmp/automation-linux-x86_64.tar.gz"),
                1024,
            ),
        ];

        manager.record_all_metadata(&packages).unwrap();

        let manifest = manager.create_release_manifest("v1.0.0").unwrap();

        assert!(manifest.contains("v1.0.0"));
        assert!(manifest.contains("total_packages"));
    }

    #[test]
    fn test_write_release_manifest() {
        let temp_dir = TempDir::new().unwrap();
        let manager = MetadataManager::new(temp_dir.path());

        let packages = vec![
            Package::new(
                Platform::LinuxX86_64,
                "automation-linux-x86_64.tar.gz".to_string(),
                PathBuf::from("/tmp/automation-linux-x86_64.tar.gz"),
                1024,
            ),
        ];

        manager.record_all_metadata(&packages).unwrap();

        let path = manager
            .write_release_manifest("v1.0.0", "release-manifest.json")
            .unwrap();

        assert!(path.exists());
    }
}
