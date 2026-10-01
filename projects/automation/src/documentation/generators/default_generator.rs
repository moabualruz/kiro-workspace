//! Default implementation of DocumentationGenerator
//!
//! Orchestrates the entire documentation generation process including
//! metadata extraction, rendering, and verification.
//!
//! Implements Requirements F27-1, F27-2, F27-3, F27-4

use crate::documentation::{
    CodeMetadataExtractor, DefaultCodeMetadataExtractor, DefaultDocumentationRenderer,
    DefaultDocumentationVerifier, DocumentationConfig, DocumentationError, DocumentationGenerator,
    DocumentationRenderer, DocumentationVerifier, ExtractedMetadata, GenerationReport, ReadmeInfo,
    Result, VerificationReport,
};
use std::fs;
use std::path::Path;
use std::time::Instant;

/// Default implementation of DocumentationGenerator
///
/// Orchestrates the entire documentation generation process including:
/// - Extracting metadata from source code
/// - Rendering documentation from metadata
/// - Verifying generated documentation
pub struct DefaultDocumentationGenerator {
    extractor: DefaultCodeMetadataExtractor,
    renderer: DefaultDocumentationRenderer,
    verifier: DefaultDocumentationVerifier,
}

impl DefaultDocumentationGenerator {
    /// Create a new default documentation generator
    pub fn new() -> Self {
        Self {
            extractor: DefaultCodeMetadataExtractor::new(),
            renderer: DefaultDocumentationRenderer::new(),
            verifier: DefaultDocumentationVerifier::new(),
        }
    }

    /// Create output directory if it doesn't exist
    fn ensure_output_dir(&self, output_dir: &Path) -> Result<()> {
        if !output_dir.exists() {
            fs::create_dir_all(output_dir).map_err(DocumentationError::IoError)?;
        }
        Ok(())
    }

    /// Write documentation file to disk
    fn write_documentation(
        &self,
        output_dir: &Path,
        filename: &str,
        content: &str,
    ) -> Result<String> {
        let file_path = output_dir.join(filename);
        fs::write(&file_path, content).map_err(DocumentationError::IoError)?;
        Ok(file_path.display().to_string())
    }
}

impl Default for DefaultDocumentationGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl DocumentationGenerator for DefaultDocumentationGenerator {
    fn generate(&self, config: DocumentationConfig) -> Result<GenerationReport> {
        let start_time = Instant::now();
        let mut report = GenerationReport::new();

        // Ensure output directory exists
        self.ensure_output_dir(&config.output_dir)?;

        // Extract metadata from source code
        // A source tree without a usable Cargo.toml still has the identity the caller configured
        let fallback = ReadmeInfo::new(
            config.project_name.clone(),
            config.project_description.clone(),
        );
        let metadata = self.collect_metadata(&config.source_dir, Some(fallback))?;

        // Render documentation
        self.render_documentation(&metadata, &config)?;

        // Verify generated documentation
        let verification_report = self.verify_documentation(&config.output_dir)?;

        // Populate generation report
        report
            .generated_files
            .push(config.output_dir.join("README.md").display().to_string());
        report.generated_files.push(
            config
                .output_dir
                .join("CLI_REFERENCE.md")
                .display()
                .to_string(),
        );
        report.generated_files.push(
            config
                .output_dir
                .join("ARCHITECTURE.md")
                .display()
                .to_string(),
        );
        report.generated_files.push(
            config
                .output_dir
                .join("API_REFERENCE.md")
                .display()
                .to_string(),
        );

        // A report that is not successful must say why: completeness issues are what fail
        // verification, so they are errors
        report
            .errors
            .extend(verification_report.completeness_issues.clone());

        // Add link validation results
        for link_result in &verification_report.link_results {
            if !link_result.valid {
                report.warnings.push(format!(
                    "Broken link: {} -> {}",
                    link_result.link_text, link_result.link_target
                ));
            }
        }

        report.generation_time_ms = start_time.elapsed().as_millis() as u64;
        report.success = verification_report.passed;

        Ok(report)
    }

    fn extract_metadata(&self, source_dir: &Path) -> Result<ExtractedMetadata> {
        self.collect_metadata(source_dir, None)
    }

    fn render_documentation(
        &self,
        metadata: &ExtractedMetadata,
        config: &DocumentationConfig,
    ) -> Result<()> {
        // Render README
        if config.include_readme {
            if let Some(readme_info) = &metadata.readme_info {
                let readme_content = self.renderer.render_readme(readme_info, config)?;
                self.write_documentation(&config.output_dir, "README.md", &readme_content)?;
            }
        }

        // Render CLI reference
        if config.include_cli_reference {
            let cli_content = self
                .renderer
                .render_cli_reference(&metadata.cli_commands, config)?;
            self.write_documentation(&config.output_dir, "CLI_REFERENCE.md", &cli_content)?;
        }

        // Render architecture documentation
        if config.include_architecture {
            if let Some(architecture_info) = &metadata.architecture_info {
                let arch_content = self
                    .renderer
                    .render_architecture(architecture_info, config)?;
                self.write_documentation(&config.output_dir, "ARCHITECTURE.md", &arch_content)?;
            }
        }

        // Render API documentation
        if config.include_api_docs {
            let api_content = self.renderer.render_api_docs(&metadata.api_items, config)?;
            self.write_documentation(&config.output_dir, "API_REFERENCE.md", &api_content)?;
        }

        Ok(())
    }

    fn verify_documentation(&self, output_dir: &Path) -> Result<VerificationReport> {
        let metadata = ExtractedMetadata::new();
        self.verifier.verify_completeness(&metadata, output_dir)
    }
}

impl DefaultDocumentationGenerator {
    /// Extract every metadata kind; `readme_fallback` stands in for README information when
    /// the source tree has no readable Cargo.toml (`None` leaves README information absent).
    fn collect_metadata(
        &self,
        source_dir: &Path,
        readme_fallback: Option<ReadmeInfo>,
    ) -> Result<ExtractedMetadata> {
        let mut metadata = ExtractedMetadata::new();

        // README information is optional: without a readable Cargo.toml the caller's
        // configured identity (if any) stands in and the other metadata still extracts
        metadata.readme_info = match self.extractor.extract_readme_info(source_dir) {
            Ok(info) => Some(info),
            Err(DocumentationError::ExtractionError(_)) => readme_fallback,
            Err(e) => return Err(e),
        };

        // Extract CLI commands
        let cli_commands = self.extractor.extract_cli_commands(source_dir)?;
        metadata.cli_commands = cli_commands;

        // Extract architecture information
        let architecture_info = self.extractor.extract_architecture_info(source_dir)?;
        metadata.architecture_info = Some(architecture_info);

        // Extract API items
        let api_items = self.extractor.extract_api_items(source_dir)?;
        metadata.api_items = api_items;

        Ok(metadata)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_default_generator_creation() {
        let generator = DefaultDocumentationGenerator::new();
        // Verify it can be created without errors
        assert_eq!(std::mem::size_of_val(&generator.extractor), 0);
    }

    #[test]
    fn test_default_generator_default_trait() {
        let generator = DefaultDocumentationGenerator::default();
        // Verify default trait implementation works
        assert_eq!(std::mem::size_of_val(&generator.extractor), 0);
    }

    #[test]
    fn test_ensure_output_dir_creates_directory() {
        let generator = DefaultDocumentationGenerator::new();
        let temp_dir = TempDir::new().unwrap();
        let output_dir = temp_dir.path().join("docs");

        assert!(!output_dir.exists());
        generator.ensure_output_dir(&output_dir).unwrap();
        assert!(output_dir.exists());
    }

    #[test]
    fn test_ensure_output_dir_existing_directory() {
        let generator = DefaultDocumentationGenerator::new();
        let temp_dir = TempDir::new().unwrap();

        // Should not fail if directory already exists
        generator.ensure_output_dir(temp_dir.path()).unwrap();
        assert!(temp_dir.path().exists());
    }

    #[test]
    fn test_write_documentation() {
        let generator = DefaultDocumentationGenerator::new();
        let temp_dir = TempDir::new().unwrap();

        let content = "# Test\n\nThis is a test.";
        let file_path = generator
            .write_documentation(temp_dir.path(), "test.md", content)
            .unwrap();

        assert!(std::path::Path::new(&file_path).exists());
        let written_content = fs::read_to_string(&file_path).unwrap();
        assert_eq!(written_content, content);
    }

    #[test]
    fn test_extract_metadata() {
        let generator = DefaultDocumentationGenerator::new();
        let temp_dir = TempDir::new().unwrap();

        // Create a minimal Cargo.toml file
        let cargo_toml_content = r#"[package]
name = "test-project"
version = "0.1.0"
description = "A test project"
"#;
        fs::write(temp_dir.path().join("Cargo.toml"), cargo_toml_content).unwrap();

        let metadata = generator.extract_metadata(temp_dir.path()).unwrap();
        assert_eq!(metadata.cli_commands.len(), 0);
        assert_eq!(metadata.api_items.len(), 0);
    }
}
