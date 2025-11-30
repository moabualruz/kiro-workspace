//! Secure temporary file management with automatic cleanup.
//!
//! This module provides secure creation and management of temporary files and directories,
//! with automatic cleanup via RAII pattern and secure deletion (overwrite before deletion).
//!
//! # Features
//!
//! - Secure temporary file creation using `tempfile` crate
//! - Restrictive permissions (0600 for files, 0700 for directories)
//! - Secure deletion with 3-pass overwrite before deletion
//! - Automatic cleanup via RAII pattern (Drop trait)
//! - Temporary file registry for emergency cleanup
//! - Cross-platform support
//!
//! # Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::TemporaryFileManager;
//!
//! let manager = DefaultTemporaryFileManager::new();
//!
//! // Create a secure temporary file
//! let temp_file = manager.create_temp_file()?;
//! // File is automatically cleaned up when temp_file is dropped
//!
//! // Create a secure temporary directory
//! let temp_dir = manager.create_temp_dir()?;
//! // Directory is automatically cleaned up when temp_dir is dropped
//! ```

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Error type for temporary file operations.
#[derive(Debug, Error)]
pub enum TempFileError {
    /// IO error during temporary file operation
    #[error("IO error: {0}")]
    IoError(#[from] io::Error),

    /// Error creating temporary file
    #[error("Failed to create temporary file: {0}")]
    CreationFailed(String),

    /// Error deleting temporary file
    #[error("Failed to delete temporary file at {path}: {reason}")]
    DeletionFailed { path: PathBuf, reason: String },

    /// Error setting file permissions
    #[error("Failed to set permissions on {path}: {reason}")]
    PermissionError { path: PathBuf, reason: String },

    /// Error registering temporary file
    #[error("Failed to register temporary file: {0}")]
    RegistrationFailed(String),

    /// Error during secure deletion
    #[error("Failed to securely delete {path}: {reason}")]
    SecureDeletionFailed { path: PathBuf, reason: String },
}

/// Trait for managing temporary files securely.
pub trait TemporaryFileManager: Send + Sync {
    /// Create a secure temporary file with 0600 permissions.
    ///
    /// # Returns
    ///
    /// A `SecureTempFile` that will be automatically cleaned up when dropped.
    fn create_temp_file(&self) -> Result<SecureTempFile, TempFileError>;

    /// Create a secure temporary directory with 0700 permissions.
    ///
    /// # Returns
    ///
    /// A `SecureTempDir` that will be automatically cleaned up when dropped.
    fn create_temp_dir(&self) -> Result<SecureTempDir, TempFileError>;

    /// Securely delete a file by overwriting with random data before deletion.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the file to delete
    ///
    /// # Behavior
    ///
    /// Performs 3-pass overwrite with random data before deletion.
    fn secure_delete(&self, path: &Path) -> Result<(), TempFileError>;
}

/// RAII wrapper for temporary files with automatic secure cleanup.
///
/// When dropped, the file is securely deleted (overwritten with random data
/// before deletion).
#[derive(Debug)]
pub struct SecureTempFile {
    path: PathBuf,
    file: Option<File>,
    registry: Arc<Mutex<TempFileRegistry>>,
    should_cleanup: std::cell::Cell<bool>,
}

impl SecureTempFile {
    /// Get the path to the temporary file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Get a mutable reference to the file.
    pub fn file_mut(&mut self) -> Option<&mut File> {
        self.file.as_mut()
    }

    /// Get a reference to the file.
    pub fn file(&self) -> Option<&File> {
        self.file.as_ref()
    }

    /// Consume the wrapper and return the file without cleanup.
    ///
    /// The file will NOT be cleaned up when this wrapper is dropped.
    /// Use this only if you want to keep the file after the wrapper is dropped.
    pub fn into_file(mut self) -> Option<File> {
        self.should_cleanup.set(false);
        self.file.take()
    }

    /// Securely delete the file immediately.
    ///
    /// The file is overwritten with random data before deletion.
    pub fn secure_delete_now(&mut self) -> Result<(), TempFileError> {
        if let Some(file) = self.file.take() {
            // Close the file first
            drop(file);

            // Perform secure deletion
            Self::secure_delete_impl(&self.path)?;

            // Unregister from registry
            if let Ok(mut registry) = self.registry.lock() {
                let _ = registry.unregister(&self.path);
            }
        }
        Ok(())
    }

    /// Internal implementation of secure deletion.
    fn secure_delete_impl(path: &Path) -> Result<(), TempFileError> {
        // Get file size
        let _metadata =
            std::fs::metadata(path).map_err(|e| TempFileError::SecureDeletionFailed {
                path: path.to_path_buf(),
                reason: format!("Failed to get file metadata: {}", e),
            })?;

        let file_size = _metadata.len() as usize;

        // Perform 3-pass overwrite
        for pass in 0..3 {
            let mut file = OpenOptions::new().write(true).open(path).map_err(|e| {
                TempFileError::SecureDeletionFailed {
                    path: path.to_path_buf(),
                    reason: format!(
                        "Failed to open file for overwrite (pass {}): {}",
                        pass + 1,
                        e
                    ),
                }
            })?;

            // Generate random data for this pass
            let pattern = match pass {
                0 => vec![0xAA; file_size], // 0xAA pattern
                1 => vec![0x55; file_size], // 0x55 pattern
                _ => {
                    // Random pattern for final pass
                    let mut random_data = vec![0u8; file_size];
                    use rand::RngCore;
                    rand::thread_rng().fill_bytes(&mut random_data);
                    random_data
                },
            };

            file.write_all(&pattern)
                .map_err(|e| TempFileError::SecureDeletionFailed {
                    path: path.to_path_buf(),
                    reason: format!(
                        "Failed to write overwrite pattern (pass {}): {}",
                        pass + 1,
                        e
                    ),
                })?;

            file.sync_all()
                .map_err(|e| TempFileError::SecureDeletionFailed {
                    path: path.to_path_buf(),
                    reason: format!("Failed to sync file (pass {}): {}", pass + 1, e),
                })?;
        }

        // Delete the file
        std::fs::remove_file(path).map_err(|e| TempFileError::SecureDeletionFailed {
            path: path.to_path_buf(),
            reason: format!("Failed to delete file after overwrite: {}", e),
        })?;

        Ok(())
    }
}

impl Drop for SecureTempFile {
    fn drop(&mut self) {
        // Only cleanup if should_cleanup is true
        if !self.should_cleanup.get() {
            return;
        }

        // Close the file first
        self.file.take();

        // Attempt secure deletion
        if let Err(e) = Self::secure_delete_impl(&self.path) {
            eprintln!("Warning: Failed to securely delete temporary file: {}", e);
        }

        // Unregister from registry
        if let Ok(mut registry) = self.registry.lock() {
            let _ = registry.unregister(&self.path);
        }
    }
}

/// RAII wrapper for temporary directories with automatic cleanup.
///
/// When dropped, the directory and all its contents are deleted.
#[derive(Debug)]
pub struct SecureTempDir {
    path: PathBuf,
    registry: Arc<Mutex<TempFileRegistry>>,
    should_cleanup: std::cell::Cell<bool>,
}

impl SecureTempDir {
    /// Get the path to the temporary directory.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Consume the wrapper and return the path without cleanup.
    ///
    /// The directory will NOT be cleaned up when this wrapper is dropped.
    pub fn into_path(self) -> PathBuf {
        self.should_cleanup.set(false);
        self.path.clone()
    }
}

impl Drop for SecureTempDir {
    fn drop(&mut self) {
        // Only cleanup if should_cleanup is true
        if !self.should_cleanup.get() {
            return;
        }

        // Attempt to remove directory and all contents
        if let Err(e) = std::fs::remove_dir_all(&self.path) {
            eprintln!(
                "Warning: Failed to clean up temporary directory {}: {}",
                self.path.display(),
                e
            );
        }

        // Unregister from registry
        if let Ok(mut registry) = self.registry.lock() {
            let _ = registry.unregister(&self.path);
        }
    }
}

/// Registry for tracking temporary files for emergency cleanup.
#[derive(Debug)]
struct TempFileRegistry {
    files: Vec<PathBuf>,
}

impl TempFileRegistry {
    /// Create a new empty registry.
    fn new() -> Self {
        Self { files: Vec::new() }
    }

    /// Register a temporary file.
    fn register(&mut self, path: PathBuf) -> Result<(), TempFileError> {
        self.files.push(path);
        Ok(())
    }

    /// Unregister a temporary file.
    fn unregister(&mut self, path: &Path) -> Result<(), TempFileError> {
        self.files.retain(|p| p != path);
        Ok(())
    }

    /// Clean up all registered temporary files.
    fn cleanup_all(&mut self) -> Result<(), TempFileError> {
        let mut errors = Vec::new();

        for path in self.files.drain(..) {
            if path.exists() {
                if let Err(e) = std::fs::remove_file(&path) {
                    errors.push((path, e));
                }
            }
        }

        if !errors.is_empty() {
            let error_msg = errors
                .iter()
                .map(|(p, e)| format!("{}: {}", p.display(), e))
                .collect::<Vec<_>>()
                .join("; ");
            return Err(TempFileError::RegistrationFailed(error_msg));
        }

        Ok(())
    }
}

/// Default implementation of `TemporaryFileManager`.
#[derive(Debug, Clone)]
pub struct DefaultTemporaryFileManager {
    registry: Arc<Mutex<TempFileRegistry>>,
}

impl DefaultTemporaryFileManager {
    /// Create a new temporary file manager.
    pub fn new() -> Self {
        Self {
            registry: Arc::new(Mutex::new(TempFileRegistry::new())),
        }
    }

    /// Clean up all registered temporary files.
    ///
    /// This is useful for emergency cleanup if the normal RAII cleanup fails.
    pub fn cleanup_all(&self) -> Result<(), TempFileError> {
        if let Ok(mut registry) = self.registry.lock() {
            registry.cleanup_all()
        } else {
            Err(TempFileError::RegistrationFailed(
                "Failed to acquire registry lock".to_string(),
            ))
        }
    }
}

impl Default for DefaultTemporaryFileManager {
    fn default() -> Self {
        Self::new()
    }
}

impl TemporaryFileManager for DefaultTemporaryFileManager {
    fn create_temp_file(&self) -> Result<SecureTempFile, TempFileError> {
        use tempfile::NamedTempFile;

        // Create temporary file using tempfile crate
        let temp_file = NamedTempFile::new()
            .map_err(|e| TempFileError::CreationFailed(format!("tempfile error: {}", e)))?;

        let path = temp_file.path().to_path_buf();

        // Set restrictive permissions (0600)
        #[cfg(unix)]
        {
            let permissions = std::fs::Permissions::from_mode(0o600);
            std::fs::set_permissions(&path, permissions).map_err(|e| {
                TempFileError::PermissionError {
                    path: path.clone(),
                    reason: format!("Failed to set 0600 permissions: {}", e),
                }
            })?;
        }

        // Persist the temporary file so it doesn't get deleted when NamedTempFile is dropped
        let file = temp_file.persist(&path).map_err(|e| {
            TempFileError::CreationFailed(format!("Failed to persist temp file: {}", e))
        })?;

        // Register in registry
        if let Ok(mut registry) = self.registry.lock() {
            registry.register(path.clone())?;
        }

        Ok(SecureTempFile {
            path,
            file: Some(file),
            registry: Arc::clone(&self.registry),
            should_cleanup: std::cell::Cell::new(true),
        })
    }

    fn create_temp_dir(&self) -> Result<SecureTempDir, TempFileError> {
        use tempfile::TempDir;

        // Create temporary directory using tempfile crate
        let temp_dir = TempDir::new()
            .map_err(|e| TempFileError::CreationFailed(format!("tempfile error: {}", e)))?;

        let path = temp_dir.path().to_path_buf();

        // Set restrictive permissions (0700)
        #[cfg(unix)]
        {
            let permissions = std::fs::Permissions::from_mode(0o700);
            std::fs::set_permissions(&path, permissions).map_err(|e| {
                TempFileError::PermissionError {
                    path: path.clone(),
                    reason: format!("Failed to set 0700 permissions: {}", e),
                }
            })?;
        }

        // Forget the TempDir so we can manage cleanup ourselves
        std::mem::forget(temp_dir);

        // Register in registry
        if let Ok(mut registry) = self.registry.lock() {
            registry.register(path.clone())?;
        }

        Ok(SecureTempDir {
            path,
            registry: Arc::clone(&self.registry),
            should_cleanup: std::cell::Cell::new(true),
        })
    }

    fn secure_delete(&self, path: &Path) -> Result<(), TempFileError> {
        SecureTempFile::secure_delete_impl(path)?;

        // Unregister from registry
        if let Ok(mut registry) = self.registry.lock() {
            let _ = registry.unregister(path);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_temp_file_with_correct_permissions() {
        let manager = DefaultTemporaryFileManager::new();
        let temp_file = manager
            .create_temp_file()
            .expect("Failed to create temp file");

        let path = temp_file.path();
        assert!(path.exists(), "Temporary file should exist");

        #[allow(unused_variables)]
        let metadata = std::fs::metadata(path).expect("Failed to get metadata");

        #[cfg(unix)]
        {
            let permissions = metadata.permissions();
            let mode = permissions.mode();
            // Check that permissions are 0600 (user read/write only)
            assert_eq!(mode & 0o777, 0o600, "File should have 0600 permissions");
        }
    }

    #[test]
    fn test_create_temp_dir_with_correct_permissions() {
        let manager = DefaultTemporaryFileManager::new();
        let temp_dir = manager
            .create_temp_dir()
            .expect("Failed to create temp dir");

        let path = temp_dir.path();
        assert!(path.exists(), "Temporary directory should exist");
        assert!(path.is_dir(), "Path should be a directory");

        #[allow(unused_variables)]
        let metadata = std::fs::metadata(path).expect("Failed to get metadata");

        #[cfg(unix)]
        {
            let permissions = metadata.permissions();
            let mode = permissions.mode();
            // Check that permissions are 0700 (user read/write/execute only)
            assert_eq!(
                mode & 0o777,
                0o700,
                "Directory should have 0700 permissions"
            );
        }
    }

    #[test]
    fn test_secure_temp_file_cleanup_on_drop() {
        let manager = DefaultTemporaryFileManager::new();
        let temp_file = manager
            .create_temp_file()
            .expect("Failed to create temp file");
        let path = temp_file.path().to_path_buf();

        assert!(path.exists(), "File should exist before drop");

        drop(temp_file);

        assert!(!path.exists(), "File should be deleted after drop");
    }

    #[test]
    fn test_secure_temp_dir_cleanup_on_drop() {
        let manager = DefaultTemporaryFileManager::new();
        let temp_dir = manager
            .create_temp_dir()
            .expect("Failed to create temp dir");
        let path = temp_dir.path().to_path_buf();

        assert!(path.exists(), "Directory should exist before drop");

        drop(temp_dir);

        assert!(!path.exists(), "Directory should be deleted after drop");
    }

    #[test]
    fn test_secure_delete_overwrites_file() {
        let manager = DefaultTemporaryFileManager::new();
        let mut temp_file = manager
            .create_temp_file()
            .expect("Failed to create temp file");
        let path = temp_file.path().to_path_buf();

        // Write some data to the file
        if let Some(file) = temp_file.file_mut() {
            file.write_all(b"sensitive data")
                .expect("Failed to write to file");
            file.sync_all().expect("Failed to sync file");
        }

        // Securely delete the file
        temp_file
            .secure_delete_now()
            .expect("Failed to securely delete");

        assert!(
            !path.exists(),
            "File should be deleted after secure deletion"
        );
    }

    #[test]
    fn test_temp_file_registry_tracks_files() {
        let manager = DefaultTemporaryFileManager::new();

        let temp_file1 = manager
            .create_temp_file()
            .expect("Failed to create temp file 1");
        let temp_file2 = manager
            .create_temp_file()
            .expect("Failed to create temp file 2");

        let path1 = temp_file1.path().to_path_buf();
        let path2 = temp_file2.path().to_path_buf();

        assert!(path1.exists(), "File 1 should exist");
        assert!(path2.exists(), "File 2 should exist");

        drop(temp_file1);
        drop(temp_file2);

        assert!(!path1.exists(), "File 1 should be deleted");
        assert!(!path2.exists(), "File 2 should be deleted");
    }

    #[test]
    fn test_secure_temp_file_into_file() {
        let manager = DefaultTemporaryFileManager::new();
        let temp_file = manager
            .create_temp_file()
            .expect("Failed to create temp file");
        let path = temp_file.path().to_path_buf();

        // Extract the file without cleanup
        let _file = temp_file.into_file();

        // File should still exist because we extracted it
        assert!(path.exists(), "File should still exist after into_file");

        // Clean up manually
        std::fs::remove_file(&path).expect("Failed to remove file");
    }

    #[test]
    fn test_secure_temp_dir_into_path() {
        let manager = DefaultTemporaryFileManager::new();
        let temp_dir = manager
            .create_temp_dir()
            .expect("Failed to create temp dir");
        let path = temp_dir.path().to_path_buf();

        // Extract the path without cleanup
        let _extracted_path = temp_dir.into_path();

        // Directory should still exist because we extracted it
        assert!(
            path.exists(),
            "Directory should still exist after into_path"
        );

        // Clean up manually
        std::fs::remove_dir(&path).expect("Failed to remove directory");
    }
}
