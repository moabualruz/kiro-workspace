//! Deprecated code module
//!
//! This module contains code that has been deprecated and is scheduled for removal.
//! Users should migrate to the recommended alternatives as documented in `DEPRECATION.md`.
//!
//! # Deprecation Timeline
//!
//! - **Current Status**: Deprecated items are isolated in this module
//! - **Migration Period**: 6 months from deprecation announcement
//! - **Removal**: Items will be removed in the next major version
//!
//! # Migration Guide
//!
//! For detailed migration instructions, see `DEPRECATION.md` in this directory.
//!
//! # Accessing Deprecated Code
//!
//! ```ignore
//! use automation::deprecated::modules::backward_compat::{CommandName, DeprecationConfig};
//! ```

pub mod modules;

// Re-export commonly used deprecated items for convenience
pub use modules::backward_compat::{CommandName, DeprecationConfig, check_legacy_flag_requirement, show_deprecation_warning};
