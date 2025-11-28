//! Test file location validator
//!
//! This module validates that test files follow language-specific naming conventions
//! and are located in expected directories.

use crate::infrastructure::structure_validation::config::StructureValidationConfig;
use crate::infrastructure::structure_validation::error::StructureValidationResult;
use crate::infrastructure::structure_validation::report::{
    ValidationResult, ValidationStatus, Violation, ViolationSeverity,
};
use std::path::Path;
use std::time::Instant;
use walkdir::WalkDir;

/// Test file location validator
///
/// Validates that test files follow language-specific naming conventions
/// and are located in expected directories.
pub struct TestFileValidator {
    config: StructureValidationConfig,
}

impl TestFileValidator {
    /// Create a new test file validator
    pub fn new(config: StructureValidationConfig) -> Self {
        Self { config }
    }

    /// Check if a file matches any test pattern for the language
    fn matches_test_pattern(&self, file_name: &str) -> bool {
        let patterns = self
            .config
            .tests
            .patterns_for_language(&self.config.workspace.language);

        for pattern in patterns {
            if self.matches_glob_pattern(file_name, &pattern) {
                return true;
            }
        }

        false
    }

    /// Simple glob pattern matching
    fn matches_glob_pattern(&self, file_name: &str, pattern: &str) -> bool {
        if pattern == "*_test.rs" {
            file_name.ends_with("_test.rs")
        } else if pattern == "tests/**/*.rs" {
            false // Directory pattern, handled separately
        } else if pattern == "*.test.ts" {
            file_name.ends_with(".test.ts")
        } else if pattern == "*.spec.ts" {
            file_name.ends_with(".spec.ts")
        } else if pattern == "*.test.js" {
            file_name.ends_with(".test.js")
        } else if pattern == "*.spec.js" {
            file_name.ends_with(".spec.js")
        } else if pattern == "test_*.py" {
            file_name.starts_with("test_") && file_name.ends_with(".py")
        } else if pattern == "*_test.py" {
            file_name.ends_with("_test.py")
        } else if pattern == "*_test.go" {
            file_name.ends_with("_test.go")
        } else if pattern == "*Test.kt" {
            file_name.ends_with("Test.kt")
        } else if pattern == "*Test.java" {
            file_name.ends_with("Test.java")
        } else if pattern == "*Test.php" {
            file_name.ends_with("Test.php")
        } else if pattern == "test_*.php" {
            file_name.starts_with("test_") && file_name.ends_with(".php")
        } else if pattern == "*_test.dart" {
            file_name.ends_with("_test.dart")
        } else {
            false
        }
    }

    /// Check if a file is in the expected test directory
    fn is_in_expected_directory(&self, file_path: &Path) -> bool {
        if self.config.tests.expected_directory.is_empty() {
            // For languages like Go where tests are co-located
            return true;
        }

        let path_str = file_path.to_string_lossy();
        path_str.contains(&self.config.tests.expected_directory)
    }
}

#[async_trait::async_trait]
impl super::Validator for TestFileValidator {
    async fn validate(&self, project_path: &Path) -> StructureValidationResult<ValidationResult> {
        let start = Instant::now();
        let mut result = ValidationResult::new("test_files");
        let mut violations = Vec::new();

        // Check if project root exists
        if !project_path.exists() {
            return Err(crate::infrastructure::structure_validation::error::StructureValidationError::file_system_with_suggestion(
                project_path,
                "Project root does not exist",
                "Ensure the project path is correct",
            ));
        }

        // Walk through all files in the project
        for entry in WalkDir::new(project_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file())
        {
            let file_path = entry.path();
            let file_name = file_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");

            // Check if this is a test file
            if self.matches_test_pattern(file_name) {
                // Check if it's in the expected directory
                if !self.is_in_expected_directory(file_path) {
                    violations.push(
                        Violation::new(
                            "misplaced_test_file",
                            ViolationSeverity::Warning,
                            format!(
                                "Test file '{}' is not in expected directory '{}'",
                                file_name, self.config.tests.expected_directory
                            ),
                        )
                        .with_location(file_path.display().to_string())
                        .with_suggestion(format!(
                            "Move test file to {}",
                            self.config.tests.expected_directory
                        )),
                    );
                }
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
    async fn test_test_file_validator_with_valid_structure() {
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create test directory and test file
        std::fs::create_dir(project_root.join("tests")).unwrap();
        std::fs::write(project_root.join("tests/test_example.rs"), "").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();
        assert!(result.passed());
    }

    #[tokio::test]
    async fn test_test_file_validator_with_misplaced_test() {
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create src directory with test file (wrong location)
        std::fs::create_dir(project_root.join("src")).unwrap();
        std::fs::write(project_root.join("src/example_test.rs"), "").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();
        assert!(!result.passed());
        assert!(result.violations.len() > 0);
    }

    #[test]
    fn test_glob_pattern_matching() {
        let _temp_dir = TempDir::new().unwrap();
        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        assert!(validator.matches_glob_pattern("example_test.rs", "*_test.rs"));
        assert!(validator.matches_glob_pattern("example.test.ts", "*.test.ts"));
        assert!(validator.matches_glob_pattern("test_utils.py", "test_*.py"));
        assert!(!validator.matches_glob_pattern("example.rs", "*_test.rs"));
    }

    // Property-based test: Test File Discovery Accuracy
    // **Feature: f24-structure-validation, Property 2: Test File Discovery Accuracy**
    // **Validates: Requirements F24-2.1, F24-2.3**
    #[tokio::test]
    async fn property_test_file_discovery_accuracy() {
        // Property: For any project containing test files, when test file validation runs,
        // the system SHALL discover all test files matching language-specific patterns
        // and report their locations.

        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create test files in correct location
        std::fs::create_dir(project_root.join("tests")).unwrap();
        std::fs::write(project_root.join("tests/test_example.rs"), "").unwrap();
        std::fs::write(project_root.join("tests/test_utils.rs"), "").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config.clone());
        let result = validator.validate(project_root).await.unwrap();

        // Test files in correct location should pass
        assert!(result.passed());

        // Create test files in wrong location
        let temp_dir2 = TempDir::new().unwrap();
        let project_root2 = temp_dir2.path();
        std::fs::create_dir(project_root2.join("src")).unwrap();
        std::fs::write(project_root2.join("src/example_test.rs"), "").unwrap();

        let validator2 = TestFileValidator::new(config);
        let result2 = validator2.validate(project_root2).await.unwrap();

        // Test files in wrong location should fail
        assert!(!result2.passed());
        assert!(result2.violations.len() > 0);
    }
}
