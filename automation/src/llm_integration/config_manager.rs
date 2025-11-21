//! Configuration Management for LLM Integration
//!
//! This module provides utilities for loading, validating, and managing LLM configuration
//! from various sources including environment variables, configuration files, and defaults.

use crate::llm_integration::config::{LLMConfig, LLMPlatform};
use crate::llm_integration::error::{LLMError, Result};
use std::path::Path;

/// LLM Configuration Manager
///
/// Handles loading and managing LLM configuration from multiple sources
/// with proper validation and defaults.
pub struct LLMConfigManager;

impl LLMConfigManager {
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
    pub fn load_from_env() -> LLMConfig {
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
    pub fn load_from_toml_file<P: AsRef<Path>>(path: P) -> Result<LLMConfig> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LLMError::ConfigError(format!("Failed to read config file: {}", e)))?;

        toml::from_str(&content)
            .map_err(|e| LLMError::ConfigError(format!("Failed to parse TOML config: {}", e)))
    }

    /// Load configuration from a JSON file
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the JSON configuration file
    ///
    /// # Returns
    ///
    /// LLM configuration loaded from file or an error
    pub fn load_from_json_file<P: AsRef<Path>>(path: P) -> Result<LLMConfig> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LLMError::ConfigError(format!("Failed to read config file: {}", e)))?;

        serde_json::from_str(&content)
            .map_err(|e| LLMError::ConfigError(format!("Failed to parse JSON config: {}", e)))
    }

    /// Load configuration from a YAML file
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the YAML configuration file
    ///
    /// # Returns
    ///
    /// LLM configuration loaded from file or an error
    pub fn load_from_yaml_file<P: AsRef<Path>>(path: P) -> Result<LLMConfig> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| LLMError::ConfigError(format!("Failed to read config file: {}", e)))?;

        serde_yaml::from_str(&content)
            .map_err(|e| LLMError::ConfigError(format!("Failed to parse YAML config: {}", e)))
    }

    /// Load configuration from a file with automatic format detection
    ///
    /// Detects format based on file extension (.toml, .json, .yaml, .yml)
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the configuration file
    ///
    /// # Returns
    ///
    /// LLM configuration loaded from file or an error
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<LLMConfig> {
        let path = path.as_ref();
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");

        match extension {
            "toml" => Self::load_from_toml_file(path),
            "json" => Self::load_from_json_file(path),
            "yaml" | "yml" => Self::load_from_yaml_file(path),
            _ => Err(LLMError::ConfigError(format!(
                "Unsupported config file format: {}",
                extension
            ))),
        }
    }

    /// Load configuration with fallback chain
    ///
    /// Tries to load configuration from multiple sources in order:
    /// 1. Environment variables
    /// 2. Configuration file (if provided)
    /// 3. Defaults
    ///
    /// # Arguments
    ///
    /// * `config_file` - Optional path to configuration file
    ///
    /// # Returns
    ///
    /// LLM configuration from the first available source
    pub fn load_with_fallback(config_file: Option<&str>) -> Result<LLMConfig> {
        // Try to load from file first if provided
        if let Some(file) = config_file {
            match Self::load_from_file(file) {
                Ok(config) => return Ok(config),
                Err(e) => {
                    eprintln!("Warning: Failed to load config from file: {}", e);
                }
            }
        }

        // Fall back to environment variables
        Ok(Self::load_from_env())
    }

    /// Validate configuration
    ///
    /// # Arguments
    ///
    /// * `config` - Configuration to validate
    ///
    /// # Returns
    ///
    /// Ok if configuration is valid, or an error if validation fails
    pub fn validate(config: &LLMConfig) -> Result<()> {
        if config.timeout_ms == 0 {
            return Err(LLMError::ConfigError(
                "Timeout must be greater than 0".to_string(),
            ));
        }

        if config.confidence_threshold < 0.0 || config.confidence_threshold > 1.0 {
            return Err(LLMError::ConfigError(
                "Confidence threshold must be between 0.0 and 1.0".to_string(),
            ));
        }

        if config.max_retries == 0 {
            return Err(LLMError::ConfigError(
                "Max retries must be greater than 0".to_string(),
            ));
        }

        if config.endpoint.is_empty() {
            return Err(LLMError::ConfigError(
                "Endpoint cannot be empty".to_string(),
            ));
        }

        Ok(())
    }

    /// Get default configuration
    ///
    /// # Returns
    ///
    /// Default LLM configuration
    pub fn default_config() -> LLMConfig {
        LLMConfig {
            enabled: false,
            platform: LLMPlatform::Ollama,
            endpoint: "http://localhost:11434".to_string(),
            timeout_ms: 30000,
            confidence_threshold: 0.6,
            max_retries: 3,
        }
    }

    /// Merge two configurations
    ///
    /// Values from `override_config` take precedence over `base_config`
    ///
    /// # Arguments
    ///
    /// * `base_config` - Base configuration
    /// * `override_config` - Configuration to override with
    ///
    /// # Returns
    ///
    /// Merged configuration
    pub fn merge(base_config: &LLMConfig, override_config: &LLMConfig) -> LLMConfig {
        LLMConfig {
            enabled: if override_config.enabled != base_config.enabled {
                override_config.enabled
            } else {
                base_config.enabled
            },
            platform: override_config.platform.clone(),
            endpoint: if override_config.endpoint != base_config.endpoint {
                override_config.endpoint.clone()
            } else {
                base_config.endpoint.clone()
            },
            timeout_ms: if override_config.timeout_ms != base_config.timeout_ms {
                override_config.timeout_ms
            } else {
                base_config.timeout_ms
            },
            confidence_threshold: if (override_config.confidence_threshold - base_config.confidence_threshold).abs() > f32::EPSILON {
                override_config.confidence_threshold
            } else {
                base_config.confidence_threshold
            },
            max_retries: if override_config.max_retries != base_config.max_retries {
                override_config.max_retries
            } else {
                base_config.max_retries
            },
        }
    }
}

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
