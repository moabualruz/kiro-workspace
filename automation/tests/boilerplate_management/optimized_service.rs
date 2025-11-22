#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_boilerplate_with_cache() {
        let service = OptimizedBoilerplateManagementService::new();
        let metadata = create_test_boilerplate();
        let id = metadata.id.clone();

        // First call should hit registry
        let result1 = service.get_boilerplate(&id).await;
        assert!(result1.is_err()); // Not registered yet

        // Register and try again
        let mut service = OptimizedBoilerplateManagementService::new();
        service.register_boilerplate(metadata).await.unwrap();

        // Should be cached now
        let result2 = service.get_boilerplate(&id).await;
        assert!(result2.is_ok());

        // Cache size should be 1
        assert_eq!(service.get_cache_size().await, 1);
    }

    #[tokio::test]
    async fn test_performance_tracking() {
        let mut service = OptimizedBoilerplateManagementService::new();
        let metadata = create_test_boilerplate();
        let id = metadata.id.clone();

        service.register_boilerplate(metadata).await.unwrap();

        // Get boilerplate to trigger performance tracking
        service.get_boilerplate(&id).await.unwrap();

        let metrics = service.get_registry_lookup_metrics().await;
        assert_eq!(metrics.total_generations, 1);
        assert!(metrics.avg_time_ms >= 0.0);
    }

    fn create_test_boilerplate() -> BoilerplateMetadata {
        BoilerplateMetadata {
            id: "test-boilerplate".to_string(),
            name: "Test Boilerplate".to_string(),
            description: "A test boilerplate".to_string(),
            version: "1.0.0".to_string(),
            technology_stack: crate::boilerplate_management::TechnologyStack {
                language: "Rust".to_string(),
                framework: "Axum".to_string(),
                runtime: "Tokio".to_string(),
                package_manager: "Cargo".to_string(),
            },
            included_features: vec!["security".to_string()],
            enterprise_features: vec![],
            documentation_url: "https://example.com/docs".to_string(),
            path: "/path/to/boilerplate".to_string(),
        }
    }
}

