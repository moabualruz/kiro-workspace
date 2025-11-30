//! Default implementation of CodeMetadataExtractor
//!
//! Orchestrates all metadata extractors to gather information from the codebase.
//! Implements Requirements F27-1, F27-2, F27-3, F27-4

use crate::documentation::{
    ApiItem, ArchitectureInfo, CliCommand, CodeMetadataExtractor, ReadmeInfo, Result,
};
use std::path::Path;

use super::{
    ApiMetadataExtractor, ArchitectureMetadataExtractor, CliCommandExtractor,
    ReadmeMetadataExtractor,
};

/// Default implementation of CodeMetadataExtractor
///
/// Orchestrates all metadata extractors to gather information from the codebase
/// for different documentation types.
pub struct DefaultCodeMetadataExtractor {
    readme_extractor: ReadmeMetadataExtractor,
    cli_extractor: CliCommandExtractor,
    architecture_extractor: ArchitectureMetadataExtractor,
    api_extractor: ApiMetadataExtractor,
}

impl DefaultCodeMetadataExtractor {
    /// Create a new default code metadata extractor
    pub fn new() -> Self {
        Self {
            readme_extractor: ReadmeMetadataExtractor::new(),
            cli_extractor: CliCommandExtractor::new(),
            architecture_extractor: ArchitectureMetadataExtractor::new(),
            api_extractor: ApiMetadataExtractor::new(),
        }
    }
}

impl Default for DefaultCodeMetadataExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl CodeMetadataExtractor for DefaultCodeMetadataExtractor {
    fn extract_readme_info(&self, source_dir: &Path) -> Result<ReadmeInfo> {
        self.readme_extractor.extract(source_dir)
    }

    fn extract_cli_commands(&self, source_dir: &Path) -> Result<Vec<CliCommand>> {
        self.cli_extractor.extract(source_dir)
    }

    fn extract_architecture_info(&self, source_dir: &Path) -> Result<ArchitectureInfo> {
        self.architecture_extractor.extract(source_dir)
    }

    fn extract_api_items(&self, source_dir: &Path) -> Result<Vec<ApiItem>> {
        self.api_extractor.extract(source_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_extractor_creation() {
        let extractor = DefaultCodeMetadataExtractor::new();
        // Verify it can be created without errors
        assert_eq!(std::mem::size_of_val(&extractor.readme_extractor), 0);
    }

    #[test]
    fn test_default_extractor_default_trait() {
        let extractor = DefaultCodeMetadataExtractor::default();
        // Verify default trait implementation works
        assert_eq!(std::mem::size_of_val(&extractor.readme_extractor), 0);
    }
}
