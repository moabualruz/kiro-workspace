//! Deprecated modules
//!
//! This module contains deprecated modules that have been moved from the main codebase.
//! Each deprecated module is re-exported here for backward compatibility.

pub mod backward_compat;

// Re-export for backward compatibility
#[allow(unused_imports)]
pub use backward_compat::{CommandName, DeprecationConfig, check_legacy_flag_requirement, show_deprecation_warning};
