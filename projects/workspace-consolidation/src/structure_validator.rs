// Structure Validator
// Verifies canonical folder organization and identifies structural issues

use std::path::Path;
use std::fs;

#[derive(Debug, Clone)]
pub struct StructuralIssue {
    pub issue_type: IssueType,
    pub location: String,
    pub description: String,
    pub severity: Severity,
}

#[derive(Debug, Clone, PartialEq)]
pub enum IssueType {
    FileInExtraFolder,
    MissingCanonicalFolder,
    IncorrectFileLocation,
    OrphanedFile,
    InvalidFolderStructure,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Severity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone)]
pub struct StructureValidationResult {
    pub is_valid: bool,
    pub total_files_checked: usize,
    pub total_folders_checked: usize,
    pub issues: Vec<StructuralIssue>,
    pub canonical_folders_found: Vec<String>,
    pub extra_folders_found: Vec<String>,
}

pub struct StructureValidator {
    canonical_folders: Vec<String>,
    extra_folders: Vec<String>,
}

impl StructureValidator {
    pub fn new() -> Self {
        Self {
            canonical_folders: vec![
                "best-practices".to_string(),
                "boilerplates".to_string(),
                "checklists".to_string(),
                "knowledge-base".to_string(),
                "operations".to_string(),
                "projects".to_string(),
                "shared".to_string(),
                "style-guides".to_string(),
                "templates".to_string(),
                ".kiro".to_string(),
            ],
            extra_folders: vec![
                "architecture-patterns".to_string(),
                "filesystem-structure".to_string(),
                "logging-and-observability".to_string(),
                "testing".to_string(),
            ],
        }
    }

    /// Validates the canonical folder organization
    pub fn validate(&self, workspace_root: &Path) -> StructureValidationResult {
        let mut issues = Vec::new();
        let mut canonical_folders_found = Vec::new();
        let mut extra_folders_found = Vec::new();
        let mut total_files_checked = 0;
        let mut total_folders_checked = 0;

        // Check for canonical folders
        for canonical_folder in &self.canonical_folders {
            let folder_path = workspace_root.join(canonical_folder);
            if folder_path.exists() && folder_path.is_dir() {
                canonical_folders_found.push(canonical_folder.clone());
                total_folders_checked += 1;
            }
        }

        // Check for extra folders (should not exist)
        for extra_folder in &self.extra_folders {
            let folder_path = workspace_root.join(extra_folder);
            if folder_path.exists() && folder_path.is_dir() {
                extra_folders_found.push(extra_folder.clone());
                issues.push(StructuralIssue {
                    issue_type: IssueType::FileInExtraFolder,
                    location: extra_folder.clone(),
                    description: format!("Extra folder '{}' still exists and should be deleted", extra_folder),
                    severity: Severity::High,
                });
                total_folders_checked += 1;
            }
        }

        // Scan all files in canonical folders
        for canonical_folder in &canonical_folders_found {
            let folder_path = workspace_root.join(canonical_folder);
            if let Ok(entries) = fs::read_dir(&folder_path) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() {
                        total_files_checked += 1;
                        // Verify file is in correct location
                        if let Some(file_name) = path.file_name() {
                            if let Some(file_str) = file_name.to_str() {
                                if !file_str.ends_with(".md") && !file_str.ends_with(".json") {
                                    issues.push(StructuralIssue {
                                        issue_type: IssueType::InvalidFolderStructure,
                                        location: path.to_string_lossy().to_string(),
                                        description: format!("Unexpected file type in canonical folder: {}", file_str),
                                        severity: Severity::Low,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        // Check for files in root that shouldn't be there
        if let Ok(entries) = fs::read_dir(workspace_root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(file_name) = path.file_name() {
                        if let Some(file_str) = file_name.to_str() {
                            // Allow certain root-level files
                            let allowed_root_files = vec![
                                "README.md",
                                "CHANGELOG.md",
                                "CONTRIBUTING.md",
                                "LICENSE",
                                ".gitignore",
                                "Cargo.toml",
                                "Cargo.lock",
                            ];
                            if !allowed_root_files.contains(&file_str) && file_str.ends_with(".md") {
                                issues.push(StructuralIssue {
                                    issue_type: IssueType::OrphanedFile,
                                    location: path.to_string_lossy().to_string(),
                                    description: format!("Orphaned file in root directory: {}", file_str),
                                    severity: Severity::Medium,
                                });
                                total_files_checked += 1;
                            }
                        }
                    }
                }
            }
        }

        let is_valid = issues.iter().all(|issue| issue.severity != Severity::High);

        StructureValidationResult {
            is_valid,
            total_files_checked,
            total_folders_checked,
            issues,
            canonical_folders_found,
            extra_folders_found,
        }
    }

    /// Validates that a specific file is in the correct canonical location
    pub fn validate_file_location(&self, file_path: &Path, expected_folder: &str) -> Result<(), StructuralIssue> {
        if let Some(parent) = file_path.parent() {
            if let Some(parent_name) = parent.file_name() {
                if let Some(parent_str) = parent_name.to_str() {
                    if parent_str != expected_folder {
                        return Err(StructuralIssue {
                            issue_type: IssueType::IncorrectFileLocation,
                            location: file_path.to_string_lossy().to_string(),
                            description: format!(
                                "File is in '{}' but should be in '{}'",
                                parent_str, expected_folder
                            ),
                            severity: Severity::High,
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// Checks if a folder is a canonical folder
    pub fn is_canonical_folder(&self, folder_name: &str) -> bool {
        self.canonical_folders.contains(&folder_name.to_string())
    }

    /// Checks if a folder is an extra folder
    pub fn is_extra_folder(&self, folder_name: &str) -> bool {
        self.extra_folders.contains(&folder_name.to_string())
    }
}

impl Default for StructureValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_structure_validator_detects_extra_folders() {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create canonical folders
        fs::create_dir(root.join("best-practices")).unwrap();
        fs::create_dir(root.join("templates")).unwrap();

        // Create extra folder
        fs::create_dir(root.join("architecture-patterns")).unwrap();

        let validator = StructureValidator::new();
        let result = validator.validate(root);

        assert!(!result.is_valid);
        assert!(result.extra_folders_found.contains(&"architecture-patterns".to_string()));
        assert!(result.issues.iter().any(|i| i.issue_type == IssueType::FileInExtraFolder));
    }

    #[test]
    fn test_structure_validator_finds_canonical_folders() {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create canonical folders
        fs::create_dir(root.join("best-practices")).unwrap();
        fs::create_dir(root.join("templates")).unwrap();
        fs::create_dir(root.join("knowledge-base")).unwrap();

        let validator = StructureValidator::new();
        let result = validator.validate(root);

        assert_eq!(result.canonical_folders_found.len(), 3);
        assert!(result.canonical_folders_found.contains(&"best-practices".to_string()));
        assert!(result.canonical_folders_found.contains(&"templates".to_string()));
        assert!(result.canonical_folders_found.contains(&"knowledge-base".to_string()));
    }

    #[test]
    fn test_is_canonical_folder() {
        let validator = StructureValidator::new();
        assert!(validator.is_canonical_folder("best-practices"));
        assert!(validator.is_canonical_folder("templates"));
        assert!(!validator.is_canonical_folder("architecture-patterns"));
    }

    #[test]
    fn test_is_extra_folder() {
        let validator = StructureValidator::new();
        assert!(validator.is_extra_folder("architecture-patterns"));
        assert!(validator.is_extra_folder("testing"));
        assert!(!validator.is_extra_folder("best-practices"));
    }

    #[test]
    fn test_validate_file_location() {
        let validator = StructureValidator::new();
        let correct_path = Path::new("/workspace/best-practices/file.md");
        let incorrect_path = Path::new("/workspace/templates/file.md");

        assert!(validator.validate_file_location(correct_path, "best-practices").is_ok());
        assert!(validator.validate_file_location(incorrect_path, "best-practices").is_err());
    }
}
