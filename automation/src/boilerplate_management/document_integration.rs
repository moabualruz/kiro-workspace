//! Document Collection Integration with Boilerplate Generation
//!
//! Integrates document context provider with boilerplate generation to ensure
//! generated projects include collected business documents in their generation context.

use crate::boilerplate_management::{
    BoilerplateError, BoilerplateResult, GeneratedProject,
};
use crate::document_management::{
    GenerationContextProvider, GenerationContextSummary, GenerationReport,
    DocumentUsage, GenerationStatus, DocumentContext,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Document integration configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentIntegrationConfig {
    /// Whether to include documents in generated project
    pub include_documents: bool,

    /// Whether to generate document context report
    pub generate_report: bool,

    /// Whether to embed document references in generated code
    pub embed_references: bool,

    /// Maximum document size to include (in bytes)
    pub max_document_size: Option<usize>,

    /// Document types to include (empty = all)
    pub included_types: Vec<String>,
}

impl Default for DocumentIntegrationConfig {
    fn default() -> Self {
        DocumentIntegrationConfig {
            include_documents: true,
            generate_report: true,
            embed_references: true,
            max_document_size: Some(10 * 1024 * 1024), // 10MB default
            included_types: Vec::new(),
        }
    }
}

/// Document integration result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentIntegrationResult {
    /// Whether integration was successful
    pub success: bool,

    /// Number of documents included
    pub documents_included: usize,

    /// Number of documents excluded
    pub documents_excluded: usize,

    /// Total document size included (bytes)
    pub total_size: usize,

    /// Generation report if generated
    pub report: Option<GenerationReport>,

    /// Integration errors
    pub errors: Vec<String>,

    /// Integration warnings
    pub warnings: Vec<String>,
}

impl DocumentIntegrationResult {
    /// Create new integration result
    pub fn new() -> Self {
        DocumentIntegrationResult {
            success: true,
            documents_included: 0,
            documents_excluded: 0,
            total_size: 0,
            report: None,
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// Add error
    pub fn add_error(&mut self, error: String) {
        self.errors.push(error);
        self.success = false;
    }

    /// Add warning
    pub fn add_warning(&mut self, warning: String) {
        self.warnings.push(warning);
    }

    /// Get summary
    pub fn get_summary(&self) -> String {
        format!(
            "Document Integration: {} documents included, {} excluded, {} bytes total",
            self.documents_included, self.documents_excluded, self.total_size
        )
    }
}

/// Document integration service
pub struct DocumentIntegrationService {
    context_provider: Arc<dyn GenerationContextProvider>,
}

impl DocumentIntegrationService {
    /// Create new document integration service
    pub fn new(context_provider: Arc<dyn GenerationContextProvider>) -> Self {
        DocumentIntegrationService { context_provider }
    }

    /// Integrate documents with boilerplate generation
    pub async fn integrate_documents(
        &self,
        project_id: &str,
        config: &DocumentIntegrationConfig,
    ) -> BoilerplateResult<DocumentIntegrationResult> {
        let mut result = DocumentIntegrationResult::new();

        // Get documents for generation
        let contexts = self
            .context_provider
            .get_documents_for_generation(project_id)
            .await
            .map_err(|e| BoilerplateError::DocumentIntegration(format!(
                "Failed to retrieve documents: {}",
                e
            )))?;

        if contexts.is_empty() {
            result.add_warning("No documents found for project".to_string());
            return Ok(result);
        }

        // Filter documents based on configuration
        let filtered_contexts = self.filter_documents(&contexts, config);

        // Process each document
        for context in filtered_contexts {
            if !context.is_available {
                result.documents_excluded += 1;
                result.add_warning(format!(
                    "Document {} not available: {}",
                    context.metadata.name,
                    context.error.as_ref().unwrap_or(&"Unknown error".to_string())
                ));
                continue;
            }

            // Check size limit
            if let Some(max_size) = config.max_document_size {
                if context.content.len() > max_size {
                    result.documents_excluded += 1;
                    result.add_warning(format!(
                        "Document {} exceeds size limit ({} > {})",
                        context.metadata.name,
                        context.content.len(),
                        max_size
                    ));
                    continue;
                }
            }

            result.documents_included += 1;
            result.total_size += context.content.len();
        }

        // Generate report if requested
        if config.generate_report {
            let report = self
                .generate_integration_report(project_id, &contexts, &result)
                .await?;
            result.report = Some(report);
        }

        Ok(result)
    }

    /// Filter documents based on configuration
    fn filter_documents(
        &self,
        contexts: &[DocumentContext],
        config: &DocumentIntegrationConfig,
    ) -> Vec<DocumentContext> {
        contexts
            .iter()
            .filter(|ctx| {
                // Filter by type if specified
                if !config.included_types.is_empty() {
                    !config.included_types.contains(&ctx.metadata.document_type)
                } else {
                    true
                }
            })
            .cloned()
            .collect()
    }

    /// Generate integration report
    async fn generate_integration_report(
        &self,
        project_id: &str,
        contexts: &[DocumentContext],
        result: &DocumentIntegrationResult,
    ) -> BoilerplateResult<GenerationReport> {
        let mut report = GenerationReport::new(project_id.to_string());

        // Get context summary
        let summary = self
            .context_provider
            .get_context_summary(project_id)
            .await
            .map_err(|e| BoilerplateError::DocumentIntegration(format!(
                "Failed to get context summary: {}",
                e
            )))?;

        report.set_context_summary(summary);

        // Add document usage
        for context in contexts {
            let usage = if context.is_available {
                DocumentUsage::new(&context.metadata)
            } else {
                DocumentUsage::error(
                    &context.metadata,
                    context.error.as_ref().unwrap_or(&"Unknown error".to_string()).clone(),
                )
            };
            report.add_document_usage(usage);
        }

        // Set report status
        let status = if result.errors.is_empty() {
            if result.warnings.is_empty() {
                GenerationStatus::Success
            } else {
                GenerationStatus::SuccessWithWarnings
            }
        } else {
            GenerationStatus::Failed
        };

        report.set_status(status);
        report.total_files_generated = result.documents_included;
        report.files_with_context = result.documents_included;

        Ok(report)
    }

    /// Add documents to generated project
    pub async fn add_documents_to_project(
        &self,
        project_id: &str,
        project: &mut GeneratedProject,
        config: &DocumentIntegrationConfig,
    ) -> BoilerplateResult<()> {
        if !config.include_documents {
            return Ok(());
        }

        // Get documents for generation
        let contexts = self
            .context_provider
            .get_documents_for_generation(project_id)
            .await
            .map_err(|e| BoilerplateError::DocumentIntegration(format!(
                "Failed to retrieve documents: {}",
                e
            )))?;

        if contexts.is_empty() {
            return Ok(());
        }

        // Create documents directory in project
        project.structure.directories.push("docs/business-documents".to_string());

        // Add each document to project
        for context in contexts {
            if !context.is_available {
                continue;
            }

            // Check size limit
            if let Some(max_size) = config.max_document_size {
                if context.content.len() > max_size {
                    continue;
                }
            }

            // Add document file to project
            let file_path = format!(
                "docs/business-documents/{}",
                context.metadata.name
            );

            project.documentation_files.push(crate::boilerplate_management::DocumentationFile {
                path: file_path,
                content: context.content.clone(),
            });
        }

        Ok(())
    }

    /// Get document context for generation
    pub async fn get_generation_context(
        &self,
        project_id: &str,
    ) -> BoilerplateResult<String> {
        let contexts = self
            .context_provider
            .get_documents_for_generation(project_id)
            .await
            .map_err(|e| BoilerplateError::DocumentIntegration(format!(
                "Failed to retrieve documents: {}",
                e
            )))?;

        Ok(self.context_provider.format_for_generation(&contexts))
    }

    /// Get context summary
    pub async fn get_context_summary(
        &self,
        project_id: &str,
    ) -> BoilerplateResult<GenerationContextSummary> {
        self.context_provider
            .get_context_summary(project_id)
            .await
            .map_err(|e| BoilerplateError::DocumentIntegration(format!(
                "Failed to get context summary: {}",
                e
            )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_management::{
        storage::MemoryStorage, audit::InMemoryAuditLogger, DefaultDocumentManagementService,
        DefaultGenerationContextProvider,
    };

    fn create_test_service() -> (
        DocumentIntegrationService,
        Arc<dyn GenerationContextProvider>,
    ) {
        let storage = Arc::new(MemoryStorage::new());
        let audit_logger = Arc::new(InMemoryAuditLogger::new());
        let doc_service = Arc::new(DefaultDocumentManagementService::new(
            storage,
            audit_logger,
        ));
        let context_provider = Arc::new(DefaultGenerationContextProvider::new(doc_service));
        let service = DocumentIntegrationService::new(context_provider.clone());
        (service, context_provider)
    }

    #[tokio::test]
    async fn test_integrate_documents_empty() {
        let (service, _provider) = create_test_service();
        let config = DocumentIntegrationConfig::default();

        let result = service
            .integrate_documents("proj-1", &config)
            .await
            .unwrap();

        assert!(result.success);
        assert_eq!(result.documents_included, 0);
    }

    #[test]
    fn test_document_integration_config_default() {
        let config = DocumentIntegrationConfig::default();

        assert!(config.include_documents);
        assert!(config.generate_report);
        assert!(config.embed_references);
        assert_eq!(config.max_document_size, Some(10 * 1024 * 1024));
        assert!(config.included_types.is_empty());
    }

    #[test]
    fn test_document_integration_result_creation() {
        let result = DocumentIntegrationResult::new();

        assert!(result.success);
        assert_eq!(result.documents_included, 0);
        assert_eq!(result.documents_excluded, 0);
        assert_eq!(result.total_size, 0);
        assert!(result.errors.is_empty());
        assert!(result.warnings.is_empty());
    }

    #[test]
    fn test_document_integration_result_add_error() {
        let mut result = DocumentIntegrationResult::new();

        result.add_error("Test error".to_string());

        assert!(!result.success);
        assert_eq!(result.errors.len(), 1);
    }

    #[test]
    fn test_document_integration_result_add_warning() {
        let mut result = DocumentIntegrationResult::new();

        result.add_warning("Test warning".to_string());

        assert!(result.success);
        assert_eq!(result.warnings.len(), 1);
    }

    #[test]
    fn test_document_integration_result_summary() {
        let mut result = DocumentIntegrationResult::new();
        result.documents_included = 5;
        result.documents_excluded = 2;
        result.total_size = 1024;

        let summary = result.get_summary();

        assert!(summary.contains("5 documents included"));
        assert!(summary.contains("2 excluded"));
        assert!(summary.contains("1024 bytes"));
    }

    #[tokio::test]
    async fn test_get_generation_context() {
        let (service, _provider) = create_test_service();

        let context = service
            .get_generation_context("proj-1")
            .await
            .unwrap();

        assert!(!context.is_empty());
    }

    #[tokio::test]
    async fn test_get_context_summary() {
        let (service, _provider) = create_test_service();

        let summary = service
            .get_context_summary("proj-1")
            .await
            .unwrap();

        assert_eq!(summary.total_documents, 0);
    }
}
