#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_cache_boilerplate() {
        let cache = BoilerplateCache::new(BoilerplateCacheConfig::default());
        let metadata = BoilerplateMetadata {
            id: "test-1".to_string(),
            name: "Test".to_string(),
            description: "Test boilerplate".to_string(),
            version: "1.0.0".to_string(),
            technology_stack: crate::boilerplate_management::TechnologyStack {
                language: "Rust".to_string(),
                framework: "Axum".to_string(),
                runtime: "Tokio".to_string(),
                package_manager: "Cargo".to_string(),
            },
            included_features: vec![],
            enterprise_features: vec![],
            documentation_url: "https://example.com".to_string(),
            path: "/path".to_string(),
        };

        cache.cache(metadata.clone()).await.unwrap();
        let cached = cache.get("test-1").await;
        assert!(cached.is_some());
        assert_eq!(cached.unwrap().id, "test-1");
    }

    #[tokio::test]
    async fn test_cache_disabled() {
        let config = BoilerplateCacheConfig {
            enabled: false,
            ..Default::default()
        };
        let cache = BoilerplateCache::new(config);
        let metadata = BoilerplateMetadata {
            id: "test-1".to_string(),
            name: "Test".to_string(),
            description: "Test boilerplate".to_string(),
            version: "1.0.0".to_string(),
            technology_stack: crate::boilerplate_management::TechnologyStack {
                language: "Rust".to_string(),
                framework: "Axum".to_string(),
                runtime: "Tokio".to_string(),
                package_manager: "Cargo".to_string(),
            },
            included_features: vec![],
            enterprise_features: vec![],
            documentation_url: "https://example.com".to_string(),
            path: "/path".to_string(),
        };

        cache.cache(metadata).await.unwrap();
        assert!(cache.get("test-1").await.is_none());
    }
}

