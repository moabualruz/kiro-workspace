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
pub mod storage_provider_impl;

// Re-export error types
pub use error::{StorageError, StorageResult};

// Re-export filesystem types
pub use filesystem::FileSystem;

// Re-export storage provider implementation
pub use storage_provider_impl::StorageProviderAdapter;

// Re-export audit types

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::storage::prelude::*;
/// ```
pub mod prelude {
    // Empty prelude - types are accessed directly from submodules
}
