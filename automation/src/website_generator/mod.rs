//! Website generation module
//!
//! This module provides automated website generation for Rust projects.
//! It creates a static project website with directory structure, metadata extraction,
//! content generation, and verification.
//!
//! # Overview
//!
//! The website generator automates the creation of project documentation websites by:
//! 1. Creating a standardized directory structure (`docs/`, `docs/guides/`, `docs/api/`, etc.)
//! 2. Extracting project metadata from `Cargo.toml`
//! 3. Generating Markdown content (overview, installation guides, CLI reference)
//! 4. Verifying generated content for correctness and validity
//!
//! # Architecture
//!
//! The website generator is organized into four core components:
//! - [`directory`]: Directory structure management and validation
//! - [`metadata`]: Project metadata extraction from manifests
//! - [`content`]: Content generation from templates and metadata
//! - [`verification`]: Generated content verification and validation
//!
//! # Quick Start
//!
//! ```ignore
//! use workspace_tools::website_generator::prelude::*;
//! use std::path::Path;
//!
//! // Create a new generator
//! let generator = DefaultWebsiteGenerator::new();
//!
//! // Generate website for current project
//! generator.generate(Path::new("."))?;
//!
//! // Website files are now in docs/ directory
//! ```
//!
//! # Components
//!
//! ## DirectoryManager
//!
//! Creates and validates the website directory structure:
//! - `docs/` - Root documentation directory
//! - `docs/guides/` - Installation and usage guides
//! - `docs/api/` - API and CLI reference documentation
//! - `docs/examples/` - Code examples and tutorials
//! - `docs/assets/` - Images, logos, and other assets
//!
//! ## MetadataExtractor
//!
//! Extracts project information from:
//! - `Cargo.toml` - Project name, version, description, repository, etc.
//! - CLI command definitions - Command hierarchy, options, and examples
//!
//! ## ContentGenerator
//!
//! Generates Markdown content:
//! - **Overview page** - Project description, features, and links
//! - **Installation guides** - Platform-specific installation instructions
//! - **CLI reference** - Complete command documentation with examples
//!
//! ## VerificationEngine
//!
//! Validates generated content:
//! - Markdown syntax and structure
//! - Internal link validity
//! - Code example correctness
//!
//! # Error Handling
//!
//! All operations return [`Result<T>`] which is an alias for `Result<T, Error>`.
//! Errors include:
//! - [`Error::DirectoryCreation`] - Failed to create directories
//! - [`Error::MetadataExtraction`] - Failed to extract project metadata
//! - [`Error::ContentGeneration`] - Failed to generate content
//! - [`Error::MarkdownValidation`] - Invalid Markdown syntax
//! - [`Error::LinkValidation`] - Broken or invalid links
//! - [`Error::CodeValidation`] - Invalid code examples
//!
//! # Example
//!
//! ```ignore
//! use workspace_tools::website_generator::prelude::*;
//! use std::path::Path;
//!
//! fn main() -> Result<()> {
//!     let generator = DefaultWebsiteGenerator::new();
//!     generator.generate(Path::new("."))?;
//!     println!("Website generated successfully!");
//!     Ok(())
//! }
//! ```

pub mod directory;
pub mod metadata;
pub mod content;
pub mod verification;
pub mod error;
pub mod models;

// Re-export commonly used types
pub use error::{Error, Result};
pub use models::{ProjectMetadata, WebsiteStructure, CommandInfo, OptionInfo};
pub use directory::DirectoryManager;
pub use metadata::MetadataExtractor;
pub use content::ContentGenerator;
pub use verification::VerificationEngine;

/// Main website generator trait
///
/// Defines the interface for website generation. Implementations orchestrate
/// the entire website generation process including directory creation,
/// metadata extraction, content generation, and verification.
///
/// # Implementing Custom Generators
///
/// You can implement this trait to create custom website generators:
///
/// ```ignore
/// use workspace_tools::website_generator::WebsiteGenerator;
/// use std::path::Path;
///
/// struct CustomGenerator;
///
/// impl WebsiteGenerator for CustomGenerator {
///     fn generate(&self, project_root: &Path) -> Result<()> {
///         // Custom implementation
///         Ok(())
///     }
/// }
/// ```
pub trait WebsiteGenerator {
    /// Generate a website for the given project
    ///
    /// This method orchestrates the complete website generation process:
    /// 1. Creates the directory structure
    /// 2. Extracts project metadata
    /// 3. Generates content files
    /// 4. Verifies generated content
    ///
    /// # Arguments
    ///
    /// * `project_root` - Path to the project root directory
    ///
    /// # Returns
    ///
    /// `Ok(())` if website generation succeeds, or an error if any step fails
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Directory creation fails
    /// - Metadata extraction fails
    /// - Content generation fails
    /// - Verification fails
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::website_generator::DefaultWebsiteGenerator;
    /// use std::path::Path;
    ///
    /// let generator = DefaultWebsiteGenerator::new();
    /// match generator.generate(Path::new(".")) {
    ///     Ok(()) => println!("Website generated successfully"),
    ///     Err(e) => eprintln!("Failed to generate website: {}", e),
    /// }
    /// ```
    fn generate(&self, project_root: &std::path::Path) -> Result<()>;
}

/// Default website generator implementation
///
/// Orchestrates the complete website generation process by coordinating
/// the four core components: directory management, metadata extraction,
/// content generation, and verification.
///
/// # Example
///
/// ```ignore
/// use workspace_tools::website_generator::DefaultWebsiteGenerator;
/// use std::path::Path;
///
/// let generator = DefaultWebsiteGenerator::new();
/// generator.generate(Path::new("."))?;
/// ```
pub struct DefaultWebsiteGenerator {
    directory_manager: DirectoryManager,
    metadata_extractor: MetadataExtractor,
    content_generator: ContentGenerator,
    verification_engine: VerificationEngine,
}

impl DefaultWebsiteGenerator {
    /// Create a new website generator with default components
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::website_generator::DefaultWebsiteGenerator;
    ///
    /// let generator = DefaultWebsiteGenerator::new();
    /// ```
    pub fn new() -> Self {
        Self {
            directory_manager: DirectoryManager::new(),
            metadata_extractor: MetadataExtractor::new(),
            content_generator: ContentGenerator::new(),
            verification_engine: VerificationEngine::new(),
        }
    }
}

impl Default for DefaultWebsiteGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl WebsiteGenerator for DefaultWebsiteGenerator {
    fn generate(&self, project_root: &std::path::Path) -> Result<()> {
        // Step 1: Create directory structure
        let structure = self.directory_manager.create_website_structure(project_root)?;
        self.directory_manager.validate_structure(&structure)?;

        // Step 2: Extract metadata
        let metadata = self.metadata_extractor.extract_project_metadata(project_root)?;
        let cli_commands = self.metadata_extractor.extract_cli_commands(project_root)?;

        // Step 3: Generate content
        self.content_generator.generate_overview(&metadata, &structure)?;
        self.content_generator.generate_installation_guide(&metadata, &structure)?;
        self.content_generator.generate_cli_reference(&cli_commands, &structure)?;

        // Step 4: Verify generated content
        self.verification_engine.verify_markdown_syntax(&structure)?;
        self.verification_engine.verify_links(&structure)?;
        self.verification_engine.verify_code_examples(&structure)?;

        Ok(())
    }
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{
        WebsiteGenerator, DefaultWebsiteGenerator, DirectoryManager, MetadataExtractor,
        ContentGenerator, VerificationEngine, Error, Result, ProjectMetadata, WebsiteStructure,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_website_generator_creation() {
        let generator = DefaultWebsiteGenerator::new();
        // Just verify it can be created
        let _ = generator;
    }
}
