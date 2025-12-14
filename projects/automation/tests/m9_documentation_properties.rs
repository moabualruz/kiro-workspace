//! Property-Based Tests for M9 Documentation Generation
//!
//! Tests the correctness properties for documentation generation:
//! - Property 2: Documentation Presence and Completeness
//!
//! **Feature: automation-refactor, Property 2: Documentation Presence and Completeness**
//! **Validates: Requirements M9-2.1, M9-2.2, M9-2.3, M9-2.4**

use proptest::prelude::*;
use tempfile::TempDir;
use workspace_tools::documentation::{DocumentationCreator, ProjectMetadata};

/// Strategy for generating valid project names
fn project_name_strategy() -> impl Strategy<Value = String> {
    r"[a-z][a-z0-9_-]{0,30}".prop_map(|s| s.to_string())
}

/// Strategy for generating valid semantic versions
fn version_strategy() -> impl Strategy<Value = String> {
    (1..10u32, 0..20u32, 0..20u32)
        .prop_map(|(major, minor, patch)| format!("{}.{}.{}", major, minor, patch))
}

/// Strategy for generating project descriptions
fn description_strategy() -> impl Strategy<Value = String> {
    r"[A-Za-z0-9 ]{10,100}".prop_map(|s| s.to_string())
}

/// Strategy for generating license types
fn license_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("MIT".to_string()),
        Just("Apache-2.0".to_string()),
        Just("GPL-3.0".to_string()),
        Just("BSD-3-Clause".to_string()),
    ]
}

/// Strategy for generating repository URLs
fn repository_url_strategy() -> impl Strategy<Value = String> {
    (project_name_strategy(), project_name_strategy())
        .prop_map(|(org, repo)| format!("https://github.com/{}/{}", org, repo))
}

/// Strategy for generating documentation URLs
fn docs_url_strategy() -> impl Strategy<Value = String> {
    project_name_strategy().prop_map(|name| format!("https://{}.dev", name))
}

/// Strategy for generating copyright holders
fn copyright_holder_strategy() -> impl Strategy<Value = String> {
    r"[A-Za-z ]{5,50}".prop_map(|s| s.to_string())
}

/// Strategy for generating copyright years
fn copyright_year_strategy() -> impl Strategy<Value = u32> {
    2020u32..2030u32
}

/// Strategy for generating project metadata
fn project_metadata_strategy() -> impl Strategy<Value = ProjectMetadata> {
    (
        project_name_strategy(),
        version_strategy(),
        description_strategy(),
        license_strategy(),
        repository_url_strategy(),
        docs_url_strategy(),
        copyright_holder_strategy(),
        copyright_year_strategy(),
    )
        .prop_map(
            |(
                name,
                version,
                description,
                license,
                repository_url,
                documentation_url,
                copyright_holder,
                copyright_year,
            )| {
                ProjectMetadata {
                    name,
                    version,
                    description,
                    license,
                    repository_url,
                    documentation_url,
                    copyright_holder,
                    copyright_year,
                }
            },
        )
}

/// Property 2: Documentation Presence and Completeness
///
/// For any project, after `create_all()` completes, all required documentation files
/// SHALL exist with correct content.
///
/// **Validates: Requirements M9-2.1, M9-2.2, M9-2.3, M9-2.4**
proptest! {
    #[test]
    fn prop_documentation_files_created_after_create_all(metadata in project_metadata_strategy()) {
        // Create a temporary directory for the test
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        // Create the documentation creator
        let creator = DocumentationCreator::new(project_root, metadata.clone());

        // Create all documentation
        let report = creator.create_all().expect("Failed to create documentation");

        // Property: All required documentation files should exist
        let contributing_path = project_root.join("CONTRIBUTING.md");
        prop_assert!(contributing_path.exists(), "CONTRIBUTING.md should exist");

        let conduct_path = project_root.join("CODE_OF_CONDUCT.md");
        prop_assert!(conduct_path.exists(), "CODE_OF_CONDUCT.md should exist");

        let changelog_path = project_root.join("CHANGELOG.md");
        prop_assert!(changelog_path.exists(), "CHANGELOG.md should exist");

        // Property: GitHub templates should exist
        let github_dir = project_root.join(".github");
        let issue_template_dir = github_dir.join("ISSUE_TEMPLATE");

        let bug_report_path = issue_template_dir.join("bug_report.md");
        prop_assert!(bug_report_path.exists(), "bug_report.md should exist");

        let feature_request_path = issue_template_dir.join("feature_request.md");
        prop_assert!(feature_request_path.exists(), "feature_request.md should exist");

        let pr_template_path = github_dir.join("pull_request_template.md");
        prop_assert!(pr_template_path.exists(), "pull_request_template.md should exist");

        // Property: Report should indicate success
        prop_assert!(report.success, "Report should indicate success");

        // Property: Report should list all created files
        prop_assert!(report.files_created.len() >= 6, "Report should list at least 6 created files");
    }
}

/// Property: Documentation files contain expected content
///
/// For any project, after `create_all()` completes, all documentation files
/// SHALL contain expected content sections.
///
/// **Validates: Requirements M9-2.1, M9-2.2, M9-2.3, M9-2.4**
proptest! {
    #[test]
    fn prop_documentation_content_is_correct(metadata in project_metadata_strategy()) {
        // Create a temporary directory for the test
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        // Create the documentation creator
        let creator = DocumentationCreator::new(project_root, metadata.clone());

        // Create all documentation
        let _ = creator.create_all().expect("Failed to create documentation");

        // Property: CONTRIBUTING.md should contain expected sections
        let contributing_path = project_root.join("CONTRIBUTING.md");
        let contributing_content = std::fs::read_to_string(&contributing_path)
            .expect("Failed to read CONTRIBUTING.md");
        prop_assert!(contributing_content.contains("Contributing to"), "CONTRIBUTING.md should contain title");
        prop_assert!(contributing_content.contains("Getting Started"), "CONTRIBUTING.md should contain Getting Started section");
        prop_assert!(contributing_content.contains("Development Setup"), "CONTRIBUTING.md should contain Development Setup section");

        // Property: CODE_OF_CONDUCT.md should contain expected sections
        let conduct_path = project_root.join("CODE_OF_CONDUCT.md");
        let conduct_content = std::fs::read_to_string(&conduct_path)
            .expect("Failed to read CODE_OF_CONDUCT.md");
        prop_assert!(conduct_content.contains("Code of Conduct"), "CODE_OF_CONDUCT.md should contain title");
        prop_assert!(conduct_content.contains("Our Commitment"), "CODE_OF_CONDUCT.md should contain Our Commitment section");
        prop_assert!(conduct_content.contains("Our Standards"), "CODE_OF_CONDUCT.md should contain Our Standards section");

        // Property: CHANGELOG.md should contain expected sections
        let changelog_path = project_root.join("CHANGELOG.md");
        let changelog_content = std::fs::read_to_string(&changelog_path)
            .expect("Failed to read CHANGELOG.md");
        prop_assert!(changelog_content.contains("Changelog"), "CHANGELOG.md should contain title");
        prop_assert!(changelog_content.contains(&metadata.version), "CHANGELOG.md should contain project version");
        prop_assert!(changelog_content.contains("Added"), "CHANGELOG.md should contain Added section");

        // Property: GitHub templates should contain expected content
        let bug_report_path = project_root.join(".github/ISSUE_TEMPLATE/bug_report.md");
        let bug_report_content = std::fs::read_to_string(&bug_report_path)
            .expect("Failed to read bug_report.md");
        prop_assert!(bug_report_content.contains("Bug Report"), "bug_report.md should contain title");
        prop_assert!(bug_report_content.contains("Description"), "bug_report.md should contain Description section");

        let feature_request_path = project_root.join(".github/ISSUE_TEMPLATE/feature_request.md");
        let feature_request_content = std::fs::read_to_string(&feature_request_path)
            .expect("Failed to read feature_request.md");
        prop_assert!(feature_request_content.contains("Feature Request"), "feature_request.md should contain title");
        prop_assert!(feature_request_content.contains("Description"), "feature_request.md should contain Description section");

        let pr_template_path = project_root.join(".github/pull_request_template.md");
        let pr_template_content = std::fs::read_to_string(&pr_template_path)
            .expect("Failed to read pull_request_template.md");
        prop_assert!(pr_template_content.contains("Description"), "pull_request_template.md should contain Description section");
        prop_assert!(pr_template_content.contains("Type of Change"), "pull_request_template.md should contain Type of Change section");
    }
}

/// Property: Verification detects all created files
///
/// For any project, after `create_all()` completes, `verify_documentation()`
/// SHALL detect all created files.
///
/// **Validates: Requirements M9-2.1, M9-2.2, M9-2.3, M9-2.4**
proptest! {
    #[test]
    fn prop_verification_detects_created_files(metadata in project_metadata_strategy()) {
        // Create a temporary directory for the test
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        // Create the documentation creator
        let creator = DocumentationCreator::new(project_root, metadata.clone());

        // Create all documentation
        let create_report = creator.create_all().expect("Failed to create documentation");

        // Verify documentation
        let verify_report = creator.verify_documentation().expect("Failed to verify documentation");

        // Property: Verification should succeed
        prop_assert!(verify_report.success, "Verification should succeed");

        // Property: Verification should detect all created files
        prop_assert!(verify_report.files_created.len() >= 6, "Verification should detect at least 6 files");

        // Property: Number of verified files should match created files
        prop_assert_eq!(
            verify_report.files_created.len(),
            create_report.files_created.len(),
            "Verification should detect all created files"
        );
    }
}

/// Property: Documentation creator is idempotent
///
/// For any project, calling `create_all()` multiple times should produce
/// the same result (idempotent operation).
///
/// **Validates: Requirements M9-2.1, M9-2.2, M9-2.3, M9-2.4**
proptest! {
    #[test]
    fn prop_documentation_creation_is_idempotent(metadata in project_metadata_strategy()) {
        // Create a temporary directory for the test
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        // Create the documentation creator
        let creator = DocumentationCreator::new(project_root, metadata.clone());

        // Create all documentation first time
        let report1 = creator.create_all().expect("Failed to create documentation (first time)");

        // Create all documentation second time (should overwrite)
        let report2 = creator.create_all().expect("Failed to create documentation (second time)");

        // Property: Both reports should indicate success
        prop_assert!(report1.success, "First creation should succeed");
        prop_assert!(report2.success, "Second creation should succeed");

        // Property: Both reports should have same number of files
        prop_assert_eq!(
            report1.files_created.len(),
            report2.files_created.len(),
            "Both creations should produce same number of files"
        );

        // Property: Files should still exist after second creation
        let contributing_path = project_root.join("CONTRIBUTING.md");
        prop_assert!(contributing_path.exists(), "CONTRIBUTING.md should exist after second creation");

        let conduct_path = project_root.join("CODE_OF_CONDUCT.md");
        prop_assert!(conduct_path.exists(), "CODE_OF_CONDUCT.md should exist after second creation");

        let changelog_path = project_root.join("CHANGELOG.md");
        prop_assert!(changelog_path.exists(), "CHANGELOG.md should exist after second creation");
    }
}

/// Property: Documentation files are readable
///
/// For any project, after `create_all()` completes, all documentation files
/// SHALL be readable and contain valid UTF-8 content.
///
/// **Validates: Requirements M9-2.1, M9-2.2, M9-2.3, M9-2.4**
proptest! {
    #[test]
    fn prop_documentation_files_are_readable(metadata in project_metadata_strategy()) {
        // Create a temporary directory for the test
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let project_root = temp_dir.path();

        // Create the documentation creator
        let creator = DocumentationCreator::new(project_root, metadata.clone());

        // Create all documentation
        let report = creator.create_all().expect("Failed to create documentation");

        // Property: All created files should be readable
        for file_path in &report.files_created {
            let content = std::fs::read_to_string(file_path)
                .expect(&format!("Failed to read file: {:?}", file_path));
            prop_assert!(!content.is_empty(), "File should not be empty: {:?}", file_path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_metadata_strategy_generates_valid_metadata() {
        let mut runner = proptest::test_runner::TestRunner::default();
        let result = runner.run(&project_metadata_strategy(), |metadata| {
            prop_assert!(!metadata.name.is_empty());
            prop_assert!(!metadata.version.is_empty());
            prop_assert!(!metadata.description.is_empty());
            prop_assert!(!metadata.license.is_empty());
            prop_assert!(!metadata.repository_url.is_empty());
            prop_assert!(!metadata.documentation_url.is_empty());
            prop_assert!(!metadata.copyright_holder.is_empty());
            prop_assert!(metadata.copyright_year > 0);
            Ok(())
        });
        assert!(result.is_ok());
    }
}
