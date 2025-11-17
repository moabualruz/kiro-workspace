//! Code generation system
//!
//! This module provides abstractions for code generation from templates and boilerplates.
//! The generation system is responsible for deterministic, reproducible code generation
//! that respects workspace rules and architectural constraints.

pub mod error;

pub use error::{GenerationError, GenerationResult};

/// Re-export commonly used types
pub mod prelude {
    pub use crate::generation::{GenerationError, GenerationResult};
}
