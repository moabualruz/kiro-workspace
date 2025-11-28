//! Report generation for structure validation results
//!
//! This module provides report generation in multiple formats (console, JSON, etc.).

use crate::infrastructure::structure_validation::types::{
    StructureValidationResult, ValidationResult, Violation,
};
use async_trait::async_trait;
use serde_json::json;

/// Output format for reports
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportFormat {
    /// Human-readable console output
    Console,
    /// JSON format for CI/CD integration
    Json,
    /// GitHub Actions annotation format
    GitHub,
}

/// Trait for generating validation reports
#[async_trait]
pub trait ReportGenerator: Send + Sync {
    /// Generate a report for structure validation results
    async fn generate_report(
        &self,
        result: &StructureValidationResult,
        format: ReportFormat,
    ) -> crate::infrastructure::structure_validation::Result<String>;
}

/// Default implementation of report generator
pub struct DefaultReportGenerator;

impl DefaultReportGenerator {
    /// Create a new default report generator
    pub fn new() -> Self {
        Self
    }

    /// Generate console output
    fn generate_console_report(&self, result: &StructureValidationResult) -> String {
        let mut output = String::new();
        output.push_str("Structure Validation Report\n");
        output.push_str("===========================\n\n");

        // Report each validator
        for validation in result.all_validations() {
            output.push_str(&format!(
                "{}: {}\n",
                validation.validator_type, validation.status
            ));

            if !validation.violations.is_empty() {
                for violation in &validation.violations {
                    output.push_str(&format!("  - {}\n", violation));
                    if let Some(suggestion) = &violation.suggestion {
                        output.push_str(&format!("    Suggestion: {}\n", suggestion));
                    }
                }
            }
            output.push('\n');
        }

        // Report overall status
        output.push_str(&format!("Overall Status: {}\n", result.overall_status));

        output
    }

    /// Generate JSON output
    fn generate_json_report(&self, result: &StructureValidationResult) -> String {
        let violations: Vec<_> = result
            .all_violations()
            .iter()
            .map(|v| {
                json!({
                    "location": v.location.to_string_lossy(),
                    "line": v.line,
                    "column": v.column,
                    "severity": v.severity.to_string(),
                    "message": v.message,
                    "suggestion": v.suggestion,
                })
            })
            .collect();

        let json_result = json!({
            "workspace": {
                "status": result.workspace.status.to_string(),
                "violations": result.workspace.violations.len(),
            },
            "test_files": {
                "status": result.test_files.status.to_string(),
                "violations": result.test_files.violations.len(),
            },
            "documentation": {
                "status": result.documentation.status.to_string(),
                "violations": result.documentation.violations.len(),
            },
            "imports": {
                "status": result.imports.status.to_string(),
                "violations": result.imports.violations.len(),
            },
            "overall_status": result.overall_status.to_string(),
            "violations": violations,
        });

        serde_json::to_string_pretty(&json_result).unwrap_or_else(|_| "{}".to_string())
    }

    /// Generate GitHub Actions annotation format
    fn generate_github_report(&self, result: &StructureValidationResult) -> String {
        let mut output = String::new();

        for violation in result.all_violations() {
            let level = match violation.severity {
                crate::infrastructure::structure_validation::types::Severity::Error => "error",
                crate::infrastructure::structure_validation::types::Severity::Warning => "warning",
                crate::infrastructure::structure_validation::types::Severity::Info => "notice",
            };

            let location = violation.location.to_string_lossy();
            let line = violation.line.unwrap_or(1);
            let col = violation.column.unwrap_or(1);

            output.push_str(&format!(
                "::{} file={},line={},col={}::{}\n",
                level, location, line, col, violation.message
            ));
        }

        output
    }
}

impl Default for DefaultReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ReportGenerator for DefaultReportGenerator {
    async fn generate_report(
        &self,
        result: &StructureValidationResult,
        format: ReportFormat,
    ) -> crate::infrastructure::structure_validation::Result<String> {
        let report = match format {
            ReportFormat::Console => self.generate_console_report(result),
            ReportFormat::Json => self.generate_json_report(result),
            ReportFormat::GitHub => self.generate_github_report(result),
        };

        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::structure_validation::types::{
        OverallStatus, ValidationResult, ValidatorType,
    };
    use std::time::Duration;

    #[tokio::test]
    async fn test_console_report_generation() {
        let generator = DefaultReportGenerator::new();

        let result = StructureValidationResult::new(
            ValidationResult::new(ValidatorType::Workspace)
                .passed(Duration::from_millis(100)),
            ValidationResult::new(ValidatorType::TestFiles)
                .passed(Duration::from_millis(100)),
            ValidationResult::new(ValidatorType::Documentation)
                .passed(Duration::from_millis(100)),
            ValidationResult::new(ValidatorType::Imports)
                .passed(Duration::from_millis(100)),
        );

        let report = generator
            .generate_report(&result, ReportFormat::Console)
            .await;

        assert!(report.is_ok());
        let report_text = report.unwrap();
        assert!(report_text.contains("Structure Validation Report"));
        assert!(report_text.contains("Overall Status"));
    }

    #[tokio::test]
    async fn test_json_report_generation() {
        let generator = DefaultReportGenerator::new();

        let result = StructureValidationResult::new(
            ValidationResult::new(ValidatorType::Workspace)
                .passed(Duration::from_millis(100)),
            ValidationResult::new(ValidatorType::TestFiles)
                .passed(Duration::from_millis(100)),
            ValidationResult::new(ValidatorType::Documentation)
                .passed(Duration::from_millis(100)),
            ValidationResult::new(ValidatorType::Imports)
                .passed(Duration::from_millis(100)),
        );

        let report = generator
            .generate_report(&result, ReportFormat::Json)
            .await;

        assert!(report.is_ok());
        let report_text = report.unwrap();
        assert!(report_text.contains("workspace"));
        assert!(report_text.contains("overall_status"));
    }
}
