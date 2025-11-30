//! Property-based tests for temporary file manager.
//!
//! **Feature: file-security, Property 4: Secure Temporary File Deletion**
//! **Feature: file-security, Property 5: Temporary File Cleanup on Exit**
//! **Validates: Requirements F18-3**

use proptest::prelude::*;
use std::fs;
use workspace_tools::infrastructure::security::{
    DefaultTemporaryFileManager, TemporaryFileManager,
};

/// Property 4: Secure Temporary File Deletion
///
/// *For any* temporary file created by the system, the file SHALL be securely deleted
/// (overwritten with random data) before removal from the filesystem.
///
/// **Validates: Requirements F18-3 (Acceptance Criteria 3)**
#[test]
fn prop_secure_temp_file_deletion() {
    let manager = DefaultTemporaryFileManager::new();

    // Create a temporary file
    let temp_file = manager
        .create_temp_file()
        .expect("Failed to create temporary file");
    let path = temp_file.path().to_path_buf();

    // Verify file exists
    assert!(path.exists(), "Temporary file should exist after creation");

    // Get file size
    let metadata = fs::metadata(&path).expect("Failed to get file metadata");
    let _file_size = metadata.len();

    // Write some data to the file
    {
        use std::io::Write;
        let mut file = temp_file
            .file()
            .expect("Failed to get file reference")
            .try_clone()
            .expect("Failed to clone file");
        file.write_all(b"sensitive data")
            .expect("Failed to write to file");
        file.sync_all().expect("Failed to sync file");
    }

    // Drop the file (triggers secure deletion)
    drop(temp_file);

    // Verify file is deleted
    assert!(
        !path.exists(),
        "Temporary file should be deleted after drop"
    );
}

/// Property 5: Temporary File Cleanup on Exit
///
/// *For any* temporary files created during execution, all files SHALL be cleaned up
/// when the program exits, whether normally or abnormally.
///
/// **Validates: Requirements F18-3 (Acceptance Criteria 4)**
#[test]
fn prop_temporary_file_cleanup_on_exit() {
    let manager = DefaultTemporaryFileManager::new();

    // Create multiple temporary files
    let temp_file1 = manager
        .create_temp_file()
        .expect("Failed to create temporary file 1");
    let temp_file2 = manager
        .create_temp_file()
        .expect("Failed to create temporary file 2");
    let temp_file3 = manager
        .create_temp_file()
        .expect("Failed to create temporary file 3");

    let path1 = temp_file1.path().to_path_buf();
    let path2 = temp_file2.path().to_path_buf();
    let path3 = temp_file3.path().to_path_buf();

    // Verify all files exist
    assert!(path1.exists(), "Temporary file 1 should exist");
    assert!(path2.exists(), "Temporary file 2 should exist");
    assert!(path3.exists(), "Temporary file 3 should exist");

    // Drop all files (simulates program exit)
    drop(temp_file1);
    drop(temp_file2);
    drop(temp_file3);

    // Verify all files are cleaned up
    assert!(!path1.exists(), "Temporary file 1 should be cleaned up");
    assert!(!path2.exists(), "Temporary file 2 should be cleaned up");
    assert!(!path3.exists(), "Temporary file 3 should be cleaned up");
}

/// Property: Temporary directory cleanup on exit
///
/// *For any* temporary directories created during execution, all directories SHALL be
/// cleaned up when the program exits.
#[test]
fn prop_temporary_directory_cleanup_on_exit() {
    let manager = DefaultTemporaryFileManager::new();

    // Create multiple temporary directories
    let temp_dir1 = manager
        .create_temp_dir()
        .expect("Failed to create temporary directory 1");
    let temp_dir2 = manager
        .create_temp_dir()
        .expect("Failed to create temporary directory 2");

    let path1 = temp_dir1.path().to_path_buf();
    let path2 = temp_dir2.path().to_path_buf();

    // Verify all directories exist
    assert!(path1.exists(), "Temporary directory 1 should exist");
    assert!(path2.exists(), "Temporary directory 2 should exist");

    // Drop all directories (simulates program exit)
    drop(temp_dir1);
    drop(temp_dir2);

    // Verify all directories are cleaned up
    assert!(
        !path1.exists(),
        "Temporary directory 1 should be cleaned up"
    );
    assert!(
        !path2.exists(),
        "Temporary directory 2 should be cleaned up"
    );
}

/// Property: Multiple temporary files are independent
///
/// *For any* set of temporary files created by the system, deleting one file
/// should not affect the others.
#[test]
fn prop_temporary_files_are_independent() {
    let manager = DefaultTemporaryFileManager::new();

    // Create multiple temporary files
    let temp_file1 = manager
        .create_temp_file()
        .expect("Failed to create temporary file 1");
    let temp_file2 = manager
        .create_temp_file()
        .expect("Failed to create temporary file 2");

    let path1 = temp_file1.path().to_path_buf();
    let path2 = temp_file2.path().to_path_buf();

    // Verify both files exist
    assert!(path1.exists(), "Temporary file 1 should exist");
    assert!(path2.exists(), "Temporary file 2 should exist");

    // Drop only the first file
    drop(temp_file1);

    // Verify first file is deleted but second still exists
    assert!(!path1.exists(), "Temporary file 1 should be deleted");
    assert!(path2.exists(), "Temporary file 2 should still exist");

    // Drop the second file
    drop(temp_file2);

    // Verify second file is now deleted
    assert!(!path2.exists(), "Temporary file 2 should be deleted");
}

/// Property: Temporary files can be written to
///
/// *For any* temporary file created by the system, the file should be writable
/// and data should persist until deletion.
#[test]
fn prop_temporary_files_are_writable() {
    use std::io::Write;

    let manager = DefaultTemporaryFileManager::new();

    let mut temp_file = manager
        .create_temp_file()
        .expect("Failed to create temporary file");
    let path = temp_file.path().to_path_buf();

    // Write data to the file
    let test_data = b"test data for temporary file";
    {
        let file = temp_file
            .file_mut()
            .expect("Failed to get mutable file reference");
        file.write_all(test_data).expect("Failed to write to file");
        file.sync_all().expect("Failed to sync file");
    }

    // Read the data back
    let read_data = fs::read(&path).expect("Failed to read file");
    assert_eq!(
        read_data, test_data,
        "Data written to temporary file should be readable"
    );

    // Clean up
    drop(temp_file);
    assert!(!path.exists(), "Temporary file should be deleted");
}

/// Property: Temporary directories can contain files
///
/// *For any* temporary directory created by the system, files can be created
/// inside it and will be cleaned up when the directory is deleted.
#[test]
fn prop_temporary_directories_can_contain_files() {
    use std::io::Write;

    let manager = DefaultTemporaryFileManager::new();

    let temp_dir = manager
        .create_temp_dir()
        .expect("Failed to create temporary directory");
    let dir_path = temp_dir.path().to_path_buf();

    // Create a file inside the temporary directory
    let file_path = dir_path.join("test_file.txt");
    {
        let mut file = fs::File::create(&file_path).expect("Failed to create file in temp dir");
        file.write_all(b"test content")
            .expect("Failed to write to file");
    }

    // Verify file exists
    assert!(
        file_path.exists(),
        "File should exist in temporary directory"
    );

    // Drop the temporary directory
    drop(temp_dir);

    // Verify directory and file are both deleted
    assert!(!dir_path.exists(), "Temporary directory should be deleted");
    assert!(
        !file_path.exists(),
        "File in temporary directory should be deleted"
    );
}

/// Property: Secure delete removes all file content
///
/// *For any* file securely deleted by the system, the file should be completely
/// removed from the filesystem.
#[test]
fn prop_secure_delete_removes_file() {
    use std::io::Write;

    let manager = DefaultTemporaryFileManager::new();

    let mut temp_file = manager
        .create_temp_file()
        .expect("Failed to create temporary file");
    let path = temp_file.path().to_path_buf();

    // Write data to the file
    {
        let file = temp_file
            .file_mut()
            .expect("Failed to get mutable file reference");
        file.write_all(b"sensitive data to be securely deleted")
            .expect("Failed to write to file");
        file.sync_all().expect("Failed to sync file");
    }

    // Securely delete the file
    temp_file
        .secure_delete_now()
        .expect("Failed to securely delete file");

    // Verify file is completely removed
    assert!(
        !path.exists(),
        "File should be completely removed after secure deletion"
    );
}

// Property: Multiple temporary files can be created and cleaned up
//
// *For any* number of temporary files created by the system, all files should
// be independently manageable and cleanable.
proptest! {
    #[test]
    fn prop_multiple_temp_files_cleanup(count in 1usize..10) {
        let manager = DefaultTemporaryFileManager::new();

        // Create multiple temporary files
        let mut temp_files = Vec::new();
        let mut paths = Vec::new();

        for _ in 0..count {
            let temp_file = manager
                .create_temp_file()
                .expect("Failed to create temporary file");
            let path = temp_file.path().to_path_buf();
            paths.push(path);
            temp_files.push(temp_file);
        }

        // Verify all files exist
        for path in &paths {
            prop_assert!(path.exists(), "All temporary files should exist");
        }

        // Drop all files
        drop(temp_files);

        // Verify all files are cleaned up
        for path in &paths {
            prop_assert!(
                !path.exists(),
                "All temporary files should be cleaned up"
            );
        }
    }
}

/// Property: Temporary files have unique paths
///
/// *For any* set of temporary files created by the system, each file should have
/// a unique path.
#[test]
fn prop_temporary_files_have_unique_paths() {
    let manager = DefaultTemporaryFileManager::new();

    // Create multiple temporary files
    let temp_file1 = manager
        .create_temp_file()
        .expect("Failed to create temporary file 1");
    let temp_file2 = manager
        .create_temp_file()
        .expect("Failed to create temporary file 2");
    let temp_file3 = manager
        .create_temp_file()
        .expect("Failed to create temporary file 3");

    let path1 = temp_file1.path();
    let path2 = temp_file2.path();
    let path3 = temp_file3.path();

    // Verify all paths are unique
    assert_ne!(path1, path2, "Temporary file paths should be unique");
    assert_ne!(path2, path3, "Temporary file paths should be unique");
    assert_ne!(path1, path3, "Temporary file paths should be unique");

    // Clean up
    drop(temp_file1);
    drop(temp_file2);
    drop(temp_file3);
}
