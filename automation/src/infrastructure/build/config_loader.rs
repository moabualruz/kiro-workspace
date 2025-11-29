//! Build configuration loading and validation.
//!
//! This module provides traits and implementations for loading build target
//! configurations from files and validating them against known Rust toolchain identifiers.

use crate::infrastructure::build::cross_platform::BuildTarget;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Errors that can occur during configuration loading and validation.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// File I/O error
    #[error("Failed to read configuration file: {0}")]
    IoError(#[from] std::io::Error),

    /// TOML parsing error
    #[error("Failed to parse TOML configuration: {0}")]
    TomlError(#[from] toml::de::Error),

    /// JSON parsing error
    #[error("Failed to parse JSON configuration: {0}")]
    JsonError(#[from] serde_json::Error),

    /// Configuration validation error
    #[error("Configuration validation failed: {0}")]
    ValidationError(String),

    /// Target not found
    #[error("Build target '{0}' not found in configuration")]
    TargetNotFound(String),

    /// Invalid configuration format
    #[error("Invalid configuration format: {0}")]
    InvalidFormat(String),
}

/// Errors that can occur during target validation.
#[derive(Debug, Error)]
pub enum ValidationError {
    /// Invalid rustup target identifier
    #[error("Invalid rustup target: {0}")]
    InvalidTarget(String),

    /// Target validation failed
    #[error("Target validation failed: {0}")]
    ValidationFailed(String),
}

/// Configuration file format for build targets.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildConfigFile {
    /// List of build targets to compile for
    pub targets: Vec<BuildTarget>,
}

/// Trait for loading and validating build target configurations.
pub trait BuildConfigLoader {
    /// Loads build targets from configuration.
    ///
    /// # Returns
    ///
    /// A vector of validated build targets, or an error if loading fails.
    fn load_targets(&self) -> Result<Vec<BuildTarget>, ConfigError>;

    /// Validates a set of build targets.
    ///
    /// # Arguments
    ///
    /// * `targets` - The targets to validate
    ///
    /// # Returns
    ///
    /// `Ok(())` if all targets are valid, or an error describing validation failures.
    fn validate_targets(&self, targets: &[BuildTarget]) -> Result<(), ValidationError>;

    /// Gets a specific target by name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the target to retrieve
    ///
    /// # Returns
    ///
    /// The requested target, or an error if not found.
    fn get_target(&self, name: &str) -> Result<BuildTarget, ConfigError>;
}

/// Default implementation of BuildConfigLoader that loads from a file.
pub struct FileConfigLoader {
    config_path: PathBuf,
}

impl FileConfigLoader {
    /// Creates a new file-based configuration loader.
    ///
    /// # Arguments
    ///
    /// * `config_path` - Path to the configuration file (TOML or JSON)
    pub fn new(config_path: impl AsRef<Path>) -> Self {
        Self {
            config_path: config_path.as_ref().to_path_buf(),
        }
    }

    /// Loads configuration from a TOML file.
    fn load_from_toml(&self) -> Result<BuildConfigFile, ConfigError> {
        let content = fs::read_to_string(&self.config_path)?;
        let config: BuildConfigFile = toml::from_str(&content)?;
        Ok(config)
    }

    /// Loads configuration from a JSON file.
    fn load_from_json(&self) -> Result<BuildConfigFile, ConfigError> {
        let content = fs::read_to_string(&self.config_path)?;
        let config: BuildConfigFile = serde_json::from_str(&content)?;
        Ok(config)
    }

    /// Determines the file format based on extension and loads accordingly.
    fn load_config(&self) -> Result<BuildConfigFile, ConfigError> {
        let extension = self
            .config_path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");

        match extension {
            "toml" => self.load_from_toml(),
            "json" => self.load_from_json(),
            _ => Err(ConfigError::InvalidFormat(
                "Configuration file must be TOML or JSON".to_string(),
            )),
        }
    }
}

impl BuildConfigLoader for FileConfigLoader {
    fn load_targets(&self) -> Result<Vec<BuildTarget>, ConfigError> {
        let config = self.load_config()?;

        if config.targets.is_empty() {
            return Err(ConfigError::ValidationError(
                "Configuration must contain at least one build target".to_string(),
            ));
        }

        // Validate all targets
        self.validate_targets(&config.targets)
            .map_err(|e| ConfigError::ValidationError(e.to_string()))?;

        Ok(config.targets)
    }

    fn validate_targets(&self, targets: &[BuildTarget]) -> Result<(), ValidationError> {
        if targets.is_empty() {
            return Err(ValidationError::ValidationFailed(
                "At least one target must be configured".to_string(),
            ));
        }

        for target in targets {
            target.validate().map_err(|e| ValidationError::InvalidTarget(e))?;
        }

        Ok(())
    }

    fn get_target(&self, name: &str) -> Result<BuildTarget, ConfigError> {
        let targets = self.load_targets()?;
        targets
            .into_iter()
            .find(|t| t.name == name)
            .ok_or_else(|| ConfigError::TargetNotFound(name.to_string()))
    }
}

/// In-memory configuration loader for testing and programmatic use.
pub struct MemoryConfigLoader {
    targets: Vec<BuildTarget>,
}

impl MemoryConfigLoader {
    /// Creates a new in-memory configuration loader.
    ///
    /// # Arguments
    ///
    /// * `targets` - The build targets to use
    pub fn new(targets: Vec<BuildTarget>) -> Self {
        Self { targets }
    }

    /// Creates a loader with default targets (all supported platforms).
    pub fn with_defaults() -> Self {
        Self {
            targets: BuildTarget::all_defaults(),
        }
    }
}

impl BuildConfigLoader for MemoryConfigLoader {
    fn load_targets(&self) -> Result<Vec<BuildTarget>, ConfigError> {
        if self.targets.is_empty() {
            return Err(ConfigError::ValidationError(
                "Configuration must contain at least one build target".to_string(),
            ));
        }

        self.validate_targets(&self.targets)
            .map_err(|e| ConfigError::ValidationError(e.to_string()))?;

        Ok(self.targets.clone())
    }

    fn validate_targets(&self, targets: &[BuildTarget]) -> Result<(), ValidationError> {
        if targets.is_empty() {
            return Err(ValidationError::ValidationFailed(
                "At least one target must be configured".to_string(),
            ));
        }

        for target in targets {
            target.validate().map_err(|e| ValidationError::InvalidTarget(e))?;
        }

        Ok(())
    }

    fn get_target(&self, name: &str) -> Result<BuildTarget, ConfigError> {
        self.targets
            .iter()
            .find(|t| t.name == name)
            .cloned()
            .ok_or_else(|| ConfigError::TargetNotFound(name.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_memory_loader_with_defaults() {
        let loader = MemoryConfigLoader::with_defaults();
        let targets = loader.load_targets().expect("Failed to load targets");

        assert_eq!(targets.len(), 4);
        assert!(targets.iter().any(|t| t.name == "linux-x86_64"));
        assert!(targets.iter().any(|t| t.name == "macos-x86_64"));
        assert!(targets.iter().any(|t| t.name == "macos-arm64"));
        assert!(targets.iter().any(|t| t.name == "windows-x86_64"));
    }

    #[test]
    fn test_memory_loader_custom_targets() {
        let targets = vec![BuildTarget::linux_x86_64(), BuildTarget::windows_x86_64()];
        let loader = MemoryConfigLoader::new(targets.clone());

        let loaded = loader.load_targets().expect("Failed to load targets");
        assert_eq!(loaded.len(), 2);
    }

    #[test]
    fn test_memory_loader_empty_targets() {
        let loader = MemoryConfigLoader::new(vec![]);
        let result = loader.load_targets();

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("at least one build target"));
    }

    #[test]
    fn test_memory_loader_get_target() {
        let loader = MemoryConfigLoader::with_defaults();

        let target = loader.get_target("linux-x86_64");
        assert!(target.is_ok());
        assert_eq!(target.unwrap().name, "linux-x86_64");

        let target = loader.get_target("nonexistent");
        assert!(target.is_err());
    }

    #[test]
    fn test_memory_loader_validate_targets() {
        let loader = MemoryConfigLoader::with_defaults();
        let targets = vec![BuildTarget::linux_x86_64(), BuildTarget::macos_arm64()];

        let result = loader.validate_targets(&targets);
        assert!(result.is_ok());
    }

    #[test]
    fn test_memory_loader_validate_empty_targets() {
        let loader = MemoryConfigLoader::with_defaults();
        let result = loader.validate_targets(&[]);

        assert!(result.is_err());
    }

    #[test]
    fn test_file_loader_toml() {
        use tempfile::NamedTempFile;
        use std::io::Write;
        
        let temp_dir = tempfile::TempDir::new().expect("Failed to create temp dir");
        let config_path = temp_dir.path().join("config.toml");
        
        let mut file = std::fs::File::create(&config_path).expect("Failed to create file");
        let config_content = r#"
[[targets]]
name = "linux-x86_64"
rustup_target = "x86_64-unknown-linux-gnu"
os = "linux"
arch = "x86_64"
binary_suffix = ""
compiler_flags = []
"#;
        file.write_all(config_content.as_bytes())
            .expect("Failed to write to file");

        let loader = FileConfigLoader::new(&config_path);
        let targets = loader.load_targets().expect("Failed to load targets");

        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].name, "linux-x86_64");
    }

    #[test]
    fn test_file_loader_json() {
        use tempfile::NamedTempFile;
        use std::io::Write;
        
        let temp_dir = tempfile::TempDir::new().expect("Failed to create temp dir");
        let config_path = temp_dir.path().join("config.json");
        
        let mut file = std::fs::File::create(&config_path).expect("Failed to create file");
        let config_content = r#"
{
  "targets": [
    {
      "name": "linux-x86_64",
      "rustup_target": "x86_64-unknown-linux-gnu",
      "os": "linux",
      "arch": "x86_64",
      "binary_suffix": "",
      "compiler_flags": []
    }
  ]
}
"#;
        file.write_all(config_content.as_bytes())
            .expect("Failed to write to file");

        let loader = FileConfigLoader::new(&config_path);
        let targets = loader.load_targets().expect("Failed to load targets");

        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].name, "linux-x86_64");
    }

    #[test]
    fn test_file_loader_invalid_format() {
        let mut file = NamedTempFile::new().expect("Failed to create temp file");
        file.write_all(b"invalid content")
            .expect("Failed to write to temp file");

        let loader = FileConfigLoader::new(file.path());
        let result = loader.load_targets();

        assert!(result.is_err());
    }

    #[test]
    fn test_file_loader_unsupported_extension() {
        let mut file = NamedTempFile::new().expect("Failed to create temp file");
        file.write_all(b"content").expect("Failed to write to temp file");

        let path = file.path().to_path_buf();
        let yaml_path = path.with_extension("yaml");

        let loader = FileConfigLoader::new(&yaml_path);
        let result = loader.load_targets();

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("TOML or JSON"));
    }
}
