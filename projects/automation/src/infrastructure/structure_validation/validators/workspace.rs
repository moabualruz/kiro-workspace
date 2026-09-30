//! Workspace structure validator
//!
//! This module validates that required directories exist and follow expected layout patterns.

use crate::infrastructure::structure_validation::config::StructureValidationConfig;
use crate::infrastructure::structure_validation::error::StructureValidationResult;
use crate::infrastructure::structure_validation::report::{
    ValidationResult, ValidationStatus, Violation, ViolationSeverity,
};
use std::path::Path;
use std::time::Instant;

/// Workspace structure validator
///
/// Validates that required directories exist and follow expected layout patterns.
pub struct WorkspaceValidator {
    config: StructureValidationConfig,
}

impl WorkspaceValidator {
    /// Create a new workspace validator
    pub fn new(config: StructureValidationConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl super::Validator for WorkspaceValidator {
    async fn validate(&self, project_path: &Path) -> StructureValidationResult<ValidationResult> {
        let start = Instant::now();
        let mut result = ValidationResult::new("workspace");
        let mut violations = Vec::new();

        // Check if project root exists
        if !project_path.exists() {
            return Err(crate::infrastructure::structure_validation::error::StructureValidationError::file_system_with_suggestion(
                project_path,
                "Project root does not exist",
                "Ensure the project path is correct",
            ));
        }

        // Check each required directory
        for dir in &self.config.workspace.required_directories {
            let dir_path = project_path.join(dir);
            if !dir_path.exists() {
                violations.push(
                    Violation::new(
                        "missing_directory",
                        ViolationSeverity::Error,
                        format!("Required directory '{}' not found", dir),
                    )
                    .with_location(dir_path.display().to_string())
                    .with_suggestion(format!("Create directory: mkdir -p {}", dir)),
                );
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
    async fn test_workspace_validator_with_valid_structure() {
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create all required directories for Rust
        std::fs::create_dir(project_root.join("src")).unwrap();
        std::fs::create_dir(project_root.join("tests")).unwrap();
        std::fs::create_dir(project_root.join("benches")).unwrap();
        std::fs::create_dir(project_root.join("docs")).unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = WorkspaceValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();
        assert!(result.passed());
        assert_eq!(result.violations.len(), 0);
    }

    #[tokio::test]
    async fn test_workspace_validator_with_missing_directory() {
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create only src directory, missing tests
        std::fs::create_dir(project_root.join("src")).unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = WorkspaceValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();
        assert!(!result.passed());
        assert!(!result.violations.is_empty());
    }

    #[tokio::test]
    async fn test_workspace_validator_with_nonexistent_root() {
        let project_root = Path::new("/nonexistent/path");
        let config = StructureValidationConfig::new(Language::Rust);
        let validator = WorkspaceValidator::new(config);

        let result = validator.validate(project_root).await;
        assert!(result.is_err());
    }

    // Property-based test: Structure Validation Completeness
    // **Feature: f24-structure-validation, Property 1: Structure Validation Completeness**
    // **Validates: Requirements F24-1.1, F24-1.3**
    #[tokio::test]
    async fn property_structure_validation_completeness() {
        // Property: For any project with a valid configuration, when structure validation runs,
        // the system SHALL check all required directories specified in the configuration
        // and report the status of each.

        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Test with all directories present
        for dir in &["src", "tests", "benches", "docs"] {
            std::fs::create_dir(project_root.join(dir)).unwrap();
        }

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = WorkspaceValidator::new(config.clone());
        let result = validator.validate(project_root).await.unwrap();

        // All directories present should pass
        assert!(result.passed());
        assert_eq!(result.violations.len(), 0);

        // Test with missing directories
        let temp_dir2 = TempDir::new().unwrap();
        let project_root2 = temp_dir2.path();
        std::fs::create_dir(project_root2.join("src")).unwrap();
        // Missing tests, benches, and docs

        let validator2 = WorkspaceValidator::new(config);
        let result2 = validator2.validate(project_root2).await.unwrap();

        // Missing directories should fail
        assert!(!result2.passed());
        // Should report violations for missing directories
        assert!(result2.violations.len() >= 3);
    }
}
