use std::fs;
use std::path::{Path, PathBuf};
use std::collections::HashSet;

/// Represents an orphaned reference
#[derive(Debug, Clone)]
pub struct OrphanedReference {
    pub file_path: PathBuf,
    pub line_number: usize,
    pub reference: String,
    pub target_folder: String,
}

/// Result of orphan detection
#[derive(Debug, Clone)]
pub struct OrphanDetectionResult {
    pub orphaned_references: Vec<OrphanedReference>,
    pub total_files_scanned: usize,
    pub total_references_found: usize,
}

/// Detects orphaned references to deleted folders
pub struct OrphanDetector;

impl OrphanDetector {
    /// Scans workspace for references to deleted folders
    /// 
    /// # Arguments
    /// * `workspace_root` - Root path of the workspace
    /// * `deleted_folders` - List of deleted folder paths
    /// 
    /// # Returns
    /// OrphanDetectionResult with all orphaned references found
    pub fn detect_orphans(
        workspace_root: &Path,
        deleted_folders: &[PathBuf],
    ) -> OrphanDetectionResult {
        let mut result = OrphanDetectionResult {
            orphaned_references: Vec::new(),
            total_files_scanned: 0,
            total_references_found: 0,
        };

        // Convert deleted folders to folder names for pattern matching
        let deleted_folder_names: HashSet<String> = deleted_folders
            .iter()
            .filter_map(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_string())
            })
            .collect();

        // Scan all markdown files in workspace
        Self::scan_directory(
            workspace_root,
            &deleted_folder_names,
            &mut result,
        );

        result
    }

    /// Recursively scans directories for orphaned references
    fn scan_directory(
        dir_path: &Path,
        deleted_folder_names: &HashSet<String>,
        result: &mut OrphanDetectionResult,
    ) {
        if let Ok(entries) = fs::read_dir(dir_path) {
            for entry in entries {
                if let Ok(entry) = entry {
                    let path = entry.path();

                    // Skip hidden directories and common non-content directories
                    if let Some(name) = path.file_name() {
                        if let Some(name_str) = name.to_str() {
                            if name_str.starts_with('.') || name_str == "node_modules" || name_str == "target" {
                                continue;
                            }
                        }
                    }

                    if path.is_dir() {
                        Self::scan_directory(&path, deleted_folder_names, result);
                    } else if path.extension().and_then(|s| s.to_str()) == Some("md") {
                        Self::scan_file(&path, deleted_folder_names, result);
                    }
                }
            }
        }
    }

    /// Scans a single markdown file for orphaned references
    fn scan_file(
        file_path: &Path,
        deleted_folder_names: &HashSet<String>,
        result: &mut OrphanDetectionResult,
    ) {
        result.total_files_scanned += 1;

        if let Ok(content) = fs::read_to_string(file_path) {
            for (line_number, line) in content.lines().enumerate() {
                for deleted_folder in deleted_folder_names {
                    // Check for various reference patterns
                    let patterns = vec![
                        format!("/{}/", deleted_folder),
                        format!("({})", deleted_folder),
                        format!("[{}]", deleted_folder),
                        format!("{}:", deleted_folder),
                        format!("{}\\", deleted_folder),
                    ];

                    for pattern in patterns {
                        if line.contains(&pattern) {
                            result.total_references_found += 1;
                            result.orphaned_references.push(OrphanedReference {
                                file_path: file_path.to_path_buf(),
                                line_number: line_number + 1,
                                reference: line.trim().to_string(),
                                target_folder: deleted_folder.clone(),
                            });
                        }
                    }
                }
            }
        }
    }

    /// Identifies orphaned references in a specific file
    /// 
    /// # Arguments
    /// * `file_path` - Path to the file to scan
    /// * `deleted_folders` - List of deleted folder paths
    /// 
    /// # Returns
    /// Vector of OrphanedReference found in the file
    pub fn find_orphans_in_file(
        file_path: &Path,
        deleted_folders: &[PathBuf],
    ) -> Vec<OrphanedReference> {
        let mut orphans = Vec::new();

        let deleted_folder_names: HashSet<String> = deleted_folders
            .iter()
            .filter_map(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_string())
            })
            .collect();

        if let Ok(content) = fs::read_to_string(file_path) {
            for (line_number, line) in content.lines().enumerate() {
                for deleted_folder in &deleted_folder_names {
                    let patterns = vec![
                        format!("/{}/", deleted_folder),
                        format!("({})", deleted_folder),
                        format!("[{}]", deleted_folder),
                        format!("{}:", deleted_folder),
                        format!("{}\\", deleted_folder),
                    ];

                    for pattern in patterns {
                        if line.contains(&pattern) {
                            orphans.push(OrphanedReference {
                                file_path: file_path.to_path_buf(),
                                line_number: line_number + 1,
                                reference: line.trim().to_string(),
                                target_folder: deleted_folder.clone(),
                            });
                        }
                    }
                }
            }
        }

        orphans
    }

    /// Reports orphaned references
    /// 
    /// # Arguments
    /// * `result` - OrphanDetectionResult to report
    /// 
    /// # Returns
    /// Formatted report string
    pub fn generate_report(result: &OrphanDetectionResult) -> String {
        let mut report = String::new();

        report.push_str("=== Orphan Detection Report ===\n\n");
        report.push_str(&format!(
            "Total files scanned: {}\n",
            result.total_files_scanned
        ));
        report.push_str(&format!(
            "Total references found: {}\n",
            result.total_references_found
        ));
        report.push_str(&format!(
            "Orphaned references: {}\n\n",
            result.orphaned_references.len()
        ));

        if result.orphaned_references.is_empty() {
            report.push_str("No orphaned references found.\n");
        } else {
            report.push_str("Orphaned References:\n");
            report.push_str("-------------------\n\n");

            for orphan in &result.orphaned_references {
                report.push_str(&format!(
                    "File: {}\n",
                    orphan.file_path.display()
                ));
                report.push_str(&format!("Line: {}\n", orphan.line_number));
                report.push_str(&format!("Target Folder: {}\n", orphan.target_folder));
                report.push_str(&format!("Reference: {}\n\n", orphan.reference));
            }
        }

        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_detect_orphans_no_references() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");
        fs::write(&file_path, "# Test\nNo references here").unwrap();

        let deleted_folders = vec![PathBuf::from("deleted-folder")];
        let result = OrphanDetector::detect_orphans(temp_dir.path(), &deleted_folders);

        assert_eq!(result.orphaned_references.len(), 0);
        assert_eq!(result.total_files_scanned, 1);
    }

    #[test]
    fn test_detect_orphans_with_references() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");
        fs::write(
            &file_path,
            "# Test\nSee /deleted-folder/ for more info",
        )
        .unwrap();

        let deleted_folders = vec![PathBuf::from("deleted-folder")];
        let result = OrphanDetector::detect_orphans(temp_dir.path(), &deleted_folders);

        assert_eq!(result.orphaned_references.len(), 1);
        assert_eq!(result.orphaned_references[0].target_folder, "deleted-folder");
    }

    #[test]
    fn test_find_orphans_in_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");
        fs::write(
            &file_path,
            "# Test\nReference to /old-folder/ and (legacy-folder)",
        )
        .unwrap();

        let deleted_folders = vec![
            PathBuf::from("old-folder"),
            PathBuf::from("legacy-folder"),
        ];
        let orphans = OrphanDetector::find_orphans_in_file(&file_path, &deleted_folders);

        assert_eq!(orphans.len(), 2);
    }

    #[test]
    fn test_generate_report() {
        let result = OrphanDetectionResult {
            orphaned_references: vec![OrphanedReference {
                file_path: PathBuf::from("test.md"),
                line_number: 5,
                reference: "See /deleted-folder/ for info".to_string(),
                target_folder: "deleted-folder".to_string(),
            }],
            total_files_scanned: 10,
            total_references_found: 1,
        };

        let report = OrphanDetector::generate_report(&result);

        assert!(report.contains("Total files scanned: 10"));
        assert!(report.contains("Orphaned references: 1"));
        assert!(report.contains("deleted-folder"));
    }

    #[test]
    fn test_generate_report_no_orphans() {
        let result = OrphanDetectionResult {
            orphaned_references: Vec::new(),
            total_files_scanned: 5,
            total_references_found: 0,
        };

        let report = OrphanDetector::generate_report(&result);

        assert!(report.contains("No orphaned references found"));
    }
}
