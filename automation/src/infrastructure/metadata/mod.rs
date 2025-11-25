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

// Re-export audit types

// Re-export backup types

// Re-export lifecycle types

// Re-export sync types

// Re-export transaction types

// Re-export utility types

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::metadata::prelude::*;
/// ```
pub mod prelude {
    // Empty prelude - types are accessed directly from submodules
}
