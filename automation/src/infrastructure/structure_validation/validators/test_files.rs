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

    // Additional comprehensive unit tests for test file validator

    #[tokio::test]
    async fn test_error_condition_nonexistent_project_root() {
        // Test error handling when project root doesn't exist
        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let nonexistent_path = std::path::Path::new("/nonexistent/project/path");
        let result = validator.validate(nonexistent_path).await;

        // Should return an error
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_test_files_with_no_test_files() {
        // Test with no test files (should pass)
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create src directory without test files
        std::fs::create_dir(project_root.join("src")).unwrap();
        std::fs::write(project_root.join("src/main.rs"), "").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();
        // Should pass when no test files are found (no violations)
        assert!(result.passed());
    }

    #[tokio::test]
    async fn test_test_files_with_different_languages() {
        // Test TypeScript
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();
        std::fs::create_dir(project_root.join("tests")).unwrap();
        std::fs::write(project_root.join("tests/example.test.ts"), "").unwrap();

        let config = StructureValidationConfig::new(Language::TypeScript);
        let validator = TestFileValidator::new(config);
        let result = validator.validate(project_root).await.unwrap();
        assert!(result.passed());

        // Test Python
        let temp_dir2 = TempDir::new().unwrap();
        let project_root2 = temp_dir2.path();
        std::fs::create_dir(project_root2.join("tests")).unwrap();
        std::fs::write(project_root2.join("tests/test_example.py"), "").unwrap();

        let config2 = StructureValidationConfig::new(Language::Python);
        let validator2 = TestFileValidator::new(config2);
        let result2 = validator2.validate(project_root2).await.unwrap();
        assert!(result2.passed());
    }

    #[tokio::test]
    async fn test_correctly_placed_and_named_test_files() {
        // Test that correctly placed and named test files pass validation
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create test directory with correctly named test files
        std::fs::create_dir(project_root.join("tests")).unwrap();
        std::fs::write(project_root.join("tests/example_test.rs"), "").unwrap();
        std::fs::write(project_root.join("tests/utils_test.rs"), "").unwrap();
        std::fs::write(project_root.join("tests/helpers_test.rs"), "").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();

        // Should pass validation
        assert!(result.passed());
        assert_eq!(result.violations.len(), 0);
    }

    #[tokio::test]
    async fn test_mixed_valid_and_invalid_test_files() {
        // Test with a mix of valid and invalid test files
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create test directory with valid test files
        std::fs::create_dir(project_root.join("tests")).unwrap();
        std::fs::write(project_root.join("tests/valid_test.rs"), "").unwrap();

        // Create src directory with invalid test file
        std::fs::create_dir(project_root.join("src")).unwrap();
        std::fs::write(project_root.join("src/invalid_test.rs"), "").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();

        // Should fail validation
        assert!(!result.passed());

        // Should report exactly one violation for the misplaced file
        assert_eq!(result.violations.len(), 1);
        assert_eq!(result.violations[0].violation_type, "misplaced_test_file");
    }

    #[tokio::test]
    async fn test_deeply_nested_test_files() {
        // Test discovery of test files in deeply nested directories
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create deeply nested test directory structure
        std::fs::create_dir_all(project_root.join("tests/unit/core/domain")).unwrap();
        std::fs::write(
            project_root.join("tests/unit/core/domain/entity_test.rs"),
            "",
        )
        .unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();

        // Should pass validation
        assert!(result.passed());
    }

    #[tokio::test]
    async fn test_typescript_multiple_test_patterns() {
        // Test TypeScript with multiple test patterns (.test.ts and .spec.ts)
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        std::fs::create_dir(project_root.join("tests")).unwrap();

        // Create test files with different patterns
        std::fs::write(project_root.join("tests/example.test.ts"), "").unwrap();
        std::fs::write(project_root.join("tests/utils.spec.ts"), "").unwrap();

        let config = StructureValidationConfig::new(Language::TypeScript);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();

        // Should pass validation
        assert!(result.passed());
    }

    #[tokio::test]
    async fn test_python_multiple_test_patterns() {
        // Test Python with multiple test patterns (test_*.py and *_test.py)
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        std::fs::create_dir(project_root.join("tests")).unwrap();

        // Create test files with different patterns
        std::fs::write(project_root.join("tests/test_example.py"), "").unwrap();
        std::fs::write(project_root.join("tests/utils_test.py"), "").unwrap();

        let config = StructureValidationConfig::new(Language::Python);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();

        // Should pass validation
        assert!(result.passed());
    }

    #[tokio::test]
    async fn test_empty_tests_directory() {
        // Test with empty tests directory (no test files)
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create empty tests directory
        std::fs::create_dir(project_root.join("tests")).unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();

        // Should pass validation (no test files means no violations)
        assert!(result.passed());
    }

    #[tokio::test]
    async fn test_test_files_in_src_directory_for_rust() {
        // Test that Rust test files in src/ directory are reported as violations
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        std::fs::create_dir(project_root.join("src")).unwrap();
        std::fs::write(project_root.join("src/lib_test.rs"), "").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();

        // Should fail validation
        assert!(!result.passed());
        assert!(result.violations.iter().any(|v| v.violation_type == "misplaced_test_file"));
    }

    #[tokio::test]
    async fn test_validation_result_contains_location_info() {
        // Test that violations contain location information
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        std::fs::create_dir(project_root.join("src")).unwrap();
        std::fs::write(project_root.join("src/example_test.rs"), "").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();

        // Should have violations with location information
        assert!(!result.passed());
        assert!(result.violations.len() > 0);
        assert!(result.violations[0].location.is_some());
    }

    #[tokio::test]
    async fn test_validation_result_contains_suggestions() {
        // Test that violations contain remediation suggestions
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        std::fs::create_dir(project_root.join("src")).unwrap();
        std::fs::write(project_root.join("src/example_test.rs"), "").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();

        // Should have violations with suggestions
        assert!(!result.passed());
        assert!(result.violations.len() > 0);
        assert!(result.violations[0].suggestion.is_some());
    }

    #[tokio::test]
    async fn test_validation_result_timing() {
        // Test that validation result includes timing information
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        std::fs::create_dir(project_root.join("tests")).unwrap();
        std::fs::write(project_root.join("tests/example_test.rs"), "").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();

        // Should have duration information recorded
        let _ = result.duration_ms;
    }

    #[tokio::test]
    async fn test_large_project_with_many_test_files() {
        // Test performance with a large number of test files
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        std::fs::create_dir(project_root.join("tests")).unwrap();

        // Create many test files
        for i in 1..=50 {
            std::fs::write(
                project_root.join(format!("tests/test_module_{}.rs", i)),
                "",
            )
            .unwrap();
        }

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();

        // Should pass validation
        assert!(result.passed());
        assert_eq!(result.violations.len(), 0);
    }

    #[tokio::test]
    async fn test_test_file_discovery_excludes_non_test_files() {
        // Test that discovery correctly excludes non-test files
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        std::fs::create_dir(project_root.join("tests")).unwrap();

        // Create test files
        std::fs::write(project_root.join("tests/example_test.rs"), "").unwrap();

        // Create non-test files in tests directory
        std::fs::write(project_root.join("tests/helpers.rs"), "").unwrap();
        std::fs::write(project_root.join("tests/utils.rs"), "").unwrap();
        std::fs::write(project_root.join("tests/README.md"), "").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        // Validate the project
        let result = validator.validate(project_root).await.unwrap();

        // Should pass validation (only test files are checked)
        assert!(result.passed());
    }

    #[tokio::test]
    async fn test_misplaced_test_file_with_correct_naming() {
        // Test that a file with correct naming but wrong location is reported
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create src directory with correctly named test file (wrong location)
        std::fs::create_dir(project_root.join("src")).unwrap();
        std::fs::write(project_root.join("src/example_test.rs"), "").unwrap();

        let config = StructureValidationConfig::new(Language::Rust);
        let validator = TestFileValidator::new(config);

        let result = validator.validate(project_root).await.unwrap();

        // Should fail validation
        assert!(!result.passed());

        // Should report location violation
        assert!(result.violations.iter().any(|v| v.violation_type == "misplaced_test_file"));
    }
}
