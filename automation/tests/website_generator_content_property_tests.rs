//! Property-based tests for website generator content generation
//!
//! **Feature: f31-website, Property 3: Overview Page Completeness**
//! **Feature: f31-website, Property 4: Installation Guide Coverage**
//! **Validates: Requirements F31-2.2, F31-2.3, F31-3.1, F31-3.2, F31-3.3**

use proptest::prelude::*;
use std::fs;
use tempfile::TempDir;
use workspace_tools::website_generator::{
    ContentGenerator, ProjectMetadata, WebsiteStructure, CommandInfo,
};

/// Property 3: Overview Page Completeness
///
/// For any extracted project metadata, the generated overview page SHALL include
/// project name, version, description, features, and links to repository,
/// documentation, and issue tracker.
#[test]
fn prop_overview_page_completeness() {
    proptest!(|(
        name in "[a-z][a-z0-9_-]{0,20}",
        version in r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)",
        description in "[a-zA-Z0-9 ]{10,100}"
    )| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.docs_dir).expect("Failed to create docs dir");

        let mut metadata = ProjectMetadata::new(name.clone(), version.clone(), description.clone());
        metadata.repository_url = Some("https://github.com/test/project".to_string());
        metadata.documentation_url = Some("https://docs.example.com".to_string());
        metadata.issue_tracker_url = Some("https://github.com/test/project/issues".to_string());

        let generator = ContentGenerator::new();
        generator
            .generate_overview(&metadata, &structure)
            .expect("Failed to generate overview");

        // Verify overview file was created
        let overview_path = structure.docs_dir.join("index.md");
        prop_assert!(overview_path.exists(), "Overview file not created");

        // Read and verify content
        let content = fs::read_to_string(&overview_path).expect("Failed to read overview");
        prop_assert!(content.contains(&name), "Project name not in overview");
        prop_assert!(content.contains(&version), "Project version not in overview");
        prop_assert!(content.contains(&description), "Project description not in overview");
        prop_assert!(content.contains("github.com"), "Repository link not in overview");
        prop_assert!(content.contains("docs.example.com"), "Documentation link not in overview");
        prop_assert!(content.contains("issues"), "Issue tracker link not in overview");
    });
}

/// Property 4: Installation Guide Coverage
///
/// For any project metadata, the generated installation guide SHALL include
/// instructions for all three platforms (Linux, macOS, Windows) with at least
/// one installation method per platform.
#[test]
fn prop_installation_guide_coverage() {
    proptest!(|(
        name in "[a-z][a-z0-9_-]{0,20}",
        version in r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)",
        description in "[a-zA-Z0-9 ]{10,100}"
    )| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.guides_dir).expect("Failed to create guides dir");

        let metadata = ProjectMetadata::new(name.clone(), version.clone(), description.clone());

        let generator = ContentGenerator::new();
        generator
            .generate_installation_guide(&metadata, &structure)
            .expect("Failed to generate installation guide");

        // Verify installation guide file was created
        let install_path = structure.guides_dir.join("installation.md");
        prop_assert!(install_path.exists(), "Installation guide file not created");

        // Read and verify content
        let content = fs::read_to_string(&install_path).expect("Failed to read installation guide");

        // Verify all platforms are covered
        prop_assert!(content.contains("## Linux"), "Linux section not in installation guide");
        prop_assert!(content.contains("## macOS"), "macOS section not in installation guide");
        prop_assert!(content.contains("## Windows"), "Windows section not in installation guide");

        // Verify installation methods are present
        prop_assert!(content.contains("cargo install"), "Cargo install method not found");
        prop_assert!(content.contains("git clone"), "Build from source method not found");
        prop_assert!(content.contains("homebrew") || content.contains("brew install"), "Homebrew method not found for macOS");
    });
}

/// Property 4b: CLI Reference Completeness
///
/// For any set of CLI commands, the generated CLI reference SHALL include
/// all commands with their descriptions, options, and examples.
#[test]
fn prop_cli_reference_completeness() {
    proptest!(|(
        cmd_count in 1usize..5,
        _opt_count in 0usize..3
    )| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.api_dir).expect("Failed to create api dir");

        // Create test commands
        let mut commands = Vec::new();
        for i in 0..cmd_count {
            let mut cmd = CommandInfo::new(
                format!("cmd{}", i),
                format!("Command {} description", i),
            );
            cmd.examples.push(format!("cargo run -- cmd{}", i));
            commands.push(cmd);
        }

        let generator = ContentGenerator::new();
        generator
            .generate_cli_reference(&commands, &structure)
            .expect("Failed to generate CLI reference");

        // Verify CLI reference file was created
        let cli_ref_path = structure.api_dir.join("cli-reference.md");
        prop_assert!(cli_ref_path.exists(), "CLI reference file not created");

        // Read and verify content
        let content = fs::read_to_string(&cli_ref_path).expect("Failed to read CLI reference");

        // Verify all commands are included
        for i in 0..cmd_count {
            let cmd_name = format!("cmd{}", i);
            prop_assert!(content.contains(&cmd_name), "Command {} not in CLI reference", i);
        }

        // Verify examples are included
        prop_assert!(content.contains("cargo run"), "Examples not in CLI reference");
    });
}
