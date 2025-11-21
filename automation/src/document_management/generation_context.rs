//! Generation Context Provider
//!
//! Provides document context for code generation system.
//! Retrieves documents from project metadata and formats them for use by the generation system.
//! Includes fallback handling for graceful degradation when documents are unavailable.

use crate::document_management::{
    DocumentManagementService, DocumentMetadata, DocumentResult, FallbackContext, FallbackContextHandler,
    DefaultFallbackContextHandler, DocumentErrorRecovery,
};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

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

/// Context quality indicator
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContextQuality {
    /// Excellent - all documents available and valid
    Excellent,
    /// Good - most documents available
    Good,
    /// Fair - some documents missing or failed
    Fair,
    /// Poor - few documents available
    Poor,
    /// Fallback - using default context
    Fallback,
}

impl ContextQuality {
    /// Get quality score (0-100)
    pub fn score(&self) -> u32 {
        match self {
            ContextQuality::Excellent => 100,
            ContextQuality::Good => 75,
            ContextQuality::Fair => 50,
            ContextQuality::Poor => 25,
            ContextQuality::Fallback => 0,
        }
    }

    /// Get human-readable description
    pub fn description(&self) -> &'static str {
        match self {
            ContextQuality::Excellent => "All documents available and valid",
            ContextQuality::Good => "Most documents available",
            ContextQuality::Fair => "Some documents missing or failed",
            ContextQuality::Poor => "Few documents available",
            ContextQuality::Fallback => "Using default context",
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

    /// Context quality indicator
    pub quality: ContextQuality,

    /// User guidance on context quality
    pub quality_guidance: String,

    /// Recommendations for improving context
    pub recommendations: Vec<String>,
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
            quality: ContextQuality::Fallback,
            quality_guidance: "No documents available. Using default context.".to_string(),
            recommendations: vec![
                "Upload business documents to improve code generation quality".to_string(),
                "Include requirements, diagrams, and specifications".to_string(),
            ],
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
            fallback_reason: Some(reason.clone()),
            quality: ContextQuality::Fallback,
            quality_guidance: format!("Using fallback context: {}", reason),
            recommendations: vec![
                "Resolve document retrieval issues".to_string(),
                "Upload missing business documents".to_string(),
                "Re-run generation after fixing issues".to_string(),
            ],
        }
    }

    /// Calculate quality based on document availability
    pub fn calculate_quality(&mut self) {
        if self.used_fallback {
            self.quality = ContextQuality::Fallback;
            self.quality_guidance = "Using fallback context. Generated code may not align with business requirements.".to_string();
            return;
        }

        if self.total_documents == 0 {
            self.quality = ContextQuality::Fallback;
            self.quality_guidance = "No documents available. Using default context.".to_string();
            self.recommendations = vec![
                "Upload business documents to improve code generation quality".to_string(),
                "Include requirements, diagrams, and specifications".to_string(),
            ];
            return;
        }

        let availability_ratio = self.available_documents as f64 / self.total_documents as f64;

        self.quality = match availability_ratio {
            r if r >= 0.95 => ContextQuality::Excellent,
            r if r >= 0.75 => ContextQuality::Good,
            r if r >= 0.50 => ContextQuality::Fair,
            r if r > 0.0 => ContextQuality::Poor,
            _ => ContextQuality::Fallback,
        };

        self.quality_guidance = format!(
            "Context quality: {} ({} of {} documents available)",
            self.quality.description(),
            self.available_documents,
            self.total_documents
        );

        // Generate recommendations based on quality
        self.recommendations.clear();

        match self.quality {
            ContextQuality::Excellent => {
                self.recommendations.push("Excellent context quality. Generated code should align well with requirements.".to_string());
            }
            ContextQuality::Good => {
                self.recommendations.push("Good context quality. Consider uploading missing documents for better results.".to_string());
                if self.failed_documents > 0 {
                    self.recommendations.push(format!("Fix {} document retrieval errors", self.failed_documents));
                }
            }
            ContextQuality::Fair => {
                self.recommendations.push("Fair context quality. Upload more documents to improve code generation.".to_string());
                self.recommendations.push("Review generated code carefully for alignment with requirements.".to_string());
            }
            ContextQuality::Poor => {
                self.recommendations.push("Poor context quality. Upload more documents before generating code.".to_string());
                self.recommendations.push("Consider collecting requirements, diagrams, and specifications.".to_string());
            }
            ContextQuality::Fallback => {
                self.recommendations.push("Using fallback context. Upload documents to improve generation quality.".to_string());
            }
        }
    }

    /// Get user guidance message
    pub fn get_user_guidance(&self) -> String {
        format!(
            "Context Quality: {}\n\n{}\n\nRecommendations:\n{}",
            self.quality.description(),
            self.quality_guidance,
            self.recommendations
                .iter()
                .enumerate()
                .map(|(i, r)| format!("{}. {}", i + 1, r))
                .collect::<Vec<_>>()
                .join("\n")
        )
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

    /// Get fallback context when documents are unavailable
    fn get_fallback_context(&self, project_id: &str) -> FallbackContext;

    /// Get user notification for fallback context
    fn get_fallback_notification(&self, project_id: &str) -> Option<String>;

    /// Get context quality guidance
    fn get_context_quality_guidance(&self, summary: &GenerationContextSummary) -> String;
}

/// Default generation context provider implementation
pub struct DefaultGenerationContextProvider {
    document_service: std::sync::Arc<dyn DocumentManagementService>,
    fallback_handler: std::sync::Arc<dyn FallbackContextHandler>,
}

impl DefaultGenerationContextProvider {
    /// Create new generation context provider
    pub fn new(document_service: std::sync::Arc<dyn DocumentManagementService>) -> Self {
        DefaultGenerationContextProvider {
            document_service,
            fallback_handler: std::sync::Arc::new(DefaultFallbackContextHandler::new()),
        }
    }

    /// Create with custom fallback handler
    pub fn with_fallback_handler(
        document_service: std::sync::Arc<dyn DocumentManagementService>,
        fallback_handler: std::sync::Arc<dyn FallbackContextHandler>,
    ) -> Self {
        DefaultGenerationContextProvider {
            document_service,
            fallback_handler,
        }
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

    /// Handle document retrieval error with fallback
    fn handle_retrieval_error(&self, project_id: &str, error: &str) -> FallbackContext {
        self.fallback_handler
            .handle_retrieval_error(project_id, error)
    }

    /// Handle processing error with fallback
    fn handle_processing_error(&self, project_id: &str, error: &str) -> FallbackContext {
        self.fallback_handler
            .handle_processing_error(project_id, error)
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
            let mut summary = GenerationContextSummary::fallback(
                "No documents available for project".to_string(),
            );
            summary.calculate_quality();
            return Ok(summary);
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
        summary.used_fallback = false;

        // Calculate quality based on availability
        summary.calculate_quality();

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

    fn get_fallback_context(&self, project_id: &str) -> FallbackContext {
        self.fallback_handler
            .handle_no_documents(project_id)
    }

    fn get_fallback_notification(&self, project_id: &str) -> Option<String> {
        let context = self.get_fallback_context(project_id);
        context.get_notification()
    }

    fn get_context_quality_guidance(&self, summary: &GenerationContextSummary) -> String {
        summary.get_user_guidance()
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

    #[test]
    fn test_context_quality_excellent() {
        let mut summary = GenerationContextSummary::new();
        summary.total_documents = 5;
        summary.available_documents = 5;
        summary.failed_documents = 0;
        summary.calculate_quality();

        assert_eq!(summary.quality, ContextQuality::Excellent);
        assert_eq!(summary.quality.score(), 100);
        assert!(summary.quality_guidance.contains("All documents available and valid"));
    }

    #[test]
    fn test_context_quality_good() {
        let mut summary = GenerationContextSummary::new();
        summary.total_documents = 10;
        summary.available_documents = 8;
        summary.failed_documents = 2;
        summary.calculate_quality();

        assert_eq!(summary.quality, ContextQuality::Good);
        assert_eq!(summary.quality.score(), 75);
        assert!(summary.quality_guidance.contains("Most documents available"));
    }

    #[test]
    fn test_context_quality_fair() {
        let mut summary = GenerationContextSummary::new();
        summary.total_documents = 10;
        summary.available_documents = 5;
        summary.failed_documents = 5;
        summary.calculate_quality();

        assert_eq!(summary.quality, ContextQuality::Fair);
        assert_eq!(summary.quality.score(), 50);
        assert!(summary.quality_guidance.contains("Some documents missing or failed"));
    }

    #[test]
    fn test_context_quality_poor() {
        let mut summary = GenerationContextSummary::new();
        summary.total_documents = 10;
        summary.available_documents = 2;
        summary.failed_documents = 8;
        summary.calculate_quality();

        assert_eq!(summary.quality, ContextQuality::Poor);
        assert_eq!(summary.quality.score(), 25);
        assert!(summary.quality_guidance.contains("Few documents available"));
    }

    #[test]
    fn test_context_quality_fallback() {
        let summary = GenerationContextSummary::fallback("No documents".to_string());

        assert_eq!(summary.quality, ContextQuality::Fallback);
        assert_eq!(summary.quality.score(), 0);
        assert!(summary.used_fallback);
    }

    #[test]
    fn test_user_guidance_generation() {
        let mut summary = GenerationContextSummary::new();
        summary.total_documents = 5;
        summary.available_documents = 5;
        summary.failed_documents = 0;
        summary.calculate_quality();

        let guidance = summary.get_user_guidance();

        assert!(guidance.contains("Excellent"));
        assert!(guidance.contains("Recommendations"));
        assert!(!guidance.is_empty());
    }

    #[tokio::test]
    async fn test_fallback_context_retrieval() {
        let (provider, _service) = create_test_provider();

        let fallback = provider.get_fallback_context("proj-1");

        assert!(!fallback.content.is_empty());
        assert!(fallback.notify_user);
        assert!(!fallback.notification.is_empty());
    }

    #[tokio::test]
    async fn test_fallback_notification() {
        let (provider, _service) = create_test_provider();

        let notification = provider.get_fallback_notification("proj-1");

        assert!(notification.is_some());
        assert!(notification.unwrap().contains("No business documents"));
    }

    #[tokio::test]
    async fn test_context_quality_guidance() {
        let (provider, _service) = create_test_provider();

        let mut summary = GenerationContextSummary::new();
        summary.total_documents = 5;
        summary.available_documents = 5;
        summary.failed_documents = 0;
        summary.calculate_quality();

        let guidance = provider.get_context_quality_guidance(&summary);

        assert!(guidance.contains("Excellent"));
        assert!(guidance.contains("Recommendations"));
    }
}
