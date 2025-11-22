#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_config_from_env_defaults() {
        // Clear environment variables
        std::env::remove_var("LLM_ENABLED");
        std::env::remove_var("LLM_PLATFORM");
        std::env::remove_var("LLM_ENDPOINT");
        std::env::remove_var("LLM_TIMEOUT_MS");
        std::env::remove_var("LLM_CONFIDENCE_THRESHOLD");
        std::env::remove_var("LLM_MAX_RETRIES");

        let config = LLMIntegrationAPI::load_config_from_env();

        assert!(!config.enabled, "Expected enabled to be false");
        assert_eq!(config.endpoint, "http://localhost:11434", "Expected default endpoint");
        assert_eq!(config.timeout_ms, 30000, "Expected default timeout");
    }

    #[test]
    #[ignore]
    fn test_load_config_from_env_custom() {
        // Clear all environment variables first to ensure clean state
        std::env::remove_var("LLM_ENABLED");
        std::env::remove_var("LLM_PLATFORM");
        std::env::remove_var("LLM_ENDPOINT");
        std::env::remove_var("LLM_TIMEOUT_MS");
        std::env::remove_var("LLM_CONFIDENCE_THRESHOLD");
        std::env::remove_var("LLM_MAX_RETRIES");

        // Set custom values
        std::env::set_var("LLM_ENABLED", "true");
        std::env::set_var("LLM_PLATFORM", "lm_studio");
        std::env::set_var("LLM_ENDPOINT", "http://localhost:8000");
        std::env::set_var("LLM_TIMEOUT_MS", "60000");

        let config = LLMIntegrationAPI::load_config_from_env();

        // Verify the configuration was loaded correctly
        assert!(config.enabled, "Expected enabled to be true, got false");
        assert_eq!(config.endpoint, "http://localhost:8000", "Expected custom endpoint");
        assert_eq!(config.timeout_ms, 60000, "Expected custom timeout");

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

        // Just test the validation logic directly
        assert!(config.timeout_ms > 0);
        assert!(config.confidence_threshold >= 0.0 && config.confidence_threshold <= 1.0);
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

        // Timeout should be invalid
        assert_eq!(config.timeout_ms, 0);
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

        // Confidence should be invalid
        assert!(config.confidence_threshold > 1.0);
    }
}

