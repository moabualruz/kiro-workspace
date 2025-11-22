//! File classification module for the Dataset Builder
//!
//! This module provides file classification based on directory path patterns.
//! It matches files against classification rules and generates appropriate
//! instruction prompts for each file type.
//!
//! Note: This module is part of the public API and will be used by the writer module.

use crate::commands::dataset_builder::config::DatasetConfig;
use crate::commands::dataset_builder::models::FileType;
use crate::commands::dataset_builder::scanner::ScannedFile;
use std::sync::Arc;

/// File classifier that determines file types based on directory patterns
pub struct FileClassifier {
    config: Arc<DatasetConfig>,
}

/// A file that has been classified with its type and instruction
#[derive(Debug)]
pub struct ClassifiedFile {
    pub file: ScannedFile,
    pub file_type: FileType,
    pub instruction: String,
}

/// Result of classifying a batch of files
#[derive(Debug)]
pub struct ClassificationResult {
    pub classified: Vec<ClassifiedFile>,
    pub unknown_files: Vec<String>,
}

impl FileClassifier {
    /// Create a new file classifier with the given configuration
    ///
    /// # Arguments
    ///
    /// * `config` - Shared configuration containing classification rules and instruction templates
    ///
    /// # Example
    ///
    /// ```no_run
    /// use std::sync::Arc;
    /// use workspace_tools::commands::dataset_builder::{DatasetConfig, FileClassifier};
    ///
    /// let config = Arc::new(DatasetConfig::default());
    /// let classifier = FileClassifier::new(config);
    /// ```
    pub fn new(config: Arc<DatasetConfig>) -> Self {
        Self { config }
    }

    /// Classify a batch of scanned files
    ///
    /// This method processes all files and determines their types based on
    /// directory path patterns. Files that don't match any classification rule
    /// are marked as unknown and tracked separately.
    ///
    /// # Arguments
    ///
    /// * `files` - Vector of scanned files to classify
    ///
    /// # Returns
    ///
    /// A `ClassificationResult` containing classified files and a list of unknown file paths
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use std::sync::Arc;
    /// # use workspace_tools::commands::dataset_builder::{DatasetConfig, FileClassifier};
    /// # use workspace_tools::commands::dataset_builder::scanner::ScannedFile;
    /// # let config = Arc::new(DatasetConfig::default());
    /// # let classifier = FileClassifier::new(config);
    /// # let files = vec![];
    /// let result = classifier.classify(files);
    /// println!("Classified {} files", result.classified.len());
    /// println!("Unknown files: {}", result.unknown_files.len());
    /// ```
    pub fn classify(&self, files: Vec<ScannedFile>) -> ClassificationResult {
        let mut classified = Vec::new();
        let mut unknown_files = Vec::new();

        for file in files {
            let classified_file = self.classify_file(file);

            // Track files that couldn't be classified
            if classified_file.file_type == FileType::Unknown {
                unknown_files.push(classified_file.file.relative_path.clone());
            }

            classified.push(classified_file);
        }

        ClassificationResult {
            classified,
            unknown_files,
        }
    }

    /// Classify a single file based on its path
    ///
    /// # Arguments
    ///
    /// * `file` - The scanned file to classify
    ///
    /// # Returns
    ///
    /// A `ClassifiedFile` with the determined file type and generated instruction
    fn classify_file(&self, file: ScannedFile) -> ClassifiedFile {
        let file_type = self.determine_type(&file.relative_path);
        let instruction = self.generate_instruction(&file_type, &file.relative_path);

        ClassifiedFile {
            file,
            file_type,
            instruction,
        }
    }

    /// Determine file type based on directory path pattern
    ///
    /// This method matches the file path against classification rules in order.
    /// The first matching rule determines the file type. If no rules match,
    /// the file is classified as Unknown.
    ///
    /// Path matching is case-insensitive for cross-platform compatibility.
    ///
    /// # Arguments
    ///
    /// * `path` - The relative file path to classify
    ///
    /// # Returns
    ///
    /// The determined `FileType`, or `FileType::Unknown` if no rules match
    fn determine_type(&self, path: &str) -> FileType {
        // Normalize path to use forward slashes for consistent matching
        let normalized_path = path.replace('\\', "/");
        let lowercase_path = normalized_path.to_lowercase();

        // Match against classification rules in order
        for rule in &self.config.classification_rules {
            // Normalize the pattern by removing leading/trailing slashes for flexible matching
            let pattern = rule.pattern.trim_matches('/').to_lowercase();

            // Check if the path contains the pattern as a directory component
            // This handles both "boilerplates/..." and "/boilerplates/..." patterns
            if lowercase_path.contains(&pattern) {
                return rule.file_type.clone();
            }
        }

        // No matching rule found
        FileType::Unknown
    }

    /// Generate instruction prompt for a file type
    ///
    /// This method looks up the instruction template for the given file type
    /// and replaces the `{path}` placeholder with the actual file path.
    ///
    /// # Arguments
    ///
    /// * `file_type` - The type of file to generate an instruction for
    /// * `path` - The file path to include in the instruction
    ///
    /// # Returns
    ///
    /// A formatted instruction string with the path inserted
    fn generate_instruction(&self, file_type: &FileType, path: &str) -> String {
        self.config
            .instruction_templates
            .get(file_type)
            .map(|template| template.replace("{path}", path))
            .unwrap_or_else(|| {
                // Fallback if template is missing (shouldn't happen with valid config)
                format!("Review and categorize this file: {}", path)
            })
    }
}
