//! Metadata extractors for documentation generation
//!
//! This module provides implementations for extracting metadata from source code
//! for different documentation types.

pub mod readme_extractor;
pub mod cli_extractor;
pub mod architecture_extractor;
pub mod api_extractor;
pub mod default_extractor;

pub use readme_extractor::ReadmeMetadataExtractor;
pub use cli_extractor::CliCommandExtractor;
pub use architecture_extractor::ArchitectureMetadataExtractor;
pub use api_extractor::ApiMetadataExtractor;
pub use default_extractor::DefaultCodeMetadataExtractor;
