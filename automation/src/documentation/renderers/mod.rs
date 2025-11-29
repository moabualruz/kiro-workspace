//! Documentation renderers
//!
//! This module provides implementations for rendering extracted metadata
//! into formatted documentation files.

pub mod readme_renderer;
pub mod cli_renderer;
pub mod architecture_renderer;
pub mod api_renderer;
pub mod default_renderer;

pub use readme_renderer::ReadmeRenderer;
pub use cli_renderer::CliReferenceRenderer;
pub use architecture_renderer::ArchitectureRenderer;
pub use api_renderer::ApiRenderer;
pub use default_renderer::DefaultDocumentationRenderer;
