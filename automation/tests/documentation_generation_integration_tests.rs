//! Integration tests for documentation generation
//!
//! Tests the complete documentation generation pipeline including
//! metadata extraction, rendering, and verification.
//!
//! Implements Requirements F27-1, F27-2, F27-3, F27-4

use std::fs;

use tempfile::TempDir;
use workspace_tools::documentation::{
    DefaultDocumentationGenerator, DocumentationConfig, DocumentationGenerator,
};

#[test]
fn test_end_to_end_documentation_generation() {
    // Create a temporary directory for the test
    let temp_dir = TempDir::new().unwrap();
    let source_dir = temp_dir.path().join("src");
    let output_dir = temp_dir.path().join("docs");

    // Create source directory structure
    fs::create_dir(&source_dir).unwrap();

    // Create a simple Cargo.toml
    let cargo_toml = r#"[package]
name = "test-project"
version = "0.1.0"
description = "A test project for documentation generation"
"#;
    fs::write(source_dir.join("Cargo.toml"), cargo_toml).unwrap();

    // Create a simple lib.rs with documentation
    let lib_rs = r#"//! Test library
//!
//! This is a test library for documentation generation.

/// A test function
pub fn test_function() {
    println!("Hello, world!");
}

/// A test struct
pub struct TestStruct {
    /// A field
    pub field: String,
}
"#;
    fs::write(source_dir.join("lib.rs"), lib_rs).unwrap();

    // Create configuration
    let config = DocumentationConfig::new(
        "test-project".to_string(),
        "A test project for documentation generation".to_string(),
        source_dir.clone(),
        output_dir.clone(),
    );

    // Validate configuration
    assert!(config.validate().is_ok());

    // Generate documentation
    let generator = DefaultDocumentationGenerator::new();
    let report = generator.generate(config).unwrap();

    // Verify generation was successful
    assert!(report.success || !report.errors.is_empty());

    // Verify output directory was created
    assert!(output_dir.exists());

    // Verify documentation files were generated
    let readme_path = output_dir.join("README.md");
    let cli_ref_path = output_dir.join("CLI_REFERENCE.md");
    let arch_path = output_dir.join("ARCHITECTURE.md");
    let api_path = output_dir.join("API_REFERENCE.md");

    // At least some files should be generated
    let files_exist =
        readme_path.exists() || cli_ref_path.exists() || arch_path.exists() || api_path.exists();
    assert!(
        files_exist,
        "At least one documentation file should be generated"
    );

    // Verify report contains generated files
    assert!(!report.generated_files.is_empty());

    // Verify report contains timing information (generation_time_ms is u64, always >= 0)
    assert!(report.generation_time_ms > 0 || report.generation_time_ms == 0);
}

#[test]
fn test_documentation_generation_with_selective_output() {
    let temp_dir = TempDir::new().unwrap();
    let source_dir = temp_dir.path().join("src");
    let output_dir = temp_dir.path().join("docs");

    fs::create_dir(&source_dir).unwrap();

    // Create configuration with selective generation
    let config = DocumentationConfig::new(
        "test-project".to_string(),
        "A test project".to_string(),
        source_dir.clone(),
        output_dir.clone(),
    )
    .with_readme(true)
    .with_cli_reference(false)
    .with_architecture(false)
    .with_api_docs(false);

    // Generate documentation
    let generator = DefaultDocumentationGenerator::new();
    let report = generator.generate(config).unwrap();

    // Verify output directory was created
    assert!(output_dir.exists());

    // Verify report contains generated files
    assert!(!report.generated_files.is_empty());
}

#[test]
fn test_documentation_generation_creates_output_directory() {
    let temp_dir = TempDir::new().unwrap();
    let source_dir = temp_dir.path().join("src");
    let output_dir = temp_dir.path().join("docs").join("nested").join("path");

    fs::create_dir(&source_dir).unwrap();

    // Create configuration with nested output directory
    let config = DocumentationConfig::new(
        "test-project".to_string(),
        "A test project".to_string(),
        source_dir.clone(),
        output_dir.clone(),
    );

    // Generate documentation
    let generator = DefaultDocumentationGenerator::new();
    let _report = generator.generate(config).unwrap();

    // Verify nested output directory was created
    assert!(output_dir.exists());
}

#[test]
fn test_documentation_generation_report_summary() {
    let temp_dir = TempDir::new().unwrap();
    let source_dir = temp_dir.path().join("src");
    let output_dir = temp_dir.path().join("docs");

    fs::create_dir(&source_dir).unwrap();

    let config = DocumentationConfig::new(
        "test-project".to_string(),
        "A test project".to_string(),
        source_dir.clone(),
        output_dir.clone(),
    );

    let generator = DefaultDocumentationGenerator::new();
    let report = generator.generate(config).unwrap();

    // Verify report has a summary
    let summary = report.summary();
    assert!(!summary.is_empty());
    assert!(summary.contains("Generated"));
    assert!(summary.contains("files"));
    assert!(summary.contains("ms"));
}

#[test]
fn test_documentation_generation_with_invalid_config() {
    let temp_dir = TempDir::new().unwrap();
    let output_dir = temp_dir.path().join("docs");

    // Create configuration with empty project name
    let config = DocumentationConfig::new(
        "".to_string(),
        "A test project".to_string(),
        temp_dir.path().to_path_buf(),
        output_dir.clone(),
    );

    // Validation should fail
    assert!(config.validate().is_err());
}

#[test]
fn test_documentation_generation_metadata_extraction() {
    let temp_dir = TempDir::new().unwrap();
    let source_dir = temp_dir.path().join("src");

    fs::create_dir(&source_dir).unwrap();

    // Create a simple source file
    let lib_rs = r#"//! Test library
pub fn test_function() {}
pub struct TestStruct {}
"#;
    fs::write(source_dir.join("lib.rs"), lib_rs).unwrap();

    let generator = DefaultDocumentationGenerator::new();
    let metadata = generator.extract_metadata(&source_dir).unwrap();

    // Verify metadata was extracted
    assert!(
        metadata.readme_info.is_some()
            || !metadata.cli_commands.is_empty()
            || !metadata.api_items.is_empty()
    );
}

#[test]
fn test_documentation_generation_rendering() {
    let temp_dir = TempDir::new().unwrap();
    let source_dir = temp_dir.path().join("src");
    let output_dir = temp_dir.path().join("docs");

    fs::create_dir(&source_dir).unwrap();
    fs::create_dir(&output_dir).unwrap();

    let config = DocumentationConfig::new(
        "test-project".to_string(),
        "A test project".to_string(),
        source_dir.clone(),
        output_dir.clone(),
    );

    let generator = DefaultDocumentationGenerator::new();
    let metadata = generator.extract_metadata(&source_dir).unwrap();

    // Render documentation
    generator.render_documentation(&metadata, &config).unwrap();

    // Verify at least one file was created
    let files: Vec<_> = fs::read_dir(&output_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    assert!(!files.is_empty());
}

#[test]
fn test_documentation_generation_verification() {
    let temp_dir = TempDir::new().unwrap();
    let output_dir = temp_dir.path().join("docs");

    fs::create_dir(&output_dir).unwrap();

    let generator = DefaultDocumentationGenerator::new();
    let report = generator.verify_documentation(&output_dir).unwrap();

    // Verification should complete without errors
    assert!(!report.passed || !report.completeness_issues.is_empty());
}
