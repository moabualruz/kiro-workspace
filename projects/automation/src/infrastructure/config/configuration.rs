//! Configuration management
//!
//! Provides configuration loading and management from environment variables and files.

use std::collections::HashMap;

/// Configuration error type
#[derive(Debug, Clone)]
pub enum ConfigError {
    /// Configuration not found
    NotFound(String),
    /// Invalid configuration value
    InvalidValue(String),
    /// Configuration validation failed
    ValidationFailed(String),
    /// File not found
    FileNotFound(String),
    /// Parsing error
    ParsingError(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::NotFound(msg) => write!(f, "Not found: {}", msg),
            ConfigError::InvalidValue(msg) => write!(f, "Invalid value: {}", msg),
            ConfigError::ValidationFailed(msg) => write!(f, "Validation failed: {}", msg),
            ConfigError::FileNotFound(msg) => write!(f, "File not found: {}", msg),
            ConfigError::ParsingError(msg) => write!(f, "Parsing error: {}", msg),
        }
    }
}

impl std::error::Error for ConfigError {}

/// Result type for configuration operations
pub type ConfigResult<T> = Result<T, ConfigError>;

/// Configuration trait
///
/// Defines the interface for configuration management.
pub trait Configuration: Send + Sync {
    /// Get a configuration value
    fn get(&self, key: &str) -> ConfigResult<String>;

    /// Get a configuration value with a default
    fn get_or_default(&self, key: &str, default: &str) -> String {
        self.get(key).unwrap_or_else(|_| default.to_string())
    }

    /// Set a configuration value
    fn set(&self, key: &str, value: String) -> ConfigResult<()>;

    /// Check if a configuration key exists
    fn exists(&self, key: &str) -> bool;

    /// Get all configuration keys
    fn keys(&self) -> Vec<String>;

    /// Validate configuration
    fn validate(&self) -> ConfigResult<()>;
}

/// In-memory configuration implementation
///
/// This is a reference implementation for testing purposes.
pub struct InMemoryConfiguration {
    values: std::sync::Arc<std::sync::RwLock<HashMap<String, String>>>,
}

impl InMemoryConfiguration {
    /// Create a new in-memory configuration
    pub fn new() -> Self {
        Self {
            values: std::sync::Arc::new(std::sync::RwLock::new(HashMap::new())),
        }
    }

    /// Load configuration from environment variables
    pub fn from_env() -> Self {
        let config = Self::new();
        for (key, value) in std::env::vars() {
            let _ = config.set(&key, value);
        }
        config
    }
}

impl Default for InMemoryConfiguration {
    fn default() -> Self {
        Self::new()
    }
}

impl Configuration for InMemoryConfiguration {
    fn get(&self, key: &str) -> ConfigResult<String> {
        let values = self
            .values
            .read()
            .map_err(|e| ConfigError::ValidationFailed(format!("Lock error: {}", e)))?;

        values
            .get(key)
            .cloned()
            .ok_or_else(|| ConfigError::NotFound(key.to_string()))
    }

    fn set(&self, key: &str, value: String) -> ConfigResult<()> {
        let mut values = self
            .values
            .write()
            .map_err(|e| ConfigError::ValidationFailed(format!("Lock error: {}", e)))?;

        values.insert(key.to_string(), value);
        Ok(())
    }

    fn exists(&self, key: &str) -> bool {
        self.values
            .read()
            .map(|v| v.contains_key(key))
            .unwrap_or(false)
    }

    fn keys(&self) -> Vec<String> {
        self.values
            .read()
            .map(|v| v.keys().cloned().collect())
            .unwrap_or_default()
    }

    fn validate(&self) -> ConfigResult<()> {
        // Basic validation - can be extended
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_configuration_set_and_get() -> ConfigResult<()> {
        let config = InMemoryConfiguration::new();

        config.set("database_url", "sqlite://data.db".to_string())?;
        let value = config.get("database_url")?;

        assert_eq!(value, "sqlite://data.db");
        Ok(())
    }

    #[test]
    fn test_configuration_not_found() {
        let config = InMemoryConfiguration::new();
        let result = config.get("nonexistent");

        assert!(result.is_err());
    }

    #[test]
    fn test_configuration_get_or_default() -> ConfigResult<()> {
        let config = InMemoryConfiguration::new();

        config.set("key1", "value1".to_string())?;

        let value1 = config.get_or_default("key1", "default");
        let value2 = config.get_or_default("nonexistent", "default");

        assert_eq!(value1, "value1");
        assert_eq!(value2, "default");
        Ok(())
    }

    #[test]
    fn test_configuration_exists() -> ConfigResult<()> {
        let config = InMemoryConfiguration::new();

        config.set("key1", "value1".to_string())?;

        assert!(config.exists("key1"));
        assert!(!config.exists("nonexistent"));
        Ok(())
    }

    #[test]
    fn test_configuration_keys() -> ConfigResult<()> {
        let config = InMemoryConfiguration::new();

        config.set("key1", "value1".to_string())?;
        config.set("key2", "value2".to_string())?;

        let keys = config.keys();
        assert_eq!(keys.len(), 2);
        Ok(())
    }
}
