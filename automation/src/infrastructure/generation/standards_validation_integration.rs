//! Standards Validation Integration with Generation Orchestrator
//!
//! This module provides integration points for standards validation
//! within the code generation pipeline.

use crate::infrastructure::generation::{
    GeneratedFile, GenerationConfig, GenerationError, GenerationOutput, GenerationResult,
    GenerationStage, GenerationStatistics, PipelineValidationResult, StandardsValidationPipeline,
    ValidationError, ValidationResults, ValidationWarning,
};
use crate::infrastructure::standards::{
    GenerationBlockerConfig, StandardsValidator, StandardDefinition, StandardViolation,
    StandardRuleDefinition, StandardsEnforcementResult,
};
use std::collections::HashMap;
use std::sync::Arc;

/// Integration point for standards validation in generation pipeline
pub struct StandardsValidationIntegration {
    /// Standards validation pipeline
    pipeline: StandardsValidationPipeline,
}

impl StandardsValidationIntegration {
    /// Create a new standards validation integration
    pub fn new(
        validator: Arc<dyn StandardsValidator>,
        blocker_config: GenerationBlockerConfig,
    ) -> Self {
        Self {
            pipeline: StandardsValidationPipeline::new(validator, blocker_config),
        }
    }

    /// Create with default configuration
    pub fn with_defaults(validator: Arc<dyn StandardsValidator>) -> Self {
        Self {
            pipeline: StandardsValidationPipeline::with_defaults(validator),
        }
    }

    /// Validate generated files and return results
    pub fn validate_generated_files(
        &self,
        files: &[GeneratedFile],
    ) -> GenerationResult<PipelineValidationResult> {
        self.pipeline.validate_files(files)
    }

    /// Check if generation should be blocked
    pub fn should_block_generation(&self, result: &PipelineValidationResult) -> bool {
        self.pipeline.should_block_generation(result)
    }

    /// Get error message for blocked generation
    pub fn get_error_message(&self, result: &PipelineValidationResult) -> String {
        self.pipeline.get_error_message(result)
    }

    /// Generate violation report
    pub fn generate_report(&self, result: &PipelineValidationResult) -> String {
        self.pipeline.generate_violation_report(result)
    }

    /// Convert pipeline validation result to generation validation results
    pub fn to_validation_results(
        &self,
        pipeline_result: &PipelineValidationResult,
    ) -> ValidationResults {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        for violation in &pipeline_result.violations {
            let error = ValidationError {
                file: violation.location.file.clone(),
                message: violation.message.clone(),
                code: violation.rule_id.clone(),
                line: Some(violation.location.line),
            };

            match violation.severity {
                crate::infrastructure::standards::ViolationSeverity::Critical
                | crate::infrastructure::standards::ViolationSeverity::Error => {
                    errors.push(error);
                }
                crate::infrastructure::standards::ViolationSeverity::Warning => {
                    warnings.push(ValidationWarning {
                        file: violation.location.file.clone(),
                        message: violation.message.clone(),
                        code: violation.rule_id.clone(),
                        line: Some(violation.location.line),
                    });
                }
                crate::infrastructure::standards::ViolationSeverity::Info => {
                    warnings.push(ValidationWarning {
                        file: violation.location.file.clone(),
                        message: violation.message.clone(),
                        code: violation.rule_id.clone(),
                        line: Some(violation.location.line),
                    });
                }
            }
        }

        ValidationResults {
            passed: pipeline_result.passed,
            errors,
            warnings,
            total_files: pipeline_result.total_files,
            files_with_errors: pipeline_result.files_with_violations,
            files_with_warnings: pipeline_result.files_with_violations,
        }
    }

    /// Create generation output with standards validation results
    pub fn create_generation_output(
        &self,
        files: Vec<GeneratedFile>,
        metadata_updates: HashMap<String, serde_json::Value>,
        pipeline_result: &PipelineValidationResult,
        statistics: GenerationStatistics,
    ) -> GenerationOutput {
        let validation_results = self.to_validation_results(pipeline_result);

        GenerationOutput {
            files,
            metadata_updates,
            validation_results,
            statistics,
        }
    }

    /// Integrate standards validation into generation pipeline
    ///
    /// This method should be called after boilerplate application
    /// and before metadata update in the generation orchestrator.
    pub fn integrate_into_pipeline(
        &self,
        generated_files: &[GeneratedFile],
        config: &GenerationConfig,
    ) -> GenerationResult<PipelineValidationResult> {
        // Validate generated files
        let validation_result = self.validate_generated_files(generated_files)?;

        // Check if generation should be blocked
        if self.should_block_generation(&validation_result) && config.rollback_on_validation_failure
        {
            let error_message = self.get_error_message(&validation_result);
            return Err(GenerationError::ValidationFailed(error_message));
        }

        Ok(validation_result)
    }
}

/// Extension trait for GenerationOrchestrator to add standards validation
pub trait StandardsValidationExtension {
    /// Validate standards for generated files
    fn validate_standards(
        &self,
        files: &[GeneratedFile],
        config: &GenerationConfig,
    ) -> GenerationResult<PipelineValidationResult>;

    /// Get stage for standards validation
    fn get_standards_validation_stage() -> GenerationStage {
        // Standards validation happens after output validation
        // but before metadata update
        GenerationStage::OutputValidation
    }
}


