//! Testing utilities and snapshot testing infrastructure
//!
//! This module provides snapshot testing capabilities for the workspace automation tool.
//! It extends the `insta` crate with custom functionality for file system snapshots
//! and normalization of volatile data. It also provides coverage measurement and analysis.

pub mod approval_history;
pub mod coverage;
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
    pub use super::coverage::{
        CoverageMeasurer, CoverageReport, CoverageResult, DefaultCoverageMeasurer, FileCoverage,
    };
}
