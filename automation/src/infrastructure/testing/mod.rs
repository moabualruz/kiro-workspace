//! Testing utilities and snapshot testing infrastructure
//!
//! This module provides snapshot testing capabilities for the workspace automation tool.
//! It extends the `insta` crate with custom functionality for file system snapshots
//! and normalization of volatile data.

pub mod approval_history;
pub mod error;
pub mod fs_snapshot_optimized;
pub mod normalization;
pub mod snapshot_cache;
pub mod snapshot_size_reporter;
pub mod validation;

#[cfg(any(test, feature = "testing"))]
pub mod snapshot;

#[cfg(any(test, feature = "testing"))]
pub mod fs_snapshot;

// Re-export commonly used items
pub use approval_history::{
    ApprovalAction, ApprovalHistoryManager, ApprovalRecord, ApprovalSummary,
};
pub use error::{SnapshotError, SnapshotResult};
pub use fs_snapshot_optimized::{
    collect_dir_entries, hash_file_streaming, is_text_file_optimized, read_file_optimized,
    FileMetadataOptimized, SnapshotCaptureConfig,
};
pub use normalization::Normalizer;
pub use snapshot_cache::SnapshotCache;
pub use snapshot_size_reporter::{SnapshotSizeConfig, SnapshotSizeReporter, SnapshotSizeStats};
pub use validation::{
    FileValidator, JsonValidator, ValidationError, ValidationResult, ValidatorRegistry,
    YamlValidator,
};

#[cfg(any(test, feature = "testing"))]
pub use snapshot::*;

#[cfg(any(test, feature = "testing"))]
pub use fs_snapshot::{FileContent, FileMetadata, FileSystemSnapshot, SnapshotEntry};
