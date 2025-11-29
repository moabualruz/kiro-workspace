//! Artifact collection for package generation

use std::path::{Path, PathBuf};

use super::error::PackagingResult;
use super::models::Platform;

/// Collects artifacts for packaging
#[derive(Debug, Clone)]
pub struct ArtifactCollector {
    /// Base directory for artifacts
    base_dir: PathBuf,
}

impl ArtifactCollector {
    /// Create a new artifact collector
    pub fn new(base_dir: impl AsRef<Path>) -> Self {
        ArtifactCollector {
            base_dir: base_dir.as_ref().to_path_buf(),
        }
    }

    /// List all artifacts for a given platform
    pub fn list_artifacts(&self, platform: Platform) -> PackagingResult<Vec<PathBuf>> {
        let platform_dir = self.base_dir.join(platform.dir_name());

        if !platform_dir.exists() {
            return Err(super::error::PackagingError::directory(format!(
                "Platform directory not found: {}",
                platform_dir.display()
            )));
        }

        let mut artifacts = Vec::new();

        // Recursively collect all files in the platform directory
        self.collect_files_recursive(&platform_dir, &mut artifacts)?;

        if artifacts.is_empty() {
            return Err(super::error::PackagingError::validation(format!(
                "No artifacts found for platform: {}",
                platform
            )));
        }

        Ok(artifacts)
    }

    /// Recursively collect files from a directory
    #[allow(clippy::only_used_in_recursion)]
    fn collect_files_recursive(
        &self,
        dir: &Path,
        artifacts: &mut Vec<PathBuf>,
    ) -> PackagingResult<()> {
        if !dir.is_dir() {
            return Ok(());
        }

        let entries = std::fs::read_dir(dir).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to read directory {}: {}",
                dir.display(),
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

            if path.is_dir() {
                self.collect_files_recursive(&path, artifacts)?;
            } else if path.is_file() {
                artifacts.push(path);
            }
        }

        Ok(())
    }

    /// Validate that all required artifacts exist
    pub fn validate_artifacts(&self, artifacts: &[PathBuf]) -> PackagingResult<()> {
        if artifacts.is_empty() {
            return Err(super::error::PackagingError::validation(
                "No artifacts provided for validation",
            ));
        }

        for artifact in artifacts {
            if !artifact.exists() {
                return Err(super::error::PackagingError::file_not_found(artifact));
            }

            if !artifact.is_file() {
                return Err(super::error::PackagingError::validation(format!(
                    "Artifact is not a file: {}",
                    artifact.display()
                )));
            }
        }

        Ok(())
    }

    /// Get the size of all artifacts combined
    pub fn total_size(&self, artifacts: &[PathBuf]) -> PackagingResult<u64> {
        let mut total = 0u64;

        for artifact in artifacts {
            let metadata = std::fs::metadata(artifact).map_err(|e| {
                super::error::PackagingError::directory(format!(
                    "Failed to get metadata for {}: {}",
                    artifact.display(),
                    e
                ))
            })?;

            total += metadata.len();
        }

        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_artifact_collector_creation() {
        let collector = ArtifactCollector::new("/tmp");
        assert_eq!(collector.base_dir, PathBuf::from("/tmp"));
    }

    #[test]
    fn test_list_artifacts_missing_directory() {
        let collector = ArtifactCollector::new("/nonexistent");
        let result = collector.list_artifacts(Platform::LinuxX86_64);
        assert!(result.is_err());
    }

    #[test]
    fn test_list_artifacts_empty_directory() {
        let temp_dir = TempDir::new().unwrap();
        let platform_dir = temp_dir.path().join("linux");
        fs::create_dir(&platform_dir).unwrap();

        let collector = ArtifactCollector::new(temp_dir.path());
        let result = collector.list_artifacts(Platform::LinuxX86_64);
        assert!(result.is_err());
    }

    #[test]
    fn test_list_artifacts_with_files() {
        let temp_dir = TempDir::new().unwrap();
        let platform_dir = temp_dir.path().join("linux");
        fs::create_dir(&platform_dir).unwrap();

        // Create test files
        fs::write(platform_dir.join("binary1"), "content1").unwrap();
        fs::write(platform_dir.join("binary2"), "content2").unwrap();

        let collector = ArtifactCollector::new(temp_dir.path());
        let artifacts = collector.list_artifacts(Platform::LinuxX86_64).unwrap();

        assert_eq!(artifacts.len(), 2);
    }

    #[test]
    fn test_list_artifacts_recursive() {
        let temp_dir = TempDir::new().unwrap();
        let platform_dir = temp_dir.path().join("linux");
        fs::create_dir(&platform_dir).unwrap();

        let subdir = platform_dir.join("subdir");
        fs::create_dir(&subdir).unwrap();

        // Create test files
        fs::write(platform_dir.join("binary1"), "content1").unwrap();
        fs::write(subdir.join("binary2"), "content2").unwrap();

        let collector = ArtifactCollector::new(temp_dir.path());
        let artifacts = collector.list_artifacts(Platform::LinuxX86_64).unwrap();

        assert_eq!(artifacts.len(), 2);
    }

    #[test]
    fn test_validate_artifacts_empty() {
        let collector = ArtifactCollector::new("/tmp");
        let result = collector.validate_artifacts(&[]);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_artifacts_missing_file() {
        let collector = ArtifactCollector::new("/tmp");
        let artifacts = vec![PathBuf::from("/nonexistent/file")];
        let result = collector.validate_artifacts(&artifacts);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_artifacts_valid() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, "content").unwrap();

        let collector = ArtifactCollector::new(temp_dir.path());
        let result = collector.validate_artifacts(&[file_path]);
        assert!(result.is_ok());
    }

    #[test]
    fn test_total_size() {
        let temp_dir = TempDir::new().unwrap();
        let file1 = temp_dir.path().join("file1.txt");
        let file2 = temp_dir.path().join("file2.txt");

        fs::write(&file1, "12345").unwrap(); // 5 bytes
        fs::write(&file2, "1234567890").unwrap(); // 10 bytes

        let collector = ArtifactCollector::new(temp_dir.path());
        let total = collector.total_size(&[file1, file2]).unwrap();

        assert_eq!(total, 15);
    }

    #[test]
    fn test_total_size_missing_file() {
        let collector = ArtifactCollector::new("/tmp");
        let artifacts = vec![PathBuf::from("/nonexistent/file")];
        let result = collector.total_size(&artifacts);
        assert!(result.is_err());
    }
}
