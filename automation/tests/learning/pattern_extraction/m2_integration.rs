#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::pattern_extraction::fixtures::*;

    #[tokio::test]
    async fn test_m2_integration_creation() {
        let extractor = Arc::new(create_test_pattern_extractor().await);
        let storage = Arc::new(create_test_pattern_storage());
        let api = Arc::new(PatternExtractionAPI::new(extractor, storage));
        let integration = M2PatternExtractionIntegration::new(api);

        let config = integration.get_config().await;
        assert!(config.auto_extract_on_generation);
    }

    #[tokio::test]
    async fn test_m2_integration_on_generation_complete() {
        let extractor = Arc::new(create_test_pattern_extractor().await);
        let storage = Arc::new(create_test_pattern_storage());
        let api = Arc::new(PatternExtractionAPI::new(extractor, storage));
        let integration = M2PatternExtractionIntegration::new(api);

        let generated_files = vec![GeneratedFileInfo {
            path: "user.ts".to_string(),
            language: "typescript".to_string(),
            content: "class User { name: string; }".to_string(),
        }];

        let result = integration.on_generation_complete(generated_files).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_m2_integration_disabled() {
        let extractor = Arc::new(create_test_pattern_extractor().await);
        let storage = Arc::new(create_test_pattern_storage());
        let api = Arc::new(PatternExtractionAPI::new(extractor, storage));

        let config = M2IntegrationConfig {
            auto_extract_on_generation: false,
            ..Default::default()
        };

        let integration = M2PatternExtractionIntegration::with_config(api, config);

        let generated_files = vec![GeneratedFileInfo {
            path: "user.ts".to_string(),
            language: "typescript".to_string(),
            content: "class User { name: string; }".to_string(),
        }];

        let result = integration.on_generation_complete(generated_files).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().pattern_count, 0);
    }

    #[tokio::test]
    async fn test_m2_integration_config_update() {
        let extractor = Arc::new(create_test_pattern_extractor().await);
        let storage = Arc::new(create_test_pattern_storage());
        let api = Arc::new(PatternExtractionAPI::new(extractor, storage));
        let integration = M2PatternExtractionIntegration::new(api);

        let new_config = M2IntegrationConfig {
            auto_extract_on_generation: false,
            min_confidence_for_proposals: 0.9,
            ..Default::default()
        };

        integration.set_config(new_config).await;
        let config = integration.get_config().await;

        assert!(!config.auto_extract_on_generation);
        assert_eq!(config.min_confidence_for_proposals, 0.9);
    }

    #[tokio::test]
    async fn test_m2_integration_on_failure() {
        let extractor = Arc::new(create_test_pattern_extractor().await);
        let storage = Arc::new(create_test_pattern_storage());
        let api = Arc::new(PatternExtractionAPI::new(extractor, storage));
        let integration = M2PatternExtractionIntegration::new(api);

        integration
            .on_generation_failure("Test error message")
            .await;
        // Should not panic
    }
}

