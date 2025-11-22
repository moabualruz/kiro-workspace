#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = LLMConfig::default();
        assert!(!config.enabled);
        assert_eq!(config.platform, LLMPlatform::Ollama);
        assert_eq!(config.timeout_ms, 30000);
        assert_eq!(config.confidence_threshold, 0.6);
        assert_eq!(config.max_retries, 3);
    }

    #[test]
    fn test_ollama_config() {
        let config = LLMConfig::ollama("http://localhost:11434".to_string());
        assert!(config.enabled);
        assert_eq!(config.platform, LLMPlatform::Ollama);
        assert_eq!(config.endpoint, "http://localhost:11434");
    }

    #[test]
    fn test_lm_studio_config() {
        let config = LLMConfig::lm_studio("http://localhost:8000".to_string());
        assert!(config.enabled);
        assert_eq!(config.platform, LLMPlatform::LMStudio);
        assert_eq!(config.endpoint, "http://localhost:8000");
    }

    #[test]
    fn test_config_builder() {
        let config = LLMConfig::ollama("http://localhost:11434".to_string())
            .with_timeout(60000)
            .with_confidence_threshold(0.8)
            .with_max_retries(5);

        assert_eq!(config.timeout_ms, 60000);
        assert_eq!(config.confidence_threshold, 0.8);
        assert_eq!(config.max_retries, 5);
    }

    #[test]
    fn test_confidence_threshold_clamping() {
        let config = LLMConfig::default()
            .with_confidence_threshold(1.5);
        assert_eq!(config.confidence_threshold, 1.0);

        let config = LLMConfig::default()
            .with_confidence_threshold(-0.5);
        assert_eq!(config.confidence_threshold, 0.0);
    }

    #[test]
    fn test_disabled_config() {
        let config = LLMConfig::disabled();
        assert!(!config.enabled);
    }

    #[test]
    fn test_platform_display() {
        assert_eq!(LLMPlatform::Ollama.to_string(), "Ollama");
        assert_eq!(LLMPlatform::LMStudio.to_string(), "LM Studio");
    }
}

