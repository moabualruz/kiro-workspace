//! File Access Auditor Module
//!
//! Provides secure file access verification and auditing capabilities.
//! Ensures all file operations comply with security policies by verifying
//! permissions before access and enforcing restrictive permissions on creation.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::Path;
use thiserror::Error;

/// Errors that can occur during file access operations
#[derive(Error, Debug)]
pub enum FileAccessError {
    #[error("File not found: {path}")]
    FileNotFound { path: String },

    #[error("Access denied: {path} (required: {required})")]
    AccessDenied { path: String, required: String },

    #[error("Invalid permissions: {path} (actual: {actual:o}, expected: {expected:o})")]
    InvalidPermissions {
        path: String,
        actual: u32,
        expected: u32,
    },

    #[error("IO error: {0}")]
    IoError(#[from] io::Error),

    #[error("Permission error: {0}")]
    PermissionError(String),
}

/// Trait for auditing and verifying file access
pub trait FileAccessAuditor {
    /// Verify that a file is readable by the current user
    fn verify_readable(&self, path: &Path) -> Result<(), FileAccessError>;

    /// Verify that a file is writable by the current user
    fn verify_writable(&self, path: &Path) -> Result<(), FileAccessError>;

    /// Create a file with secure permissions (0600)
    fn create_file_secure(&self, path: &Path) -> Result<File, FileAccessError>;

    /// Create a directory with secure permissions (0700)
    fn create_dir_secure(&self, path: &Path) -> Result<(), FileAccessError>;
}

/// Default implementation of FileAccessAuditor
#[derive(Debug, Clone)]
pub struct DefaultFileAccessAuditor;

impl DefaultFileAccessAuditor {
    /// Create a new file access auditor
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultFileAccessAuditor {
    fn default() -> Self {
        Self::new()
    }
}

impl FileAccessAuditor for DefaultFileAccessAuditor {
    fn verify_readable(&self, path: &Path) -> Result<(), FileAccessError> {
        let metadata = fs::metadata(path).map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                FileAccessError::FileNotFound {
                    path: path.display().to_string(),
                }
            } else {
                FileAccessError::IoError(e)
            }
        })?;

        // Check if file is readable
        if metadata.permissions().readonly() {
            // On Unix, readonly means no write permission, but read is still allowed
            // On Windows, readonly means no write permission
            // We need to verify read permission is available
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = metadata.permissions().mode();
                let user_read = (mode & 0o400) != 0;
                if !user_read {
                    return Err(FileAccessError::AccessDenied {
                        path: path.display().to_string(),
                        required: "read".to_string(),
                    });
                }
            }
        }

        Ok(())
    }

    fn verify_writable(&self, path: &Path) -> Result<(), FileAccessError> {
        let metadata = fs::metadata(path).map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                FileAccessError::FileNotFound {
                    path: path.display().to_string(),
                }
            } else {
                FileAccessError::IoError(e)
            }
        })?;

        // Check if file is writable
        if metadata.permissions().readonly() {
            return Err(FileAccessError::AccessDenied {
                path: path.display().to_string(),
                required: "write".to_string(),
            });
        }

        Ok(())
    }

    fn create_file_secure(&self, path: &Path) -> Result<File, FileAccessError> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;

            let file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(path)
                .map_err(|e| {
                    if e.kind() == io::ErrorKind::PermissionDenied {
                        FileAccessError::PermissionError(format!(
                            "Permission denied creating file: {}",
                            path.display()
                        ))
                    } else {
                        FileAccessError::IoError(e)
                    }
                })?;

            Ok(file)
        }

        #[cfg(not(unix))]
        {
            // On Windows, create the file and then set permissions
            let file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(path)
                .map_err(|e| {
                    if e.kind() == io::ErrorKind::PermissionDenied {
                        FileAccessError::PermissionError(format!(
                            "Permission denied creating file: {}",
                            path.display()
                        ))
                    } else {
                        FileAccessError::IoError(e)
                    }
                })?;

            // Set file to read-only for current user (Windows equivalent of 0600)
            let mut perms = fs::metadata(path)?.permissions();
            perms.set_readonly(true);
            fs::set_permissions(path, perms)?;

            Ok(file)
        }
    }

    fn create_dir_secure(&self, path: &Path) -> Result<(), FileAccessError> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;

            let mut builder = fs::DirBuilder::new();
            builder.mode(0o700);
            builder.create(path).map_err(|e| {
                if e.kind() == io::ErrorKind::PermissionDenied {
                    FileAccessError::PermissionError(format!(
                        "Permission denied creating directory: {}",
                        path.display()
                    ))
                } else {
                    FileAccessError::IoError(e)
                }
            })?;

            Ok(())
        }

        #[cfg(not(unix))]
        {
            // On Windows, create the directory
            fs::create_dir(path).map_err(|e| {
                if e.kind() == io::ErrorKind::PermissionDenied {
                    FileAccessError::PermissionError(format!(
                        "Permission denied creating directory: {}",
                        path.display()
                    ))
                } else {
                    FileAccessError::IoError(e)
                }
            })?;

            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_verify_readable_existing_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, "test content").unwrap();

        let auditor = DefaultFileAccessAuditor::new();
        assert!(auditor.verify_readable(&file_path).is_ok());
    }

    #[test]
    fn test_verify_readable_nonexistent_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("nonexistent.txt");

        let auditor = DefaultFileAccessAuditor::new();
        let result = auditor.verify_readable(&file_path);
        assert!(result.is_err());
        assert!(matches!(result, Err(FileAccessError::FileNotFound { .. })));
    }

    #[test]
    fn test_verify_writable_existing_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, "test content").unwrap();

        let auditor = DefaultFileAccessAuditor::new();
        assert!(auditor.verify_writable(&file_path).is_ok());
    }

    #[test]
    fn test_verify_writable_readonly_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("readonly.txt");
        fs::write(&file_path, "test content").unwrap();

        // Make file read-only
        let mut perms = fs::metadata(&file_path).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&file_path, perms).unwrap();

        let auditor = DefaultFileAccessAuditor::new();
        let result = auditor.verify_writable(&file_path);
        assert!(result.is_err());
        assert!(matches!(result, Err(FileAccessError::AccessDenied { .. })));
    }

    #[test]
    fn test_create_file_secure_sets_correct_permissions() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("secure.txt");

        let auditor = DefaultFileAccessAuditor::new();
        let _file = auditor.create_file_secure(&file_path).unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let metadata = fs::metadata(&file_path).unwrap();
            let mode = metadata.permissions().mode();
            let permissions = mode & 0o777;
            assert_eq!(permissions, 0o600, "File should have 0600 permissions");
        }
    }

    #[test]
    fn test_create_dir_secure_sets_correct_permissions() {
        let temp_dir = TempDir::new().unwrap();
        let dir_path = temp_dir.path().join("secure_dir");

        let auditor = DefaultFileAccessAuditor::new();
        auditor.create_dir_secure(&dir_path).unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let metadata = fs::metadata(&dir_path).unwrap();
            let mode = metadata.permissions().mode();
            let permissions = mode & 0o777;
            assert_eq!(permissions, 0o700, "Directory should have 0700 permissions");
        }
    }

    #[test]
    fn test_create_file_secure_creates_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("new_file.txt");

        let auditor = DefaultFileAccessAuditor::new();
        let file = auditor.create_file_secure(&file_path).unwrap();

        assert!(file_path.exists());
        drop(file);
    }

    #[test]
    fn test_create_dir_secure_creates_directory() {
        let temp_dir = TempDir::new().unwrap();
        let dir_path = temp_dir.path().join("new_dir");

        let auditor = DefaultFileAccessAuditor::new();
        auditor.create_dir_secure(&dir_path).unwrap();

        assert!(dir_path.exists());
        assert!(dir_path.is_dir());
    }
}
