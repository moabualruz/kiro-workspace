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

