//! Documentation generation module
//!
//! Provides the main orchestrator for documentation generation.
//! Implements Requirements F27-1, F27-2, F27-3, F27-4

mod default_generator;

pub use default_generator::DefaultDocumentationGenerator;

// Re-export commonly used types
pub use super::{DocumentationConfig, DocumentationGenerator};
