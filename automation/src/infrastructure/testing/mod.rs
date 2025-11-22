//! Testing utilities and snapshot testing infrastructure
//!
//! This module provides snapshot testing capabilities for the workspace automation tool.
//! It extends the `insta` crate with custom functionality for file system snapshots
//! and normalization of volatile data.

pub mod approval_history;
pub mod error;
pub mod normalization;
pub mod validation;
pub mod snapshot_cache;
pub mod fs_snapshot_optimized;
pub mod snapshot_size_reporter;

#[cfg(any(test, feature = "testing"))]
pub mod snapshot;

#[cfg(any(test, feature = "testing"))]
pub mod fs_snapshot;

// Re-export commonly used items
pub use approval_history::{ApprovalHistoryManager, ApprovalRecord, ApprovalAction, ApprovalSummary};
pub use error::{SnapshotError, SnapshotResult};
pub use normalization::Normalizer;
pub use snapshot_cache::SnapshotCache;
pub use fs_snapshot_optimized::{
    hash_file_streaming, is_text_file_optimized, read_file_optimized,
    collect_dir_entries, FileMetadataOptimized, SnapshotCaptureConfig,
};
pub use validation::{
    FileValidator, JsonValidator, YamlValidator, ValidatorRegistry, ValidationError,
    ValidationResult,
};
pub use snapshot_size_reporter::{
    SnapshotSizeReporter, SnapshotSizeConfig, SnapshotSizeStats,
};

#[cfg(any(test, feature = "testing"))]
pub use snapshot::*;

#[cfg(any(test, feature = "testing"))]
pub use fs_snapshot::{FileSystemSnapshot, SnapshotEntry, FileContent, FileMetadata};
