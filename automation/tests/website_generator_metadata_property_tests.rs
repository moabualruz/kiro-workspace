//! Property-based tests for website generator metadata extraction
//!
//! **Feature: f31-website, Property 2: Metadata Extraction Accuracy**
//! **Validates: Requirements F31-2.1**

use proptest::prelude::*;
use std::fs::File;
use std::io::Write;
use tempfile::TempDir;
use workspace_tools::website_generator::MetadataExtractor;

/// Property 2: Metadata Extraction Accuracy
///
/// For any valid Cargo.toml file, the metadata extractor SHALL extract
/// project name, version, and description accurately matching the manifest.
#[test]
fn prop_metadata_extraction_accuracy() {
    proptest!(|(
        name in "[a-z][a-z0-9_-]{0,20}",
        version in r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)",
        description in "[a-zA-Z0-9 ]{10,100}"
    )| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cargo_toml_path = temp_dir.path().join("Cargo.toml");

        // Create a valid Cargo.toml with the generated values
        let cargo_content = format!(
            r#"[package]
name = "{}"
version = "{}"
description = "{}"
"#,
            name, version, description
        );

        let mut file = File::create(&cargo_toml_path).expect("Failed to create Cargo.toml");
        file.write_all(cargo_content.as_bytes()).expect("Failed to write Cargo.toml");

        // Extract metadata
        let extractor = MetadataExtractor::new();
        let metadata = extractor
            .extract_project_metadata(temp_dir.path())
            .expect("Failed to extract metadata");

        // Verify extracted values match the manifest
        prop_assert_eq!(metadata.name, name, "Project name mismatch");
        prop_assert_eq!(metadata.version, version, "Project version mismatch");
        prop_assert_eq!(metadata.description, description, "Project description mismatch");
    });
}

/// Property 2b: Metadata Extraction with URLs
///
/// For any valid Cargo.toml with repository and documentation URLs,
/// the metadata extractor SHALL extract these URLs accurately.
#[test]
fn prop_metadata_extraction_with_urls() {
    proptest!(|(
        name in "[a-z][a-z0-9_-]{0,20}",
        version in r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)",
        description in "[a-zA-Z0-9 ]{10,100}"
    )| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cargo_toml_path = temp_dir.path().join("Cargo.toml");

        // Create a valid Cargo.toml with URLs
        let cargo_content = format!(
            r#"[package]
name = "{}"
version = "{}"
description = "{}"
repository = "https://github.com/test/project"
homepage = "https://example.com"
documentation = "https://docs.example.com"
"#,
            name, version, description
        );

        let mut file = File::create(&cargo_toml_path).expect("Failed to create Cargo.toml");
        file.write_all(cargo_content.as_bytes()).expect("Failed to write Cargo.toml");

        // Extract metadata
        let extractor = MetadataExtractor::new();
        let metadata = extractor
            .extract_project_metadata(temp_dir.path())
            .expect("Failed to extract metadata");

        // Verify URLs are extracted
        prop_assert_eq!(
            metadata.repository_url,
            Some("https://github.com/test/project".to_string()),
            "Repository URL mismatch"
        );
        prop_assert_eq!(
            metadata.homepage_url,
            Some("https://example.com".to_string()),
            "Homepage URL mismatch"
        );
        prop_assert_eq!(
            metadata.documentation_url,
            Some("https://docs.example.com".to_string()),
            "Documentation URL mismatch"
        );

        // Verify issue tracker URL is derived from repository
        prop_assert_eq!(
            metadata.issue_tracker_url,
            Some("https://github.com/test/project/issues".to_string()),
            "Issue tracker URL mismatch"
        );
    });
}

/// Property 2c: CLI Commands Extraction
///
/// For any project, the metadata extractor SHALL extract CLI commands
/// without errors.
#[test]
fn prop_cli_commands_extraction() {
    proptest!(|(_seed in 0u64..100)| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");

        // Extract CLI commands
        let extractor = MetadataExtractor::new();
        let commands = extractor
            .extract_cli_commands(temp_dir.path())
            .expect("Failed to extract CLI commands");

        // Verify we got some commands
        prop_assert!(!commands.is_empty(), "No CLI commands extracted");

        // Verify each command has a name and description
        for cmd in &commands {
            prop_assert!(!cmd.name.is_empty(), "Command name is empty");
            prop_assert!(!cmd.description.is_empty(), "Command description is empty");
        }
    });
}
