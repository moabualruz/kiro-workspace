//! Property-based tests for website generator directory structure
//!
//! **Feature: f31-website, Property 1: Directory Structure Completeness**
//! **Validates: Requirements F31-1.1, F31-1.2, F31-1.3, F31-1.4**

use proptest::prelude::*;
use tempfile::TempDir;
use workspace_tools::website_generator::DirectoryManager;

/// Property 1: Directory Structure Completeness
///
/// For any project root path, when the directory manager creates a website structure,
/// all required directories (docs/, docs/guides/, docs/api/, docs/examples/, docs/assets/)
/// SHALL be created and be accessible and writable.
#[test]
fn prop_directory_structure_completeness() {
    proptest!(|(_seed in 0u64..100)| {
        // Create a temporary directory for testing
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_root = temp_dir.path();

        // Create website structure
        let manager = DirectoryManager::new();
        let structure = manager
            .create_website_structure(project_root)
            .expect("Failed to create website structure");

        // Verify all required directories exist
        prop_assert!(structure.docs_dir.exists(), "docs/ directory does not exist");
        prop_assert!(structure.guides_dir.exists(), "docs/guides/ directory does not exist");
        prop_assert!(structure.api_dir.exists(), "docs/api/ directory does not exist");
        prop_assert!(structure.examples_dir.exists(), "docs/examples/ directory does not exist");
        prop_assert!(structure.assets_dir.exists(), "docs/assets/ directory does not exist");

        // Verify all directories are actually directories
        prop_assert!(structure.docs_dir.is_dir(), "docs/ is not a directory");
        prop_assert!(structure.guides_dir.is_dir(), "docs/guides/ is not a directory");
        prop_assert!(structure.api_dir.is_dir(), "docs/api/ is not a directory");
        prop_assert!(structure.examples_dir.is_dir(), "docs/examples/ is not a directory");
        prop_assert!(structure.assets_dir.is_dir(), "docs/assets/ is not a directory");

        // Verify all directories are writable
        prop_assert!(
            manager.validate_structure(&structure).is_ok(),
            "Directory structure validation failed"
        );
    });
}

/// Property 1b: Directory Structure Idempotence
///
/// For any project root path, creating the website structure multiple times
/// SHALL produce the same result (idempotent operation).
#[test]
fn prop_directory_structure_idempotence() {
    proptest!(|(_seed in 0u64..100)| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_root = temp_dir.path();

        let manager = DirectoryManager::new();

        // Create structure first time
        let structure1 = manager
            .create_website_structure(project_root)
            .expect("Failed to create website structure (first time)");

        // Create structure second time (should be idempotent)
        let structure2 = manager
            .create_website_structure(project_root)
            .expect("Failed to create website structure (second time)");

        // Verify both structures are identical
        prop_assert_eq!(&structure1.docs_dir, &structure2.docs_dir);
        prop_assert_eq!(&structure1.guides_dir, &structure2.guides_dir);
        prop_assert_eq!(&structure1.api_dir, &structure2.api_dir);
        prop_assert_eq!(&structure1.examples_dir, &structure2.examples_dir);
        prop_assert_eq!(&structure1.assets_dir, &structure2.assets_dir);

        // Verify validation still passes
        prop_assert!(
            manager.validate_structure(&structure2).is_ok(),
            "Directory structure validation failed after second creation"
        );
    });
}

/// Property 1c: Directory Structure Validation
///
/// For any valid website structure, validation SHALL pass.
/// For any invalid website structure (missing directories), validation SHALL fail.
#[test]
fn prop_directory_structure_validation() {
    proptest!(|(_seed in 0u64..100)| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_root = temp_dir.path();

        let manager = DirectoryManager::new();

        // Create valid structure
        let structure = manager
            .create_website_structure(project_root)
            .expect("Failed to create website structure");

        // Validation should pass for valid structure
        prop_assert!(
            manager.validate_structure(&structure).is_ok(),
            "Validation failed for valid structure"
        );

        // Create invalid structure (missing docs directory)
        let mut invalid_structure = structure.clone();
        invalid_structure.docs_dir = project_root.join("nonexistent");

        // Validation should fail for invalid structure
        prop_assert!(
            manager.validate_structure(&invalid_structure).is_err(),
            "Validation passed for invalid structure"
        );
    });
}
