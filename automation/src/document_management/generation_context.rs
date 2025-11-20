//! Generation Context Provider
//!
//! Provides document context for code generation system.
//! Retrieves documents from project metadata and formats them for use by the generation system.

use crate::document_management::{
    DocumentContent, DocumentManagementService, DocumentMetadata, DocumentResult, DocumentError,
};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Document context for generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentContext {
    /// Document metadata
    pub metadata: DocumentMetadata,

    /// Document content
    pub content: String,

    /// Whether content is available
    pub is_available: bool,

    /// Error message if content is not available
    pub error: Option<String>,
}

impl DocumentContext {
    /// Create new document context
    pub fn new(metadata: DocumentMetadata, content: String) -> Self {
        DocumentContext {
            metadata,
            content,
            is_available: true,
            error: None,
        }
    }

    /// Create error context
    pub fn error(metadata: DocumentMetadata, error: String) -> Self {
        DocumentContext {
            metadata,
            content: String::new(),
            is_available: false,
            error: Some(error),
        }
    }
}

/// Generation context summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationContextSummary {
    /// Total documents available
    pub total_documents: usize,

    /// Documents successfully retrieved
    pub available_documents: usize,

    /// Documents with errors
    pub failed_documents: usize,

    /// Total content size in bytes
    pub total_size: usize,

    /// Document types included
    pub document_types: Vec<String>,

    /// Whether fallback context was used
    pub used_fallback: bool,

    /// Fallback reason if applicable
    pub fallback_reason: Option<String>,
}

impl GenerationContextSummary {
    /// Create new summary
    pub fn new() -> Self {
        GenerationContextSummary {
            total_documents: 0,
            available_documents: 0,
            failed_documents: 0,
            total_size: 0,
            document_types: Vec::new(),
            used_fallback: false,
            fallback_reason: None,
        }
    }

    /// Create fallback summary
    pub fn fallback(reason: String) -> Self {
        GenerationContextSummary {
            total_documents: 0,
            available_documents: 0,
            failed_documents: 0,
            total_size: 0,
            document_types: Vec::new(),
            used_fallback: true,
            fallback_reason: Some(reason),
        }
    }
}

/// Generation context provider trait
#[async_trait]
pub trait GenerationContextProvider: Send + Sync {
    /// Get documents for generation
    async fn get_documents_for_generation(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DocumentContext>>;

    /// Get generation context summary
    async fn get_context_summary(
        &self,
        project_id: &str,
    ) -> DocumentResult<GenerationContextSummary>;

    /// Format documents for generation system
    fn format_for_generation(&self, contexts: &[DocumentContext]) -> String;

    /// Get default context when no documents available
    fn get_default_context(&self) -> String;
}

/// Default generation context provider implementation
pub struct DefaultGenerationContextProvider {
    document_service: std::sync::Arc<dyn DocumentManagementService>,
}

impl DefaultGenerationContextProvider {
    /// Create new generation context provider
    pub fn new(document_service: std::sync::Arc<dyn DocumentManagementService>) -> Self {
        DefaultGenerationContextProvider { document_service }
    }

    /// Log context retrieval
    fn log_context_retrieval(project_id: &str, success: bool, count: usize) {
        if success {
            eprintln!(
                "[INFO] Successfully retrieved {} documents for generation context (project: {})",
                count, project_id
            );
        } else {
            eprintln!(
                "[WARN] Failed to retrieve some documents for generation context (project: {})",
                project_id
            );
        }
    }

    /// Log fallback usage
    fn log_fallback_usage(project_id: &str, reason: &str) {
        eprintln!(
            "[INFO] Using fallback generation context for project {} (reason: {})",
            project_id, reason
        );
    }
}

#[async_trait]
impl GenerationContextProvider for DefaultGenerationContextProvider {
    async fn get_documents_for_generation(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DocumentContext>> {
        // Get all documents for project
        let metadata_list = self
            .document_service
            .list_documents(project_id)
            .await?;

        if metadata_list.is_empty() {
            Self::log_fallback_usage(project_id, "No documents found for project");
            return Ok(Vec::new());
        }

        let mut contexts = Vec::new();
        let mut failed_count = 0;

        // Retrieve content for each document
        for metadata in metadata_list {
            match self.document_service.get_document(&metadata.id).await {
                Ok(doc_content) => {
                    // Convert bytes to string
                    match String::from_utf8(doc_content.content) {
                        Ok(content_str) => {
                            contexts.push(DocumentContext::new(metadata, content_str));
                        }
                        Err(e) => {
                            eprintln!(
                                "[WARN] Failed to decode document content as UTF-8 (document_id: {}, error: {})",
                                metadata.id, e
                            );
                            failed_count += 1;
                            contexts.push(DocumentContext::error(
                                metadata,
                                format!("Failed to decode content: {}", e),
                            ));
                        }
                    }
                }
                Err(e) => {
                    eprintln!(
                        "[WARN] Failed to retrieve document content (document_id: {}, error: {})",
                        metadata.id, e
                    );
                    failed_count += 1;
                    contexts.push(DocumentContext::error(
                        metadata,
                        format!("Failed to retrieve: {}", e),
                    ));
                }
            }
        }

        let success = failed_count == 0;
        Self::log_context_retrieval(project_id, success, contexts.len());

        Ok(contexts)
    }

    async fn get_context_summary(
        &self,
        project_id: &str,
    ) -> DocumentResult<GenerationContextSummary> {
        let contexts = self.get_documents_for_generation(project_id).await?;

        if contexts.is_empty() {
            return Ok(GenerationContextSummary::fallback(
                "No documents available for project".to_string(),
            ));
        }

        let mut summary = GenerationContextSummary::new();
        summary.total_documents = contexts.len();

        let mut document_types = std::collections::HashSet::new();

        for context in &contexts {
            if context.is_available {
                summary.available_documents += 1;
                summary.total_size += context.content.len();
            } else {
                summary.failed_documents += 1;
            }

            document_types.insert(context.metadata.document_type.clone());
        }

        summary.document_types = document_types.into_iter().collect();
        summary.document_types.sort();

        Ok(summary)
    }

    fn format_for_generation(&self, contexts: &[DocumentContext]) -> String {
        if contexts.is_empty() {
            return self.get_default_context();
        }

        let mut formatted = String::new();
        formatted.push_str("# Generation Context - Business Documents\n\n");
        formatted.push_str(&format!("Total Documents: {}\n\n", contexts.len()));

        for (idx, context) in contexts.iter().enumerate() {
            formatted.push_str(&format!("## Document {}: {}\n", idx + 1, context.metadata.name));
            formatted.push_str(&format!("Type: {}\n", context.metadata.document_type));
            formatted.push_str(&format!("Size: {} bytes\n", context.metadata.size));
            formatted.push_str(&format!("Uploaded: {}\n", context.metadata.uploaded_at));

            if context.is_available {
                formatted.push_str("\n### Content\n\n");
                formatted.push_str(&context.content);
            } else {
                formatted.push_str("\n### Error\n\n");
                if let Some(error) = &context.error {
                    formatted.push_str(&format!("Failed to retrieve: {}\n", error));
                }
            }

            formatted.push_str("\n---\n\n");
        }

        formatted
    }

    fn get_default_context(&self) -> String {
        r#"# Generation Context - Default

No business documents are available for this project.

## Recommendations

1. Upload business documents to provide context for code generation
2. Supported document types:
   - Requirements: Project requirements and specifications
   - Diagrams: Architecture and design diagrams
   - Specifications: API and system specifications
   - Samples: Sample code and implementations
   - Patterns: Design patterns and best practices

3. Generated code will use default templates and patterns

## Next Steps

- Collect business documents for your project
- Re-run generation with document context
- Review and refine generated code based on your requirements
"#
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_management::{
        storage::MemoryStorage, audit::InMemoryAuditLogger, DefaultDocumentManagementService,
    };

    fn create_test_provider() -> (
        DefaultGenerationContextProvider,
        std::sync::Arc<dyn DocumentManagementService>,
    ) {
        let storage = std::sync::Arc::new(MemoryStorage::new());
        let audit_logger = std::sync::Arc::new(InMemoryAuditLogger::new());
        let service = std::sync::Arc::new(DefaultDocumentManagementService::new(
            storage,
            audit_logger,
        ));
        let provider = DefaultGenerationContextProvider::new(service.clone());
        (provider, service)
    }

    #[tokio::test]
    async fn test_get_documents_for_generation_empty() {
        let (provider, _service) = create_test_provider();

        let contexts = provider
            .get_documents_for_generation("proj-1")
            .await
            .unwrap();

        assert_eq!(contexts.len(), 0);
    }

    #[tokio::test]
    async fn test_get_documents_for_generation_with_documents() {
        let (provider, service) = create_test_provider();

        // Upload test documents
        service
            .upload_document(
                "proj-1",
                "requirements.md",
                "requirement",
                "text/markdown",
                b"# Requirements\n\nTest requirements",
                "user-1",
            )
            .await
            .unwrap();

        service
            .upload_document(
                "proj-1",
                "design.md",
                "specification",
                "text/markdown",
                b"# Design\n\nTest design",
                "user-1",
            )
            .await
            .unwrap();

        let contexts = provider
            .get_documents_for_generation("proj-1")
            .await
            .unwrap();

        assert_eq!(contexts.len(), 2);
        assert!(contexts[0].is_available);
        assert!(contexts[1].is_available);
    }

    #[tokio::test]
    async fn test_get_context_summary() {
        let (provider, service) = create_test_provider();

        service
            .upload_document(
                "proj-1",
                "requirements.md",
                "requirement",
                "text/markdown",
                b"# Requirements",
                "user-1",
            )
            .await
            .unwrap();

        let summary = provider
            .get_context_summary("proj-1")
            .await
            .unwrap();

        assert_eq!(summary.total_documents, 1);
        assert_eq!(summary.available_documents, 1);
        assert_eq!(summary.failed_documents, 0);
        assert!(!summary.used_fallback);
    }

    #[tokio::test]
    async fn test_format_for_generation_empty() {
        let (provider, _service) = create_test_provider();

        let formatted = provider.format_for_generation(&[]);

        assert!(formatted.contains("Default"));
        assert!(formatted.contains("No business documents"));
    }

    #[test]
    fn test_get_default_context() {
        let (provider, _service) = create_test_provider();

        let default = provider.get_default_context();

        assert!(default.contains("Default"));
        assert!(default.contains("No business documents"));
        assert!(default.contains("Requirements"));
    }
}
