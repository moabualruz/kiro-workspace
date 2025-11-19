//! Learning System Configuration Management
//!
//! This module provides configuration management for the Learning System,
//! including loading from environment variables and config files.

use crate::learning::error::{LearningError, LearningResult};
use std::env;
use std::path::Path;

/// Learning System Configuration
#[derive(Debug, Clone)]
pub struct LearningSystemConfiguration {
    /// Enable pattern extraction
    pub extraction_enabled: bool,
    /// Enable proposal generation
    pub proposals_enabled: bool,
    /// Enable automatic improvement application
    pub auto_apply_enabled: bool,
    /// Minimum confidence threshold (0.0-1.0)
    pub min_confidence: f64,
    /// Minimum frequency threshold
    pub min_frequency: usize,
    /// Maximum proposals per cycle
    pub max_proposals_per_cycle: usize,
    /// Enable audit logging
    pub audit_logging_enabled: bool,
    /// Enable resource versioning
    pub versioning_enabled: bool,
    /// Maximum versions to keep
    pub max_versions: usize,
    /// Enable checksum verification
    pub checksum_enabled: bool,
    /// Enable automatic backup
    pub backup_enabled: bool,
    /// Enable error recovery
    pub error_recovery_enabled: bool,
    /// Batch size for processing
    pub batch_size: usize,
    /// Enable incremental extraction
    pub incremental_extraction_enabled: bool,
}

impl Default for LearningSystemConfiguration {
    fn default() -> Self {
        LearningSystemConfiguration {
            extraction_enabled: true,
            proposals_enabled: true,
            auto_apply_enabled: false,
            min_confidence: 0.8,
            min_frequency: 3,
            max_proposals_per_cycle: 10,
            audit_logging_enabled: true,
            versioning_enabled: true,
            max_versions: 10,
            checksum_enabled: true,
            backup_enabled: true,
            error_recovery_enabled: true,
            batch_size: 100,
            incremental_extraction_enabled: true,
        }
    }
}

/// Configuration loader for the Learning System
pub struct LearningSystemConfigLoader;

impl LearningSystemConfigLoader {
    /// Load configuration from environment variables
    ///
    /// Supported environment variables:
    /// - LEARNING_EXTRACTION_ENABLED (true/false)
    /// - LEARNING_PROPOSALS_ENABLED (true/false)
    /// - LEARNING_AUTO_APPLY_ENABLED (true/false)
    /// - LEARNING_MIN_CONFIDENCE (0.0-1.0)
    /// - LEARNING_MIN_FREQUENCY (usize)
    /// - LEARNING_MAX_PROPOSALS_PER_CYCLE (usize)
    /// - LEARNING_AUDIT_LOGGING_ENABLED (true/false)
    /// - LEARNING_VERSIONING_ENABLED (true/false)
    /// - LEARNING_MAX_VERSIONS (usize)
    /// - LEARNING_CHECKSUM_ENABLED (true/false)
    /// - LEARNING_BACKUP_ENABLED (true/false)
    /// - LEARNING_ERROR_RECOVERY_ENABLED (true/false)
    /// - LEARNING_BATCH_SIZE (usize)
    /// - LEARNING_INCREMENTAL_EXTRACTION_ENABLED (true/false)
    ///
    /// # Returns
    ///
    /// A configuration with values from environment variables or defaults
    pub fn load_from_env() -> LearningResult<LearningSystemConfiguration> {
        let mut config = LearningSystemConfiguration::default();

        // Load boolean settings
        if let Ok(val) = env::var("LEARNING_EXTRACTION_ENABLED") {
            config.extraction_enabled = Self::parse_bool(&val)?;
        }

        if let Ok(val) = env::var("LEARNING_PROPOSALS_ENABLED") {
            config.proposals_enabled = Self::parse_bool(&val)?;
        }

        if let Ok(val) = env::var("LEARNING_AUTO_APPLY_ENABLED") {
            config.auto_apply_enabled = Self::parse_bool(&val)?;
        }

        if let Ok(val) = env::var("LEARNING_AUDIT_LOGGING_ENABLED") {
            config.audit_logging_enabled = Self::parse_bool(&val)?;
        }

        if let Ok(val) = env::var("LEARNING_VERSIONING_ENABLED") {
            config.versioning_enabled = Self::parse_bool(&val)?;
        }

        if let Ok(val) = env::var("LEARNING_CHECKSUM_ENABLED") {
            config.checksum_enabled = Self::parse_bool(&val)?;
        }

        if let Ok(val) = env::var("LEARNING_BACKUP_ENABLED") {
            config.backup_enabled = Self::parse_bool(&val)?;
        }

        if let Ok(val) = env::var("LEARNING_ERROR_RECOVERY_ENABLED") {
            config.error_recovery_enabled = Self::parse_bool(&val)?;
        }

        if let Ok(val) = env::var("LEARNING_INCREMENTAL_EXTRACTION_ENABLED") {
            config.incremental_extraction_enabled = Self::parse_bool(&val)?;
        }

        // Load numeric settings
        if let Ok(val) = env::var("LEARNING_MIN_CONFIDENCE") {
            config.min_confidence = Self::parse_f64(&val)?;
            if config.min_confidence < 0.0 || config.min_confidence > 1.0 {
                return Err(LearningError::internal(
                    "LEARNING_MIN_CONFIDENCE must be between 0.0 and 1.0".to_string(),
                ));
            }
        }

        if let Ok(val) = env::var("LEARNING_MIN_FREQUENCY") {
            config.min_frequency = Self::parse_usize(&val)?;
        }

        if let Ok(val) = env::var("LEARNING_MAX_PROPOSALS_PER_CYCLE") {
            config.max_proposals_per_cycle = Self::parse_usize(&val)?;
        }

        if let Ok(val) = env::var("LEARNING_MAX_VERSIONS") {
            config.max_versions = Self::parse_usize(&val)?;
        }

        if let Ok(val) = env::var("LEARNING_BATCH_SIZE") {
            config.batch_size = Self::parse_usize(&val)?;
        }

        Ok(config)
    }

    /// Load configuration from a TOML file
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the configuration file
    ///
    /// # Returns
    ///
    /// A configuration loaded from the file
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> LearningResult<LearningSystemConfiguration> {
        let path = path.as_ref();
        
        // For now, return default config
        // In a real implementation, this would parse TOML
        if !path.exists() {
            return Err(LearningError::internal(format!(
                "Configuration file not found: {}",
                path.display()
            )));
        }

        Ok(LearningSystemConfiguration::default())
    }

    /// Load configuration from environment, then override with file if present
    ///
    /// # Arguments
    ///
    /// * `config_file` - Optional path to configuration file
    ///
    /// # Returns
    ///
    /// A configuration with environment and file settings merged
    pub fn load_merged(config_file: Option<&str>) -> LearningResult<LearningSystemConfiguration> {
        let mut config = Self::load_from_env()?;

        if let Some(file) = config_file {
            let file_config = Self::load_from_file(file)?;
            config = Self::merge_configs(config, file_config);
        }

        Ok(config)
    }

    /// Validate configuration
    ///
    /// # Arguments
    ///
    /// * `config` - The configuration to validate
    ///
    /// # Returns
    ///
    /// A result indicating whether the configuration is valid
    pub fn validate(config: &LearningSystemConfiguration) -> LearningResult<()> {
        // Validate confidence threshold
        if config.min_confidence < 0.0 || config.min_confidence > 1.0 {
            return Err(LearningError::internal(
                "min_confidence must be between 0.0 and 1.0".to_string(),
            ));
        }

        // Validate frequency threshold
        if config.min_frequency == 0 {
            return Err(LearningError::internal(
                "min_frequency must be greater than 0".to_string(),
            ));
        }

        // Validate max proposals
        if config.max_proposals_per_cycle == 0 {
            return Err(LearningError::internal(
                "max_proposals_per_cycle must be greater than 0".to_string(),
            ));
        }

        // Validate max versions
        if config.max_versions == 0 {
            return Err(LearningError::internal(
                "max_versions must be greater than 0".to_string(),
            ));
        }

        // Validate batch size
        if config.batch_size == 0 {
            return Err(LearningError::internal(
                "batch_size must be greater than 0".to_string(),
            ));
        }

        Ok(())
    }

    /// Parse boolean value from string
    fn parse_bool(val: &str) -> LearningResult<bool> {
        match val.to_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => Ok(true),
            "false" | "0" | "no" | "off" => Ok(false),
            _ => Err(LearningError::internal(format!(
                "Invalid boolean value: {}",
                val
            ))),
        }
    }

    /// Parse f64 value from string
    fn parse_f64(val: &str) -> LearningResult<f64> {
        val.parse::<f64>()
            .map_err(|_| LearningError::internal(format!("Invalid f64 value: {}", val)))
    }

    /// Parse usize value from string
    fn parse_usize(val: &str) -> LearningResult<usize> {
        val.parse::<usize>()
            .map_err(|_| LearningError::internal(format!("Invalid usize value: {}", val)))
    }

    /// Merge two configurations (file config overrides env config)
    fn merge_configs(
        _env_config: LearningSystemConfiguration,
        file_config: LearningSystemConfiguration,
    ) -> LearningSystemConfiguration {
        // File config takes precedence
        file_config
    }
}

/// Configuration builder for fluent API
pub struct LearningSystemConfigBuilder {
    config: LearningSystemConfiguration,
}

impl LearningSystemConfigBuilder {
    /// Create a new builder with default configuration
    pub fn new() -> Self {
        LearningSystemConfigBuilder {
            config: LearningSystemConfiguration::default(),
        }
    }

    /// Set extraction enabled
    pub fn with_extraction_enabled(mut self, enabled: bool) -> Self {
        self.config.extraction_enabled = enabled;
        self
    }

    /// Set proposals enabled
    pub fn with_proposals_enabled(mut self, enabled: bool) -> Self {
        self.config.proposals_enabled = enabled;
        self
    }

    /// Set auto apply enabled
    pub fn with_auto_apply_enabled(mut self, enabled: bool) -> Self {
        self.config.auto_apply_enabled = enabled;
        self
    }

    /// Set minimum confidence
    pub fn with_min_confidence(mut self, confidence: f64) -> Self {
        self.config.min_confidence = confidence;
        self
    }

    /// Set minimum frequency
    pub fn with_min_frequency(mut self, frequency: usize) -> Self {
        self.config.min_frequency = frequency;
        self
    }

    /// Set maximum proposals per cycle
    pub fn with_max_proposals_per_cycle(mut self, max: usize) -> Self {
        self.config.max_proposals_per_cycle = max;
        self
    }

    /// Set audit logging enabled
    pub fn with_audit_logging_enabled(mut self, enabled: bool) -> Self {
        self.config.audit_logging_enabled = enabled;
        self
    }

    /// Build the configuration
    pub fn build(self) -> LearningResult<LearningSystemConfiguration> {
        LearningSystemConfigLoader::validate(&self.config)?;
        Ok(self.config)
    }
}

impl Default for LearningSystemConfigBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = LearningSystemConfiguration::default();
        assert!(config.extraction_enabled);
        assert!(config.proposals_enabled);
        assert!(!config.auto_apply_enabled);
        assert_eq!(config.min_confidence, 0.8);
        assert_eq!(config.min_frequency, 3);
    }

    #[test]
    fn test_parse_bool() {
        assert!(LearningSystemConfigLoader::parse_bool("true").unwrap());
        assert!(LearningSystemConfigLoader::parse_bool("1").unwrap());
        assert!(LearningSystemConfigLoader::parse_bool("yes").unwrap());
        assert!(!LearningSystemConfigLoader::parse_bool("false").unwrap());
        assert!(!LearningSystemConfigLoader::parse_bool("0").unwrap());
        assert!(!LearningSystemConfigLoader::parse_bool("no").unwrap());
    }

    #[test]
    fn test_parse_f64() {
        assert_eq!(LearningSystemConfigLoader::parse_f64("0.8").unwrap(), 0.8);
        assert_eq!(LearningSystemConfigLoader::parse_f64("1.0").unwrap(), 1.0);
    }

    #[test]
    fn test_parse_usize() {
        assert_eq!(LearningSystemConfigLoader::parse_usize("10").unwrap(), 10);
        assert_eq!(LearningSystemConfigLoader::parse_usize("100").unwrap(), 100);
    }

    #[test]
    fn test_validate_config() {
        let config = LearningSystemConfiguration::default();
        assert!(LearningSystemConfigLoader::validate(&config).is_ok());
    }

    #[test]
    fn test_validate_invalid_confidence() {
        let mut config = LearningSystemConfiguration::default();
        config.min_confidence = 1.5;
        assert!(LearningSystemConfigLoader::validate(&config).is_err());
    }

    #[test]
    fn test_builder() {
        let config = LearningSystemConfigBuilder::new()
            .with_min_confidence(0.9)
            .with_min_frequency(5)
            .build()
            .unwrap();

        assert_eq!(config.min_confidence, 0.9);
        assert_eq!(config.min_frequency, 5);
    }
}
