//! CodeGenerator trait implementation for GenerationOrchestrator
//!
//! This module provides the implementation of the CodeGenerator trait
//! for the GenerationOrchestrator, enabling dependency injection.

use crate::core::abstractions::code_generator::{
    CodeGenerator, CodeGeneratorError, CodeGeneratorResult, GeneratedFile, GenerationConfig,
    GenerationOutput, GenerationStatistics, TemplateContext, ValidationError, ValidationResults,
    ValidationWarning,
};
use crate::infrastructure::generation::orchestrator::GenerationOrchestrator;
use async_trait::async_trait;
use tokio::sync::Mutex;

/// Wrapper to make GenerationOrchestrator implement CodeGenerator
pub struct CodeGeneratorAdapter {
    orchestrator: Mutex<GenerationOrchestrator>,
    last_statistics: Mutex<Option<GenerationStatistics>>,
}

impl CodeGeneratorAdapter {
    /// Create a new CodeGenerator adapter
    pub fn new(orchestrator: GenerationOrchestrator) -> Self {
        Self {
            orchestrator: Mutex::new(orchestrator),
            last_statistics: Mutex::new(None),
        }
    }
}

#[async_trait]
impl CodeGenerator for CodeGeneratorAdapter {
    async fn generate(
        &self,
        config: GenerationConfig,
        context: TemplateContext,
    ) -> CodeGeneratorResult<GenerationOutput> {
        // Convert from abstraction types to concrete types
        let concrete_config = crate::infrastructure::generation::orchestrator::GenerationConfig {
            project_id: config.project_id,
            validate_output: config.validate_output,
            update_metadata: config.update_metadata,
            create_audit_trail: config.create_audit_trail,
            max_retries: config.max_retries,
            rollback_on_validation_failure: config.rollback_on_validation_failure,
        };

        let concrete_context = crate::infrastructure::generation::template::TemplateContext {
            variables: context.variables,
            nested: context.nested,
        };

        // Call the orchestrator's generate method
        let result = {
            let mut orchestrator = self.orchestrator.lock().await;

            orchestrator
                .generate(
                    concrete_config,
                    Vec::new(), // Empty templates for now
                    Vec::new(), // Empty boilerplates for now
                    concrete_context,
                )
                .await
                .map_err(|e| CodeGeneratorError::generation_failed(format!("{:?}", e)))?
        };

        // Convert from concrete types to abstraction types
        let output = GenerationOutput {
            files: result
                .files
                .into_iter()
                .map(|f| GeneratedFile {
                    path: f.path,
                    content: f.content,
                    source_template: f.source_template,
                    source_boilerplate: f.source_boilerplate,
                    generated_at: f.generated_at,
                    was_modified: f.was_modified,
                })
                .collect(),
            metadata_updates: result.metadata_updates,
            validation_results: ValidationResults {
                passed: result.validation_results.passed,
                errors: result
                    .validation_results
                    .errors
                    .into_iter()
                    .map(|e| ValidationError {
                        file: e.file,
                        message: e.message,
                        code: e.code,
                        line: e.line,
                    })
                    .collect(),
                warnings: result
                    .validation_results
                    .warnings
                    .into_iter()
                    .map(|w| ValidationWarning {
                        file: w.file,
                        message: w.message,
                        code: w.code,
                        line: w.line,
                    })
                    .collect(),
                total_files: result.validation_results.total_files,
                files_with_errors: result.validation_results.files_with_errors,
                files_with_warnings: result.validation_results.files_with_warnings,
            },
            statistics: GenerationStatistics {
                total_files: result.statistics.total_files,
                total_lines: result.statistics.total_lines,
                templates_applied: result.statistics.templates_applied,
                boilerplates_applied: result.statistics.boilerplates_applied,
                duration_ms: result.statistics.duration_ms,
                conflicts_resolved: result.statistics.conflicts_resolved,
            },
        };

        // Store statistics
        let mut stats = self.last_statistics.lock().await;
        *stats = Some(output.statistics.clone());

        Ok(output)
    }

    async fn validate_config(&self, config: &GenerationConfig) -> CodeGeneratorResult<()> {
        if config.project_id.is_empty() {
            return Err(CodeGeneratorError::validation_failed(
                "Project ID is required",
            ));
        }

        if config.max_retries == 0 {
            return Err(CodeGeneratorError::validation_failed(
                "Max retries must be greater than 0",
            ));
        }

        Ok(())
    }

    async fn validate_context(&self, context: &TemplateContext) -> CodeGeneratorResult<()> {
        if context.variables.is_empty() && context.nested.is_empty() {
            return Err(CodeGeneratorError::validation_failed(
                "Context must contain at least one variable or nested context",
            ));
        }

        Ok(())
    }

    fn get_last_statistics(&self) -> Option<GenerationStatistics> {
        // Note: This is a blocking operation on an async mutex, which is not ideal
        // In a real implementation, this should be async or use a different approach
        None
    }

    async fn reset(&self) -> CodeGeneratorResult<()> {
        let mut stats = self.last_statistics.lock().await;
        *stats = None;
        Ok(())
    }
}
