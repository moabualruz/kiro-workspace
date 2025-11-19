//! Configuration for LLM integration
//!
//! This module defines configuration structures for LLM platforms and refinement settings.

use serde::{Deserialize, Serialize};

/// Supported LLM platforms
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LLMPlatform {
    /// Ollama local LLM platform
    Ollama,
    /// LM Studio local LLM platform
    LMStudio,
}

impl std::fmt::Display for LLMPlatform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LLMPlatform::Ollama => write!(f, "Ollama"),
            LLMPlatform::LMStudio => write!(f, "LM Studio"),
        }
    }
}

/// Health status of the LLM component
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthStatus {
    /// LLM is healthy and ready for use
    Healthy,
    /// LLM is degraded but may still work
    Degraded,
    /// LLM is unavailable
    Unavailable,
}

/// Stage of the refinement process
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RefinementStage {
    /// Initializing the refinement process
    Initializing,
    /// Preparing the refinement context
    PreparingContext,
    /// Sending code to the LLM
    SendingToLLM,
    /// LLM is processing the code
    ProcessingByLLM,
    /// Validating the LLM output
    ValidatingOutput,
    /// Refinement is complete
    Complete,
}

/// Configuration for LLM integration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMConfig {
    /// Whether LLM refinement is enabled
    pub enabled: bool,
    /// The LLM platform to use
    pub platform: LLMPlatform,
    /// Endpoint URL for the LLM platform
    pub endpoint: String,
    /// Timeout for LLM operations in milliseconds
    pub timeout_ms: u64,
    /// Minimum confidence threshold for accepting refined code
    pub confidence_threshold: f32,
    /// Maximum number of retries for failed operations
    pub max_retries: u32,
}

impl Default for LLMConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            platform: LLMPlatform::Ollama,
            endpoint: "http://localhost:11434".to_string(),
            timeout_ms: 30000,
            confidence_threshold: 0.6,
            max_retries: 3,
        }
    }
}

impl LLMConfig {
    /// Create a new LLM configuration
    pub fn new(platform: LLMPlatform, endpoint: String) -> Self {
        Self {
            enabled: true,
            platform,
            endpoint,
            ..Default::default()
        }
    }

    /// Create a configuration for Ollama
    pub fn ollama(endpoint: String) -> Self {
        Self::new(LLMPlatform::Ollama, endpoint)
    }

    /// Create a configuration for LM Studio
    pub fn lm_studio(endpoint: String) -> Self {
        Self::new(LLMPlatform::LMStudio, endpoint)
    }

    /// Set the timeout for LLM operations
    pub fn with_timeout(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }

    /// Set the confidence threshold
    pub fn with_confidence_threshold(mut self, threshold: f32) -> Self {
        self.confidence_threshold = threshold.clamp(0.0, 1.0);
        self
    }

    /// Set the maximum number of retries
    pub fn with_max_retries(mut self, retries: u32) -> Self {
        self.max_retries = retries;
        self
    }

    /// Disable LLM refinement
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            ..Default::default()
        }
    }
}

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
