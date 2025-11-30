//! CLI Integration Tests for Structure Validation
//!
//! Tests the structure validation command through the CLI interface,
//! verifying argument parsing, output formatting, and exit codes.

use tempfile::TempDir;
use workspace_tools::commands::structure_validation;

/// Helper function to create a valid test project structure
fn create_valid_project(root: &std::path::Path) -> std::io::Result<()> {
    // Create required directories
    std::fs::create_dir(root.join("src"))?;
    std::fs::create_dir(root.join("tests"))?;
    std::fs::create_dir(root.join("benches"))?;
    std::fs::create_dir(root.join("docs"))?;

    // Create documentation files
    std::fs::write(root.join("README.md"), "# Test Project")?;
    std::fs::write(root.join("CONTRIBUTING.md"), "# Contributing Guidelines")?;
    std::fs::write(root.join("CHANGELOG.md"), "# Changelog")?;

    Ok(())
}

/// Helper function to create a project with missing directories
fn create_incomplete_project(root: &std::path::Path) -> std::io::Result<()> {
    // Create only src directory
    std::fs::create_dir(root.join("src"))?;

    // Create documentation files
    std::fs::write(root.join("README.md"), "# Test Project")?;
    std::fs::write(root.join("CONTRIBUTING.md"), "# Contributing Guidelines")?;
    std::fs::write(root.join("CHANGELOG.md"), "# Changelog")?;

    Ok(())
}

#[tokio::test]
async fn test_cli_structure_validation_with_valid_project() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_valid_project(project_root).unwrap();

    let result = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        None,
        Some("console".to_string()),
        None,
    )
    .await;

    assert!(result.is_ok(), "Validation should pass for valid project");
}

#[tokio::test]
async fn test_cli_structure_validation_with_missing_directories() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_incomplete_project(project_root).unwrap();

    let result = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        None,
        Some("console".to_string()),
        None,
    )
    .await;

    assert!(
        result.is_err(),
        "Validation should fail when required directories are missing"
    );
}

#[tokio::test]
async fn test_cli_structure_validation_with_json_format() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_valid_project(project_root).unwrap();

    let result = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        None,
        Some("json".to_string()),
        None,
    )
    .await;

    assert!(result.is_ok(), "JSON format should work with valid project");
}

#[tokio::test]
async fn test_cli_structure_validation_with_github_format() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_valid_project(project_root).unwrap();

    let result = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        None,
        Some("github".to_string()),
        None,
    )
    .await;

    assert!(
        result.is_ok(),
        "GitHub format should work with valid project"
    );
}

#[tokio::test]
async fn test_cli_structure_validation_with_specific_validator_workspace() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_valid_project(project_root).unwrap();

    let result = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        Some("workspace".to_string()),
        Some("console".to_string()),
        None,
    )
    .await;

    assert!(
        result.is_ok(),
        "Workspace validator should pass for valid project"
    );
}

#[tokio::test]
async fn test_cli_structure_validation_with_specific_validator_documentation() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_valid_project(project_root).unwrap();

    let result = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        Some("documentation".to_string()),
        Some("console".to_string()),
        None,
    )
    .await;

    assert!(
        result.is_ok(),
        "Documentation validator should pass for valid project"
    );
}

#[tokio::test]
async fn test_cli_structure_validation_with_specific_validator_test_files() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_valid_project(project_root).unwrap();

    let result = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        Some("test_files".to_string()),
        Some("console".to_string()),
        None,
    )
    .await;

    assert!(
        result.is_ok(),
        "Test files validator should pass for valid project"
    );
}

#[tokio::test]
async fn test_cli_structure_validation_with_specific_validator_imports() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_valid_project(project_root).unwrap();

    let result = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        Some("imports".to_string()),
        Some("console".to_string()),
        None,
    )
    .await;

    assert!(
        result.is_ok(),
        "Imports validator should pass for valid project"
    );
}

#[tokio::test]
async fn test_cli_structure_validation_with_nonexistent_project() {
    let result = structure_validation::run(
        Some("/nonexistent/project/path".to_string()),
        None,
        Some("console".to_string()),
        None,
    )
    .await;

    assert!(
        result.is_err(),
        "Validation should fail for nonexistent project"
    );
}

#[tokio::test]
async fn test_cli_structure_validation_with_current_directory() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_valid_project(project_root).unwrap();

    // Change to temp directory
    let original_dir = std::env::current_dir().unwrap();
    std::env::set_current_dir(project_root).unwrap();

    let result = structure_validation::run(
        None, // Use current directory
        None,
        Some("console".to_string()),
        None,
    )
    .await;

    // Restore original directory
    std::env::set_current_dir(original_dir).unwrap();

    assert!(
        result.is_ok(),
        "Validation should work with current directory"
    );
}

#[tokio::test]
async fn test_cli_structure_validation_with_multiple_format_options() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_valid_project(project_root).unwrap();

    // Test console format
    let result_console = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        None,
        Some("console".to_string()),
        None,
    )
    .await;

    // Test json format
    let result_json = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        None,
        Some("json".to_string()),
        None,
    )
    .await;

    // Test github format
    let result_github = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        None,
        Some("github".to_string()),
        None,
    )
    .await;

    assert!(result_console.is_ok(), "Console format should work");
    assert!(result_json.is_ok(), "JSON format should work");
    assert!(result_github.is_ok(), "GitHub format should work");
}

#[tokio::test]
async fn test_cli_structure_validation_exit_code_on_failure() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_incomplete_project(project_root).unwrap();

    let result = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        None,
        Some("console".to_string()),
        None,
    )
    .await;

    assert!(result.is_err(), "Should return error when validation fails");
}

#[tokio::test]
async fn test_cli_structure_validation_with_all_validators_sequentially() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_valid_project(project_root).unwrap();

    let validators = vec!["workspace", "test_files", "documentation", "imports"];

    for validator in validators {
        let result = structure_validation::run(
            Some(project_root.to_string_lossy().to_string()),
            Some(validator.to_string()),
            Some("console".to_string()),
            None,
        )
        .await;

        assert!(
            result.is_ok(),
            "Validator {} should pass for valid project",
            validator
        );
    }
}

#[tokio::test]
async fn test_cli_structure_validation_with_invalid_format() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_valid_project(project_root).unwrap();

    // Invalid format should default to console
    let result = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        None,
        Some("invalid_format".to_string()),
        None,
    )
    .await;

    // Should still work, just use default format
    assert!(result.is_ok(), "Invalid format should default to console");
}

#[tokio::test]
async fn test_cli_structure_validation_with_invalid_validator() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    create_valid_project(project_root).unwrap();

    let result = structure_validation::run(
        Some(project_root.to_string_lossy().to_string()),
        Some("invalid_validator".to_string()),
        Some("console".to_string()),
        None,
    )
    .await;

    // Should fail with invalid validator
    assert!(
        result.is_err(),
        "Invalid validator should cause validation to fail"
    );
}
