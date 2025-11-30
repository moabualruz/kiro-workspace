//! Directory structure management for website generation

use crate::website_generator::error::{Error, Result};
use crate::website_generator::models::WebsiteStructure;
use std::fs;
use std::path::Path;

/// Directory structure manager
///
/// Responsible for creating and validating the website directory structure.
#[derive(Debug, Clone)]
pub struct DirectoryManager;

impl DirectoryManager {
    /// Create a new directory manager
    pub fn new() -> Self {
        Self
    }

    /// Create website directory structure
    ///
    /// Creates all required directories for the website:
    /// - docs/
    /// - docs/guides/
    /// - docs/api/
    /// - docs/examples/
    /// - docs/assets/
    ///
    /// # Arguments
    ///
    /// * `project_root` - Path to the project root
    ///
    /// # Returns
    ///
    /// WebsiteStructure with all directory paths
    pub fn create_website_structure(&self, project_root: &Path) -> Result<WebsiteStructure> {
        let structure = WebsiteStructure::new(project_root.to_path_buf());

        // Create all directories
        for dir in structure.all_directories() {
            fs::create_dir_all(dir).map_err(|e| {
                Error::DirectoryCreation(format!(
                    "Failed to create directory {}: {}",
                    dir.display(),
                    e
                ))
            })?;
        }

        Ok(structure)
    }

    /// Validate website directory structure
    ///
    /// Verifies that all required directories exist and are accessible.
    ///
    /// # Arguments
    ///
    /// * `structure` - WebsiteStructure to validate
    ///
    /// # Returns
    ///
    /// Ok if all directories exist and are accessible, Err otherwise
    pub fn validate_structure(&self, structure: &WebsiteStructure) -> Result<()> {
        for dir in structure.all_directories() {
            if !dir.exists() {
                return Err(Error::DirectoryValidation(format!(
                    "Directory does not exist: {}",
                    dir.display()
                )));
            }

            if !dir.is_dir() {
                return Err(Error::DirectoryValidation(format!(
                    "Path is not a directory: {}",
                    dir.display()
                )));
            }

            // Check if directory is writable by attempting to create a test file
            let test_file = dir.join(".write_test");
            match fs::write(&test_file, "") {
                Ok(_) => {
                    let _ = fs::remove_file(&test_file);
                },
                Err(e) => {
                    return Err(Error::DirectoryValidation(format!(
                        "Directory is not writable: {} ({})",
                        dir.display(),
                        e
                    )));
                },
            }
        }

        Ok(())
    }
}

impl Default for DirectoryManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_create_website_structure() {
        let temp_dir = TempDir::new().unwrap();
        let manager = DirectoryManager::new();
        let structure = manager.create_website_structure(temp_dir.path()).unwrap();

        assert!(structure.docs_dir.exists());
        assert!(structure.guides_dir.exists());
        assert!(structure.api_dir.exists());
        assert!(structure.examples_dir.exists());
        assert!(structure.assets_dir.exists());
    }

    #[test]
    fn test_validate_structure() {
        let temp_dir = TempDir::new().unwrap();
        let manager = DirectoryManager::new();
        let structure = manager.create_website_structure(temp_dir.path()).unwrap();

        assert!(manager.validate_structure(&structure).is_ok());
    }

    #[test]
    fn test_validate_structure_missing_directory() {
        let temp_dir = TempDir::new().unwrap();
        let mut structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        structure.docs_dir = temp_dir.path().join("nonexistent");

        let manager = DirectoryManager::new();
        assert!(manager.validate_structure(&structure).is_err());
    }
}
