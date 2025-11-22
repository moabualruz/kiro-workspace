#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn test_generation_fallback_chain() {
        let manager = FallbackManager::new(PathBuf::from("/tmp/cache"));
        let chain = manager.get_generation_fallback_chain();
        assert_eq!(chain.len(), 4);
        assert_eq!(chain[0], GenerationFallbackLevel::LocalLLM);
        assert_eq!(chain[1], GenerationFallbackLevel::StaticWithCache);
        assert_eq!(chain[2], GenerationFallbackLevel::StaticLocal);
        assert_eq!(chain[3], GenerationFallbackLevel::Queue);
    }

    #[test]
    fn test_cached_template_manager() {
        let mut manager = CachedTemplateManager::new(PathBuf::from("/tmp/cache"));
        let template = "fn main() {}".to_string();
        let metadata = TemplateMetadata {
            name: "rust_main".to_string(),
            version: "1.0.0".to_string(),
            last_updated: "2024-01-01".to_string(),
            language: "rust".to_string(),
            cache_hits: 0,
        };

        manager.cache_template("rust_main".to_string(), template.clone(), metadata);
        assert_eq!(manager.get_template("rust_main"), Some(template));
        assert_eq!(manager.cache_size(), 1);
    }

    #[test]
    fn test_cache_hit_tracking() {
        let mut manager = CachedTemplateManager::new(PathBuf::from("/tmp/cache"));
        let metadata = TemplateMetadata {
            name: "test".to_string(),
            version: "1.0.0".to_string(),
            last_updated: "2024-01-01".to_string(),
            language: "rust".to_string(),
            cache_hits: 0,
        };

        manager.cache_template("test".to_string(), "content".to_string(), metadata);
        manager.record_cache_hit("test");
        manager.record_cache_hit("test");

        let updated = manager.get_metadata("test").unwrap();
        assert_eq!(updated.cache_hits, 2);
    }

    #[test]
    fn test_local_validation_engine() {
        let mut engine = LocalValidationEngine::new();
        let rule = ValidationRule {
            id: "rule1".to_string(),
            name: "Test Rule".to_string(),
            description: "Test validation rule".to_string(),
            pattern: "fn main".to_string(),
            severity: "required".to_string(),
        };

        engine.add_rule(rule);
        let issues = engine.validate("fn main() {}");
        assert_eq!(issues.len(), 0);

        let issues = engine.validate("fn other() {}");
        assert_eq!(issues.len(), 1);
    }

    #[test]
    fn test_fallback_manager_service_status() {
        let mut manager = FallbackManager::new(PathBuf::from("/tmp/cache"));
        manager.activate_service_fallback(
            "metadata".to_string(),
            "cached".to_string(),
            "Service unavailable".to_string(),
        );

        assert!(manager.is_fallback_active("metadata"));
        let status = manager.get_service_status("metadata").unwrap();
        assert_eq!(status.service_name, "metadata");
        assert!(status.fallback_active);
    }

    #[test]
    fn test_fallback_manager_deactivate() {
        let mut manager = FallbackManager::new(PathBuf::from("/tmp/cache"));
        manager.activate_service_fallback(
            "metadata".to_string(),
            "cached".to_string(),
            "Service unavailable".to_string(),
        );

        manager.deactivate_service_fallback("metadata");
        assert!(!manager.is_fallback_active("metadata"));
    }

    #[test]
    fn test_generation_fallback_level_display() {
        assert_eq!(GenerationFallbackLevel::LocalLLM.to_string(), "Local LLM");
        assert_eq!(
            GenerationFallbackLevel::StaticWithCache.to_string(),
            "Static (Cached)"
        );
        assert_eq!(
            GenerationFallbackLevel::StaticLocal.to_string(),
            "Static (Local)"
        );
        assert_eq!(
            GenerationFallbackLevel::Queue.to_string(),
            "Queue for Later"
        );
    }
}

