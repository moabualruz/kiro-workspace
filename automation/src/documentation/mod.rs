//! Documentation generation module
//!
//! This module provides automated documentation generation for Rust projects.
//! It extracts metadata from code and generates comprehensive documentation including:
//! - README files with project overview and examples
//! - CLI command references
//! - Architecture documentation
//! - API documentation

pub mod config;
pub mod documentation_creator;
pub mod error;
pub mod extractors;
pub mod generators;
pub mod models;
pub mod renderers;
pub mod verifiers;

// Re-export commonly used types
pub use config::DocumentationConfig;
pub use documentation_creator::{
    DocumentationCreator, DocumentationIssue, DocumentationReport, ProjectMetadata,
};
pub use error::DocumentationError;
pub use extractors::DefaultCodeMetadataExtractor;
pub use generators::DefaultDocumentationGenerator;
pub use models::{
    ApiItem, ApiItemType, ArchitectureInfo, CliCommand, CodeExample, CommandOption, Component,
    DesignDecision, ExtractedMetadata, GenerationReport, Parameter, ReadmeInfo, Relationship,
};
pub use renderers::DefaultDocumentationRenderer;
pub use verifiers::DefaultDocumentationVerifier;

use std::path::Path;

/// Result type for documentation operations
pub type Result<T> = std::result::Result<T, DocumentationError>;

/// Main documentation generator trait
///
/// Orchestrates the entire documentation generation process including
/// metadata extraction, rendering, and verification.
///
/// # Methods
///
/// - `generate()`: Main entry point that orchestrates full generation
/// - `extract_metadata()`: Calls all metadata extractors
/// - `render_documentation()`: Calls all renderers
/// - `verify_documentation()`: Calls verifier
///
/// # Example
///
/// ```ignore
/// use workspace_tools::documentation::prelude::*;
///
/// let generator = MyDocumentationGenerator::new();
/// let config = DocumentationConfig::new(
///     "my-project".to_string(),
///     "description".to_string(),
///     "./docs".into(),
/// );
/// let report = generator.generate(config)?;
/// ```
pub trait DocumentationGenerator {
    /// Generate documentation from source code
    ///
    /// This is the main entry point that orchestrates the entire documentation
    /// generation process. It extracts metadata, renders documentation, and
    /// verifies the results.
    ///
    /// # Arguments
    ///
    /// * `config` - Documentation generation configuration
    ///
    /// # Returns
    ///
    /// A generation report containing generated files, warnings, and errors
    fn generate(&self, config: DocumentationConfig) -> Result<GenerationReport>;

    /// Extract metadata from source code
    ///
    /// Calls all metadata extractors to gather information from the codebase.
    ///
    /// # Arguments
    ///
    /// * `source_dir` - Path to the source code directory
    ///
    /// # Returns
    ///
    /// Extracted metadata from the codebase
    fn extract_metadata(&self, source_dir: &Path) -> Result<ExtractedMetadata>;

    /// Render documentation from extracted metadata
    ///
    /// Calls all renderers to generate formatted documentation files.
    ///
    /// # Arguments
    ///
    /// * `metadata` - Extracted metadata from source code
    /// * `config` - Documentation generation configuration
    fn render_documentation(
        &self,
        metadata: &ExtractedMetadata,
        config: &DocumentationConfig,
    ) -> Result<()>;

    /// Verify generated documentation
    ///
    /// Verifies that generated documentation is complete and correct.
    ///
    /// # Arguments
    ///
    /// * `output_dir` - Path to the output directory containing generated documentation
    ///
    /// # Returns
    ///
    /// A verification report with completeness issues and link validation results
    fn verify_documentation(&self, output_dir: &Path) -> Result<VerificationReport>;
}

/// Code metadata extractor trait
///
/// Extracts metadata from source code for different documentation types.
/// Implementations should parse the codebase and extract relevant information
/// for each documentation type.
///
/// # Methods
///
/// - `extract_readme_info()`: Extract project overview and examples
/// - `extract_cli_commands()`: Extract CLI command definitions
/// - `extract_architecture_info()`: Extract system architecture information
/// - `extract_api_items()`: Extract public API definitions
///
/// # Example
///
/// ```ignore
/// use workspace_tools::documentation::prelude::*;
///
/// let extractor = MyCodeMetadataExtractor::new();
/// let readme_info = extractor.extract_readme_info("./src")?;
/// let cli_commands = extractor.extract_cli_commands("./src")?;
/// ```
pub trait CodeMetadataExtractor {
    /// Extract README information from source code
    ///
    /// Extracts project name, description, features, installation steps,
    /// and usage examples from the codebase.
    ///
    /// # Arguments
    ///
    /// * `source_dir` - Path to the source code directory
    ///
    /// # Returns
    ///
    /// README information including project overview and examples
    fn extract_readme_info(&self, source_dir: &Path) -> Result<ReadmeInfo>;

    /// Extract CLI commands from source code
    ///
    /// Parses CLI command definitions and extracts command names, descriptions,
    /// options, flags, and usage examples.
    ///
    /// # Arguments
    ///
    /// * `source_dir` - Path to the source code directory
    ///
    /// # Returns
    ///
    /// Vector of CLI commands with their options and examples
    fn extract_cli_commands(&self, source_dir: &Path) -> Result<Vec<CliCommand>>;

    /// Extract architecture information from source code
    ///
    /// Analyzes the module structure and extracts component hierarchy,
    /// dependencies, and design decisions.
    ///
    /// # Arguments
    ///
    /// * `source_dir` - Path to the source code directory
    ///
    /// # Returns
    ///
    /// Architecture information including components and relationships
    fn extract_architecture_info(&self, source_dir: &Path) -> Result<ArchitectureInfo>;

    /// Extract API items from source code
    ///
    /// Parses public functions, types, and traits using AST analysis.
    /// Extracts function signatures, parameters, return types, and doc comments.
    ///
    /// # Arguments
    ///
    /// * `source_dir` - Path to the source code directory
    ///
    /// # Returns
    ///
    /// Vector of API items with their signatures and documentation
    fn extract_api_items(&self, source_dir: &Path) -> Result<Vec<ApiItem>>;
}

/// Documentation renderer trait
///
/// Renders extracted metadata into formatted documentation.
/// Implementations should apply templates and formatting to produce
/// well-formatted markdown or HTML documentation.
///
/// # Methods
///
/// - `render_readme()`: Render README.md with project overview
/// - `render_cli_reference()`: Render CLI command reference
/// - `render_architecture()`: Render architecture documentation
/// - `render_api_docs()`: Render API reference documentation
///
/// # Example
///
/// ```ignore
/// use workspace_tools::documentation::prelude::*;
///
/// let renderer = MyDocumentationRenderer::new();
/// let readme_content = renderer.render_readme(&readme_info, &config)?;
/// ```
pub trait DocumentationRenderer {
    /// Render README documentation
    ///
    /// Generates a formatted README.md file containing project overview,
    /// installation instructions, usage examples, and links to other documentation.
    ///
    /// # Arguments
    ///
    /// * `info` - README information extracted from source code
    /// * `config` - Documentation generation configuration
    ///
    /// # Returns
    ///
    /// Formatted README content as a string
    fn render_readme(&self, info: &ReadmeInfo, config: &DocumentationConfig) -> Result<String>;

    /// Render CLI reference documentation
    ///
    /// Generates a formatted CLI reference document containing all commands,
    /// options, flags, and usage examples organized by category.
    ///
    /// # Arguments
    ///
    /// * `commands` - CLI commands extracted from source code
    /// * `config` - Documentation generation configuration
    ///
    /// # Returns
    ///
    /// Formatted CLI reference content as a string
    fn render_cli_reference(
        &self,
        commands: &[CliCommand],
        config: &DocumentationConfig,
    ) -> Result<String>;

    /// Render architecture documentation
    ///
    /// Generates a formatted architecture document containing system design,
    /// component diagrams, component responsibilities, and design decisions.
    ///
    /// # Arguments
    ///
    /// * `info` - Architecture information extracted from source code
    /// * `config` - Documentation generation configuration
    ///
    /// # Returns
    ///
    /// Formatted architecture documentation content as a string
    fn render_architecture(
        &self,
        info: &ArchitectureInfo,
        config: &DocumentationConfig,
    ) -> Result<String>;

    /// Render API documentation
    ///
    /// Generates a formatted API reference document containing function signatures,
    /// parameters, return types, error conditions, and usage examples.
    ///
    /// # Arguments
    ///
    /// * `items` - API items extracted from source code
    /// * `config` - Documentation generation configuration
    ///
    /// # Returns
    ///
    /// Formatted API reference content as a string
    fn render_api_docs(&self, items: &[ApiItem], config: &DocumentationConfig) -> Result<String>;
}

/// Documentation verifier trait
///
/// Verifies that generated documentation is complete and correct.
/// Implementations should validate documentation completeness, verify code examples,
/// and check that all links are valid.
///
/// # Methods
///
/// - `verify_completeness()`: Verify all required sections are present
/// - `verify_examples()`: Verify code examples execute successfully
/// - `verify_links()`: Verify all documentation links are valid
///
/// # Example
///
/// ```ignore
/// use workspace_tools::documentation::prelude::*;
///
/// let verifier = MyDocumentationVerifier::new();
/// let report = verifier.verify_completeness(&metadata, "./docs")?;
/// ```
pub trait DocumentationVerifier {
    /// Verify documentation completeness
    ///
    /// Checks that all required sections are present in the generated documentation
    /// and that all extracted metadata is properly documented.
    ///
    /// # Arguments
    ///
    /// * `metadata` - Extracted metadata from source code
    /// * `output_dir` - Path to the output directory containing generated documentation
    ///
    /// # Returns
    ///
    /// Verification report with completeness issues and validation results
    fn verify_completeness(
        &self,
        metadata: &ExtractedMetadata,
        output_dir: &Path,
    ) -> Result<VerificationReport>;

    /// Verify code examples
    ///
    /// Executes code examples to ensure they work correctly and produce
    /// expected output.
    ///
    /// # Arguments
    ///
    /// * `examples` - Code examples to verify
    ///
    /// # Returns
    ///
    /// Vector of example verification results
    fn verify_examples(&self, examples: &[CodeExample]) -> Result<Vec<ExampleResult>>;

    /// Verify documentation links
    ///
    /// Checks that all markdown links in the documentation point to existing files
    /// and that anchor links exist in target files.
    ///
    /// # Arguments
    ///
    /// * `output_dir` - Path to the output directory containing generated documentation
    ///
    /// # Returns
    ///
    /// Vector of link verification results
    fn verify_links(&self, output_dir: &Path) -> Result<Vec<LinkResult>>;
}

/// Verification report
#[derive(Debug, Clone)]
pub struct VerificationReport {
    /// Whether verification passed
    pub passed: bool,
    /// Completeness issues
    pub completeness_issues: Vec<String>,
    /// Example verification results
    pub example_results: Vec<ExampleResult>,
    /// Link verification results
    pub link_results: Vec<LinkResult>,
}

impl VerificationReport {
    /// Create a new verification report
    pub fn new() -> Self {
        Self {
            passed: true,
            completeness_issues: Vec::new(),
            example_results: Vec::new(),
            link_results: Vec::new(),
        }
    }
}

impl Default for VerificationReport {
    fn default() -> Self {
        Self::new()
    }
}

/// Result of verifying a code example
#[derive(Debug, Clone)]
pub struct ExampleResult {
    /// Example title
    pub title: String,
    /// Whether the example executed successfully
    pub success: bool,
    /// Error message if execution failed
    pub error: Option<String>,
}

/// Result of verifying a documentation link
#[derive(Debug, Clone)]
pub struct LinkResult {
    /// Link text
    pub link_text: String,
    /// Link target
    pub link_target: String,
    /// Whether the link is valid
    pub valid: bool,
    /// Error message if link is invalid
    pub error: Option<String>,
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{
        CodeMetadataExtractor, DocumentationConfig, DocumentationError, DocumentationGenerator,
        DocumentationRenderer, DocumentationVerifier, Result,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verification_report_creation() {
        let report = VerificationReport::new();
        assert!(report.passed);
        assert!(report.completeness_issues.is_empty());
    }

    #[test]
    fn test_example_result_creation() {
        let result = ExampleResult {
            title: "test".to_string(),
            success: true,
            error: None,
        };
        assert!(result.success);
        assert!(result.error.is_none());
    }

    #[test]
    fn test_link_result_creation() {
        let result = LinkResult {
            link_text: "link".to_string(),
            link_target: "target".to_string(),
            valid: true,
            error: None,
        };
        assert!(result.valid);
    }
}
