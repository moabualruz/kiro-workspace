//! Database migrations management
//!
//! Provides database migration tracking and execution.

use std::collections::HashMap;

/// Migration error type
#[derive(Debug, Clone)]
pub enum MigrationError {
    /// Migration not found
    NotFound(String),
    /// Migration already applied
    AlreadyApplied(String),
    /// Migration failed
    Failed(String),
    /// Dependency not met
    DependencyNotMet(String),
}

impl std::fmt::Display for MigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MigrationError::NotFound(msg) => write!(f, "Migration not found: {}", msg),
            MigrationError::AlreadyApplied(msg) => write!(f, "Migration already applied: {}", msg),
            MigrationError::Failed(msg) => write!(f, "Migration failed: {}", msg),
            MigrationError::DependencyNotMet(msg) => write!(f, "Dependency not met: {}", msg),
        }
    }
}

impl std::error::Error for MigrationError {}

/// Result type for migration operations
pub type MigrationResult<T> = Result<T, MigrationError>;

/// Migration trait
///
/// Defines the interface for database migrations.
pub trait Migration: Send + Sync {
    /// Get the migration name
    fn name(&self) -> &str;

    /// Get the migration version
    fn version(&self) -> &str;

    /// Get dependencies (other migration versions that must be applied first)
    fn dependencies(&self) -> Vec<&str> {
        vec![]
    }

    /// Apply the migration
    fn up(&self) -> MigrationResult<()>;

    /// Rollback the migration
    fn down(&self) -> MigrationResult<()>;
}

/// Migration tracker
///
/// Tracks which migrations have been applied.
pub struct MigrationTracker {
    applied_migrations: HashMap<String, String>, // version -> name
}

impl MigrationTracker {
    /// Create a new migration tracker
    pub fn new() -> Self {
        Self {
            applied_migrations: HashMap::new(),
        }
    }

    /// Record a migration as applied
    pub fn record_applied(&mut self, version: String, name: String) -> MigrationResult<()> {
        if self.applied_migrations.contains_key(&version) {
            return Err(MigrationError::AlreadyApplied(version));
        }
        self.applied_migrations.insert(version, name);
        Ok(())
    }

    /// Check if a migration has been applied
    pub fn is_applied(&self, version: &str) -> bool {
        self.applied_migrations.contains_key(version)
    }

    /// Get all applied migrations
    pub fn get_applied(&self) -> Vec<(String, String)> {
        self.applied_migrations
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// Remove a migration from the applied list
    pub fn remove_applied(&mut self, version: &str) -> MigrationResult<()> {
        self.applied_migrations
            .remove(version)
            .ok_or_else(|| MigrationError::NotFound(version.to_string()))?;
        Ok(())
    }
}

impl Default for MigrationTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_tracker() -> MigrationResult<()> {
        let mut tracker = MigrationTracker::new();

        // Record a migration
        tracker.record_applied("001".to_string(), "create_users_table".to_string())?;

        // Check if applied
        assert!(tracker.is_applied("001"));
        assert!(!tracker.is_applied("002"));

        // Get applied migrations
        let applied = tracker.get_applied();
        assert_eq!(applied.len(), 1);

        // Remove migration
        tracker.remove_applied("001")?;
        assert!(!tracker.is_applied("001"));

        Ok(())
    }

    #[test]
    fn test_migration_already_applied() {
        let mut tracker = MigrationTracker::new();
        tracker
            .record_applied("001".to_string(), "create_users_table".to_string())
            .unwrap();

        let result = tracker.record_applied("001".to_string(), "create_users_table".to_string());
        assert!(result.is_err());
    }
}
