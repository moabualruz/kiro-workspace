#![allow(
    clippy::should_implement_trait,
    clippy::wrong_self_convention,
    clippy::too_many_arguments,
    clippy::vec_init_then_push,
    dead_code
)]

//! Library interface for workspace-tools
//!
//! This allows integration tests to access internal modules

/// Core abstractions and traits
pub mod core;

/// CLI framework
pub mod cli;

/// Command implementations
pub mod commands;

/// Infrastructure layer containing all service implementations
pub mod infrastructure;

/// Shared utilities
pub mod utils;

// Re-export infrastructure modules for easier access in tests
pub use infrastructure::build;
pub use infrastructure::generation;
pub use infrastructure::governance;
pub use infrastructure::learning;
pub use infrastructure::llm_integration;
pub use infrastructure::protocol;
pub use infrastructure::standards;
pub use infrastructure::testing;
pub use infrastructure::workflow;

// Re-export commonly used types
#[allow(ambiguous_glob_reexports)]
pub mod prelude {
    #[allow(unused_imports)]
    pub use crate::infrastructure::generation::prelude::*;
    #[allow(unused_imports)]
    pub use crate::infrastructure::learning::prelude::*;
    #[allow(unused_imports)]
    pub use crate::infrastructure::metadata::prelude::*;
    #[allow(unused_imports)]
    pub use crate::infrastructure::telemetry::prelude::*;
}
