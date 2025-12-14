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

