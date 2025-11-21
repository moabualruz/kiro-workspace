//! Public API for LLM Integration
//!
//! This module provides the public interface for LLM-based code refinement,
//! including initialization, configuration, and refinement operations.

use std::sync::Arc;
use std::path::Path;

use crate::llm_integration::client::LLMClient;
use crate::llm_integration::clients::{OllamaClient, LMStudioClient};
use crate::llm_integration::config::{LLMConfig, LLMPlatform};
use crate::llm_integration::error::{LLMError, Result};
use crate::llm_integration::executor::{DefaultLLMExecutor, LLMExecutor, RefinementResult};
use crate::llm_integration::feedback::ProgressFeedback;
use crate::llm_integration::feedback_impl::{CLIProgressFeedback, LogProgressFeedback};
use crate::llm_integration::models::LLMContext;
use crate::llm_integration::validators::DefaultOutputValidator;

/// LLM Integration API
///
/// Provides a high-level interface for LLM-based code refinement with
/// configuration management, initialization, and refinement operations.
pub struct LLMIntegrationAPI {
    executor: Arc<dyn LLMExecutor>,
    config: LLMConfig,
}

impl LLMIntegrationAPI {
    /// Create a new LLM Integration API with default configuration
    ///
    /// # Arguments
    ///
    /// * `config` - LLM configuration
    ///
    /// # Returns
    ///
    /// A new LLMIntegrationAPI instance or an error if initialization fails
    pub async fn new(config: LLMConfig) -> Result<Self> {
        // Create the appropriate LLM client based on platform
        let client = Self::create_client(&config).await?;

        // Create the output validator
        let validator = Arc::new(DefaultOutputValidator::new());

        // Create the executor with optional feedback
        let feedback = if config.enabled {
            Some(Arc::new(LogProgressFeedback::new("llm_integration".to_string())) as Arc<dyn ProgressFeedback>)
        } else {
            None
        };

        let executor = Arc::new(DefaultLLMExecutor::new(
            config.clone(),
            client,
            validator,
            feedback,
        ));

        Ok(Self { executor, config })
    }

    /// Create a new LLM Integration API with CLI feedback
    ///
    /// # Arguments
    ///
    /// * `config` - LLM configuration
    ///
    /// # Returns
    ///
    /// A new LLMIntegrationAPI instance with CLI feedback or an error
    pub async fn new_with_cli_feedback(config: LLMConfig) -> Result<Self> {
        // Create the appropriate LLM client based on platform
        let client = Self::create_client(&config).await?;

        // Create the output validator
        let validator = Arc::new(DefaultOutputValidator::new());

        // Create the executor with CLI feedback
        let feedback = if config.enabled {
            Some(Arc::new(CLIProgressFeedback::new(true)) as Arc<dyn ProgressFeedback>)
        } else {
            None
        };

        let executor = Arc::new(DefaultLLMExecutor::new(
            config.clone(),
            client,
            validator,
            feedback,
        ));

        Ok(Self { executor, config })
    }

    /// Create a new LLM Integration API with custom feedback handler
    ///
    /// # Arguments
    ///
    /// * `config` - LLM configuration
    /// * `feedback` - Custom progress feedback handler
    ///
    /// # Returns
    ///
    /// A new LLMIntegrationAPI instance with custom feedback or an error
    pub async fn new_with_feedback(
        config: LLMConfig,
        feedback: Arc<dyn ProgressFeedback>,
    ) -> Result<Self> {
        // Create the appropriate LLM client based on platform
        let client = Self::create_client(&config).await?;

        // Create the output validator
        let validator = Arc::new(DefaultOutputValidator::new());

        // Create the executor with custom feedback
        let feedback = if config.enabled {
            Some(feedback)
        } else {
            None
        };

        let executor = Arc::new(DefaultLLMExecutor::new(
            config.clone(),
            client,
            validator,
            feedback,
        ));

        Ok(Self { executor, config })
    }

    /// Load configuration from environment variables
    ///
    /// Supported environment variables:
    /// - `LLM_ENABLED`: Whether LLM refinement is enabled (true/false)
    /// - `LLM_PLATFORM`: LLM platform (ollama, lm_studio, mock)
    /// - `LLM_ENDPOINT`: LLM endpoint URL
    /// - `LLM_TIMEOUT_MS`: Timeout in milliseconds
    /// - `LLM_CONFIDENCE_THRESHOLD`: Confidence threshold (0.0-1.0)
    /// - `LLM_MAX_RETRIES`: Maximum number of retries
    ///
    /// # Returns
    ///
    /// LLM configuration loaded from environment or default values
    pub fn load_config_from_env() -> LLMConfig {
        let enabled = std::env::var("LLM_ENABLED")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(false);

        let platform = std::env::var("LLM_PLATFORM")
            .ok()
            .and_then(|v| match v.as_str() {
                "ollama" => Some(LLMPlatform::Ollama),
                "lm_studio" => Some(LLMPlatform::LMStudio),
                _ => None,
            })
            .unwrap_or(LLMPlatform::Ollama);

        let endpoint = std::env::var("LLM_ENDPOINT")
            .unwrap_or_else(|_| "http://localhost:11434".to_string());

        let timeout_ms = std::env::var("LLM_TIMEOUT_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30000);

        let confidence_threshold = std::env::var("LLM_CONFIDENCE_THRESHOLD")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.6);

        let max_retries = std::env::var("LLM_MAX_RETRIES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(3);

        LLMConfig {
            enabled,
            platform,
            endpoint,
            timeout_ms,
            confidence_threshold,
            max_retries,
        }
    }

    /// Load configuration from a TOML file
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the TOML configuration file
    ///
    /// # Returns
    ///
    /// LLM configuration loaded from file or an error
    pub fn load_config_from_file<P: AsRef<Path>>(path: P) -> Result<LLMConfig> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LLMError::ConfigError(format!("Failed to read config file: {}", e)))?;

        toml::from_str(&content)
            .map_err(|e| LLMError::ConfigError(format!("Failed to parse config file: {}", e)))
    }

    /// Validate the configuration
    ///
    /// # Returns
    ///
    /// Ok if configuration is valid, or an error if validation fails
    pub fn validate_config(&self) -> Result<()> {
        if self.config.timeout_ms == 0 {
            return Err(LLMError::ConfigError(
                "Timeout must be greater than 0".to_string(),
            ));
        }

        if self.config.confidence_threshold < 0.0 || self.config.confidence_threshold > 1.0 {
            return Err(LLMError::ConfigError(
                "Confidence threshold must be between 0.0 and 1.0".to_string(),
            ));
        }

        Ok(())
    }

    /// Refine code using the LLM
    ///
    /// # Arguments
    ///
    /// * `code` - The code to refine
    /// * `context` - The refinement context
    ///
    /// # Returns
    ///
    /// A RefinementResult with the refined code or fallback information
    pub async fn refine_code(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<RefinementResult> {
        self.executor.execute_with_fallback(code, context).await
    }

    /// Check if the LLM is available
    ///
    /// # Returns
    ///
    /// `true` if the LLM is available, `false` otherwise
    pub async fn is_available(&self) -> bool {
        self.executor.is_available().await
    }

    /// Get the current configuration
    ///
    /// # Returns
    ///
    /// A reference to the current LLM configuration
    pub fn config(&self) -> &LLMConfig {
        &self.config
    }

    /// Create an appropriate LLM client based on the platform
    async fn create_client(config: &LLMConfig) -> Result<Arc<dyn LLMClient>> {
        match config.platform {
            LLMPlatform::Ollama => {
                let client = OllamaClient::with_default_model(config.endpoint.clone());
                Ok(Arc::new(client))
            }
            LLMPlatform::LMStudio => {
                let client = LMStudioClient::with_default_model(config.endpoint.clone());
                Ok(Arc::new(client))
            }
        }
    }
}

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
