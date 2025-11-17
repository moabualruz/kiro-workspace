//! Learning and evolution system
//!
//! This module provides abstractions for workspace learning, pattern extraction,
//! and continuous improvement. The learning system analyzes projects to extract
//! patterns and propose improvements to templates and workspace rules.

pub mod error;

pub use error::{LearningError, LearningResult};

/// Re-export commonly used types
pub mod prelude {
    pub use crate::learning::{LearningError, LearningResult};
}
