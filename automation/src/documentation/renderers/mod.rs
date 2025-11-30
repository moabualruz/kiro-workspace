//! Documentation renderers
//!
//! This module provides implementations for rendering extracted metadata
//! into formatted documentation files.

pub mod api_renderer;
pub mod architecture_renderer;
pub mod cli_renderer;
pub mod default_renderer;
pub mod readme_renderer;

pub use api_renderer::ApiRenderer;
pub use architecture_renderer::ArchitectureRenderer;
pub use cli_renderer::CliReferenceRenderer;
pub use default_renderer::DefaultDocumentationRenderer;
pub use readme_renderer::ReadmeRenderer;
