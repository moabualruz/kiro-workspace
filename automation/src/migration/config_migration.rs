/// Configuration migration from legacy `wst` to AutoHelper
///
/// Handles detection, backup, conversion, and validation of legacy configuration
/// during the migration from `wst` to `autohelper`.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use anyhow::{Result, anyhow};
use chrono::Utc;

/// Legacy configuration format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegacyConfig {
    /// Configuration version
    pub version: String,
    /// Workspace settings
    pub workspace: Option<serde_json::Value>,
    /// Project settings
    pub projects: Option<serde_json::Value>,
    /// Generation settings
    pub generation: Option<serde_json::Value>,
    /// Other settings
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

/// New configuration format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewConfig {
    /// Configuration version
    pub version: String,
    /// Workspace settings
    pub workspace: Option<serde_json::Value>,
    /// Projects settings
    pub projects: Option<serde_json::Value>,
    /// Generation settings
    pub generation: Option<serde_json::Value>,
    /// Migration metadata
    pub migration: MigrationMetadata,
    /// Other settings
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

/// Migration metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationMetadata {
    /// When the migration occurred
    pub migrated_at: String,
    /// Source configuration path
    pub source_config: String,
    /// Backup configuration path
    pub backup_config: String,
    /// Migration status
    pub status: String,
}

/// Migration result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationResult {
    /// Whether migration was successful
    pub success: bool,
    /// Migration status message
    pub message: String,
    /// Source configuration path
    pub source_config: Option<PathBuf>,
    /// New configuration path
    pub new_config: Option<PathBuf>,
    /// Backup configuration path
    pub backup_config: Option<PathBuf>,
    /// Warnings during migration
    pub warnings: Vec<String>,
    /// Errors during migration
    pub errors: Vec<String>,
}

impl MigrationResult {
    /// Create a successful migration result
    pub fn success(message: impl Into<String>) -> Self {
        Self {
            success: true,
            message: message.into(),
            source_config: None,
            new_config: None,
            backup_config: None,
            warnings: Vec::new(),
            errors: Vec::new(),
        }
    }

    /// Create a failed migration result
    pub fn failure(message: impl Into<String>) -> Self {
        Self {
            success: false,
            message: message.into(),
            source_config: None,
            new_config: None,
            backup_config: None,
            warnings: Vec::new(),
            errors: Vec::new(),
        }
    }

    /// Add a warning
    pub fn with_warning(mut self, warning: impl Into<String>) -> Self {
        self.warnings.push(warning.into());
        self
    }

    /// Add an error
    pub fn with_error(mut self, error: impl Into<String>) -> Self {
        self.errors.push(error.into());
        self
    }
}

/// Configuration migration tool
pub struct ConfigMigrator;

impl ConfigMigrator {
    /// Detect legacy configuration
    pub async fn detect_legacy_config() -> Result<Option<PathBuf>> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| anyhow!("Could not determine config directory"))?;
        
        // Check for legacy .workspace/config.yaml
        let legacy_path = config_dir.join(".workspace").join("config.yaml");
        if legacy_path.exists() {
            return Ok(Some(legacy_path));
        }
        
        // Check for legacy .workspace/config.json
        let legacy_path = config_dir.join(".workspace").join("config.json");
        if legacy_path.exists() {
            return Ok(Some(legacy_path));
        }
        
        Ok(None)
    }

    /// Backup legacy configuration
    pub async fn backup_config(source: &PathBuf) -> Result<PathBuf> {
        let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
        let backup_name = format!("config.backup.{}.json", timestamp);
        
        let backup_dir = source.parent()
            .ok_or_else(|| anyhow!("Could not determine backup directory"))?;
        let backup_path = backup_dir.join(&backup_name);
        
        let content = tokio::fs::read(source).await?;
        tokio::fs::write(&backup_path, content).await?;
        
        Ok(backup_path)
    }

    /// Convert legacy configuration to new format
    pub async fn convert_config(source: &PathBuf) -> Result<NewConfig> {
        let content = tokio::fs::read_to_string(source).await?;
        
        // Try to parse as JSON first
        let legacy: LegacyConfig = if let Ok(config) = serde_json::from_str(&content) {
            config
        } else {
            // Try to parse as YAML
            serde_yaml::from_str(&content)?
        };
        
        // Convert to new format
        let new_config = NewConfig {
            version: "2.0.0".to_string(),
            workspace: legacy.workspace,
            projects: legacy.projects,
            generation: legacy.generation,
            migration: MigrationMetadata {
                migrated_at: Utc::now().to_rfc3339(),
                source_config: source.to_string_lossy().to_string(),
                backup_config: String::new(), // Will be filled in by caller
                status: "completed".to_string(),
            },
            other: legacy.other,
        };
        
        Ok(new_config)
    }

    /// Validate new configuration
    pub async fn validate_config(config: &NewConfig) -> Result<()> {
        // Check required fields
        if config.version.is_empty() {
            return Err(anyhow!("Configuration version is required"));
        }
        
        // Validate version format
        if !config.version.contains('.') {
            return Err(anyhow!("Configuration version must be in format X.Y.Z"));
        }
        
        Ok(())
    }

    /// Write new configuration
    pub async fn write_config(config: &NewConfig, target: &PathBuf) -> Result<()> {
        // Create parent directories if needed
        if let Some(parent) = target.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        
        let content = serde_json::to_string_pretty(config)?;
        tokio::fs::write(target, content).await?;
        
        Ok(())
    }

    /// Create migration report
    pub fn create_migration_report(
        source: &PathBuf,
        backup: &PathBuf,
        target: &PathBuf,
    ) -> MigrationResult {
        MigrationResult {
            success: true,
            message: "Configuration migration completed successfully".to_string(),
            source_config: Some(source.clone()),
            new_config: Some(target.clone()),
            backup_config: Some(backup.clone()),
            warnings: vec![
                "Please review the new configuration file".to_string(),
                "Some settings may need manual adjustment".to_string(),
            ],
            errors: Vec::new(),
        }
    }

    /// Run full migration
    pub async fn migrate() -> Result<MigrationResult> {
        // 1. Detect legacy configuration
        let legacy_config = match Self::detect_legacy_config().await? {
            Some(path) => path,
            None => {
                return Ok(MigrationResult::success("No legacy configuration found"));
            }
        };
        
        // 2. Backup legacy configuration
        let backup_config = Self::backup_config(&legacy_config).await?;
        
        // 3. Convert to new format
        let new_config = Self::convert_config(&legacy_config).await?;
        
        // 4. Validate new configuration
        Self::validate_config(&new_config).await?;
        
        // 5. Write new configuration
        let config_dir = dirs::config_dir()
            .ok_or_else(|| anyhow!("Could not determine config directory"))?;
        let new_config_path = config_dir.join("autohelper").join("config.json");
        
        Self::write_config(&new_config, &new_config_path).await?;
        
        // 6. Create migration report
        Ok(Self::create_migration_report(&legacy_config, &backup_config, &new_config_path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_result_success() {
        let result = MigrationResult::success("Test success");
        assert!(result.success);
        assert_eq!(result.message, "Test success");
    }

    #[test]
    fn test_migration_result_failure() {
        let result = MigrationResult::failure("Test failure");
        assert!(!result.success);
        assert_eq!(result.message, "Test failure");
    }

    #[test]
    fn test_migration_result_with_warning() {
        let result = MigrationResult::success("Test")
            .with_warning("Warning 1")
            .with_warning("Warning 2");
        assert_eq!(result.warnings.len(), 2);
    }

    #[test]
    fn test_migration_result_with_error() {
        let result = MigrationResult::failure("Test")
            .with_error("Error 1");
        assert_eq!(result.errors.len(), 1);
    }
}
