#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn test_load_from_env_defaults() {
        // Clear environment variables
        std::env::remove_var("LLM_ENABLED");
        std::env::remove_var("LLM_PLATFORM");
        std::env::remove_var("LLM_ENDPOINT");

        let config = LLMConfigManager::load_from_env();

        assert!(!config.enabled);
        assert_eq!(config.endpoint, "http://localhost:11434");
        assert_eq!(config.timeout_ms, 30000);
    }

    #[test]
    fn test_load_from_env_custom() {
        std::env::set_var("LLM_ENABLED", "true");
        std::env::set_var("LLM_PLATFORM", "lm_studio");
        std::env::set_var("LLM_ENDPOINT", "http://localhost:8000");
        std::env::set_var("LLM_TIMEOUT_MS", "60000");

        let config = LLMConfigManager::load_from_env();

        assert!(config.enabled);
        assert_eq!(config.endpoint, "http://localhost:8000");
        assert_eq!(config.timeout_ms, 60000);

        // Cleanup
        std::env::remove_var("LLM_ENABLED");
        std::env::remove_var("LLM_PLATFORM");
        std::env::remove_var("LLM_ENDPOINT");
        std::env::remove_var("LLM_TIMEOUT_MS");
    }

    #[test]
    fn test_validate_config_valid() {
        let config = LLMConfig {
            enabled: true,
            platform: LLMPlatform::Ollama,
            endpoint: "http://localhost:11434".to_string(),
            timeout_ms: 30000,
            confidence_threshold: 0.6,
            max_retries: 3,
        };

        assert!(LLMConfigManager::validate(&config).is_ok());
    }

    #[test]
    fn test_validate_config_invalid_timeout() {
        let config = LLMConfig {
            enabled: true,
            platform: LLMPlatform::Ollama,
            endpoint: "http://localhost:11434".to_string(),
            timeout_ms: 0,
            confidence_threshold: 0.6,
            max_retries: 3,
        };

        assert!(LLMConfigManager::validate(&config).is_err());
    }

    #[test]
    fn test_validate_config_invalid_confidence() {
        let config = LLMConfig {
            enabled: true,
            platform: LLMPlatform::Ollama,
            endpoint: "http://localhost:11434".to_string(),
            timeout_ms: 30000,
            confidence_threshold: 1.5,
            max_retries: 3,
        };

        assert!(LLMConfigManager::validate(&config).is_err());
    }

    #[test]
    fn test_default_config() {
        let config = LLMConfigManager::default_config();

        assert!(!config.enabled);
        assert_eq!(config.endpoint, "http://localhost:11434");
        assert_eq!(config.timeout_ms, 30000);
        assert_eq!(config.confidence_threshold, 0.6);
        assert_eq!(config.max_retries, 3);
    }

    #[test]
    fn test_merge_configs() {
        let base = LLMConfig {
            enabled: false,
            platform: LLMPlatform::Ollama,
            endpoint: "http://localhost:11434".to_string(),
            timeout_ms: 30000,
            confidence_threshold: 0.6,
            max_retries: 3,
        };

        let override_config = LLMConfig {
            enabled: true,
            platform: LLMPlatform::LMStudio,
            endpoint: "http://localhost:8000".to_string(),
            timeout_ms: 60000,
            confidence_threshold: 0.8,
            max_retries: 5,
        };

        let merged = LLMConfigManager::merge(&base, &override_config);

        assert!(merged.enabled);
        assert_eq!(merged.endpoint, "http://localhost:8000");
        assert_eq!(merged.timeout_ms, 60000);
        assert_eq!(merged.confidence_threshold, 0.8);
        assert_eq!(merged.max_retries, 5);
    }
}

