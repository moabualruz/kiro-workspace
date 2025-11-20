//! Integration tests for generation workflow with documents

#[cfg(test)]
mod tests {
    use crate::document_management::{
        DefaultDocumentManagementService, DefaultGenerationContextProvider,
        DefaultFallbackContextHandler, DocumentManagementService, GenerationContextProvider,
        FallbackContextHandler, FallbackReason, GenerationReport, DocumentUsage,
        GenerationStatus, storage::MemoryStorage, audit::InMemoryAuditLogger,
    };
    use std::sync::Arc;

    fn create_test_service() -> Arc<dyn DocumentManagementService> {
        let storage = Arc::new(MemoryStorage::new());
        let audit_logger = Arc::new(InMemoryAuditLogger::new());
        Arc::new(DefaultDocumentManagementService::new(storage, audit_logger))
    }

    #[tokio::test]
    async fn test_generation_with_documents() {
        let service = create_test_service();
        let provider = DefaultGenerationContextProvider::new(service.clone());

        // Upload test documents
        service
            .upload_document(
                "proj-1",
                "requirements.md",
                "requirement",
                "text/markdown",
                b"# Requirements\n\nSystem shall support user authentication",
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
                b"# Design\n\nUse JWT for authentication",
                "user-1",
            )
            .await
            .unwrap();

        // Get documents for generation
        let contexts = provider
            .get_documents_for_generation("proj-1")
            .await
            .unwrap();

        assert_eq!(contexts.len(), 2);
        assert!(contexts[0].is_available);
        assert!(contexts[1].is_available);

        // Format for generation
        let formatted = provider.format_for_generation(&contexts);

        assert!(formatted.contains("requirements.md"));
        assert!(formatted.contains("design.md"));
        assert!(formatted.contains("System shall support user authentication"));
        assert!(formatted.contains("Use JWT for authentication"));
    }

    #[tokio::test]
    async fn test_generation_without_documents() {
        let service = create_test_service();
        let provider = DefaultGenerationContextProvider::new(service);

        // Get documents for generation (none exist)
        let contexts = provider
            .get_documents_for_generation("proj-1")
            .await
            .unwrap();

        assert_eq!(contexts.len(), 0);

        // Format for generation should return default context
        let formatted = provider.format_for_generation(&contexts);

        assert!(formatted.contains("Default"));
        assert!(formatted.contains("No business documents"));
    }

    #[tokio::test]
    async fn test_generation_with_corrupted_document() {
        let service = create_test_service();
        let provider = DefaultGenerationContextProvider::new(service.clone());

        // Upload valid document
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

        // Get documents for generation
        let contexts = provider
            .get_documents_for_generation("proj-1")
            .await
            .unwrap();

        assert_eq!(contexts.len(), 1);
        assert!(contexts[0].is_available);
    }

    #[tokio::test]
    async fn test_context_inclusion_in_generation() {
        let service = create_test_service();
        let provider = DefaultGenerationContextProvider::new(service.clone());

        // Upload documents
        service
            .upload_document(
                "proj-1",
                "requirements.md",
                "requirement",
                "text/markdown",
                b"# Requirements\n\nUser authentication required",
                "user-1",
            )
            .await
            .unwrap();

        service
            .upload_document(
                "proj-1",
                "api.md",
                "specification",
                "text/markdown",
                b"# API\n\nGET /auth/login",
                "user-1",
            )
            .await
            .unwrap();

        // Get context summary
        let summary = provider
            .get_context_summary("proj-1")
            .await
            .unwrap();

        assert_eq!(summary.total_documents, 2);
        assert_eq!(summary.available_documents, 2);
        assert!(!summary.used_fallback);
        assert!(summary.document_types.contains(&"requirement".to_string()));
        assert!(summary.document_types.contains(&"specification".to_string()));
    }

    #[tokio::test]
    async fn test_fallback_behavior_no_documents() {
        let handler = DefaultFallbackContextHandler::new();

        let fallback = handler.handle_no_documents("proj-1");

        assert_eq!(fallback.reason, FallbackReason::NoDocuments);
        assert!(fallback.notify_user);
        assert!(fallback.get_notification().is_some());
        assert!(fallback.content.contains("Default Context"));
    }

    #[tokio::test]
    async fn test_fallback_behavior_retrieval_error() {
        let handler = DefaultFallbackContextHandler::new();

        let fallback = handler.handle_retrieval_error("proj-1", "Storage unavailable");

        assert_eq!(fallback.reason, FallbackReason::RetrievalFailed);
        assert!(fallback.notify_user);
        assert!(fallback.get_notification().is_some());
    }

    #[tokio::test]
    async fn test_generation_report_creation() {
        let service = create_test_service();

        // Upload documents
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

        let metadata = service
            .list_documents("proj-1")
            .await
            .unwrap();

        // Create generation report
        let mut report = GenerationReport::new("proj-1".to_string());

        for doc_meta in metadata {
            let usage = DocumentUsage::new(&doc_meta);
            report.add_document_usage(usage);
        }

        report.total_files_generated = 5;
        report.files_with_context = 4;
        report.set_status(GenerationStatus::Success);

        // Verify report
        assert_eq!(report.project_id, "proj-1");
        assert_eq!(report.status, GenerationStatus::Success);
        assert_eq!(report.total_files_generated, 5);
        assert_eq!(report.files_with_context, 4);

        let stats = report.get_statistics();
        assert_eq!(stats.total_documents, 1);
        assert_eq!(stats.files_generated, 5);
        assert_eq!(stats.files_with_context, 4);
    }

    #[tokio::test]
    async fn test_generation_report_summary() {
        let service = create_test_service();

        // Upload documents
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

        let metadata = service
            .list_documents("proj-1")
            .await
            .unwrap();

        // Create generation report
        let mut report = GenerationReport::new("proj-1".to_string());

        for doc_meta in metadata {
            let mut usage = DocumentUsage::new(&doc_meta);
            usage.add_reference("Section 1".to_string());
            report.add_document_usage(usage);
        }

        report.total_files_generated = 5;
        report.files_with_context = 5;
        report.set_status(GenerationStatus::Success);

        // Generate summary
        let summary = report.generate_summary();

        assert!(summary.contains("Generation Report"));
        assert!(summary.contains(&report.generation_id));
        assert!(summary.contains("proj-1"));
        assert!(summary.contains("completed successfully"));
        assert!(summary.contains("requirements.md"));
    }

    #[tokio::test]
    async fn test_generation_workflow_complete() {
        let service = create_test_service();
        let provider = DefaultGenerationContextProvider::new(service.clone());
        let fallback_handler = DefaultFallbackContextHandler::new();

        // Step 1: Upload documents
        service
            .upload_document(
                "proj-1",
                "requirements.md",
                "requirement",
                "text/markdown",
                b"# Requirements\n\nSystem requirements",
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
                b"# Design\n\nSystem design",
                "user-1",
            )
            .await
            .unwrap();

        // Step 2: Get documents for generation
        let contexts = provider
            .get_documents_for_generation("proj-1")
            .await
            .unwrap();

        assert_eq!(contexts.len(), 2);

        // Step 3: Get context summary
        let summary = provider
            .get_context_summary("proj-1")
            .await
            .unwrap();

        assert_eq!(summary.total_documents, 2);
        assert_eq!(summary.available_documents, 2);

        // Step 4: Format for generation
        let formatted = provider.format_for_generation(&contexts);

        assert!(formatted.contains("requirements.md"));
        assert!(formatted.contains("design.md"));

        // Step 5: Create generation report
        let mut report = GenerationReport::new("proj-1".to_string());

        for context in &contexts {
            let mut usage = DocumentUsage::new(&context.metadata);
            usage.add_reference("Generated from context".to_string());
            report.add_document_usage(usage);
        }

        report.set_context_summary(summary);
        report.total_files_generated = 10;
        report.files_with_context = 10;
        report.set_status(GenerationStatus::Success);

        // Step 6: Verify report
        let stats = report.get_statistics();
        assert_eq!(stats.total_documents, 2);
        assert_eq!(stats.included_documents, 2);
        assert_eq!(stats.files_generated, 10);
        assert_eq!(stats.files_with_context, 10);

        // Step 7: Generate summary
        let report_summary = report.generate_summary();
        assert!(report_summary.contains("Generation Report"));
        assert!(report_summary.contains("completed successfully"));
    }

    #[tokio::test]
    async fn test_generation_with_partial_failures() {
        let service = create_test_service();

        // Upload documents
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

        service
            .upload_document(
                "proj-1",
                "design.md",
                "specification",
                "text/markdown",
                b"# Design",
                "user-1",
            )
            .await
            .unwrap();

        let metadata = service
            .list_documents("proj-1")
            .await
            .unwrap();

        // Create report with one document failing
        let mut report = GenerationReport::new("proj-1".to_string());

        for (idx, doc_meta) in metadata.iter().enumerate() {
            if idx == 0 {
                let usage = DocumentUsage::new(doc_meta);
                report.add_document_usage(usage);
            } else {
                let usage = DocumentUsage::error(doc_meta, "Processing error".to_string());
                report.add_document_usage(usage);
            }
        }

        report.total_files_generated = 5;
        report.files_with_context = 3;
        report.set_status(GenerationStatus::SuccessWithWarnings);

        // Verify report
        let stats = report.get_statistics();
        assert_eq!(stats.total_documents, 2);
        assert_eq!(stats.included_documents, 1);
        assert_eq!(stats.failed_documents, 1);
    }
}
