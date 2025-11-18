//! Workspace upgrade migration
//!
//! Handles metadata migration during workspace upgrades.

use crate::core::versioning::SemanticVersion;
use crate::metadata::error::{MetadataError, MetadataResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Migration script
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationScript {
    /// Migration ID (e.g., "001_add_project_categories")
    pub id: String,

    /// Source version
    pub from_version: SemanticVersion,

    /// Target version
    pub to_version: SemanticVersion,

    /// Migration description
    pub description: String,

    /// Migration steps
    pub steps: Vec<MigrationStep>,

    /// Rollback steps (in reverse order)
    pub rollback_steps: Vec<MigrationStep>,

    /// Whether migration is idempotent
    pub is_idempotent: bool,

    /// Whether migration requires downtime
    pub requires_downtime: bool,

    /// Estimated duration in seconds
    pub estimated_duration_seconds: u32,
}

/// Migration step
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationStep {
    /// Step name
    pub name: String,

    /// Step description
    pub description: String,

    /// Step type (schema_change, data_migration, validation, etc.)
    pub step_type: String,

    /// Step implementation (pseudo-code or actual code)
    pub implementation: String,

    /// Whether step is reversible
    pub is_reversible: bool,
}

/// Migration execution record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationExecutionRecord {
    /// Migration ID
    pub migration_id: String,

    /// Execution status
    pub status: MigrationStatus,

    /// Start time
    pub started_at: DateTime<Utc>,

    /// End time
    pub ended_at: Option<DateTime<Utc>>,

    /// Steps executed
    pub steps_executed: Vec<StepExecutionRecord>,

    /// Error message (if failed)
    pub error_message: Option<String>,

    /// Executed by
    pub executed_by: Option<String>,
}

/// Migration status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MigrationStatus {
    /// Migration is pending
    Pending,
    /// Migration is in progress
    InProgress,
    /// Migration completed successfully
    Completed,
    /// Migration failed
    Failed,
    /// Migration was rolled back
    RolledBack,
}

/// Step execution record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepExecutionRecord {
    /// Step name
    pub step_name: String,

    /// Execution status
    pub status: MigrationStatus,

    /// Start time
    pub started_at: DateTime<Utc>,

    /// End time
    pub ended_at: Option<DateTime<Utc>>,

    /// Error message (if failed)
    pub error_message: Option<String>,
}

/// Migration executor
#[derive(Debug, Clone)]
pub struct MigrationExecutor {
    /// Available migrations
    migrations: HashMap<String, MigrationScript>,

    /// Execution history
    execution_history: Vec<MigrationExecutionRecord>,
}

impl MigrationExecutor {
    /// Create a new migration executor
    pub fn new() -> Self {
        MigrationExecutor {
            migrations: HashMap::new(),
            execution_history: Vec::new(),
        }
    }

    /// Register a migration script
    pub fn register_migration(&mut self, migration: MigrationScript) -> MetadataResult<()> {
        if self.migrations.contains_key(&migration.id) {
            return Err(MetadataError::invalid(format!(
                "Migration {} already registered",
                migration.id
            )));
        }

        self.migrations.insert(migration.id.clone(), migration);
        Ok(())
    }

    /// Get migration by ID
    pub fn get_migration(&self, migration_id: &str) -> Option<&MigrationScript> {
        self.migrations.get(migration_id)
    }

    /// Get all migrations
    pub fn get_all_migrations(&self) -> Vec<&MigrationScript> {
        self.migrations.values().collect()
    }

    /// Get migrations for version upgrade
    pub fn get_migrations_for_upgrade(
        &self,
        from_version: SemanticVersion,
        to_version: SemanticVersion,
    ) -> MetadataResult<Vec<&MigrationScript>> {
        let mut applicable_migrations: Vec<&MigrationScript> = self
            .migrations
            .values()
            .filter(|m| m.from_version >= from_version && m.to_version <= to_version)
            .collect();

        // Sort by version
        applicable_migrations.sort_by(|a, b| a.from_version.cmp(&b.from_version));

        Ok(applicable_migrations)
    }

    /// Execute a migration
    pub fn execute_migration(
        &mut self,
        migration_id: &str,
        executed_by: Option<String>,
    ) -> MetadataResult<MigrationExecutionRecord> {
        let migration = self
            .get_migration(migration_id)
            .ok_or_else(|| {
                MetadataError::not_found(format!("Migration not found: {}", migration_id))
            })?
            .clone();

        let mut record = MigrationExecutionRecord {
            migration_id: migration_id.to_string(),
            status: MigrationStatus::InProgress,
            started_at: Utc::now(),
            ended_at: None,
            steps_executed: Vec::new(),
            error_message: None,
            executed_by,
        };

        // Execute each step
        for step in &migration.steps {
            let mut step_record = StepExecutionRecord {
                step_name: step.name.clone(),
                status: MigrationStatus::InProgress,
                started_at: Utc::now(),
                ended_at: None,
                error_message: None,
            };

            // Simulate step execution
            // In real implementation, would execute actual migration logic
            step_record.status = MigrationStatus::Completed;
            step_record.ended_at = Some(Utc::now());

            record.steps_executed.push(step_record);
        }

        record.status = MigrationStatus::Completed;
        record.ended_at = Some(Utc::now());

        self.execution_history.push(record.clone());
        Ok(record)
    }

    /// Rollback a migration
    pub fn rollback_migration(
        &mut self,
        migration_id: &str,
        executed_by: Option<String>,
    ) -> MetadataResult<MigrationExecutionRecord> {
        let migration = self
            .get_migration(migration_id)
            .ok_or_else(|| {
                MetadataError::not_found(format!("Migration not found: {}", migration_id))
            })?
            .clone();

        let mut record = MigrationExecutionRecord {
            migration_id: format!("{}_rollback", migration_id),
            status: MigrationStatus::InProgress,
            started_at: Utc::now(),
            ended_at: None,
            steps_executed: Vec::new(),
            error_message: None,
            executed_by,
        };

        // Execute rollback steps in reverse order
        for step in migration.rollback_steps.iter().rev() {
            let mut step_record = StepExecutionRecord {
                step_name: format!("rollback_{}", step.name),
                status: MigrationStatus::InProgress,
                started_at: Utc::now(),
                ended_at: None,
                error_message: None,
            };

            // Simulate step execution
            step_record.status = MigrationStatus::Completed;
            step_record.ended_at = Some(Utc::now());

            record.steps_executed.push(step_record);
        }

        record.status = MigrationStatus::Completed;
        record.ended_at = Some(Utc::now());

        self.execution_history.push(record.clone());
        Ok(record)
    }

    /// Get execution history
    pub fn get_execution_history(&self) -> &[MigrationExecutionRecord] {
        &self.execution_history
    }

    /// Get execution history for migration
    pub fn get_migration_history(&self, migration_id: &str) -> Vec<&MigrationExecutionRecord> {
        self.execution_history
            .iter()
            .filter(|r| r.migration_id == migration_id)
            .collect()
    }

    /// Validate migration script
    pub fn validate_migration(&self, migration: &MigrationScript) -> MetadataResult<()> {
        // Check migration ID is not empty
        if migration.id.is_empty() {
            return Err(MetadataError::invalid(
                "Migration ID cannot be empty".to_string(),
            ));
        }

        // Check versions are valid
        if migration.from_version >= migration.to_version {
            return Err(MetadataError::invalid(format!(
                "Migration from version {} must be less than to version {}",
                migration.from_version, migration.to_version
            )));
        }

        // Check steps are not empty
        if migration.steps.is_empty() {
            return Err(MetadataError::invalid(
                "Migration must have at least one step".to_string(),
            ));
        }

        // Check rollback steps match forward steps
        if migration.rollback_steps.len() != migration.steps.len() {
            return Err(MetadataError::invalid(
                "Rollback steps must match forward steps".to_string(),
            ));
        }

        Ok(())
    }
}

impl Default for MigrationExecutor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_migration() -> MigrationScript {
        MigrationScript {
            id: "001_test_migration".to_string(),
            from_version: SemanticVersion::new(1, 0, 0),
            to_version: SemanticVersion::new(1, 1, 0),
            description: "Test migration".to_string(),
            steps: vec![MigrationStep {
                name: "step1".to_string(),
                description: "Test step".to_string(),
                step_type: "test".to_string(),
                implementation: "// test".to_string(),
                is_reversible: true,
            }],
            rollback_steps: vec![MigrationStep {
                name: "rollback_step1".to_string(),
                description: "Rollback test step".to_string(),
                step_type: "test".to_string(),
                implementation: "// rollback".to_string(),
                is_reversible: true,
            }],
            is_idempotent: true,
            requires_downtime: false,
            estimated_duration_seconds: 60,
        }
    }

    #[test]
    fn test_create_executor() {
        let executor = MigrationExecutor::new();
        assert_eq!(executor.migrations.len(), 0);
    }

    #[test]
    fn test_register_migration() {
        let mut executor = MigrationExecutor::new();
        let migration = create_test_migration();

        executor.register_migration(migration).unwrap();
        assert_eq!(executor.migrations.len(), 1);
    }

    #[test]
    fn test_get_migration() {
        let mut executor = MigrationExecutor::new();
        let migration = create_test_migration();

        executor.register_migration(migration.clone()).unwrap();
        let retrieved = executor.get_migration("001_test_migration").unwrap();
        assert_eq!(retrieved.id, migration.id);
    }

    #[test]
    fn test_execute_migration() {
        let mut executor = MigrationExecutor::new();
        let migration = create_test_migration();

        executor.register_migration(migration).unwrap();
        let record = executor
            .execute_migration("001_test_migration", Some("admin".to_string()))
            .unwrap();

        assert_eq!(record.status, MigrationStatus::Completed);
        assert_eq!(record.steps_executed.len(), 1);
    }

    #[test]
    fn test_rollback_migration() {
        let mut executor = MigrationExecutor::new();
        let migration = create_test_migration();

        executor.register_migration(migration).unwrap();
        let record = executor
            .rollback_migration("001_test_migration", Some("admin".to_string()))
            .unwrap();

        assert_eq!(record.status, MigrationStatus::Completed);
    }

    #[test]
    fn test_validate_migration() {
        let executor = MigrationExecutor::new();
        let migration = create_test_migration();

        assert!(executor.validate_migration(&migration).is_ok());
    }

    #[test]
    fn test_validate_migration_invalid_versions() {
        let executor = MigrationExecutor::new();
        let mut migration = create_test_migration();
        migration.from_version = SemanticVersion::new(1, 1, 0);
        migration.to_version = SemanticVersion::new(1, 0, 0);

        assert!(executor.validate_migration(&migration).is_err());
    }
}
