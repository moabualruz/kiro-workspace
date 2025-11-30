//! Integration tests for structure validation orchestrator
//!
//! Tests the orchestrator's ability to coordinate all validators and generate reports.

use std::fs;
use tempfile::TempDir;
use workspace_tools::infrastructure::structure_validation::prelude::*;
use workspace_tools::infrastructure::structure_validation::{
    ReportFormat, ReportGenerator, StructureValidationError,
};

/// Helper function to create a test project structure
fn create_test_project(temp_dir: &TempDir, language: Language) -> std::path::PathBuf {
    let project_root = temp_dir.path();

    // Create required directories based on language
    match language {
        Language::Rust => {
            fs::create_dir(project_root.join("src")).unwrap();
            fs::create_dir(project_root.join("tests")).unwrap();
            fs::create_dir(project_root.join("benches")).unwrap();
            fs::create_dir(project_root.join("docs")).unwrap();
        },
        Language::TypeScript => {
            fs::create_dir(project_root.join("src")).unwrap();
            fs::create_dir(project_root.join("tests")).unwrap();
            fs::create_dir(project_root.join("docs")).unwrap();
        },
        Language::Python => {
            fs::create_dir(project_root.join("src")).unwrap();
            fs::create_dir(project_root.join("tests")).unwrap();
            fs::create_dir(project_root.join("docs")).unwrap();
        },
        _ => {
            fs::create_dir(project_root.join("src")).unwrap();
        },
    }

    // Create required documentation files
    fs::write(project_root.join("README.md"), "# Test Project").unwrap();
    fs::write(project_root.join("CONTRIBUTING.md"), "# Contributing").unwrap();
    fs::write(project_root.join("CHANGELOG.md"), "# Changelog").unwrap();

    project_root.to_path_buf()
}

#[tokio::test]
async fn test_orchestrator_all_validators_pass() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = create_test_project(&temp_dir, Language::Rust);

    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let result = orchestrator.validate(&project_root).await;
    assert!(result.is_ok());

    let report = result.unwrap();
    assert!(report.passed());
    assert_eq!(report.results.len(), 4);
    assert_eq!(report.exit_code(), 0);
}

#[tokio::test]
async fn test_orchestrator_missing_directory() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    // Create only some required directories
    fs::create_dir(project_root.join("src")).unwrap();
    // Missing: tests, benches, docs

    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let result = orchestrator.validate(&project_root).await;
    assert!(result.is_ok());

    let report = result.unwrap();
    assert!(!report.passed());
    assert!(report.violation_count() > 0);
    assert_eq!(report.exit_code(), 1);
}

#[tokio::test]
async fn test_orchestrator_missing_documentation() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = create_test_project(&temp_dir, Language::Rust);

    // Remove documentation files
    fs::remove_file(project_root.join("CONTRIBUTING.md")).unwrap();
    fs::remove_file(project_root.join("CHANGELOG.md")).unwrap();

    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let result = orchestrator.validate(&project_root).await;
    assert!(result.is_ok());

    let report = result.unwrap();
    assert!(!report.passed());
    assert!(report.violation_count() > 0);
}

#[tokio::test]
async fn test_orchestrator_validate_specific_workspace() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = create_test_project(&temp_dir, Language::Rust);

    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let result = orchestrator
        .validate_specific(&project_root, "workspace")
        .await;
    assert!(result.is_ok());

    let report = result.unwrap();
    assert_eq!(report.results.len(), 1);
    assert_eq!(report.results[0].validator, "workspace");
}

#[tokio::test]
async fn test_orchestrator_validate_specific_documentation() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = create_test_project(&temp_dir, Language::Rust);

    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let result = orchestrator
        .validate_specific(&project_root, "documentation")
        .await;
    assert!(result.is_ok());

    let report = result.unwrap();
    assert_eq!(report.results.len(), 1);
    assert_eq!(report.results[0].validator, "documentation");
}

#[tokio::test]
async fn test_orchestrator_validate_specific_invalid_validator() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = create_test_project(&temp_dir, Language::Rust);

    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let result = orchestrator
        .validate_specific(&project_root, "invalid_validator")
        .await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_orchestrator_report_console_format() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = create_test_project(&temp_dir, Language::Rust);

    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let report = orchestrator.validate(&project_root).await.unwrap();
    let console_output = ReportGenerator::generate(&report, ReportFormat::Console);

    assert!(console_output.contains("Structure Validation Report"));
    assert!(console_output.contains("Overall Status"));
    assert!(console_output.contains("workspace"));
}

#[tokio::test]
async fn test_orchestrator_report_json_format() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = create_test_project(&temp_dir, Language::Rust);

    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let report = orchestrator.validate(&project_root).await.unwrap();
    let json_output = ReportGenerator::generate(&report, ReportFormat::Json);

    assert!(json_output.contains("results"));
    assert!(json_output.contains("overall_status"));
    assert!(json_output.contains("workspace"));

    // Verify it's valid JSON
    let _: serde_json::Value = serde_json::from_str(&json_output).unwrap();
}

#[tokio::test]
async fn test_orchestrator_report_github_format() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = create_test_project(&temp_dir, Language::Rust);

    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let report = orchestrator.validate(&project_root).await.unwrap();
    let github_output = ReportGenerator::generate(&report, ReportFormat::GitHub);

    // When all validations pass, should have a notice
    if report.passed() {
        assert!(github_output.contains("::notice"));
    }
}

#[tokio::test]
async fn test_orchestrator_exit_code_success() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = create_test_project(&temp_dir, Language::Rust);

    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let report = orchestrator.validate(&project_root).await.unwrap();
    let exit_code = orchestrator.get_exit_code(Some(&report), None);

    assert_eq!(exit_code, 0);
}

#[tokio::test]
async fn test_orchestrator_exit_code_failure() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    // Create incomplete project
    fs::create_dir(project_root.join("src")).unwrap();

    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let report = orchestrator.validate(&project_root).await.unwrap();
    let exit_code = orchestrator.get_exit_code(Some(&report), None);

    assert_eq!(exit_code, 1);
}

#[tokio::test]
async fn test_orchestrator_exit_code_configuration_error() {
    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let error = StructureValidationError::configuration("Test config error");
    let exit_code = orchestrator.get_exit_code(None, Some(&error));

    assert_eq!(exit_code, 2);
}

#[tokio::test]
async fn test_orchestrator_exit_code_file_system_error() {
    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let error = StructureValidationError::file_system("./test.txt", "File not found");
    let exit_code = orchestrator.get_exit_code(None, Some(&error));

    assert_eq!(exit_code, 3);
}

#[tokio::test]
async fn test_orchestrator_exit_code_parse_error() {
    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let error = StructureValidationError::parse("./test.rs", 42, "Syntax error");
    let exit_code = orchestrator.get_exit_code(None, Some(&error));

    assert_eq!(exit_code, 4);
}

#[tokio::test]
async fn test_orchestrator_multiple_validators_mixed_results() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    // Create some directories but not all
    fs::create_dir(project_root.join("src")).unwrap();
    fs::create_dir(project_root.join("tests")).unwrap();
    // Missing: benches, docs

    // Create some documentation but not all
    fs::write(project_root.join("README.md"), "# Test").unwrap();
    // Missing: CONTRIBUTING.md, CHANGELOG.md

    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let report = orchestrator.validate(&project_root).await.unwrap();

    // Should have results from all 4 validators
    assert_eq!(report.results.len(), 4);

    // Overall should be failed
    assert!(!report.passed());

    // Should have violations
    assert!(report.violation_count() > 0);
}

#[tokio::test]
async fn test_orchestrator_typescript_project() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = create_test_project(&temp_dir, Language::TypeScript);

    let config = StructureValidationConfig::new(Language::TypeScript);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let result = orchestrator.validate(&project_root).await;
    assert!(result.is_ok());

    let report = result.unwrap();
    assert!(report.passed());
}

#[tokio::test]
async fn test_orchestrator_python_project() {
    let temp_dir = TempDir::new().unwrap();
    let project_root = create_test_project(&temp_dir, Language::Python);

    let config = StructureValidationConfig::new(Language::Python);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let result = orchestrator.validate(&project_root).await;
    assert!(result.is_ok());

    let report = result.unwrap();
    assert!(report.passed());
}

#[tokio::test]
async fn test_orchestrator_nonexistent_project() {
    let config = StructureValidationConfig::new(Language::Rust);
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    let result = orchestrator
        .validate(std::path::Path::new("/nonexistent/project"))
        .await;

    assert!(result.is_err());
}
