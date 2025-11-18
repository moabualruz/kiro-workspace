//! Configuration for AI-Automation Protocol
//!
//! This module provides configuration management for the AI-Automation Protocol,
//! supporting multiple configuration sources with a clear priority order.
//!
//! # Configuration Sources
//!
//! Configuration can be loaded from multiple sources with the following priority:
//! 1. Environment variables (highest priority)
//! 2. Configuration file (TOML format)
//! 3. Default values (lowest priority)
//!
//! # Environment Variables
//!
//! The following environment variables are supported:
//! - `PROTOCOL_TIMEOUT_SECS`: Timeout duration in seconds (default: 30)
//! - `PROTOCOL_MAX_MESSAGE_SIZE`: Max message size in bytes (default: 1048576)
//! - `PROTOCOL_LOG_RETENTION_DAYS`: Log retention in days (default: 90)
//! - `PROTOCOL_LOG_ROTATION_SIZE_MB`: Log rotation size in MB (default: 1024)
//! - `PROTOCOL_ENABLE_COMPRESSION`: Enable compression (default: true)
//!
//! # Configuration File Format
//!
//! Configuration files use TOML format:
//!
//! ```toml
//! [ai_automation_protocol]
//! timeout_duration_seconds = 30
//! max_message_size_bytes = 1048576
//! log_retention_days = 90
//! log_rotation_size_mb = 1024
//! enable_compression = true
//! ```
//!
//! # Examples
//!
//! Load configuration with defaults:
//! ```ignore
//! let config = ProtocolConfig::new();
//! ```
//!
//! Load from file:
//! ```ignore
//! let config = ProtocolConfig::from_file("protocol.toml")?;
//! ```
//!
//! Load from environment:
//! ```ignore
//! let config = ProtocolConfig::from_env()?;
//! ```
//!
//! Load with priority (file + environment):
//! ```ignore
//! let config = ProtocolConfig::load(Some("protocol.toml"))?;
//! ```
//!
//! Build with fluent API:
//! ```ignore
//! let config = ProtocolConfig::new()
//!     .with_timeout(Duration::from_secs(60))
//!     .with_log_retention(180);
//! ```

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::time::Duration;
use thiserror::Error;

/// Configuration errors
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("TOML parse error: {0}")]
    TomlError(#[from] toml::de::Error),

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("Environment variable error: {0}")]
    EnvError(String),
}

/// Protocol configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolConfig {
    /// Timeout duration for AI requests
    pub timeout_duration: Duration,

    /// Maximum message size in bytes
    pub max_message_size: usize,

    /// Log retention in days
    pub log_retention_days: u32,

    /// Log rotation size in MB
    pub log_rotation_size_mb: u32,

    /// Enable compression
    pub enable_compression: bool,
}

/// Configuration file format (for TOML deserialization)
#[derive(Debug, Serialize, Deserialize)]
struct ConfigFile {
    #[serde(default)]
    ai_automation_protocol: ConfigFileSection,
}

/// Configuration section from file
#[derive(Debug, Serialize, Deserialize, Default)]
struct ConfigFileSection {
    timeout_duration_seconds: Option<u64>,
    max_message_size_bytes: Option<usize>,
    log_retention_days: Option<u32>,
    log_rotation_size_mb: Option<u32>,
    enable_compression: Option<bool>,
}

impl ProtocolConfig {
    /// Creates a new configuration with defaults
    pub fn new() -> Self {
        Self {
            timeout_duration: Duration::from_secs(30),
            max_message_size: 1024 * 1024, // 1MB
            log_retention_days: 90,
            log_rotation_size_mb: 1024,
            enable_compression: true,
        }
    }

    /// Loads configuration from environment variables
    ///
    /// Supported environment variables:
    /// - `PROTOCOL_TIMEOUT_SECS`: Timeout duration in seconds (default: 30)
    /// - `PROTOCOL_MAX_MESSAGE_SIZE`: Max message size in bytes (default: 1048576)
    /// - `PROTOCOL_LOG_RETENTION_DAYS`: Log retention in days (default: 90)
    /// - `PROTOCOL_LOG_ROTATION_SIZE_MB`: Log rotation size in MB (default: 1024)
    /// - `PROTOCOL_ENABLE_COMPRESSION`: Enable compression (default: true)
    pub fn from_env() -> Result<Self, ConfigError> {
        let mut config = Self::new();

        if let Ok(timeout_secs) = std::env::var("PROTOCOL_TIMEOUT_SECS") {
            let secs: u64 = timeout_secs
                .parse()
                .map_err(|_| ConfigError::EnvError("Invalid PROTOCOL_TIMEOUT_SECS".to_string()))?;
            config.timeout_duration = Duration::from_secs(secs);
        }

        if let Ok(max_size) = std::env::var("PROTOCOL_MAX_MESSAGE_SIZE") {
            config.max_message_size = max_size.parse().map_err(|_| {
                ConfigError::EnvError("Invalid PROTOCOL_MAX_MESSAGE_SIZE".to_string())
            })?;
        }

        if let Ok(retention) = std::env::var("PROTOCOL_LOG_RETENTION_DAYS") {
            config.log_retention_days = retention.parse().map_err(|_| {
                ConfigError::EnvError("Invalid PROTOCOL_LOG_RETENTION_DAYS".to_string())
            })?;
        }

        if let Ok(rotation_size) = std::env::var("PROTOCOL_LOG_ROTATION_SIZE_MB") {
            config.log_rotation_size_mb = rotation_size.parse().map_err(|_| {
                ConfigError::EnvError("Invalid PROTOCOL_LOG_ROTATION_SIZE_MB".to_string())
            })?;
        }

        if let Ok(compression) = std::env::var("PROTOCOL_ENABLE_COMPRESSION") {
            config.enable_compression = compression.parse().map_err(|_| {
                ConfigError::EnvError("Invalid PROTOCOL_ENABLE_COMPRESSION".to_string())
            })?;
        }

        Ok(config)
    }

    /// Loads configuration from a TOML file
    ///
    /// File format:
    /// ```toml
    /// [ai_automation_protocol]
    /// timeout_duration_seconds = 30
    /// max_message_size_bytes = 1048576
    /// log_retention_days = 90
    /// log_rotation_size_mb = 1024
    /// enable_compression = true
    /// ```
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let content = fs::read_to_string(path)?;
        let config_file: ConfigFile = toml::from_str(&content)?;

        let mut config = Self::new();

        if let Some(timeout_secs) = config_file.ai_automation_protocol.timeout_duration_seconds {
            config.timeout_duration = Duration::from_secs(timeout_secs);
        }

        if let Some(max_size) = config_file.ai_automation_protocol.max_message_size_bytes {
            config.max_message_size = max_size;
        }

        if let Some(retention) = config_file.ai_automation_protocol.log_retention_days {
            config.log_retention_days = retention;
        }

        if let Some(rotation_size) = config_file.ai_automation_protocol.log_rotation_size_mb {
            config.log_rotation_size_mb = rotation_size;
        }

        if let Some(compression) = config_file.ai_automation_protocol.enable_compression {
            config.enable_compression = compression;
        }

        Ok(config)
    }

    /// Loads configuration from multiple sources with priority:
    /// 1. Environment variables (highest priority)
    /// 2. Configuration file (if provided)
    /// 3. Defaults (lowest priority)
    pub fn load(config_file: Option<&Path>) -> Result<Self, ConfigError> {
        let mut config = Self::new();

        // Load from file if provided
        if let Some(path) = config_file {
            config = Self::from_file(path)?;
        }

        // Override with environment variables
        if let Ok(env_config) = Self::from_env() {
            // Only override values that were explicitly set in environment
            if std::env::var("PROTOCOL_TIMEOUT_SECS").is_ok() {
                config.timeout_duration = env_config.timeout_duration;
            }
            if std::env::var("PROTOCOL_MAX_MESSAGE_SIZE").is_ok() {
                config.max_message_size = env_config.max_message_size;
            }
            if std::env::var("PROTOCOL_LOG_RETENTION_DAYS").is_ok() {
                config.log_retention_days = env_config.log_retention_days;
            }
            if std::env::var("PROTOCOL_LOG_ROTATION_SIZE_MB").is_ok() {
                config.log_rotation_size_mb = env_config.log_rotation_size_mb;
            }
            if std::env::var("PROTOCOL_ENABLE_COMPRESSION").is_ok() {
                config.enable_compression = env_config.enable_compression;
            }
        }

        Ok(config)
    }

    /// Saves configuration to a TOML file
    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<(), ConfigError> {
        let config_file = ConfigFile {
            ai_automation_protocol: ConfigFileSection {
                timeout_duration_seconds: Some(self.timeout_duration.as_secs()),
                max_message_size_bytes: Some(self.max_message_size),
                log_retention_days: Some(self.log_retention_days),
                log_rotation_size_mb: Some(self.log_rotation_size_mb),
                enable_compression: Some(self.enable_compression),
            },
        };

        let content = toml::to_string_pretty(&config_file)
            .map_err(|e| ConfigError::InvalidConfig(e.to_string()))?;

        fs::write(path, content)?;
        Ok(())
    }

    /// Sets timeout duration
    pub fn with_timeout(mut self, duration: Duration) -> Self {
        self.timeout_duration = duration;
        self
    }

    /// Sets maximum message size
    pub fn with_max_message_size(mut self, size: usize) -> Self {
        self.max_message_size = size;
        self
    }

    /// Sets log retention
    pub fn with_log_retention(mut self, days: u32) -> Self {
        self.log_retention_days = days;
        self
    }

    /// Sets log rotation size
    pub fn with_log_rotation_size(mut self, size_mb: u32) -> Self {
        self.log_rotation_size_mb = size_mb;
        self
    }

    /// Sets compression
    pub fn with_compression(mut self, enabled: bool) -> Self {
        self.enable_compression = enabled;
        self
    }

    /// Validates the configuration
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.timeout_duration.as_secs() == 0 {
            return Err(ConfigError::InvalidConfig(
                "Timeout duration must be greater than 0".to_string(),
            ));
        }

        if self.max_message_size == 0 {
            return Err(ConfigError::InvalidConfig(
                "Max message size must be greater than 0".to_string(),
            ));
        }

        if self.log_retention_days == 0 {
            return Err(ConfigError::InvalidConfig(
                "Log retention days must be greater than 0".to_string(),
            ));
        }

        if self.log_rotation_size_mb == 0 {
            return Err(ConfigError::InvalidConfig(
                "Log rotation size must be greater than 0".to_string(),
            ));
        }

        Ok(())
    }
}

impl Default for ProtocolConfig {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_config_creation() {
        let config = ProtocolConfig::new();
        assert_eq!(config.timeout_duration, Duration::from_secs(30));
        assert_eq!(config.max_message_size, 1024 * 1024);
        assert_eq!(config.log_retention_days, 90);
        assert_eq!(config.log_rotation_size_mb, 1024);
        assert!(config.enable_compression);
    }

    #[test]
    fn test_config_builder() {
        let config = ProtocolConfig::new()
            .with_timeout(Duration::from_secs(60))
            .with_max_message_size(2048)
            .with_log_retention(180)
            .with_log_rotation_size(2048)
            .with_compression(false);

        assert_eq!(config.timeout_duration, Duration::from_secs(60));
        assert_eq!(config.max_message_size, 2048);
        assert_eq!(config.log_retention_days, 180);
        assert_eq!(config.log_rotation_size_mb, 2048);
        assert!(!config.enable_compression);
    }

    #[test]
    fn test_config_from_file() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("protocol.toml");

        let config_content = r#"
[ai_automation_protocol]
timeout_duration_seconds = 60
max_message_size_bytes = 2097152
log_retention_days = 180
log_rotation_size_mb = 2048
enable_compression = false
"#;

        fs::write(&config_path, config_content).unwrap();

        let config = ProtocolConfig::from_file(&config_path).unwrap();
        assert_eq!(config.timeout_duration, Duration::from_secs(60));
        assert_eq!(config.max_message_size, 2097152);
        assert_eq!(config.log_retention_days, 180);
        assert_eq!(config.log_rotation_size_mb, 2048);
        assert!(!config.enable_compression);
    }

    #[test]
    fn test_config_from_file_partial() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("protocol.toml");

        let config_content = r#"
[ai_automation_protocol]
timeout_duration_seconds = 45
"#;

        fs::write(&config_path, config_content).unwrap();

        let config = ProtocolConfig::from_file(&config_path).unwrap();
        assert_eq!(config.timeout_duration, Duration::from_secs(45));
        // Other values should be defaults
        assert_eq!(config.max_message_size, 1024 * 1024);
        assert_eq!(config.log_retention_days, 90);
    }

    #[test]
    fn test_config_save() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("protocol.toml");

        let config = ProtocolConfig::new()
            .with_timeout(Duration::from_secs(60))
            .with_max_message_size(2048)
            .with_log_retention(180)
            .with_log_rotation_size(2048)
            .with_compression(false);

        config.save(&config_path).unwrap();

        let loaded_config = ProtocolConfig::from_file(&config_path).unwrap();
        assert_eq!(loaded_config.timeout_duration, config.timeout_duration);
        assert_eq!(loaded_config.max_message_size, config.max_message_size);
        assert_eq!(loaded_config.log_retention_days, config.log_retention_days);
        assert_eq!(
            loaded_config.log_rotation_size_mb,
            config.log_rotation_size_mb
        );
        assert_eq!(loaded_config.enable_compression, config.enable_compression);
    }

    #[test]
    fn test_config_validate() {
        let config = ProtocolConfig::new();
        assert!(config.validate().is_ok());

        let invalid_config = ProtocolConfig {
            timeout_duration: Duration::from_secs(0),
            ..Default::default()
        };
        assert!(invalid_config.validate().is_err());

        let invalid_config = ProtocolConfig {
            max_message_size: 0,
            ..Default::default()
        };
        assert!(invalid_config.validate().is_err());

        let invalid_config = ProtocolConfig {
            log_retention_days: 0,
            ..Default::default()
        };
        assert!(invalid_config.validate().is_err());

        let invalid_config = ProtocolConfig {
            log_rotation_size_mb: 0,
            ..Default::default()
        };
        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn test_config_load_with_file_and_env() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("protocol.toml");

        let config_content = r#"
[ai_automation_protocol]
timeout_duration_seconds = 60
max_message_size_bytes = 2097152
"#;

        fs::write(&config_path, config_content).unwrap();

        // Load with file (no env vars set)
        let config = ProtocolConfig::load(Some(&config_path)).unwrap();
        assert_eq!(config.timeout_duration, Duration::from_secs(60));
        assert_eq!(config.max_message_size, 2097152);
    }

    #[test]
    fn test_config_default() {
        let config = ProtocolConfig::default();
        assert_eq!(config.timeout_duration, Duration::from_secs(30));
        assert_eq!(config.max_message_size, 1024 * 1024);
        assert_eq!(config.log_retention_days, 90);
        assert_eq!(config.log_rotation_size_mb, 1024);
        assert!(config.enable_compression);
    }
}
