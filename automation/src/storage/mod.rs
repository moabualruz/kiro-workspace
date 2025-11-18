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

pub use error::{StorageError, StorageResult};
pub use filesystem::FileSystem;

/// Re-export commonly used types
pub mod prelude {}
