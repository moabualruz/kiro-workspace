//! Property-based tests for file access auditor
//!
//! **Feature: file-security, Property 2: Restrictive Permissions on Creation**
//! **Validates: Requirements F18-1, F18-3**

#![allow(unused_imports)]

use proptest::prelude::*;
use std::fs;
use tempfile::TempDir;
use workspace_tools::infrastructure::security::{DefaultFileAccessAuditor, FileAccessAuditor};

/// Strategy for generating valid file names
fn valid_filename_strategy() -> impl Strategy<Value = String> {
    r"[a-zA-Z0-9_\-]{1,20}\.txt"
}

/// Strategy for generating valid directory names
fn valid_dirname_strategy() -> impl Strategy<Value = String> {
    r"[a-zA-Z0-9_\-]{1,20}"
}

/// Strategy for generating unique file names with index
fn unique_filename_strategy(index: usize) -> String {
    format!("file_{}.txt", index)
}

/// Strategy for generating unique directory names with index
fn unique_dirname_strategy(index: usize) -> String {
    format!("dir_{}", index)
}

proptest! {
    /// Property 2: Restrictive Permissions on Creation
    /// *For any* file or directory created by the system, the permissions SHALL be set to 0600 (files) or 0700 (directories) immediately after creation.
    /// **Validates: Requirements F18-1, F18-3**
    #[test]
    fn prop_file_created_with_restrictive_permissions(filename in valid_filename_strategy()) {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join(&filename);

        let auditor = DefaultFileAccessAuditor::new();
        let _file = auditor.create_file_secure(&file_path).unwrap();

        // Verify file exists
        prop_assert!(file_path.exists(), "File should exist after creation");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let metadata = fs::metadata(&file_path).unwrap();
            let mode = metadata.permissions().mode();
            let permissions = mode & 0o777;
            prop_assert_eq!(permissions, 0o600, "File should have exactly 0600 permissions");
        }
    }

    /// Property 2: Restrictive Permissions on Creation (Directories)
    /// *For any* directory created by the system, the permissions SHALL be set to 0700 immediately after creation.
    /// **Validates: Requirements F18-1, F18-3**
    #[test]
    fn prop_directory_created_with_restrictive_permissions(dirname in valid_dirname_strategy()) {
        let temp_dir = TempDir::new().unwrap();
        let dir_path = temp_dir.path().join(&dirname);

        let auditor = DefaultFileAccessAuditor::new();
        auditor.create_dir_secure(&dir_path).unwrap();

        // Verify directory exists
        prop_assert!(dir_path.exists(), "Directory should exist after creation");
        prop_assert!(dir_path.is_dir(), "Path should be a directory");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let metadata = fs::metadata(&dir_path).unwrap();
            let mode = metadata.permissions().mode();
            let permissions = mode & 0o777;
            prop_assert_eq!(permissions, 0o700, "Directory should have exactly 0700 permissions");
        }
    }

    /// Property: Multiple files created with consistent permissions
    /// *For any* sequence of files created by the system, all files SHALL have 0600 permissions.
    /// **Validates: Requirements F18-1, F18-3**
    #[test]
    fn prop_multiple_files_have_consistent_permissions(
        count in 1usize..10
    ) {
        let temp_dir = TempDir::new().unwrap();
        let auditor = DefaultFileAccessAuditor::new();

        for i in 0..count {
            let filename = unique_filename_strategy(i);
            let file_path = temp_dir.path().join(&filename);
            let _file = auditor.create_file_secure(&file_path).unwrap();

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let metadata = fs::metadata(&file_path).unwrap();
                let mode = metadata.permissions().mode();
                let permissions = mode & 0o777;
                prop_assert_eq!(permissions, 0o600, "All files should have 0600 permissions");
            }
        }
    }

    /// Property: Multiple directories created with consistent permissions
    /// *For any* sequence of directories created by the system, all directories SHALL have 0700 permissions.
    /// **Validates: Requirements F18-1, F18-3**
    #[test]
    fn prop_multiple_directories_have_consistent_permissions(
        count in 1usize..10
    ) {
        let temp_dir = TempDir::new().unwrap();
        let auditor = DefaultFileAccessAuditor::new();

        for i in 0..count {
            let dirname = unique_dirname_strategy(i);
            let dir_path = temp_dir.path().join(&dirname);
            auditor.create_dir_secure(&dir_path).unwrap();

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let metadata = fs::metadata(&dir_path).unwrap();
                let mode = metadata.permissions().mode();
                let permissions = mode & 0o777;
                prop_assert_eq!(permissions, 0o700, "All directories should have 0700 permissions");
            }
        }
    }
}
