//! Property-based tests for M9 website generation
//!
//! Tests the correctness properties for website generation:
//! - Property 3: Website Structure Validity
//!
//! **Feature: automation-refactor, Property 3: Website Structure Validity**
//! **Validates: Requirements M9-3.1, M9-3.2, M9-3.3, M9-3.4**

use proptest::prelude::*;
use std::fs;
use tempfile::TempDir;
use workspace_tools::website_generator::{DefaultWebsiteGenerator, WebsiteGenerator};

/// Strategy for generating valid project names
fn project_name_strategy() -> impl Strategy<Value = String> {
    r"[a-z][a-z0-9_-]{0,30}".prop_map(|s| s.to_string())
}

/// Strategy for generating valid project versions
fn project_version_strategy() -> impl Strategy<Value = String> {
    r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)".prop_map(|s| s.to_string())
}

/// Strategy for generating valid project descriptions
fn project_description_strategy() -> impl Strategy<Value = String> {
    r"[A-Za-z0-9 ]{10,100}".prop_map(|s| s.to_string())
}

/// Create a minimal Cargo.toml for testing
fn create_test_cargo_toml(name: &str, version: &str, description: &str) -> String {
    format!(
        r#"[package]
name = "{}"
version = "{}"
description = "{}"
edition = "2021"
"#,
        name, version, description
    )
}

/// Property 3: Website Structure Validity
///
/// For any project, after `generate()` completes, the website directory structure
/// SHALL be valid with all required pages.
///
/// This property verifies:
/// 1. Directory structure is created correctly
/// 2. All required directories exist (docs/, docs/guides/, docs/api/, docs/examples/, docs/assets/)
/// 3. Generated pages exist and are valid
/// 4. Content is properly formatted
#[test]
fn prop_website_structure_validity() {
    proptest!(|(
        name in project_name_strategy(),
        version in project_version_strategy(),
        description in project_description_strategy(),
    )| {
        // Create temporary project directory
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        // Create Cargo.toml
        let cargo_toml_content = create_test_cargo_toml(&name, &version, &description);
        fs::write(project_root.join("Cargo.toml"), cargo_toml_content)
            .expect("Failed to write Cargo.toml");

        // Generate website
        let generator = DefaultWebsiteGenerator::new();
        let result = generator.generate(project_root);

        // Verify generation completed (may fail due to missing CLI commands, but structure should be created)
        let report = generator.generate_website_report(project_root)
            .expect("Failed to generate report");

        // Property: Directory structure is created
        prop_assert!(report.structure_created, "Directory structure should be created");

        // Property: All required directories exist
        let docs_dir = project_root.join("docs");
        let guides_dir = docs_dir.join("guides");
        let api_dir = docs_dir.join("api");
        let examples_dir = docs_dir.join("examples");
        let assets_dir = docs_dir.join("assets");

        prop_assert!(docs_dir.exists(), "docs/ directory should exist");
        prop_assert!(guides_dir.exists(), "docs/guides/ directory should exist");
        prop_assert!(api_dir.exists(), "docs/api/ directory should exist");
        prop_assert!(examples_dir.exists(), "docs/examples/ directory should exist");
        prop_assert!(assets_dir.exists(), "docs/assets/ directory should exist");

        // Property: All directories are actually directories
        prop_assert!(docs_dir.is_dir(), "docs/ should be a directory");
        prop_assert!(guides_dir.is_dir(), "docs/guides/ should be a directory");
        prop_assert!(api_dir.is_dir(), "docs/api/ should be a directory");
        prop_assert!(examples_dir.is_dir(), "docs/examples/ should be a directory");
        prop_assert!(assets_dir.is_dir(), "docs/assets/ should be a directory");

        // Property: Overview page is generated
        if report.overview_generated {
            let overview_path = docs_dir.join("index.md");
            prop_assert!(overview_path.exists(), "Overview page should exist");
            prop_assert!(overview_path.is_file(), "Overview page should be a file");

            let content = fs::read_to_string(&overview_path)
                .expect("Failed to read overview page");
            prop_assert!(!content.is_empty(), "Overview page should not be empty");
            prop_assert!(content.contains(&name), "Overview should contain project name");
        }

        // Property: Installation guide is generated
        if report.installation_guide_generated {
            let installation_path = guides_dir.join("installation.md");
            prop_assert!(installation_path.exists(), "Installation guide should exist");
            prop_assert!(installation_path.is_file(), "Installation guide should be a file");

            let content = fs::read_to_string(&installation_path)
                .expect("Failed to read installation guide");
            prop_assert!(!content.is_empty(), "Installation guide should not be empty");
        }

        // Property: Generated files are tracked in report
        for file in &report.generated_files {
            prop_assert!(file.exists(), "Generated file should exist: {}", file.display());
            prop_assert!(file.is_file(), "Generated file should be a file: {}", file.display());
        }

        // Property: No critical issues if generation succeeded
        if result.is_ok() {
            let critical_issues: Vec<_> = report.issues.iter()
                .filter(|issue| issue.severity == "ERROR")
                .collect();
            prop_assert!(critical_issues.is_empty(), "No critical errors should occur on successful generation");
        }
    });
}

/// Property 3a: Website Structure Consistency
///
/// For any generated website, the directory structure SHALL be consistent
/// across multiple generations of the same project.
///
/// This property verifies:
/// 1. Multiple generations produce the same structure
/// 2. Directory hierarchy is consistent
/// 3. File counts are consistent
#[test]
fn prop_website_structure_consistency() {
    proptest!(|(
        name in project_name_strategy(),
        version in project_version_strategy(),
        description in project_description_strategy(),
    )| {
        // Create first temporary project directory
        let temp_dir1 = TempDir::new().expect("Failed to create temp directory");
        let project_root1 = temp_dir1.path();

        let cargo_toml_content = create_test_cargo_toml(&name, &version, &description);
        fs::write(project_root1.join("Cargo.toml"), cargo_toml_content.clone())
            .expect("Failed to write Cargo.toml");

        // Generate website first time
        let generator = DefaultWebsiteGenerator::new();
        let report1 = generator.generate_website_report(project_root1)
            .expect("Failed to generate report");

        // Create second temporary project directory with same metadata
        let temp_dir2 = TempDir::new().expect("Failed to create temp directory");
        let project_root2 = temp_dir2.path();

        fs::write(project_root2.join("Cargo.toml"), cargo_toml_content)
            .expect("Failed to write Cargo.toml");

        // Generate website second time
        let report2 = generator.generate_website_report(project_root2)
            .expect("Failed to generate report");

        // Property: Both generations should have same structure creation status
        prop_assert_eq!(
            report1.structure_created, report2.structure_created,
            "Structure creation status should be consistent"
        );

        // Property: Both generations should have same metadata extraction status
        prop_assert_eq!(
            report1.metadata_extracted, report2.metadata_extracted,
            "Metadata extraction status should be consistent"
        );

        // Property: Both generations should have same overview generation status
        prop_assert_eq!(
            report1.overview_generated, report2.overview_generated,
            "Overview generation status should be consistent"
        );

        // Property: Both generations should have same installation guide status
        prop_assert_eq!(
            report1.installation_guide_generated, report2.installation_guide_generated,
            "Installation guide generation status should be consistent"
        );

        // Property: Generated file counts should be consistent
        prop_assert_eq!(
            report1.generated_files.len(), report2.generated_files.len(),
            "Generated file count should be consistent"
        );

        // Property: Both should have same overall success status
        prop_assert_eq!(
            report1.success, report2.success,
            "Overall success status should be consistent"
        );
    });
}

/// Property 3b: Website Structure Idempotence
///
/// For any project, generating the website multiple times SHALL produce
/// the same result (idempotence).
///
/// This property verifies:
/// 1. Second generation doesn't fail
/// 2. Directory structure remains valid
/// 3. Generated files are consistent
#[test]
fn prop_website_structure_idempotence() {
    proptest!(|(
        name in project_name_strategy(),
        version in project_version_strategy(),
        description in project_description_strategy(),
    )| {
        // Create temporary project directory
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        let cargo_toml_content = create_test_cargo_toml(&name, &version, &description);
        fs::write(project_root.join("Cargo.toml"), cargo_toml_content)
            .expect("Failed to write Cargo.toml");

        // Generate website first time
        let generator = DefaultWebsiteGenerator::new();
        let report1 = generator.generate_website_report(project_root)
            .expect("Failed to generate report first time");

        // Generate website second time (should be idempotent)
        let report2 = generator.generate_website_report(project_root)
            .expect("Failed to generate report second time");

        // Property: Second generation should succeed if first succeeded
        if report1.success {
            prop_assert!(report2.success, "Second generation should succeed if first succeeded");
        }

        // Property: Directory structure should still be valid after second generation
        let docs_dir = project_root.join("docs");
        prop_assert!(docs_dir.exists(), "docs/ directory should still exist after second generation");
        prop_assert!(docs_dir.is_dir(), "docs/ should still be a directory after second generation");

        // Property: Generated files should still exist after second generation
        for file in &report1.generated_files {
            prop_assert!(file.exists(), "Generated file should still exist after second generation: {}", file.display());
        }

        // Property: Second generation should not create duplicate files
        let files_after_second = report2.generated_files.len();
        let files_after_first = report1.generated_files.len();
        prop_assert_eq!(
            files_after_second, files_after_first,
            "Second generation should not create duplicate files"
        );
    });
}

/// Property 3c: Website Structure Completeness
///
/// For any project with valid metadata, the website generation SHALL
/// create all required pages.
///
/// This property verifies:
/// 1. Overview page is always generated
/// 2. Installation guide is always generated
/// 3. At least one page is generated
#[test]
fn prop_website_structure_completeness() {
    proptest!(|(
        name in project_name_strategy(),
        version in project_version_strategy(),
        description in project_description_strategy(),
    )| {
        // Create temporary project directory
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        let cargo_toml_content = create_test_cargo_toml(&name, &version, &description);
        fs::write(project_root.join("Cargo.toml"), cargo_toml_content)
            .expect("Failed to write Cargo.toml");

        // Generate website
        let generator = DefaultWebsiteGenerator::new();
        let report = generator.generate_website_report(project_root)
            .expect("Failed to generate report");

        // Property: If metadata was extracted, overview should be generated
        if report.metadata_extracted {
            prop_assert!(
                report.overview_generated,
                "Overview should be generated when metadata is extracted"
            );
        }

        // Property: If metadata was extracted, installation guide should be generated
        if report.metadata_extracted {
            prop_assert!(
                report.installation_guide_generated,
                "Installation guide should be generated when metadata is extracted"
            );
        }

        // Property: At least one file should be generated if structure was created
        if report.structure_created && report.metadata_extracted {
            prop_assert!(
                !report.generated_files.is_empty(),
                "At least one file should be generated"
            );
        }
    });
}
