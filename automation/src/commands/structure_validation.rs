//! Structure Validation CLI Command
//!
//! Provides CLI interface for validating workspace structure, test file locations,
//! documentation completeness, and import dependencies.

use anyhow::Result;
use std::path::PathBuf;

use crate::infrastructure::structure_validation::prelude::*;
use crate::utils::*;

/// Run structure validation on a project
///
/// # Arguments
///
/// * `project_root` - Path to the project root directory
/// * `validator` - Optional specific validator to run (workspace, test_files, documentation, imports)
/// * `format` - Output format (console, json, github)
/// * `config_file` - Optional configuration file path
pub async fn run(
    project_root: Option<String>,
    validator: Option<String>,
    format: Option<String>,
    config_file: Option<String>,
) -> Result<()> {
    header("Structure Validation");

    // Determine project root
    let root_path = if let Some(root) = project_root {
        PathBuf::from(root)
    } else {
        std::env::current_dir()?
    };

    if !root_path.exists() {
        error(&format!("Project root not found: {}", root_path.display()));
        return Err(anyhow::anyhow!("Project root does not exist"));
    }

    info(&format!("Validating project: {}\n", root_path.display()));

    // Load configuration
    let config = if let Some(config_path) = config_file {
        info(&format!("Loading configuration from: {}", config_path));
        if config_path.ends_with(".yaml") || config_path.ends_with(".yml") {
            StructureValidationConfig::from_yaml_file(&config_path)?
        } else if config_path.ends_with(".json") {
            StructureValidationConfig::from_json_file(&config_path)?
        } else {
            error("Configuration file must be YAML or JSON");
            return Err(anyhow::anyhow!("Invalid configuration file format"));
        }
    } else {
        // Use default configuration
        StructureValidationConfig::default()
    };

    // Create orchestrator
    let orchestrator = DefaultStructureValidationOrchestrator::new(config);

    // Run validation
    let report = if let Some(validator_name) = validator {
        info(&format!("Running validator: {}\n", validator_name));
        orchestrator
            .validate_specific(&root_path, &validator_name)
            .await?
    } else {
        info("Running all validators\n");
        orchestrator.validate(&root_path).await?
    };

    // Determine output format
    let output_format = match format.as_deref() {
        Some("json") => ReportFormat::Json,
        Some("github") => ReportFormat::GitHub,
        _ => ReportFormat::Console,
    };

    // Generate and display report
    let report_output = ReportGenerator::generate(&report, output_format);
    println!("{}", report_output);

    // Return appropriate exit code
    let exit_code = report.exit_code();
    if exit_code != 0 {
        // In tests, we return an error instead of calling exit
        #[cfg(not(test))]
        std::process::exit(exit_code);

        #[cfg(test)]
        return Err(anyhow::anyhow!(
            "Validation failed with exit code {}",
            exit_code
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_structure_validation_command_with_valid_project() {
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create required directories
        std::fs::create_dir(project_root.join("src")).unwrap();
        std::fs::create_dir(project_root.join("tests")).unwrap();
        std::fs::create_dir(project_root.join("benches")).unwrap();
        std::fs::create_dir(project_root.join("docs")).unwrap();

        // Create documentation files
        std::fs::write(project_root.join("README.md"), "# Test").unwrap();
        std::fs::write(project_root.join("CONTRIBUTING.md"), "# Contributing").unwrap();
        std::fs::write(project_root.join("CHANGELOG.md"), "# Changelog").unwrap();

        let result = run(
            Some(project_root.to_string_lossy().to_string()),
            None,
            Some("console".to_string()),
            None,
        )
        .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_structure_validation_command_with_missing_directory() {
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create only src directory
        std::fs::create_dir(project_root.join("src")).unwrap();

        // Create documentation files
        std::fs::write(project_root.join("README.md"), "# Test").unwrap();
        std::fs::write(project_root.join("CONTRIBUTING.md"), "# Contributing").unwrap();
        std::fs::write(project_root.join("CHANGELOG.md"), "# Changelog").unwrap();

        let result = run(
            Some(project_root.to_string_lossy().to_string()),
            None,
            Some("console".to_string()),
            None,
        )
        .await;

        // Should fail because directories are missing
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_structure_validation_command_with_specific_validator() {
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create required directories
        std::fs::create_dir(project_root.join("src")).unwrap();
        std::fs::create_dir(project_root.join("tests")).unwrap();
        std::fs::create_dir(project_root.join("benches")).unwrap();
        std::fs::create_dir(project_root.join("docs")).unwrap();

        let result = run(
            Some(project_root.to_string_lossy().to_string()),
            Some("workspace".to_string()),
            Some("console".to_string()),
            None,
        )
        .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_structure_validation_command_with_json_format() {
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create required directories
        std::fs::create_dir(project_root.join("src")).unwrap();
        std::fs::create_dir(project_root.join("tests")).unwrap();
        std::fs::create_dir(project_root.join("benches")).unwrap();
        std::fs::create_dir(project_root.join("docs")).unwrap();

        // Create documentation files
        std::fs::write(project_root.join("README.md"), "# Test").unwrap();
        std::fs::write(project_root.join("CONTRIBUTING.md"), "# Contributing").unwrap();
        std::fs::write(project_root.join("CHANGELOG.md"), "# Changelog").unwrap();

        let result = run(
            Some(project_root.to_string_lossy().to_string()),
            None,
            Some("json".to_string()),
            None,
        )
        .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_structure_validation_command_with_github_format() {
        let temp_dir = TempDir::new().unwrap();
        let project_root = temp_dir.path();

        // Create required directories
        std::fs::create_dir(project_root.join("src")).unwrap();
        std::fs::create_dir(project_root.join("tests")).unwrap();
        std::fs::create_dir(project_root.join("benches")).unwrap();
        std::fs::create_dir(project_root.join("docs")).unwrap();

        // Create documentation files
        std::fs::write(project_root.join("README.md"), "# Test").unwrap();
        std::fs::write(project_root.join("CONTRIBUTING.md"), "# Contributing").unwrap();
        std::fs::write(project_root.join("CHANGELOG.md"), "# Changelog").unwrap();

        let result = run(
            Some(project_root.to_string_lossy().to_string()),
            None,
            Some("github".to_string()),
            None,
        )
        .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_structure_validation_command_with_nonexistent_project() {
        let result = run(
            Some("/nonexistent/project".to_string()),
            None,
            Some("console".to_string()),
            None,
        )
        .await;

        assert!(result.is_err());
    }
}
