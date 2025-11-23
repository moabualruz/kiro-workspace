//! Metadata management system
//!
//! This module provides abstractions and implementations for managing workspace
//! and project metadata. Metadata serves as the single source of truth for all
//! project configuration, architecture, and state.

pub mod atomic_manager;
pub mod audit_trail;
pub mod backup_scheduler;
pub mod backup_verification;
pub mod collaboration_audit_trail;
pub mod concurrent_update_handler;
pub mod error;
pub mod feature_reservation;
pub mod file_store;
pub mod merge_conflict_resolver;
pub mod project_archival;
pub mod project_archival_manager;
pub mod project_lifecycle;
pub mod project_lifecycle_manager;
pub mod project_store;
pub mod recovery_procedures;
pub mod recovery_testing;
pub mod scheduled_operations_executor;
pub mod schema;
pub mod store;
pub mod sync;
pub mod sync_engine;
pub mod tests;
pub mod time_constraints;
pub mod transaction;
pub mod upgrade_backup;
pub mod upgrade_manager;
pub mod upgrade_migration;
pub mod upgrade_validation;
pub mod versioning;
pub mod workspace_versioning;

// Re-export error types
pub use error::MetadataResult;

// Re-export manager types
pub use project_lifecycle_manager::ProjectLifecycleManager;
pub use project_archival_manager::ProjectArchivalManager;
pub use upgrade_manager::UpgradeManager;

// Re-export audit types
pub use audit_trail::AuditTrail;
pub use collaboration_audit_trail::CollaborationAuditTrail;

// Re-export backup types
pub use backup_scheduler::BackupScheduler;

// Re-export lifecycle types
pub use project_lifecycle::ProjectLifecycle;

// Re-export sync types
pub use concurrent_update_handler::ConcurrentUpdateHandler;
pub use merge_conflict_resolver::MergeConflictResolver;

// Re-export transaction types
pub use transaction::Transaction;

// Re-export utility types
pub use feature_reservation::FeatureReservation;
pub use scheduled_operations_executor::ScheduledOperationsExecutor;

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::metadata::prelude::*;
/// ```
pub mod prelude {
    pub use super::{
        // Error types
        MetadataResult,
        // Manager types
        ProjectLifecycleManager, ProjectArchivalManager, UpgradeManager,
        // Audit types
        AuditTrail, CollaborationAuditTrail,
        // Backup types
        BackupScheduler,
        // Lifecycle types
        ProjectLifecycle,
        // Sync types
        ConcurrentUpdateHandler, MergeConflictResolver,
        // Transaction types
        Transaction,
        // Utility types
        FeatureReservation, ScheduledOperationsExecutor,
    };
}
