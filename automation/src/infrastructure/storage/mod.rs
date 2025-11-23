//! Storage and persistence layer
//!
//! This module provides abstractions for file system operations, backup/recovery,
//! audit logging, and workspace portability. The storage layer handles all persistent
//! data operations with proper error handling and recovery mechanisms.

pub mod audit_log;
pub mod backup;
pub mod error;
pub mod filesystem;
pub mod portability;

// Re-export error types
pub use error::{StorageError, StorageResult};

// Re-export filesystem types
pub use filesystem::FileSystem;

// Re-export audit types
pub use audit_log::AuditLog;

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::storage::prelude::*;
/// ```
pub mod prelude {
    pub use super::{
        // Error types
        StorageError, StorageResult,
        // Filesystem types
        FileSystem,
        // Audit types
        AuditLog,
    };
}
