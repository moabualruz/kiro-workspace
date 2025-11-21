use std::fs;
use std::path::{Path, PathBuf};
use crate::folder_deleter::{FolderDeleter, FolderDeletionResult};
use crate::orphan_detector::{OrphanDetector, OrphanDetectionResult};

/// Result of cleanup execution
#[derive(Debug, Clone)]
pub struct CleanupExecutionResult {
    pub workspace_root: PathBuf,
    pub deleted_folders: Vec<FolderDeletionResult>,
    pub orphan_detection: OrphanDetectionResult,
    pub cleanup_report_path: Option<PathBuf>,
    pub success: bool,
    pub error: Option<String>,
}

/// Executes the cleanup phase of migration
pub struct CleanupExecutor;

impl CleanupExecutor {
    /// Executes cleanup: deletes extra folders and verifies no orphaned references
    /// 
    /// # Arguments
    /// * `workspace_root` - Root path of the workspace
    /// * `extra_folders` - List of extra folders to delete
    /// 
    /// # Returns
    /// CleanupExecutionResult with cleanup status and report
    pub fn execute_cleanup(
        workspace_root: &Path,
        extra_folders: &[PathBuf],
    ) -> CleanupExecutionResult {
        let mut result = CleanupExecutionResult {
            workspace_root: workspace_root.to_path_buf(),
            deleted_folders: Vec::new(),
            orphan_detection: OrphanDetectionResult {
                orphaned_references: Vec::new(),
                total_files_scanned: 0,
                total_references_found: 0,
            },
            cleanup_report_path: None,
            success: false,
            error: None,
        };

        // Step 1: Delete extra folders
        result.deleted_folders = FolderDeleter::delete_folders(extra_folders);

        // Check if all deletions were successful
        let all_deleted = result.deleted_folders.iter().all(|r| r.deleted);
        if !all_deleted {
            let failed_folders: Vec<String> = result
                .deleted_folders
                .iter()
                .filter(|r| !r.deleted)
                .map(|r| r.folder_path.display().to_string())
                .collect();

            result.error = Some(format!(
                "Failed to delete folders: {}",
                failed_folders.join(", ")
            ));
            return result;
        }

        // Step 2: Detect orphaned references
        result.orphan_detection = OrphanDetector::detect_orphans(workspace_root, extra_folders);

        // Step 3: Create cleanup report
        match Self::create_cleanup_report(workspace_root, &result) {
            Ok(report_path) => {
                result.cleanup_report_path = Some(report_path);
                result.success = true;
            }
            Err(e) => {
                result.error = Some(format!("Failed to create cleanup report: {}", e));
            }
        }

        result
    }

    /// Creates a cleanup report documenting the cleanup execution
    fn create_cleanup_report(
        workspace_root: &Path,
        result: &CleanupExecutionResult,
    ) -> Result<PathBuf, String> {
        let report_path = workspace_root.join("cleanup_report.md");

        let mut report = String::new();
        report.push_str("# Cleanup Execution Report\n\n");

        // Summary
        report.push_str("## Summary\n\n");
        report.push_str(&format!(
            "- Folders deleted: {}\n",
            result.deleted_folders.len()
        ));
        report.push_str(&format!(
            "- Total files deleted: {}\n",
            result
                .deleted_folders
                .iter()
                .map(|r| r.files_deleted)
                .sum::<usize>()
        ));
        report.push_str(&format!(
            "- Orphaned references found: {}\n",
            result.orphan_detection.orphaned_references.len()
        ));
        report.push_str(&format!(
            "- Cleanup successful: {}\n\n",
            result.success
        ));

        // Deleted Folders
        report.push_str("## Deleted Folders\n\n");
        for deletion in &result.deleted_folders {
            report.push_str(&format!("### {}\n\n", deletion.folder_path.display()));
            report.push_str(&format!("- Status: {}\n", if deletion.deleted { "Deleted" } else { "Failed" }));
            report.push_str(&format!("- Files deleted: {}\n", deletion.files_deleted));
            if let Some(error) = &deletion.error {
                report.push_str(&format!("- Error: {}\n", error));
            }
            report.push_str("\n");
        }

        // Orphaned References
        report.push_str("## Orphaned References\n\n");
        if result.orphan_detection.orphaned_references.is_empty() {
            report.push_str("No orphaned references found.\n\n");
        } else {
            report.push_str(&format!(
                "Found {} orphaned references:\n\n",
                result.orphan_detection.orphaned_references.len()
            ));

            for orphan in &result.orphan_detection.orphaned_references {
                report.push_str(&format!(
                    "- File: {}\n",
                    orphan.file_path.display()
                ));
                report.push_str(&format!("  Line: {}\n", orphan.line_number));
                report.push_str(&format!("  Target: {}\n", orphan.target_folder));
                report.push_str(&format!("  Reference: {}\n\n", orphan.reference));
            }
        }

        // Recommendations
        report.push_str("## Recommendations\n\n");
        if result.orphan_detection.orphaned_references.is_empty() {
            report.push_str("✓ All cleanup completed successfully with no orphaned references.\n");
        } else {
            report.push_str("⚠ Manual review required:\n");
            report.push_str("- Review and fix orphaned references listed above\n");
            report.push_str("- Update links to point to new canonical locations\n");
            report.push_str("- Re-run cleanup verification after fixes\n");
        }

        fs::write(&report_path, report)
            .map_err(|e| e.to_string())?;

        Ok(report_path)
    }

    /// Verifies that no orphaned references remain after cleanup
    /// 
    /// # Arguments
    /// * `workspace_root` - Root path of the workspace
    /// * `extra_folders` - List of deleted folders
    /// 
    /// # Returns
    /// true if no orphaned references found, false otherwise
    pub fn verify_no_orphans(
        workspace_root: &Path,
        extra_folders: &[PathBuf],
    ) -> bool {
        let result = OrphanDetector::detect_orphans(workspace_root, extra_folders);
        result.orphaned_references.is_empty()
    }

    /// Gets the cleanup report as a string
    /// 
    /// # Arguments
    /// * `report_path` - Path to the cleanup report
    /// 
    /// # Returns
    /// Result with report content or error
    pub fn read_cleanup_report(report_path: &Path) -> Result<String, String> {
        fs::read_to_string(report_path)
            .map_err(|e| format!("Failed to read cleanup report: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_execute_cleanup_success() {
        let temp_dir = TempDir::new().unwrap();
        let extra_folder = temp_dir.path().join("extra");
        fs::create_dir(&extra_folder).unwrap();
        fs::write(extra_folder.join("file.txt"), "content").unwrap();

        let result = CleanupExecutor::execute_cleanup(
            temp_dir.path(),
            &[extra_folder.clone()],
        );

        assert!(result.success);
        assert!(!extra_folder.exists());
        assert_eq!(result.deleted_folders.len(), 1);
        assert!(result.deleted_folders[0].deleted);
    }

    #[test]
    fn test_execute_cleanup_with_orphans() {
        let temp_dir = TempDir::new().unwrap();
        let extra_folder = temp_dir.path().join("extra");
        fs::create_dir(&extra_folder).unwrap();

        let file_path = temp_dir.path().join("test.md");
        fs::write(&file_path, "Reference to /extra/ folder").unwrap();

        let result = CleanupExecutor::execute_cleanup(
            temp_dir.path(),
            &[extra_folder.clone()],
        );

        assert!(result.success);
        assert!(!result.orphan_detection.orphaned_references.is_empty());
    }

    #[test]
    fn test_verify_no_orphans() {
        let temp_dir = TempDir::new().unwrap();
        let extra_folder = temp_dir.path().join("extra");
        fs::create_dir(&extra_folder).unwrap();

        let file_path = temp_dir.path().join("test.md");
        fs::write(&file_path, "No references here").unwrap();

        let has_no_orphans = CleanupExecutor::verify_no_orphans(
            temp_dir.path(),
            &[extra_folder],
        );

        assert!(has_no_orphans);
    }

    #[test]
    fn test_create_cleanup_report() {
        let temp_dir = TempDir::new().unwrap();
        let result = CleanupExecutionResult {
            workspace_root: temp_dir.path().to_path_buf(),
            deleted_folders: vec![FolderDeletionResult {
                folder_path: PathBuf::from("extra"),
                deleted: true,
                error: None,
                files_deleted: 5,
            }],
            orphan_detection: OrphanDetectionResult {
                orphaned_references: Vec::new(),
                total_files_scanned: 10,
                total_references_found: 0,
            },
            cleanup_report_path: None,
            success: true,
            error: None,
        };

        let report_path = CleanupExecutor::create_cleanup_report(
            temp_dir.path(),
            &result,
        ).unwrap();

        assert!(report_path.exists());
        let content = fs::read_to_string(&report_path).unwrap();
        assert!(content.contains("Cleanup Execution Report"));
        assert!(content.contains("Deleted Folders"));
    }
}
