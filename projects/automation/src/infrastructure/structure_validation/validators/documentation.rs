//! Documentation verification validator
//!
//! This module validates that required documentation files are present and not empty.

use crate::infrastructure::structure_validation::config::StructureValidationConfig;
use crate::infrastructure::structure_validation::error::StructureValidationResult;
use crate::infrastructure::structure_validation::report::{
    ValidationResult, ValidationStatus, Violation, ViolationSeverity,
};
use std::path::Path;
use std::time::Instant;

/// Documentation verification validator
///
/// Validates that required documentation files are present and not empty.
pub struct DocumentationValidator {
    config: StructureValidationConfig,
}

impl DocumentationValidator {
    /// Create a new documentation validator
    pub fn new(config: StructureValidationConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl super::Validator for DocumentationValidator {
    async fn validate(&self, project_path: &Path) -> StructureValidationResult<ValidationResult> {
        let start = Instant::now();
        let mut result = ValidationResult::new("documentation");
        let mut violations = Vec::new();

        // Check if project root exists
        if !project_path.exists() {
            return Err(crate::infrastructure::structure_validation::error::StructureValidationError::file_system_with_suggestion(
                project_path,
                "Project root does not exist",
                "Ensure the project path is correct",
            ));
        }

        // Check each required documentation file
        for file in &self.config.documentation.required_files {
            let file_path = project_path.join(file);

            // `Path::exists` turns permission errors into `false`, hiding the
            // distinction between missing files and inaccessible directories.
            match std::fs::metadata(&file_path) {
                Ok(metadata) => {
                    if metadata.len() == 0 {
                        violations.push(
                            Violation::new(
                                "empty_documentation",
                                ViolationSeverity::Error,
                                format!("Documentation file '{}' is empty", file),
                            )
                            .with_location(file_path.display().to_string())
                            .with_suggestion(format!("Add content to {}", file)),
                        );
                    }
                },
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    violations.push(
                        Violation::new(
                            "missing_documentation",
                            ViolationSeverity::Error,
                            format!("Required documentation file '{}' not found", file),
                        )
                        .with_location(file_path.display().to_string())
                        .with_suggestion(format!("Create file: touch {}", file)),
                    );
                },
                Err(e) => {
                    let (error_type, suggestion) = match e.kind() {
                        std::io::ErrorKind::PermissionDenied => (
                            "permission_denied",
                            format!("Check file permissions: chmod +r {}", file_path.display()),
                        ),
                        _ => (
                            "documentation_read_error",
                            format!("Verify file exists and is readable: {}", file),
                        ),
                    };

                    violations.push(
                        Violation::new(
                            error_type,
                            ViolationSeverity::Error,
                            format!("Failed to read documentation file '{}': {}", file, e),
                        )
                        .with_location(file_path.display().to_string())
                        .with_suggestion(suggestion),
                    );
                },
            }
        }

        let duration = start.elapsed();
        result.set_duration(duration);

        if !violations.is_empty() {
            result.status = ValidationStatus::Fail;
            for violation in violations {
                result.add_violation(violation);
            }
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::structure_validation::config::Language;
    use crate::infrastructure::structure_validation::validators::Validator;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_documentation_validator_with_all_files_present() {
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create required documentation files
        std::fs::write(project_root.join("README.md"), "# Project").unwrap();
        std::fs::write(project_root.join("CONTRIBUTING.md"), "# Contributing").unwrap();
        std::fs::write(project_root.join("CHANGELOG.md"), "# Changelog").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = DocumentationValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();
        assert!(result.passed());
        assert_eq!(result.violations.len(), 0);
    }

    #[tokio::test]
    async fn test_documentation_validator_with_missing_file() {
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create only README.md, missing CONTRIBUTING.md
        std::fs::write(project_root.join("README.md"), "# Project").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = DocumentationValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();
        assert!(!result.passed());
        assert!(result.violations.len() > 0);
    }

    #[tokio::test]
    async fn test_documentation_validator_with_empty_file() {
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create empty README.md
        std::fs::write(project_root.join("README.md"), "").unwrap();
        std::fs::write(project_root.join("CONTRIBUTING.md"), "# Contributing").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = DocumentationValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();
        assert!(!result.passed());
        assert!(result.violations.len() > 0);
    }

    // Property-based test: Documentation Completeness Verification
    // **Feature: f24-structure-validation, Property 5: Documentation Completeness Verification**
    // **Validates: Requirements F24-3.1, F24-3.2**
    #[tokio::test]
    async fn property_documentation_completeness_verification() {
        // Property: For any project with missing required documentation files,
        // when documentation verification runs, the system SHALL report all missing files
        // with their expected locations.

        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // All files present
        std::fs::write(project_root.join("README.md"), "# Project").unwrap();
        std::fs::write(project_root.join("CONTRIBUTING.md"), "# Contributing").unwrap();
        std::fs::write(project_root.join("CHANGELOG.md"), "# Changelog").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = DocumentationValidator::new(config.clone());
        let result = validator.validate(project_root).await.unwrap();

        assert!(result.passed());
        assert_eq!(result.violations.len(), 0);

        // Missing files
        let temp_dir2 = TempDir::new().unwrap();
        let project_root2 = temp_dir2.path();
        // Don't create any files

        let validator2 = DocumentationValidator::new(config);
        let result2 = validator2.validate(project_root2).await.unwrap();

        assert!(!result2.passed());
        assert!(result2.violations.len() >= 3);
    }

    #[tokio::test]
    async fn test_documentation_validator_handles_permission_denied() {
        // Test that permission denied errors are properly handled with suggestions
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create a file and then remove directory traversal permissions
        let readme_path = project_root.join("README.md");
        std::fs::write(&readme_path, "# Project").unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let original_mode = std::fs::metadata(project_root)
                .unwrap()
                .permissions()
                .mode();
            std::fs::set_permissions(project_root, std::fs::Permissions::from_mode(0o000)).unwrap();

            let config = StructureValidationConfig::new(Language::Rust);
            let validator = DocumentationValidator::new(config);

            let result = validator.validate(project_root).await.unwrap();

            std::fs::set_permissions(project_root, std::fs::Permissions::from_mode(original_mode))
                .unwrap();
            assert!(!result.passed());

            // Check that we have violations related to permission denied
            let has_permission_error = result
                .violations
                .iter()
                .any(|v| v.violation_type == "permission_denied");
            assert!(has_permission_error);

            // Restore permissions for cleanup
            let perms = std::fs::Permissions::from_mode(0o644);
            std::fs::set_permissions(&readme_path, perms).unwrap();
        }
    }
}
