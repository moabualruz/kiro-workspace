//! Distribution directory management

use std::fs;
use std::path::{Path, PathBuf};

use super::error::PackagingResult;

/// Manages the distribution directory structure
#[derive(Debug, Clone)]
pub struct DirectoryManager {
    /// Root distribution directory path
    root_path: PathBuf,
}

impl DirectoryManager {
    /// Create a new directory manager
    pub fn new(root_path: impl AsRef<Path>) -> Self {
        DirectoryManager {
            root_path: root_path.as_ref().to_path_buf(),
        }
    }

    /// Get the root distribution directory path
    pub fn root_path(&self) -> &Path {
        &self.root_path
    }

    /// Get the linux subdirectory path
    pub fn linux_dir(&self) -> PathBuf {
        self.root_path.join("linux")
    }

    /// Get the macos subdirectory path
    pub fn macos_dir(&self) -> PathBuf {
        self.root_path.join("macos")
    }

    /// Get the windows subdirectory path
    pub fn windows_dir(&self) -> PathBuf {
        self.root_path.join("windows")
    }

    /// Get the checksums subdirectory path
    pub fn checksums_dir(&self) -> PathBuf {
        self.root_path.join("checksums")
    }

    /// Get the metadata subdirectory path
    pub fn metadata_dir(&self) -> PathBuf {
        self.root_path.join("metadata")
    }

    /// Initialize the distribution directory structure
    pub fn initialize(&self) -> PackagingResult<()> {
        // Create root directory
        fs::create_dir_all(&self.root_path).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to create root directory {}: {}",
                self.root_path.display(),
                e
            ))
        })?;

        // Create platform directories
        fs::create_dir_all(self.linux_dir()).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to create linux directory: {}",
                e
            ))
        })?;

        fs::create_dir_all(self.macos_dir()).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to create macos directory: {}",
                e
            ))
        })?;

        fs::create_dir_all(self.windows_dir()).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to create windows directory: {}",
                e
            ))
        })?;

        // Create checksums directory
        fs::create_dir_all(self.checksums_dir()).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to create checksums directory: {}",
                e
            ))
        })?;

        // Create metadata directory
        fs::create_dir_all(self.metadata_dir()).map_err(|e| {
            super::error::PackagingError::directory(format!(
                "Failed to create metadata directory: {}",
                e
            ))
        })?;

        Ok(())
    }

    /// Validate that the directory structure exists and is accessible
    pub fn validate(&self) -> PackagingResult<()> {
        self.validate_directory(&self.root_path, "root")?;
        self.validate_directory(&self.linux_dir(), "linux")?;
        self.validate_directory(&self.macos_dir(), "macos")?;
        self.validate_directory(&self.windows_dir(), "windows")?;
        self.validate_directory(&self.checksums_dir(), "checksums")?;
        self.validate_directory(&self.metadata_dir(), "metadata")?;

        Ok(())
    }

    /// Validate a single directory exists and is writable
    fn validate_directory(&self, path: &Path, name: &str) -> PackagingResult<()> {
        if !path.exists() {
            return Err(super::error::PackagingError::directory(format!(
                "{} directory does not exist: {}",
                name,
                path.display()
            )));
        }

        if !path.is_dir() {
            return Err(super::error::PackagingError::directory(format!(
                "{} path is not a directory: {}",
                name,
                path.display()
            )));
        }

        // Check if directory is writable by attempting to create a test file
        let test_file = path.join(".write_test");
        match fs::write(&test_file, "") {
            Ok(_) => {
                let _ = fs::remove_file(&test_file);
                Ok(())
            }
            Err(e) => Err(super::error::PackagingError::directory(format!(
                "{} directory is not writable: {}",
                name, e
            ))),
        }
    }

    /// Check if all directories are empty
    pub fn is_empty(&self) -> PackagingResult<bool> {
        let dirs = [
            self.linux_dir(),
            self.macos_dir(),
            self.windows_dir(),
            self.checksums_dir(),
            self.metadata_dir(),
        ];

        for dir in &dirs {
            let entries = fs::read_dir(dir).map_err(|e| {
                super::error::PackagingError::directory(format!(
                    "Failed to read directory {}: {}",
                    dir.display(),
                    e
                ))
            })?;

            if entries.count() > 0 {
                return Ok(false);
            }
        }

        Ok(true)
    }

    /// Clean all directories (remove all files)
    pub fn clean(&self) -> PackagingResult<()> {
        let dirs = [
            self.linux_dir(),
            self.macos_dir(),
            self.windows_dir(),
            self.checksums_dir(),
            self.metadata_dir(),
        ];

        for dir in &dirs {
            if dir.exists() {
                for entry in fs::read_dir(dir).map_err(|e| {
                    super::error::PackagingError::directory(format!(
                        "Failed to read directory {}: {}",
                        dir.display(),
                        e
                    ))
                })? {
                    let entry = entry.map_err(|e| {
                        super::error::PackagingError::directory(format!(
                            "Failed to read directory entry: {}",
                            e
                        ))
                    })?;

                    let path = entry.path();
                    if path.is_file() {
                        fs::remove_file(&path).map_err(|e| {
                            super::error::PackagingError::directory(format!(
                                "Failed to remove file {}: {}",
                                path.display(),
                                e
                            ))
                        })?;
                    }
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_directory_manager_creation() {
        let manager = DirectoryManager::new("/tmp/dist");
        assert_eq!(manager.root_path(), Path::new("/tmp/dist"));
    }

    #[test]
    fn test_directory_paths() {
        let manager = DirectoryManager::new("/tmp/dist");
        assert_eq!(manager.linux_dir(), PathBuf::from("/tmp/dist/linux"));
        assert_eq!(manager.macos_dir(), PathBuf::from("/tmp/dist/macos"));
        assert_eq!(manager.windows_dir(), PathBuf::from("/tmp/dist/windows"));
        assert_eq!(
            manager.checksums_dir(),
            PathBuf::from("/tmp/dist/checksums")
        );
        assert_eq!(
            manager.metadata_dir(),
            PathBuf::from("/tmp/dist/metadata")
        );
    }

    #[test]
    fn test_initialize_creates_directories() {
        let temp_dir = TempDir::new().unwrap();
        let dist_path = temp_dir.path().join("dist");
        let manager = DirectoryManager::new(&dist_path);

        assert!(!dist_path.exists());
        manager.initialize().unwrap();
        assert!(dist_path.exists());
        assert!(manager.linux_dir().exists());
        assert!(manager.macos_dir().exists());
        assert!(manager.windows_dir().exists());
        assert!(manager.checksums_dir().exists());
        assert!(manager.metadata_dir().exists());
    }

    #[test]
    fn test_validate_after_initialization() {
        let temp_dir = TempDir::new().unwrap();
        let dist_path = temp_dir.path().join("dist");
        let manager = DirectoryManager::new(&dist_path);

        manager.initialize().unwrap();
        assert!(manager.validate().is_ok());
    }

    #[test]
    fn test_validate_missing_directory() {
        let temp_dir = TempDir::new().unwrap();
        let dist_path = temp_dir.path().join("nonexistent");
        let manager = DirectoryManager::new(&dist_path);

        assert!(manager.validate().is_err());
    }

    #[test]
    fn test_is_empty_after_initialization() {
        let temp_dir = TempDir::new().unwrap();
        let dist_path = temp_dir.path().join("dist");
        let manager = DirectoryManager::new(&dist_path);

        manager.initialize().unwrap();
        assert!(manager.is_empty().unwrap());
    }

    #[test]
    fn test_is_empty_with_files() {
        let temp_dir = TempDir::new().unwrap();
        let dist_path = temp_dir.path().join("dist");
        let manager = DirectoryManager::new(&dist_path);

        manager.initialize().unwrap();

        // Create a test file
        let test_file = manager.linux_dir().join("test.txt");
        fs::write(&test_file, "test").unwrap();

        assert!(!manager.is_empty().unwrap());
    }

    #[test]
    fn test_clean_removes_files() {
        let temp_dir = TempDir::new().unwrap();
        let dist_path = temp_dir.path().join("dist");
        let manager = DirectoryManager::new(&dist_path);

        manager.initialize().unwrap();

        // Create test files
        let test_file1 = manager.linux_dir().join("test1.txt");
        let test_file2 = manager.macos_dir().join("test2.txt");
        fs::write(&test_file1, "test1").unwrap();
        fs::write(&test_file2, "test2").unwrap();

        assert!(!manager.is_empty().unwrap());
        manager.clean().unwrap();
        assert!(manager.is_empty().unwrap());
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    use tempfile::TempDir;

    // **Feature: f26-packaging, Property 4: Directory Structure Initialization**
    // **Validates: Requirements F26-1**
    proptest! {
        #[test]
        fn prop_directory_initialization_creates_all_subdirectories(
            dir_suffix in "[a-z0-9]{1,10}"
        ) {
            let temp_dir = TempDir::new().unwrap();
            let dist_path = temp_dir.path().join(format!("dist_{}", dir_suffix));
            let manager = DirectoryManager::new(&dist_path);

            // Initialize the directory structure
            prop_assert!(manager.initialize().is_ok());

            // Verify all required subdirectories exist
            prop_assert!(manager.linux_dir().exists());
            prop_assert!(manager.macos_dir().exists());
            prop_assert!(manager.windows_dir().exists());
            prop_assert!(manager.checksums_dir().exists());
            prop_assert!(manager.metadata_dir().exists());

            // Verify all directories are empty after initialization
            prop_assert!(manager.is_empty().unwrap());

            // Verify validation passes
            prop_assert!(manager.validate().is_ok());
        }
    }
}
