//! Testing utilities and snapshot testing infrastructure
//!
//! This module provides snapshot testing capabilities for the workspace automation tool.
//! It extends the `insta` crate with custom functionality for file system snapshots
//! and normalization of volatile data.

pub mod error;
pub mod normalization;

#[cfg(any(test, feature = "testing"))]
pub mod snapshot;

// Re-export commonly used items
pub use error::{SnapshotError, SnapshotResult};
pub use normalization::Normalizer;

#[cfg(any(test, feature = "testing"))]
pub use snapshot::*;
