use std::fs;
use std::path::{Path, PathBuf};

/// Result of a folder deletion operation
#[derive(Debug, Clone)]
pub struct FolderDeletionResult {
    pub folder_path: PathBuf,
    pub deleted: bool,
    pub error: Option<String>,
    pub files_deleted: usize,
}

/// Deletes extra folders after migration
pub struct FolderDeleter;

impl FolderDeleter {
    /// Deletes a folder and all its contents
    /// 
    /// # Arguments
    /// * `folder_path` - Path to the folder to delete
    /// 
    /// # Returns
    /// FolderDeletionResult with deletion status and error information
    pub fn delete_folder(folder_path: &Path) -> FolderDeletionResult {
        let mut result = FolderDeletionResult {
            folder_path: folder_path.to_path_buf(),
            deleted: false,
            error: None,
            files_deleted: 0,
        };

        // Check if folder exists
        if !folder_path.exists() {
            result.error = Some(format!("Folder does not exist: {}", folder_path.display()));
            return result;
        }

        // Check if it's a directory
        if !folder_path.is_dir() {
            result.error = Some(format!("Path is not a directory: {}", folder_path.display()));
            return result;
        }

        // Count files before deletion
        match Self::count_files_recursive(folder_path) {
            Ok(count) => result.files_deleted = count,
            Err(e) => {
                result.error = Some(format!("Failed to count files: {}", e));
                return result;
            }
        }

        // Delete the folder
        match fs::remove_dir_all(folder_path) {
            Ok(_) => {
                result.deleted = true;
            }
            Err(e) => {
                result.error = Some(format!("Failed to delete folder: {}", e));
            }
        }

        result
    }

    /// Verifies that a folder is empty before deletion
    /// 
    /// # Arguments
    /// * `folder_path` - Path to the folder to verify
    /// 
    /// # Returns
    /// true if folder is empty, false otherwise
    pub fn is_folder_empty(folder_path: &Path) -> bool {
        if !folder_path.exists() || !folder_path.is_dir() {
            return false;
        }

        match fs::read_dir(folder_path) {
            Ok(mut entries) => entries.next().is_none(),
            Err(_) => false,
        }
    }

    /// Counts the number of files in a folder recursively
    /// 
    /// # Arguments
    /// * `folder_path` - Path to the folder
    /// 
    /// # Returns
    /// Result with file count or error
    fn count_files_recursive(folder_path: &Path) -> Result<usize, String> {
        let mut count = 0;

        match fs::read_dir(folder_path) {
            Ok(entries) => {
                for entry in entries {
                    match entry {
                        Ok(entry) => {
                            let path = entry.path();
                            if path.is_dir() {
                                count += Self::count_files_recursive(&path)?;
                            } else {
                                count += 1;
                            }
                        }
                        Err(e) => return Err(e.to_string()),
                    }
                }
                Ok(count)
            }
            Err(e) => Err(e.to_string()),
        }
    }

    /// Deletes multiple folders
    /// 
    /// # Arguments
    /// * `folder_paths` - Vector of folder paths to delete
    /// 
    /// # Returns
    /// Vector of FolderDeletionResult for each folder
    pub fn delete_folders(folder_paths: &[PathBuf]) -> Vec<FolderDeletionResult> {
        folder_paths
            .iter()
            .map(|path| Self::delete_folder(path))
            .collect()
    }

    /// Handles deletion errors gracefully
    /// 
    /// # Arguments
    /// * `result` - FolderDeletionResult to check
    /// 
    /// # Returns
    /// true if deletion was successful, false otherwise
    pub fn handle_deletion_error(result: &FolderDeletionResult) -> bool {
        if result.deleted {
            return true;
        }

        if let Some(error) = &result.error {
            eprintln!(
                "Error deleting folder {}: {}",
                result.folder_path.display(),
                error
            );
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_delete_folder_success() {
        let temp_dir = TempDir::new().unwrap();
        let folder_path = temp_dir.path().join("test_folder");
        fs::create_dir(&folder_path).unwrap();

        let result = FolderDeleter::delete_folder(&folder_path);

        assert!(result.deleted);
        assert!(result.error.is_none());
        assert!(!folder_path.exists());
    }

    #[test]
    fn test_delete_folder_with_files() {
        let temp_dir = TempDir::new().unwrap();
        let folder_path = temp_dir.path().join("test_folder");
        fs::create_dir(&folder_path).unwrap();
        fs::write(folder_path.join("file1.txt"), "content").unwrap();
        fs::write(folder_path.join("file2.txt"), "content").unwrap();

        let result = FolderDeleter::delete_folder(&folder_path);

        assert!(result.deleted);
        assert_eq!(result.files_deleted, 2);
        assert!(!folder_path.exists());
    }

    #[test]
    fn test_delete_nonexistent_folder() {
        let folder_path = PathBuf::from("/nonexistent/path/to/folder");

        let result = FolderDeleter::delete_folder(&folder_path);

        assert!(!result.deleted);
        assert!(result.error.is_some());
    }

    #[test]
    fn test_is_folder_empty() {
        let temp_dir = TempDir::new().unwrap();
        let empty_folder = temp_dir.path().join("empty");
        fs::create_dir(&empty_folder).unwrap();

        assert!(FolderDeleter::is_folder_empty(&empty_folder));

        fs::write(empty_folder.join("file.txt"), "content").unwrap();
        assert!(!FolderDeleter::is_folder_empty(&empty_folder));
    }

    #[test]
    fn test_count_files_recursive() {
        let temp_dir = TempDir::new().unwrap();
        let folder_path = temp_dir.path().join("test_folder");
        fs::create_dir(&folder_path).unwrap();
        fs::create_dir(folder_path.join("subfolder")).unwrap();
        fs::write(folder_path.join("file1.txt"), "content").unwrap();
        fs::write(folder_path.join("subfolder/file2.txt"), "content").unwrap();

        let count = FolderDeleter::count_files_recursive(&folder_path).unwrap();

        assert_eq!(count, 2);
    }

    #[test]
    fn test_delete_folders_multiple() {
        let temp_dir = TempDir::new().unwrap();
        let folder1 = temp_dir.path().join("folder1");
        let folder2 = temp_dir.path().join("folder2");
        fs::create_dir(&folder1).unwrap();
        fs::create_dir(&folder2).unwrap();

        let results = FolderDeleter::delete_folders(&[folder1.clone(), folder2.clone()]);

        assert_eq!(results.len(), 2);
        assert!(results[0].deleted);
        assert!(results[1].deleted);
        assert!(!folder1.exists());
        assert!(!folder2.exists());
    }
}
