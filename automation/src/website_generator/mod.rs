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

pub mod content;
pub mod directory;
pub mod error;
pub mod metadata;
pub mod models;
pub mod verification;

// Re-export commonly used types
pub use content::ContentGenerator;
pub use directory::DirectoryManager;
pub use error::{Error, Result};
pub use metadata::MetadataExtractor;
pub use models::{
    CommandInfo, OptionInfo, ProjectMetadata, WebsiteIssue, WebsiteReport, WebsiteStructure,
};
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

    /// Generate a website report for the given project
    ///
    /// Creates a comprehensive report of the website generation process including:
    /// - Whether each step completed successfully
    /// - List of generated files
    /// - Any issues encountered
    /// - Timestamp of generation
    ///
    /// # Arguments
    ///
    /// * `project_root` - Path to the project root directory
    ///
    /// # Returns
    ///
    /// A WebsiteReport with generation results
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::website_generator::DefaultWebsiteGenerator;
    /// use std::path::Path;
    ///
    /// let generator = DefaultWebsiteGenerator::new();
    /// let report = generator.generate_website_report(Path::new("."))?;
    /// println!("Generated {} files", report.generated_files.len());
    /// ```
    pub fn generate_website_report(&self, project_root: &std::path::Path) -> Result<WebsiteReport> {
        let mut report = WebsiteReport::new();

        // Step 1: Create directory structure
        match self
            .directory_manager
            .create_website_structure(project_root)
        {
            Ok(structure) => {
                report.structure_created = true;

                // Validate structure
                if let Err(e) = self.directory_manager.validate_structure(&structure) {
                    report.issues.push(WebsiteIssue {
                        severity: "ERROR".to_string(),
                        category: "directory_validation".to_string(),
                        file_path: None,
                        description: e.to_string(),
                        remediation: "Ensure all directories are writable and accessible"
                            .to_string(),
                    });
                    return Ok(report);
                }

                // Step 2: Extract metadata
                match self
                    .metadata_extractor
                    .extract_project_metadata(project_root)
                {
                    Ok(metadata) => {
                        report.metadata_extracted = true;

                        // Step 3: Generate content
                        if let Err(e) = self
                            .content_generator
                            .generate_overview(&metadata, &structure)
                        {
                            report.issues.push(WebsiteIssue {
                                severity: "ERROR".to_string(),
                                category: "overview_generation".to_string(),
                                file_path: Some(structure.docs_dir.join("index.md")),
                                description: e.to_string(),
                                remediation: "Check project metadata is complete".to_string(),
                            });
                        } else {
                            report.overview_generated = true;
                            report
                                .generated_files
                                .push(structure.docs_dir.join("index.md"));
                        }

                        if let Err(e) = self
                            .content_generator
                            .generate_installation_guide(&metadata, &structure)
                        {
                            report.issues.push(WebsiteIssue {
                                severity: "ERROR".to_string(),
                                category: "installation_guide_generation".to_string(),
                                file_path: Some(structure.guides_dir.join("installation.md")),
                                description: e.to_string(),
                                remediation: "Check project metadata is complete".to_string(),
                            });
                        } else {
                            report.installation_guide_generated = true;
                            report
                                .generated_files
                                .push(structure.guides_dir.join("installation.md"));
                        }

                        // Extract CLI commands
                        match self.metadata_extractor.extract_cli_commands(project_root) {
                            Ok(cli_commands) => {
                                if let Err(e) = self
                                    .content_generator
                                    .generate_cli_reference(&cli_commands, &structure)
                                {
                                    report.issues.push(WebsiteIssue {
                                        severity: "ERROR".to_string(),
                                        category: "cli_reference_generation".to_string(),
                                        file_path: Some(structure.api_dir.join("cli-reference.md")),
                                        description: e.to_string(),
                                        remediation: "Check CLI command definitions".to_string(),
                                    });
                                } else {
                                    report.cli_reference_generated = true;
                                    report
                                        .generated_files
                                        .push(structure.api_dir.join("cli-reference.md"));
                                }
                            },
                            Err(e) => {
                                report.issues.push(WebsiteIssue {
                                    severity: "WARNING".to_string(),
                                    category: "cli_extraction".to_string(),
                                    file_path: None,
                                    description: format!("Failed to extract CLI commands: {}", e),
                                    remediation: "CLI reference will not be generated".to_string(),
                                });
                            },
                        }

                        // Step 4: Verify generated content
                        if let Err(e) = self.verification_engine.verify_markdown_syntax(&structure)
                        {
                            report.issues.push(WebsiteIssue {
                                severity: "ERROR".to_string(),
                                category: "markdown_validation".to_string(),
                                file_path: None,
                                description: e.to_string(),
                                remediation: "Check generated Markdown files for syntax errors"
                                    .to_string(),
                            });
                        } else if let Err(e) = self.verification_engine.verify_links(&structure) {
                            report.issues.push(WebsiteIssue {
                                severity: "ERROR".to_string(),
                                category: "link_validation".to_string(),
                                file_path: None,
                                description: e.to_string(),
                                remediation: "Check all internal links point to existing files"
                                    .to_string(),
                            });
                        } else if let Err(e) =
                            self.verification_engine.verify_code_examples(&structure)
                        {
                            report.issues.push(WebsiteIssue {
                                severity: "ERROR".to_string(),
                                category: "code_validation".to_string(),
                                file_path: None,
                                description: e.to_string(),
                                remediation: "Check code examples in generated files".to_string(),
                            });
                        } else {
                            report.content_verified = true;
                        }
                    },
                    Err(e) => {
                        report.issues.push(WebsiteIssue {
                            severity: "ERROR".to_string(),
                            category: "metadata_extraction".to_string(),
                            file_path: None,
                            description: e.to_string(),
                            remediation: "Ensure Cargo.toml exists and is valid".to_string(),
                        });
                        return Ok(report);
                    },
                }
            },
            Err(e) => {
                report.issues.push(WebsiteIssue {
                    severity: "ERROR".to_string(),
                    category: "directory_creation".to_string(),
                    file_path: None,
                    description: e.to_string(),
                    remediation: "Ensure project root directory is writable".to_string(),
                });
                return Ok(report);
            },
        }

        // Determine overall success
        report.success = report.structure_created
            && report.metadata_extracted
            && report.overview_generated
            && report.installation_guide_generated
            && report.content_verified;

        Ok(report)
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
        let structure = self
            .directory_manager
            .create_website_structure(project_root)?;
        self.directory_manager.validate_structure(&structure)?;

        // Step 2: Extract metadata
        let metadata = self
            .metadata_extractor
            .extract_project_metadata(project_root)?;
        let cli_commands = self.metadata_extractor.extract_cli_commands(project_root)?;

        // Step 3: Generate content
        self.content_generator
            .generate_overview(&metadata, &structure)?;
        self.content_generator
            .generate_installation_guide(&metadata, &structure)?;
        self.content_generator
            .generate_cli_reference(&cli_commands, &structure)?;

        // Step 4: Verify generated content
        self.verification_engine
            .verify_markdown_syntax(&structure)?;
        self.verification_engine.verify_links(&structure)?;
        self.verification_engine.verify_code_examples(&structure)?;

        Ok(())
    }
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{
        ContentGenerator, DefaultWebsiteGenerator, DirectoryManager, Error, MetadataExtractor,
        ProjectMetadata, Result, VerificationEngine, WebsiteGenerator, WebsiteIssue, WebsiteReport,
        WebsiteStructure,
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
