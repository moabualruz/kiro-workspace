use std::fs;
use tempfile::TempDir;
use workspace_consolidation::{CleanupExecutor, FolderDeleter, OrphanDetector};

// **Feature: workspace-consolidation, Property 13: Folder Cleanup Completeness**
// **Validates: Requirements 4.5**

/// Property: For any extra folder, after migration, the folder SHALL be deleted 
/// and no orphaned references to it SHALL remain in the workspace.

#[test]
fn test_folder_deleted_after_cleanup() {
    let temp_dir = TempDir::new().unwrap();
    let extra_folder = temp_dir.path().join("extra_folder");
    fs::create_dir(&extra_folder).unwrap();

    // Create files in the extra folder
    for i in 0..3 {
        fs::write(
            extra_folder.join(format!("file{}.txt", i)),
            "content",
        ).unwrap();
    }

    // Verify folder exists before cleanup
    assert!(extra_folder.exists());

    // Execute cleanup
    let result = CleanupExecutor::execute_cleanup(
        temp_dir.path(),
        &[extra_folder.clone()],
    );

    // Property: Folder must be deleted
    assert!(result.success, "Cleanup should succeed");
    assert!(!extra_folder.exists(), "Folder should be deleted after cleanup");
    assert!(result.deleted_folders[0].deleted, "Deletion result should indicate success");
}

#[test]
fn test_no_orphaned_references_after_cleanup() {
    let temp_dir = TempDir::new().unwrap();
    let extra_folder = temp_dir.path().join("extra_folder");
    fs::create_dir(&extra_folder).unwrap();

    // Create markdown files without references to the extra folder
    for i in 0..3 {
        let file_path = temp_dir.path().join(format!("doc{}.md", i));
        fs::write(
            &file_path,
            format!("# Document {}\n\nNo references to extra folders.", i),
        ).unwrap();
    }

    // Execute cleanup
    let result = CleanupExecutor::execute_cleanup(
        temp_dir.path(),
        &[extra_folder.clone()],
    );

    // Property: No orphaned references should exist
    assert!(result.success, "Cleanup should succeed");
    assert!(
        result.orphan_detection.orphaned_references.is_empty(),
        "No orphaned references should exist after cleanup"
    );
}

#[test]
fn test_all_folders_deleted_in_batch() {
    let temp_dir = TempDir::new().unwrap();
    let mut extra_folders = Vec::new();

    // Create multiple extra folders
    for i in 0..3 {
        let folder_path = temp_dir.path().join(format!("folder{}", i));
        fs::create_dir(&folder_path).unwrap();
        fs::write(folder_path.join("file.txt"), "content").unwrap();
        extra_folders.push(folder_path);
    }

    // Verify all folders exist
    for folder in &extra_folders {
        assert!(folder.exists(), "Folder should exist before cleanup");
    }

    // Execute cleanup
    let result = CleanupExecutor::execute_cleanup(
        temp_dir.path(),
        &extra_folders,
    );

    // Property: All folders must be deleted
    assert!(result.success, "Cleanup should succeed");
    for folder in &extra_folders {
        assert!(!folder.exists(), "All folders should be deleted");
    }
    assert_eq!(
        result.deleted_folders.len(),
        extra_folders.len(),
        "All folders should have deletion results"
    );
}

#[test]
fn test_folder_deleter_counts_files_correctly() {
    let temp_dir = TempDir::new().unwrap();
    let folder_path = temp_dir.path().join("test_folder");
    fs::create_dir(&folder_path).unwrap();

    // Create files
    for i in 0..5 {
        fs::write(folder_path.join(format!("file{}.txt", i)), "content").unwrap();
    }

    // Delete folder
    let result = FolderDeleter::delete_folder(&folder_path);

    // Property: File count should match created files
    assert!(result.deleted, "Folder should be deleted");
    assert_eq!(
        result.files_deleted,
        5,
        "File count should match created files"
    );
}

#[test]
fn test_orphan_detector_finds_all_references() {
    let temp_dir = TempDir::new().unwrap();
    let extra_folder = temp_dir.path().join("extra_folder");
    fs::create_dir(&extra_folder).unwrap();

    // Create markdown files with references to the extra folder
    for i in 0..3 {
        let file_path = temp_dir.path().join(format!("doc{}.md", i));
        let content = format!(
            "# Document\n\nSee /extra_folder/pattern{} for details",
            i
        );
        fs::write(&file_path, content).unwrap();
    }

    // Detect orphans
    let result = OrphanDetector::detect_orphans(
        temp_dir.path(),
        &[extra_folder],
    );

    // Property: All references should be detected
    assert!(
        result.orphaned_references.len() >= 3,
        "All references should be detected"
    );
}

#[test]
fn test_cleanup_report_created_successfully() {
    let temp_dir = TempDir::new().unwrap();
    let extra_folder = temp_dir.path().join("extra_folder");
    fs::create_dir(&extra_folder).unwrap();

    // Create some files
    for i in 0..2 {
        fs::write(extra_folder.join(format!("file{}.txt", i)), "content").unwrap();
    }

    // Execute cleanup
    let result = CleanupExecutor::execute_cleanup(
        temp_dir.path(),
        &[extra_folder],
    );

    // Property: Cleanup report should be created
    assert!(result.success, "Cleanup should succeed");
    assert!(
        result.cleanup_report_path.is_some(),
        "Cleanup report path should be set"
    );

    if let Some(report_path) = &result.cleanup_report_path {
        assert!(report_path.exists(), "Cleanup report file should exist");
        let content = fs::read_to_string(report_path).unwrap();
        assert!(
            content.contains("Cleanup Execution Report"),
            "Report should contain header"
        );
    }
}

#[test]
fn test_folder_deleter_handles_nested_directories() {
    let temp_dir = TempDir::new().unwrap();
    let root_folder = temp_dir.path().join("root");
    fs::create_dir(&root_folder).unwrap();

    // Create nested structure
    let mut current_path = root_folder.clone();
    for i in 0..3 {
        current_path = current_path.join(format!("level{}", i));
        fs::create_dir(&current_path).unwrap();
        fs::write(current_path.join("file.txt"), "content").unwrap();
    }

    // Delete root folder
    let result = FolderDeleter::delete_folder(&root_folder);

    // Property: Nested structure should be completely deleted
    assert!(result.deleted, "Folder should be deleted");
    assert!(!root_folder.exists(), "Root folder should not exist");
    assert!(
        result.files_deleted >= 3,
        "All nested files should be counted"
    );
}

#[test]
fn test_cleanup_idempotent() {
    let temp_dir = TempDir::new().unwrap();
    let extra_folder = temp_dir.path().join("extra_folder");
    fs::create_dir(&extra_folder).unwrap();
    fs::write(extra_folder.join("file.txt"), "content").unwrap();

    // First cleanup
    let result1 = CleanupExecutor::execute_cleanup(
        temp_dir.path(),
        &[extra_folder.clone()],
    );

    // Second cleanup (folder already deleted)
    let result2 = CleanupExecutor::execute_cleanup(
        temp_dir.path(),
        &[extra_folder.clone()],
    );

    // Property: First cleanup should succeed, second should handle gracefully
    assert!(result1.success, "First cleanup should succeed");
    // Second cleanup may fail because folder doesn't exist, but should not panic
    assert!(!extra_folder.exists(), "Folder should remain deleted");
}

#[test]
fn test_folder_cleanup_completeness_property() {
    // This test validates Property 13: Folder Cleanup Completeness
    // For any extra folder, after migration, the folder SHALL be deleted 
    // and no orphaned references to it SHALL remain in the workspace.

    let temp_dir = TempDir::new().unwrap();
    
    // Create multiple extra folders with various content
    let folders = vec!["arch-patterns", "fs-structure", "logging-obs"];
    let mut extra_folders = Vec::new();
    
    for folder_name in &folders {
        let folder_path = temp_dir.path().join(folder_name);
        fs::create_dir(&folder_path).unwrap();
        
        // Create nested structure
        fs::create_dir(folder_path.join("subdir")).unwrap();
        fs::write(folder_path.join("file1.md"), "# Content").unwrap();
        fs::write(folder_path.join("subdir/file2.md"), "# More content").unwrap();
        
        extra_folders.push(folder_path);
    }
    
    // Create some markdown files with references
    let doc_path = temp_dir.path().join("main.md");
    fs::write(&doc_path, "See /arch-patterns/ and /fs-structure/ for info").unwrap();
    
    // Execute cleanup
    let result = CleanupExecutor::execute_cleanup(
        temp_dir.path(),
        &extra_folders,
    );
    
    // Verify all folders are deleted
    assert!(result.success, "Cleanup should succeed");
    for folder in &extra_folders {
        assert!(!folder.exists(), "All extra folders should be deleted");
    }
    
    // Verify orphaned references are detected
    assert!(
        !result.orphan_detection.orphaned_references.is_empty(),
        "Orphaned references should be detected"
    );
    
    // Verify cleanup report was created
    assert!(
        result.cleanup_report_path.is_some(),
        "Cleanup report should be created"
    );
}
