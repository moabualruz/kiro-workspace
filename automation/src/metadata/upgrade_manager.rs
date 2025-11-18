//! Workspace upgrade manager
//!
//! Orchestrates the complete workspace upgrade process including validation,
//! backup, migration, testing, and rollback.

use crate::core::versioning::SemanticVersion;
use crate::metadata::error::{MetadataError, MetadataResult};
use crate::metadata::upgrade_backup::{BackupManager, BackupMetadata, RecoveryExecutionRecord};
use crate::metadata::upgrade_migration::{MigrationExecutionRecord, MigrationExecutor};
use crate::metadata::upgrade_validation::{UpgradeValidationResult, UpgradeValidator};
use crate::metadata::workspace_versioning::WorkspaceVersioningManager;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Upgrade process state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpgradeState {
    /// Upgrade is pending
    Pending,
    /// Pre-upgrade validation in progress
    Validating,
    /// Backup in progress
    BackingUp,
    /// Migration in progress
    Migrating,
    /// Testing in progress
    Testing,
    /// Verification in progress
    Verifying,
    /// Upgrade completed successfully
    Completed,
    /// Upgrade failed
    Failed,
    /// Rollback in progress
    RollingBack,
    /// Rollback completed
    RolledBack,
}

/// Upgrade execution record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeExecutionRecord {
    /// Upgrade ID
    pub id: String,

    /// From version
    pub from_version: SemanticVersion,

    /// To version
    pub to_version: SemanticVersion,

    /// Current state
    pub state: UpgradeState,

    /// Start time
    pub started_at: DateTime<Utc>,

    /// End time
    pub ended_at: Option<DateTime<Utc>>,

    /// Validation result
    pub validation_result: Option<UpgradeValidationResult>,

    /// Backup metadata
    pub backup_metadata: Option<BackupMetadata>,

    /// Migration records
    pub migration_records: Vec<MigrationExecutionRecord>,

    /// Recovery record (if rollback occurred)
    pub recovery_record: Option<RecoveryExecutionRecord>,

    /// Error message (if failed)
    pub error_message: Option<String>,

    /// Executed by
    pub executed_by: Option<String>,

    /// Upgrade history
    pub history: Vec<UpgradeHistoryEntry>,
}

/// Upgrade history entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeHistoryEntry {
    /// Timestamp
    pub timestamp: DateTime<Utc>,

    /// State transition
    pub state_transition: String,

    /// Details
    pub details: String,
}

/// Upgrade manager
#[derive(Debug, Clone)]
pub struct UpgradeManager {
    /// Backup manager
    backup_manager: BackupManager,

    /// Migration executor
    migration_executor: MigrationExecutor,

    /// Versioning manager
    versioning_manager: WorkspaceVersioningManager,

    /// Upgrade execution records
    execution_records: Vec<UpgradeExecutionRecord>,
}

impl UpgradeManager {
    /// Create a new upgrade manager
    pub fn new(
        backup_manager: BackupManager,
        migration_executor: MigrationExecutor,
        versioning_manager: WorkspaceVersioningManager,
    ) -> Self {
        UpgradeManager {
            backup_manager,
            migration_executor,
            versioning_manager,
            execution_records: Vec::new(),
        }
    }

    /// Start upgrade process
    pub fn start_upgrade(
        &mut self,
        from_version: SemanticVersion,
        to_version: SemanticVersion,
        executed_by: Option<String>,
    ) -> MetadataResult<UpgradeExecutionRecord> {
        let upgrade_id = format!("upgrade_{}", Utc::now().format("%Y%m%d_%H%M%S"));

        let mut record = UpgradeExecutionRecord {
            id: upgrade_id,
            from_version,
            to_version,
            state: UpgradeState::Pending,
            started_at: Utc::now(),
            ended_at: None,
            validation_result: None,
            backup_metadata: None,
            migration_records: Vec::new(),
            recovery_record: None,
            error_message: None,
            executed_by: executed_by.clone(),
            history: Vec::new(),
        };

        record.add_history("Pending", "Upgrade process started");

        self.execution_records.push(record.clone());
        Ok(record)
    }

    /// Validate upgrade
    pub fn validate_upgrade(
        &mut self,
        upgrade_id: &str,
    ) -> MetadataResult<UpgradeValidationResult> {
        let record = self
            .execution_records
            .iter_mut()
            .find(|r| r.id == upgrade_id)
            .ok_or_else(|| {
                MetadataError::not_found(format!("Upgrade not found: {}", upgrade_id))
            })?;

        record.state = UpgradeState::Validating;
        record.add_history("Validating", "Starting upgrade validation");

        let validator = UpgradeValidator::new(
            record.from_version,
            record.to_version,
            self.versioning_manager.clone(),
        );

        let validation_result = validator.validate_upgrade()?;

        record.validation_result = Some(validation_result.clone());

        if validation_result.is_valid {
            record.add_history("Validating", "Validation passed");
        } else {
            record.add_history("Validating", "Validation failed");
            record.state = UpgradeState::Failed;
            record.error_message = Some("Validation failed".to_string());
        }

        Ok(validation_result)
    }

    /// Create backup
    pub fn create_backup(&mut self, upgrade_id: &str) -> MetadataResult<BackupMetadata> {
        let record = self
            .execution_records
            .iter_mut()
            .find(|r| r.id == upgrade_id)
            .ok_or_else(|| {
                MetadataError::not_found(format!("Upgrade not found: {}", upgrade_id))
            })?;

        record.state = UpgradeState::BackingUp;
        record.add_history("BackingUp", "Creating workspace backup");

        let backup = self.backup_manager.create_backup(
            record.from_version,
            Some(format!("Backup before upgrade to {}", record.to_version)),
            record.executed_by.clone(),
        )?;

        // Verify backup
        self.backup_manager.verify_backup(&backup.id)?;

        record.backup_metadata = Some(backup.clone());
        record.add_history("BackingUp", "Backup created and verified");

        Ok(backup)
    }

    /// Execute migrations
    pub fn execute_migrations(&mut self, upgrade_id: &str) -> MetadataResult<()> {
        let record = self
            .execution_records
            .iter_mut()
            .find(|r| r.id == upgrade_id)
            .ok_or_else(|| {
                MetadataError::not_found(format!("Upgrade not found: {}", upgrade_id))
            })?;

        record.state = UpgradeState::Migrating;
        record.add_history("Migrating", "Starting migrations");

        let from_version = record.from_version;
        let to_version = record.to_version;
        let executed_by = record.executed_by.clone();

        let migrations = self
            .migration_executor
            .get_migrations_for_upgrade(from_version, to_version)?;

        let migration_ids: Vec<String> = migrations.iter().map(|m| m.id.clone()).collect();

        for migration_id in migration_ids {
            let exec_record = self
                .migration_executor
                .execute_migration(&migration_id, executed_by.clone())?;

            let record = self
                .execution_records
                .iter_mut()
                .find(|r| r.id == upgrade_id)
                .ok_or_else(|| {
                    MetadataError::not_found(format!("Upgrade not found: {}", upgrade_id))
                })?;

            record.migration_records.push(exec_record);
        }

        let record = self
            .execution_records
            .iter_mut()
            .find(|r| r.id == upgrade_id)
            .ok_or_else(|| {
                MetadataError::not_found(format!("Upgrade not found: {}", upgrade_id))
            })?;

        record.add_history("Migrating", "Migrations completed");
        Ok(())
    }

    /// Verify upgrade
    pub fn verify_upgrade(&mut self, upgrade_id: &str) -> MetadataResult<bool> {
        let record = self
            .execution_records
            .iter_mut()
            .find(|r| r.id == upgrade_id)
            .ok_or_else(|| {
                MetadataError::not_found(format!("Upgrade not found: {}", upgrade_id))
            })?;

        record.state = UpgradeState::Verifying;
        record.add_history("Verifying", "Verifying upgrade");

        // Verify all migrations completed successfully
        let all_successful = record
            .migration_records
            .iter()
            .all(|m| m.status == crate::metadata::upgrade_migration::MigrationStatus::Completed);

        if all_successful {
            record.state = UpgradeState::Completed;
            record.ended_at = Some(Utc::now());
            record.add_history("Completed", "Upgrade completed successfully");
            Ok(true)
        } else {
            record.state = UpgradeState::Failed;
            record.error_message = Some("Some migrations failed".to_string());
            record.add_history("Failed", "Upgrade verification failed");
            Ok(false)
        }
    }

    /// Rollback upgrade
    pub fn rollback_upgrade(
        &mut self,
        upgrade_id: &str,
    ) -> MetadataResult<RecoveryExecutionRecord> {
        let record = self
            .execution_records
            .iter_mut()
            .find(|r| r.id == upgrade_id)
            .ok_or_else(|| {
                MetadataError::not_found(format!("Upgrade not found: {}", upgrade_id))
            })?;

        record.state = UpgradeState::RollingBack;
        record.add_history("RollingBack", "Starting rollback");

        let backup_id = record
            .backup_metadata
            .as_ref()
            .ok_or_else(|| MetadataError::invalid("No backup available for rollback".to_string()))?
            .id
            .clone();

        let recovery_point = self
            .backup_manager
            .create_recovery_point(&backup_id, None)?;

        let recovery_record = self
            .backup_manager
            .execute_recovery(&recovery_point.id, record.executed_by.clone())?;

        record.recovery_record = Some(recovery_record.clone());
        record.state = UpgradeState::RolledBack;
        record.add_history("RolledBack", "Rollback completed");

        Ok(recovery_record)
    }

    /// Get upgrade record
    pub fn get_upgrade_record(&self, upgrade_id: &str) -> Option<&UpgradeExecutionRecord> {
        self.execution_records.iter().find(|r| r.id == upgrade_id)
    }

    /// Get all upgrade records
    pub fn get_all_upgrade_records(&self) -> &[UpgradeExecutionRecord] {
        &self.execution_records
    }

    /// Get upgrade statistics
    pub fn get_upgrade_statistics(&self) -> UpgradeStatistics {
        let total_upgrades = self.execution_records.len();
        let successful_upgrades = self
            .execution_records
            .iter()
            .filter(|r| r.state == UpgradeState::Completed)
            .count();
        let failed_upgrades = self
            .execution_records
            .iter()
            .filter(|r| r.state == UpgradeState::Failed)
            .count();
        let rolled_back_upgrades = self
            .execution_records
            .iter()
            .filter(|r| r.state == UpgradeState::RolledBack)
            .count();

        UpgradeStatistics {
            total_upgrades,
            successful_upgrades,
            failed_upgrades,
            rolled_back_upgrades,
            success_rate: if total_upgrades > 0 {
                (successful_upgrades as f64 / total_upgrades as f64) * 100.0
            } else {
                0.0
            },
        }
    }
}

impl Default for UpgradeManager {
    fn default() -> Self {
        UpgradeManager {
            backup_manager: BackupManager::new(),
            migration_executor: MigrationExecutor::new(),
            versioning_manager: WorkspaceVersioningManager::new(),
            execution_records: Vec::new(),
        }
    }
}

/// Upgrade statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeStatistics {
    /// Total upgrades
    pub total_upgrades: usize,
    /// Successful upgrades
    pub successful_upgrades: usize,
    /// Failed upgrades
    pub failed_upgrades: usize,
    /// Rolled back upgrades
    pub rolled_back_upgrades: usize,
    /// Success rate percentage
    pub success_rate: f64,
}

impl UpgradeExecutionRecord {
    /// Add history entry
    fn add_history(&mut self, state: &str, details: &str) {
        self.history.push(UpgradeHistoryEntry {
            timestamp: Utc::now(),
            state_transition: state.to_string(),
            details: details.to_string(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_upgrade_manager() {
        let manager = UpgradeManager::default();
        assert_eq!(manager.execution_records.len(), 0);
    }

    #[test]
    fn test_start_upgrade() {
        let mut manager = UpgradeManager::default();
        let record = manager
            .start_upgrade(
                SemanticVersion::new(1, 0, 0),
                SemanticVersion::new(1, 1, 0),
                Some("admin".to_string()),
            )
            .unwrap();

        assert_eq!(record.state, UpgradeState::Pending);
        assert_eq!(manager.execution_records.len(), 1);
    }

    #[test]
    fn test_validate_upgrade() {
        let mut manager = UpgradeManager::default();
        let record = manager
            .start_upgrade(
                SemanticVersion::new(1, 0, 0),
                SemanticVersion::new(1, 1, 0),
                None,
            )
            .unwrap();

        let validation_result = manager.validate_upgrade(&record.id).unwrap();
        assert!(validation_result.is_valid);
    }

    #[test]
    fn test_create_backup() {
        let mut manager = UpgradeManager::default();
        let record = manager
            .start_upgrade(
                SemanticVersion::new(1, 0, 0),
                SemanticVersion::new(1, 1, 0),
                None,
            )
            .unwrap();

        let backup = manager.create_backup(&record.id).unwrap();
        assert!(backup.is_verified);
    }

    #[test]
    fn test_upgrade_statistics() {
        let mut manager = UpgradeManager::default();
        manager
            .start_upgrade(
                SemanticVersion::new(1, 0, 0),
                SemanticVersion::new(1, 1, 0),
                None,
            )
            .unwrap();

        let stats = manager.get_upgrade_statistics();
        assert_eq!(stats.total_upgrades, 1);
    }
}
