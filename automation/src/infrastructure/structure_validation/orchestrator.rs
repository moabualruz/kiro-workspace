//! Orchestrator for coordinating structure validation

use async_trait::async_trait;
use std::path::Path;
use std::time::Instant;

use crate::infrastructure::structure_validation::config::StructureValidationConfig;
use crate::infrastructure::structure_validation::error::StructureValidationResult;
use crate::infrastructure::structure_validation::report::ValidationReport;
use crate::infrastructure::structure_validation::validators::{
    documentation::DocumentationValidator, imports::ImportValidator, test_files::TestFileValidator,
    workspace::WorkspaceValidator, Validator,
};

/// Trait for structure validation orchestrators
#[async_trait]
pub trait StructureValidationOrchestrator: Send + Sync {
    /// Run all validations on a project
    async fn validate(&self, project_path: &Path) -> StructureValidationResult<ValidationReport>;

    /// Run a specific validator
    async fn validate_specific(
        &self,
        project_path: &Path,
        validator_name: &str,
    ) -> StructureValidationResult<ValidationReport>;
}

/// Default implementation of the orchestrator
pub struct DefaultStructureValidationOrchestrator {
    config: StructureValidationConfig,
}

impl DefaultStructureValidationOrchestrator {
    /// Create a new orchestrator with the given configuration
    pub fn new(config: StructureValidationConfig) -> Self {
        Self { config }
    }

    /// Get the configuration
    pub fn config(&self) -> &StructureValidationConfig {
        &self.config
    }

    /// Get the exit code for a validation result
    ///
    /// Exit codes:
    /// - 0: All validations passed
    /// - 1: Validation failed (violations found)
    /// - 2: Configuration error
    /// - 3: File system error
    /// - 4: Parse error
    pub fn get_exit_code(
        &self,
        report: Option<&ValidationReport>,
        error: Option<
            &crate::infrastructure::structure_validation::error::StructureValidationError,
        >,
    ) -> i32 {
        if let Some(err) = error {
            err.exit_code()
        } else if let Some(rep) = report {
            rep.exit_code()
        } else {
            0
        }
    }
}

#[async_trait]
impl StructureValidationOrchestrator for DefaultStructureValidationOrchestrator {
    async fn validate(&self, project_path: &Path) -> StructureValidationResult<ValidationReport> {
        let start = Instant::now();
        let mut report = ValidationReport::new();

        // Validate configuration first
        self.config.validate()?;

        // Run all validators
        let workspace_validator = WorkspaceValidator::new(self.config.clone());
        let test_file_validator = TestFileValidator::new(self.config.clone());
        let documentation_validator = DocumentationValidator::new(self.config.clone());
        let import_validator = ImportValidator::new(self.config.clone());

        // Run workspace structure validator
        let workspace_result = workspace_validator.validate(project_path).await?;
        report.add_result(workspace_result);

        // Run test file location validator
        let test_file_result = test_file_validator.validate(project_path).await?;
        report.add_result(test_file_result);

        // Run documentation validator
        let documentation_result = documentation_validator.validate(project_path).await?;
        report.add_result(documentation_result);

        // Run import validator
        let import_result = import_validator.validate(project_path).await?;
        report.add_result(import_result);

        report.total_duration_ms = start.elapsed().as_millis();

        Ok(report)
    }

    async fn validate_specific(
        &self,
        project_path: &Path,
        validator_name: &str,
    ) -> StructureValidationResult<ValidationReport> {
        let start = Instant::now();
        let mut report = ValidationReport::new();

        // Validate configuration first
        self.config.validate()?;

        // Run specific validator based on validator_name
        match validator_name.to_lowercase().as_str() {
            "workspace" => {
                let validator = WorkspaceValidator::new(self.config.clone());
                let result = validator.validate(project_path).await?;
                report.add_result(result);
            },
            "test_files" | "test-files" => {
                let validator = TestFileValidator::new(self.config.clone());
                let result = validator.validate(project_path).await?;
                report.add_result(result);
            },
            "documentation" => {
                let validator = DocumentationValidator::new(self.config.clone());
                let result = validator.validate(project_path).await?;
                report.add_result(result);
            },
            "imports" => {
                let validator = ImportValidator::new(self.config.clone());
                let result = validator.validate(project_path).await?;
                report.add_result(result);
            },
            _ => {
                return Err(crate::infrastructure::structure_validation::error::StructureValidationError::validation_with_suggestion(
                    format!("Unknown validator: {}", validator_name),
                    "Supported validators: workspace, test_files, documentation, imports",
                ));
            },
        }

        report.total_duration_ms = start.elapsed().as_millis();

        Ok(report)
    }
}

pub mod prelude {
    pub use super::{DefaultStructureValidationOrchestrator, StructureValidationOrchestrator};
}
