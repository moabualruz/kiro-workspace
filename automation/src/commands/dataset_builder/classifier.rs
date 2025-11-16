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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn create_test_file(path: &str, content: &str) -> ScannedFile {
        ScannedFile {
            path: PathBuf::from(path),
            content: content.to_string(),
            relative_path: path.to_string(),
        }
    }

    #[test]
    fn test_classify_boilerplate() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("boilerplates/rust-axum/src/main.rs", "// content");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::Boilerplate);
        assert!(classified.instruction.contains("boilerplate"));
        assert!(classified.instruction.contains("boilerplates/rust-axum/src/main.rs"));
    }

    #[test]
    fn test_classify_framework_template() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file(
            "language_ecosystem_boilerplate_templates/nestjs/controller.ts",
            "// content",
        );
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::FrameworkTemplate);
        assert!(classified.instruction.contains("framework-specific"));
    }

    #[test]
    fn test_classify_best_practice() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("best-practices/security/auth.md", "# Auth");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::BestPractice);
        assert!(classified.instruction.contains("best-practice"));
    }

    #[test]
    fn test_classify_example() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("examples/api/user.rs", "// example");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::Example);
        assert!(classified.instruction.contains("example patterns"));
    }

    #[test]
    fn test_classify_template() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("templates/component.tsx", "// template");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::Template);
        assert!(classified.instruction.contains("template"));
    }

    #[test]
    fn test_classify_auto_correction_logic() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("rust-auto-correction/rules.rs", "// rules");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::AutoCorrectionLogic);
        assert!(classified.instruction.contains("auto-correction"));
    }

    #[test]
    fn test_classify_workspace_population_rule() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file(
            "automated_workspace_population/setup.sh",
            "#!/bin/bash",
        );
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::WorkspacePopulationRule);
        assert!(classified.instruction.contains("project structures"));
    }

    #[test]
    fn test_classify_design_analysis_example() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file(".kiro/specs/feature/design.md", "# Design");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::DesignAnalysisExample);
        assert!(classified.instruction.contains("requirements, design, and tasks"));
    }

    #[test]
    fn test_classify_design_analysis() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("docs/analysis/architecture.md", "# Architecture");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::DesignAnalysis);
        assert!(classified.instruction.contains("requirements, analysis"));
    }

    #[test]
    fn test_classify_unknown() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let file = create_test_file("random/unknown.txt", "content");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::Unknown);
        assert!(classified.instruction.contains("Review and categorize"));
    }

    #[test]
    fn test_case_insensitive_matching() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        // Test with uppercase path
        let file = create_test_file("BOILERPLATES/Rust-Axum/SRC/Main.rs", "// content");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::Boilerplate);
    }

    #[test]
    fn test_windows_path_separators() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        // Test with Windows-style backslashes
        let file = create_test_file("boilerplates\\rust-axum\\src\\main.rs", "// content");
        let classified = classifier.classify_file(file);

        assert_eq!(classified.file_type, FileType::Boilerplate);
    }

    #[test]
    fn test_classify_batch() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let files = vec![
            create_test_file("boilerplates/rust/main.rs", "// rust"),
            create_test_file("best-practices/coding.md", "# Coding"),
            create_test_file("unknown/file.txt", "content"),
        ];

        let result = classifier.classify(files);

        assert_eq!(result.classified.len(), 3);
        assert_eq!(result.unknown_files.len(), 1);
        assert_eq!(result.unknown_files[0], "unknown/file.txt");
    }

    #[test]
    fn test_classify_batch_all_known() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let files = vec![
            create_test_file("boilerplates/rust/main.rs", "// rust"),
            create_test_file("examples/api/user.rs", "// example"),
        ];

        let result = classifier.classify(files);

        assert_eq!(result.classified.len(), 2);
        assert_eq!(result.unknown_files.len(), 0);
    }

    #[test]
    fn test_instruction_path_replacement() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        let path = "boilerplates/rust-axum/src/main.rs";
        let instruction = classifier.generate_instruction(&FileType::Boilerplate, path);

        assert!(instruction.contains(path));
        assert!(!instruction.contains("{path}"));
    }

    #[test]
    fn test_determine_type_order_matters() {
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);

        // If a path matches multiple patterns, the first one should win
        // In this case, .kiro/specs/ should match before any other pattern
        let file_type = classifier.determine_type(".kiro/specs/feature/design.md");
        assert_eq!(file_type, FileType::DesignAnalysisExample);
    }
}
