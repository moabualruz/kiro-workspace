/// Migration detection and status tracking
///
/// Tracks usage of legacy `wst` vs new `autohelper` commands to determine
/// migration status and provide data-driven deprecation timeline.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use chrono::{DateTime, Utc, Duration};
use anyhow::Result;

/// Migration status information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationStatus {
    /// Count of legacy `wst` command usage
    pub legacy_command_usage: u32,
    /// Count of new `autohelper` command usage
    pub new_command_usage: u32,
    /// Whether migration is complete (no wst usage in 30 days)
    pub migration_complete: bool,
    /// Last time legacy `wst` command was used
    pub last_legacy_usage: Option<DateTime<Utc>>,
    /// Last time new `autohelper` command was used
    pub last_new_usage: Option<DateTime<Utc>>,
    /// Migration percentage (0-100)
    pub migration_percentage: u32,
}

impl MigrationStatus {
    /// Create a new migration status
    pub fn new() -> Self {
        Self {
            legacy_command_usage: 0,
            new_command_usage: 0,
            migration_complete: false,
            last_legacy_usage: None,
            last_new_usage: None,
            migration_percentage: 0,
        }
    }

    /// Calculate migration percentage
    pub fn calculate_percentage(&mut self) {
        let total = self.legacy_command_usage + self.new_command_usage;
        if total == 0 {
            self.migration_percentage = 0;
        } else {
            self.migration_percentage = ((self.new_command_usage as f64 / total as f64) * 100.0) as u32;
        }
    }

    /// Check if migration is complete (no legacy usage in 30 days)
    pub fn check_migration_complete(&mut self) {
        if let Some(last_usage) = self.last_legacy_usage {
            let thirty_days_ago = Utc::now() - Duration::days(30);
            self.migration_complete = last_usage < thirty_days_ago;
        } else {
            self.migration_complete = true;
        }
    }

    /// Record legacy command usage
    pub fn record_legacy_usage(&mut self) {
        self.legacy_command_usage += 1;
        self.last_legacy_usage = Some(Utc::now());
        self.calculate_percentage();
        self.check_migration_complete();
    }

    /// Record new command usage
    pub fn record_new_usage(&mut self) {
        self.new_command_usage += 1;
        self.last_new_usage = Some(Utc::now());
        self.calculate_percentage();
        self.check_migration_complete();
    }

    /// Get human-readable migration status
    pub fn status_message(&self) -> String {
        if self.migration_complete {
            "✓ Migration complete - no legacy command usage in 30 days".to_string()
        } else if self.migration_percentage >= 90 {
            format!(
                "✓ Migration nearly complete - {}% of commands using new name",
                self.migration_percentage
            )
        } else if self.migration_percentage >= 50 {
            format!(
                "⚠ Migration in progress - {}% of commands using new name",
                self.migration_percentage
            )
        } else {
            format!(
                "⚠ Migration not started - only {}% of commands using new name",
                self.migration_percentage
            )
        }
    }
}

impl Default for MigrationStatus {
    fn default() -> Self {
        Self::new()
    }
}

/// Migration status file location
pub fn migration_status_file() -> Result<PathBuf> {
    let config_dir = dirs::config_dir()
        .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))?;
    Ok(config_dir.join("autohelper").join("migration-status.json"))
}

/// Load migration status from file
pub async fn load_migration_status() -> Result<MigrationStatus> {
    let path = migration_status_file()?;
    
    if !path.exists() {
        return Ok(MigrationStatus::new());
    }
    
    let content = tokio::fs::read_to_string(&path).await?;
    let status = serde_json::from_str(&content)?;
    Ok(status)
}

/// Save migration status to file
pub async fn save_migration_status(status: &MigrationStatus) -> Result<()> {
    let path = migration_status_file()?;
    
    // Create parent directories if needed
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    
    let content = serde_json::to_string_pretty(status)?;
    tokio::fs::write(&path, content).await?;
    Ok(())
}

/// Record command usage (legacy or new)
pub async fn record_command_usage(is_legacy: bool) -> Result<()> {
    let mut status = load_migration_status().await?;
    
    if is_legacy {
        status.record_legacy_usage();
    } else {
        status.record_new_usage();
    }
    
    save_migration_status(&status).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_status_new() {
        let status = MigrationStatus::new();
        assert_eq!(status.legacy_command_usage, 0);
        assert_eq!(status.new_command_usage, 0);
        assert!(!status.migration_complete);
        assert_eq!(status.migration_percentage, 0);
    }

    #[test]
    fn test_record_legacy_usage() {
        let mut status = MigrationStatus::new();
        status.record_legacy_usage();
        assert_eq!(status.legacy_command_usage, 1);
        assert_eq!(status.migration_percentage, 0);
    }

    #[test]
    fn test_record_new_usage() {
        let mut status = MigrationStatus::new();
        status.record_new_usage();
        assert_eq!(status.new_command_usage, 1);
        assert_eq!(status.migration_percentage, 100);
    }

    #[test]
    fn test_calculate_percentage() {
        let mut status = MigrationStatus::new();
        status.legacy_command_usage = 1;
        status.new_command_usage = 9;
        status.calculate_percentage();
        assert_eq!(status.migration_percentage, 90);
    }

    #[test]
    fn test_status_message() {
        let mut status = MigrationStatus::new();
        status.new_command_usage = 100;
        status.calculate_percentage();
        assert!(status.status_message().contains("100%"));
    }
}
