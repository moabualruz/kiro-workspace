//! Integration test for website generator
//!
//! Tests end-to-end website generation from a sample project.
//! Validates: Requirements F31-1, F31-2, F31-3, F31-4

use std::fs;
use tempfile::TempDir;
use workspace_tools::website_generator::{DefaultWebsiteGenerator, WebsiteGenerator};

/// Integration test: End-to-end website generation
///
/// This test creates a sample project with Cargo.toml and verifies that
/// the website generator creates all required files and content.
#[test]
fn test_end_to_end_website_generation() {
    // Create a temporary directory for the test project
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_root = temp_dir.path();

    // Create a sample Cargo.toml
    let cargo_toml_content = r#"[package]
name = "test-project"
version = "0.1.0"
description = "A test project for website generation"
repository = "https://github.com/test/project"
homepage = "https://example.com"
documentation = "https://docs.example.com"
"#;

    let cargo_toml_path = project_root.join("Cargo.toml");
    fs::write(&cargo_toml_path, cargo_toml_content).expect("Failed to write Cargo.toml");

    // Generate website
    let generator = DefaultWebsiteGenerator::new();
    generator
        .generate(project_root)
        .expect("Failed to generate website");

    // Verify directory structure
    let docs_dir = project_root.join("docs");
    assert!(docs_dir.exists(), "docs/ directory not created");
    assert!(
        docs_dir.join("guides").exists(),
        "docs/guides/ directory not created"
    );
    assert!(
        docs_dir.join("api").exists(),
        "docs/api/ directory not created"
    );
    assert!(
        docs_dir.join("examples").exists(),
        "docs/examples/ directory not created"
    );
    assert!(
        docs_dir.join("assets").exists(),
        "docs/assets/ directory not created"
    );

    // Verify generated files
    let overview_path = docs_dir.join("index.md");
    assert!(overview_path.exists(), "Overview file not created");

    let install_path = docs_dir.join("guides").join("installation.md");
    assert!(install_path.exists(), "Installation guide not created");

    let cli_ref_path = docs_dir.join("api").join("cli-reference.md");
    assert!(cli_ref_path.exists(), "CLI reference not created");

    // Verify content
    let overview_content = fs::read_to_string(&overview_path).expect("Failed to read overview");
    assert!(
        overview_content.contains("test-project"),
        "Project name not in overview"
    );
    assert!(
        overview_content.contains("0.1.0"),
        "Project version not in overview"
    );
    assert!(
        overview_content.contains("A test project"),
        "Project description not in overview"
    );
    assert!(
        overview_content.contains("github.com"),
        "Repository link not in overview"
    );

    let install_content =
        fs::read_to_string(&install_path).expect("Failed to read installation guide");
    assert!(
        install_content.contains("## Linux"),
        "Linux section not in installation guide"
    );
    assert!(
        install_content.contains("## macOS"),
        "macOS section not in installation guide"
    );
    assert!(
        install_content.contains("## Windows"),
        "Windows section not in installation guide"
    );
    assert!(
        install_content.contains("cargo install"),
        "Cargo install method not in installation guide"
    );

    let cli_ref_content = fs::read_to_string(&cli_ref_path).expect("Failed to read CLI reference");
    assert!(
        cli_ref_content.contains("# CLI Reference"),
        "CLI Reference title not found"
    );
    assert!(
        cli_ref_content.contains("##"),
        "No commands documented in CLI reference"
    );
}

/// Integration test: Website generation with verification
///
/// This test verifies that the generated website passes all verification checks.
#[test]
fn test_website_generation_with_verification() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_root = temp_dir.path();

    // Create a sample Cargo.toml
    let cargo_toml_content = r#"[package]
name = "verified-project"
version = "1.0.0"
description = "A verified test project"
"#;

    let cargo_toml_path = project_root.join("Cargo.toml");
    fs::write(&cargo_toml_path, cargo_toml_content).expect("Failed to write Cargo.toml");

    // Generate website
    let generator = DefaultWebsiteGenerator::new();
    let result = generator.generate(project_root);

    // Verify generation succeeded
    assert!(
        result.is_ok(),
        "Website generation failed: {:?}",
        result.err()
    );

    // Verify all required files exist
    let docs_dir = project_root.join("docs");
    assert!(docs_dir.join("index.md").exists(), "Overview not created");
    assert!(
        docs_dir.join("guides").join("installation.md").exists(),
        "Installation guide not created"
    );
    assert!(
        docs_dir.join("api").join("cli-reference.md").exists(),
        "CLI reference not created"
    );

    // Verify files are not empty
    let overview = fs::read_to_string(docs_dir.join("index.md")).expect("Failed to read overview");
    assert!(!overview.is_empty(), "Overview file is empty");
    assert!(
        overview.contains("verified-project"),
        "Project name not in overview"
    );

    let install = fs::read_to_string(docs_dir.join("guides").join("installation.md"))
        .expect("Failed to read installation guide");
    assert!(!install.is_empty(), "Installation guide is empty");
    assert!(install.contains("##"), "Installation guide has no sections");

    let cli_ref = fs::read_to_string(docs_dir.join("api").join("cli-reference.md"))
        .expect("Failed to read CLI reference");
    assert!(!cli_ref.is_empty(), "CLI reference is empty");
}

/// Integration test: Multiple website generations
///
/// This test verifies that generating a website multiple times is idempotent.
#[test]
fn test_multiple_website_generations() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_root = temp_dir.path();

    // Create a sample Cargo.toml
    let cargo_toml_content = r#"[package]
name = "idempotent-project"
version = "2.0.0"
description = "Testing idempotent generation"
"#;

    let cargo_toml_path = project_root.join("Cargo.toml");
    fs::write(&cargo_toml_path, cargo_toml_content).expect("Failed to write Cargo.toml");

    let generator = DefaultWebsiteGenerator::new();

    // Generate website first time
    generator
        .generate(project_root)
        .expect("First generation failed");

    let overview_path = project_root.join("docs").join("index.md");
    let first_content =
        fs::read_to_string(&overview_path).expect("Failed to read first generation");

    // Generate website second time
    generator
        .generate(project_root)
        .expect("Second generation failed");

    let second_content =
        fs::read_to_string(&overview_path).expect("Failed to read second generation");

    // Verify content is identical (idempotent)
    assert_eq!(
        first_content, second_content,
        "Website generation is not idempotent"
    );
}
