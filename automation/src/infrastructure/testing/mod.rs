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

// Re-export snapshot types

#[cfg(any(test, feature = "testing"))]
#[allow(unused_imports)]
pub use fs_snapshot::FileSystemSnapshot;

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::testing::prelude::*;
/// ```
pub mod prelude {
    // Empty prelude - types are accessed directly from submodules
}
