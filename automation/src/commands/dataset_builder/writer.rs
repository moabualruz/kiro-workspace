//! Dataset writer module for the Dataset Builder
//!
//! This module provides functionality to write dataset entries and unknown reports to disk:
//! - JSONL format for dataset entries (one JSON object per line)
//! - JSON format for unknown reports
//! - UTF-8 encoding without ASCII escaping
//! - Buffered writing for performance
//! - Overwrite behavior (no append/merge)
//! - Split-mode support for separate shared, planner, and coder datasets
//!
//! Requirements: 5.1, 5.2, 5.7, 5.8, 6.1, 6.2, 6.3, 6.4, 6.5, 7.1, 7.2, 7.3, 7.4,
//!               8.5 (write errors fail fast with clear messages),
//!               13.1, 13.2, 13.3, 13.4, 13.5, 13.6, 14.1, 14.2, 14.3, 14.4, 14.5, 14.6,
//!               15.1, 15.2, 15.3, 15.4, 15.5, 15.6, 16.1, 16.2, 16.3, 16.4, 16.5

use crate::commands::dataset_builder::error::{DatasetBuilderError, Result};
use crate::commands::dataset_builder::models::{DatasetEntry, FileType, UnknownReport};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

/// Dataset category for split-mode output
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatasetCategory {
    /// Shared knowledge: engineering principles, structures, conventions
    Shared,
    /// Planning tasks: requirements, design, analysis
    Planner,
    /// Coding tasks: implementation, examples, transformations
    Coder,
}

impl DatasetCategory {
    /// Determine category from file type (Requirement 14.1-14.4)
    ///
    /// Maps file types to dataset categories:
    /// - Shared: BestPractice, Boilerplate, FrameworkTemplate, Template, WorkspacePopulationRule
    /// - Planner: DesignAnalysisExample, DesignAnalysis
    /// - Coder: Example, AutoCorrectionLogic
    /// - Unknown: None (excluded from all datasets)
    ///
    /// # Arguments
    ///
    /// * `file_type` - The file type to categorize
    ///
    /// # Returns
    ///
    /// `Some(DatasetCategory)` if the file type should be included in a dataset,
    /// `None` if it should be excluded (Unknown files)
    pub fn from_file_type(file_type: &FileType) -> Option<Self> {
        match file_type {
            // Shared: templates, core rules, folder structures, global conventions, boilerplates, universal patterns
            FileType::BestPractice => Some(Self::Shared),
            FileType::Template => Some(Self::Shared),
            FileType::WorkspacePopulationRule => Some(Self::Shared),
            FileType::Boilerplate => Some(Self::Shared),
            FileType::FrameworkTemplate => Some(Self::Shared),

            // Planner: system design, requirements/analysis, architecture, dependency graphs, breakdown rules
            FileType::DesignAnalysisExample => Some(Self::Planner),
            FileType::DesignAnalysis => Some(Self::Planner),

            // Coder: code examples, refactor examples, scaffolding, language rules, coding guidelines
            FileType::Example => Some(Self::Coder),
            FileType::AutoCorrectionLogic => Some(Self::Coder),

            // Unknown: Excluded from all datasets (Requirement 14.4)
            FileType::Unknown => None,
        }
    }

    /// Get filename for this category (Requirement 15.1-15.3)
    ///
    /// # Returns
    ///
    /// The filename to use for this category's dataset
    pub fn filename(&self) -> &'static str {
        match self {
            Self::Shared => "shared.jsonl",
            Self::Planner => "planner.jsonl",
            Self::Coder => "coder.jsonl",
        }
    }

    /// Get category name as string for dataset_category field
    ///
    /// # Returns
    ///
    /// The category name as a lowercase string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Shared => "shared",
            Self::Planner => "planner",
            Self::Coder => "coder",
        }
    }
}

/// Dataset writer for generating output files
pub struct DatasetWriter {
    /// Directory where output files will be written
    output_dir: PathBuf,
    /// Enable split-mode output (three separate datasets)
    split_mode: bool,
}

/// Category counts for split-mode output
#[derive(Debug, Clone)]
pub struct CategoryCounts {
    /// Number of entries in shared dataset
    pub shared: usize,
    /// Number of entries in planner dataset
    pub planner: usize,
    /// Number of entries in coder dataset
    pub coder: usize,
}

/// Result of write operation with summary information
#[derive(Debug)]
pub struct WriteResult {
    /// Paths to the generated dataset file(s)
    /// - Combined mode: vec![training-data.jsonl]
    /// - Split mode: vec![shared.jsonl, planner.jsonl, coder.jsonl]
    pub dataset_paths: Vec<PathBuf>,

    /// Path to the generated unknown_report.json file
    pub report_path: PathBuf,

    /// Total number of entries written to dataset(s)
    pub entry_count: usize,

    /// Category counts (only present in split mode)
    pub category_counts: Option<CategoryCounts>,
}

impl DatasetWriter {
    /// Create a new dataset writer
    ///
    /// # Arguments
    ///
    /// * `output_dir` - Directory where output files will be written
    /// * `split_mode` - Enable split-mode output (three separate datasets)
    ///
    /// # Example
    ///
    /// ```no_run
    /// use std::path::PathBuf;
    /// use workspace_tools::commands::dataset_builder::DatasetWriter;
    ///
    /// // Combined mode (default)
    /// let writer = DatasetWriter::new(PathBuf::from("."), false);
    ///
    /// // Split mode
    /// let writer = DatasetWriter::new(PathBuf::from("."), true);
    /// ```
    pub fn new(output_dir: PathBuf, split_mode: bool) -> Self {
        Self {
            output_dir,
            split_mode,
        }
    }

    /// Write dataset entries to JSONL file(s) based on mode
    ///
    /// This method:
    /// - Combined mode: Creates/overwrites training-data.jsonl (Requirement 13.2)
    /// - Split mode: Creates/overwrites shared.jsonl, planner.jsonl, coder.jsonl (Requirement 13.3)
    /// - Writes each entry as a single-line JSON object (Requirement 5.2)
    /// - Uses UTF-8 encoding without ASCII escaping (Requirement 5.7)
    /// - Adds newline after each JSON object (Requirement 5.8)
    /// - Uses buffered writing for performance (Requirement 9.3)
    /// - Sets dataset_category field on entries in split mode (Requirement 14.6)
    ///
    /// # Arguments
    ///
    /// * `entries` - Vector of dataset entries to write
    ///
    /// # Returns
    ///
    /// Vector of paths to the created dataset file(s)
    ///
    /// # Errors
    ///
    /// Returns error if file cannot be created or written
    pub fn write_dataset(&self, entries: Vec<DatasetEntry>) -> Result<Vec<PathBuf>> {
        if self.split_mode {
            self.write_split_mode(entries)
        } else {
            self.write_combined_mode(entries)
        }
    }

    /// Write dataset in combined mode (single training-data.jsonl file)
    ///
    /// # Arguments
    ///
    /// * `entries` - Vector of dataset entries to write
    ///
    /// # Returns
    ///
    /// Vector containing the path to training-data.jsonl
    fn write_combined_mode(&self, entries: Vec<DatasetEntry>) -> Result<Vec<PathBuf>> {
        let dataset_path = self.output_dir.join("training-data.jsonl");
        self.write_jsonl(&dataset_path, &entries)?;
        Ok(vec![dataset_path])
    }

    /// Write dataset in split mode (three separate files)
    ///
    /// This method:
    /// - Categorizes entries into shared, planner, and coder
    /// - Sets dataset_category field on each entry (Requirement 14.6)
    /// - Writes each category to its own file (Requirements 15.1-15.3)
    /// - Creates empty files for categories with zero entries (Requirement 15.6)
    /// - Excludes unknown files from all datasets (Requirement 14.4)
    ///
    /// # Arguments
    ///
    /// * `entries` - Vector of dataset entries to write
    ///
    /// # Returns
    ///
    /// Vector containing paths to shared.jsonl, planner.jsonl, coder.jsonl
    fn write_split_mode(&self, entries: Vec<DatasetEntry>) -> Result<Vec<PathBuf>> {
        // Categorize entries and set dataset_category field
        let (shared, planner, coder) = self.categorize_entries(entries);

        // Write each category to its own file
        let shared_path = self.output_dir.join(DatasetCategory::Shared.filename());
        let planner_path = self.output_dir.join(DatasetCategory::Planner.filename());
        let coder_path = self.output_dir.join(DatasetCategory::Coder.filename());

        self.write_jsonl(&shared_path, &shared)?;
        self.write_jsonl(&planner_path, &planner)?;
        self.write_jsonl(&coder_path, &coder)?;

        Ok(vec![shared_path, planner_path, coder_path])
    }

    /// Categorize entries for split mode
    ///
    /// This method:
    /// - Assigns each entry to a category based on its file type (Requirement 14.1-14.3)
    /// - Sets the dataset_category field on each entry (Requirement 14.6)
    /// - Excludes unknown files from all categories (Requirement 14.4)
    /// - Ensures no duplication across categories (Requirement 14.5)
    ///
    /// # Arguments
    ///
    /// * `entries` - Vector of dataset entries to categorize
    ///
    /// # Returns
    ///
    /// Tuple of (shared_entries, planner_entries, coder_entries)
    fn categorize_entries(
        &self,
        entries: Vec<DatasetEntry>,
    ) -> (Vec<DatasetEntry>, Vec<DatasetEntry>, Vec<DatasetEntry>) {
        let mut shared = Vec::new();
        let mut planner = Vec::new();
        let mut coder = Vec::new();

        for mut entry in entries {
            if let Some(category) = DatasetCategory::from_file_type(&entry.file_type) {
                // Set the dataset_category field (Requirement 14.6)
                entry.metadata.dataset_category = Some(category.as_str().to_string());

                // Add to appropriate category vector
                match category {
                    DatasetCategory::Shared => shared.push(entry),
                    DatasetCategory::Planner => planner.push(entry),
                    DatasetCategory::Coder => coder.push(entry),
                }
            }
            // Unknown files are excluded (not added to any category)
        }

        (shared, planner, coder)
    }

    /// Write entries to a JSONL file
    ///
    /// This is an internal method used by both combined and split modes.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the JSONL file to create
    /// * `entries` - Entries to write
    ///
    /// # Errors
    ///
    /// Returns `WriteError` if file cannot be created or written (Requirement 8.5: fail fast)
    fn write_jsonl(&self, path: &PathBuf, entries: &[DatasetEntry]) -> Result<()> {
        // Create file (overwrites if exists - Requirement 7.1, 7.3, 15.5)
        let file = File::create(path).map_err(|e| DatasetBuilderError::WriteError {
            path: path.clone(),
            error: format!("Failed to create file: {}", e),
        })?;

        // Use buffered writer for performance (Requirement 9.3)
        let mut writer = BufWriter::new(file);

        // Write each entry as a single-line JSON object
        for entry in entries {
            // Serialize without ASCII escaping (Requirement 5.7)
            let json = serde_json::to_string(entry)?;

            // Write JSON line with newline (Requirement 5.8)
            writeln!(writer, "{}", json).map_err(|e| DatasetBuilderError::WriteError {
                path: path.clone(),
                error: format!("Failed to write entry: {}", e),
            })?;
        }

        // Flush buffer to ensure all data is written
        writer
            .flush()
            .map_err(|e| DatasetBuilderError::WriteError {
                path: path.clone(),
                error: format!("Failed to flush buffer: {}", e),
            })?;

        Ok(())
    }

    /// Write unknown report to JSON file
    ///
    /// This method:
    /// - Creates/overwrites unknown_report.json in the output directory (Requirement 7.2)
    /// - Writes report as formatted JSON (Requirement 6.4)
    /// - Uses UTF-8 encoding (Requirement 6.4)
    /// - Handles empty reports (Requirement 6.5)
    ///
    /// # Arguments
    ///
    /// * `report` - Unknown report to write
    ///
    /// # Returns
    ///
    /// Path to the created unknown_report.json file
    ///
    /// # Errors
    ///
    /// Returns `WriteError` if file cannot be created or written (Requirement 8.5: fail fast)
    pub fn write_report(&self, report: &UnknownReport) -> Result<PathBuf> {
        let report_path = self.output_dir.join("unknown_report.json");

        // Create file (overwrites if exists - Requirement 7.2, 7.3)
        let file = File::create(&report_path).map_err(|e| DatasetBuilderError::WriteError {
            path: report_path.clone(),
            error: format!("Failed to create file: {}", e),
        })?;

        // Use buffered writer
        let writer = BufWriter::new(file);

        // Write formatted JSON (pretty-printed for readability)
        serde_json::to_writer_pretty(writer, report)?;

        Ok(report_path)
    }

    /// Write both dataset and report files
    ///
    /// This is a convenience method that writes both output files and returns
    /// a summary of the operation.
    ///
    /// # Arguments
    ///
    /// * `entries` - Vector of dataset entries to write
    /// * `report` - Unknown report to write
    ///
    /// # Returns
    ///
    /// `WriteResult` containing paths to created files, entry count, and category counts (if split mode)
    ///
    /// # Errors
    ///
    /// Returns error if either file cannot be created or written
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use std::path::PathBuf;
    /// # use workspace_tools::commands::dataset_builder::{DatasetWriter, DatasetEntry, UnknownReport};
    /// # use workspace_tools::commands::dataset_builder::models::FileType;
    /// # let writer = DatasetWriter::new(PathBuf::from("."), false);
    /// # let entries = vec![];
    /// # let report = UnknownReport::new();
    /// let result = writer.write_all(entries, &report)?;
    /// println!("Wrote {} entries", result.entry_count);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    pub fn write_all(
        &self,
        entries: Vec<DatasetEntry>,
        report: &UnknownReport,
    ) -> Result<WriteResult> {
        let entry_count = entries.len();

        // Calculate category counts if in split mode
        let category_counts = if self.split_mode {
            let mut shared_count = 0;
            let mut planner_count = 0;
            let mut coder_count = 0;

            for entry in &entries {
                if let Some(category) = DatasetCategory::from_file_type(&entry.file_type) {
                    match category {
                        DatasetCategory::Shared => shared_count += 1,
                        DatasetCategory::Planner => planner_count += 1,
                        DatasetCategory::Coder => coder_count += 1,
                    }
                }
            }

            Some(CategoryCounts {
                shared: shared_count,
                planner: planner_count,
                coder: coder_count,
            })
        } else {
            None
        };

        let dataset_paths = self.write_dataset(entries)?;
        let report_path = self.write_report(report)?;

        Ok(WriteResult {
            dataset_paths,
            report_path,
            entry_count,
            category_counts,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::dataset_builder::models::FileType;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_entry(path: &str, file_type: FileType) -> DatasetEntry {
        DatasetEntry::new(
            path,
            file_type,
            format!("Test instruction for {}", path),
            format!("Test content for {}", path),
            None,
        )
    }

    #[test]
    fn test_dataset_category_from_file_type() {
        // Shared category: templates, core rules, boilerplates, universal patterns
        assert_eq!(
            DatasetCategory::from_file_type(&FileType::BestPractice),
            Some(DatasetCategory::Shared)
        );
        assert_eq!(
            DatasetCategory::from_file_type(&FileType::Template),
            Some(DatasetCategory::Shared)
        );
        assert_eq!(
            DatasetCategory::from_file_type(&FileType::WorkspacePopulationRule),
            Some(DatasetCategory::Shared)
        );
        assert_eq!(
            DatasetCategory::from_file_type(&FileType::Boilerplate),
            Some(DatasetCategory::Shared)
        );
        assert_eq!(
            DatasetCategory::from_file_type(&FileType::FrameworkTemplate),
            Some(DatasetCategory::Shared)
        );

        // Planner category: requirements, design, architecture
        assert_eq!(
            DatasetCategory::from_file_type(&FileType::DesignAnalysisExample),
            Some(DatasetCategory::Planner)
        );
        assert_eq!(
            DatasetCategory::from_file_type(&FileType::DesignAnalysis),
            Some(DatasetCategory::Planner)
        );

        // Coder category: code examples, refactor examples, coding guidelines
        assert_eq!(
            DatasetCategory::from_file_type(&FileType::Example),
            Some(DatasetCategory::Coder)
        );
        assert_eq!(
            DatasetCategory::from_file_type(&FileType::AutoCorrectionLogic),
            Some(DatasetCategory::Coder)
        );

        // Unknown excluded
        assert_eq!(DatasetCategory::from_file_type(&FileType::Unknown), None);
    }

    #[test]
    fn test_dataset_category_filename() {
        assert_eq!(DatasetCategory::Shared.filename(), "shared.jsonl");
        assert_eq!(DatasetCategory::Planner.filename(), "planner.jsonl");
        assert_eq!(DatasetCategory::Coder.filename(), "coder.jsonl");
    }

    #[test]
    fn test_dataset_category_as_str() {
        assert_eq!(DatasetCategory::Shared.as_str(), "shared");
        assert_eq!(DatasetCategory::Planner.as_str(), "planner");
        assert_eq!(DatasetCategory::Coder.as_str(), "coder");
    }

    #[test]
    fn test_write_dataset_combined_mode() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), false);

        let entries = vec![
            create_test_entry("boilerplates/rust/main.rs", FileType::Boilerplate),
            create_test_entry("best-practices/coding.md", FileType::BestPractice),
        ];

        let dataset_paths = writer.write_dataset(entries).unwrap();

        // Should create single file
        assert_eq!(dataset_paths.len(), 1);
        assert_eq!(dataset_paths[0].file_name().unwrap(), "training-data.jsonl");
        assert!(dataset_paths[0].exists());

        // Verify content
        let content = fs::read_to_string(&dataset_paths[0]).unwrap();
        let lines: Vec<&str> = content.lines().collect();

        assert_eq!(lines.len(), 2, "Should have 2 lines");

        // Each line should be valid JSON
        for line in lines {
            let parsed: serde_json::Value = serde_json::from_str(line).unwrap();
            assert!(parsed.is_object());
            assert!(parsed.get("id").is_some());
            assert!(parsed.get("timestamp").is_some());
            assert!(parsed.get("path").is_some());
            assert!(parsed.get("type").is_some());
            assert!(parsed.get("instruction").is_some());
            assert!(parsed.get("response").is_some());
            assert!(parsed.get("metadata").is_some());
        }
    }

    #[test]
    fn test_write_dataset_split_mode() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), true);

        let entries = vec![
            create_test_entry("boilerplates/rust/main.rs", FileType::Boilerplate),
            create_test_entry("best-practices/coding.md", FileType::BestPractice),
            create_test_entry("examples/api.rs", FileType::Example),
            create_test_entry(
                ".kiro/specs/feature/design.md",
                FileType::DesignAnalysisExample,
            ),
        ];

        let dataset_paths = writer.write_dataset(entries).unwrap();

        // Should create three files
        assert_eq!(dataset_paths.len(), 3);

        // Verify all files exist
        let shared_path = temp_dir.path().join("shared.jsonl");
        let planner_path = temp_dir.path().join("planner.jsonl");
        let coder_path = temp_dir.path().join("coder.jsonl");

        assert!(shared_path.exists());
        assert!(planner_path.exists());
        assert!(coder_path.exists());

        // Verify shared has 2 entries (Boilerplate + BestPractice)
        let shared_content = fs::read_to_string(&shared_path).unwrap();
        assert_eq!(shared_content.lines().count(), 2);

        // Verify planner has 1 entry (DesignAnalysisExample)
        let planner_content = fs::read_to_string(&planner_path).unwrap();
        assert_eq!(planner_content.lines().count(), 1);

        // Verify coder has 1 entry (Example)
        let coder_content = fs::read_to_string(&coder_path).unwrap();
        assert_eq!(coder_content.lines().count(), 1);

        // Verify dataset_category field is set in metadata
        for line in shared_content.lines() {
            let parsed: serde_json::Value = serde_json::from_str(line).unwrap();
            let metadata = parsed.get("metadata").unwrap();
            assert_eq!(
                metadata.get("dataset_category").unwrap().as_str().unwrap(),
                "shared"
            );
        }
    }

    #[test]
    fn test_write_dataset_split_mode_excludes_unknown() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), true);

        let entries = vec![
            create_test_entry("boilerplates/rust/main.rs", FileType::Boilerplate),
            create_test_entry("unknown/file.txt", FileType::Unknown),
        ];

        let _dataset_paths = writer.write_dataset(entries).unwrap();

        // Verify shared has 1 entry (Boilerplate), Unknown excluded
        let shared_path = temp_dir.path().join("shared.jsonl");
        let shared_content = fs::read_to_string(&shared_path).unwrap();
        assert_eq!(shared_content.lines().count(), 1);

        // Verify other files are empty
        let planner_path = temp_dir.path().join("planner.jsonl");
        let coder_path = temp_dir.path().join("coder.jsonl");

        let planner_content = fs::read_to_string(&planner_path).unwrap();
        let coder_content = fs::read_to_string(&coder_path).unwrap();

        assert_eq!(planner_content.lines().count(), 0);
        assert_eq!(coder_content.lines().count(), 0);
    }

    #[test]
    fn test_write_dataset_split_mode_empty_categories() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), true);

        // Only shared entries
        let entries = vec![create_test_entry(
            "boilerplates/rust/main.rs",
            FileType::Boilerplate,
        )];

        let dataset_paths = writer.write_dataset(entries).unwrap();

        // All three files should exist
        assert_eq!(dataset_paths.len(), 3);

        let shared_path = temp_dir.path().join("shared.jsonl");
        let planner_path = temp_dir.path().join("planner.jsonl");
        let coder_path = temp_dir.path().join("coder.jsonl");

        assert!(shared_path.exists());
        assert!(planner_path.exists());
        assert!(coder_path.exists());

        // Shared should have content, others should be empty
        let shared_content = fs::read_to_string(&shared_path).unwrap();
        let planner_content = fs::read_to_string(&planner_path).unwrap();
        let coder_content = fs::read_to_string(&coder_path).unwrap();

        assert_eq!(shared_content.lines().count(), 1);
        assert_eq!(planner_content.lines().count(), 0);
        assert_eq!(coder_content.lines().count(), 0);
    }

    #[test]
    fn test_write_dataset_empty() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), false);

        let entries: Vec<DatasetEntry> = vec![];
        let dataset_paths = writer.write_dataset(entries).unwrap();

        // File should be created even if empty
        assert!(dataset_paths[0].exists());

        let content = fs::read_to_string(&dataset_paths[0]).unwrap();
        assert!(content.is_empty());
    }

    #[test]
    fn test_write_dataset_utf8_no_escaping() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), false);

        // Create entry with non-ASCII characters
        let entry = DatasetEntry::new(
            "test/file.rs",
            FileType::Example,
            "Test with émojis 🚀 and ñoñ-ASCII".to_string(),
            "Content with 中文 characters".to_string(),
            None,
        );

        let dataset_paths = writer.write_dataset(vec![entry]).unwrap();
        let content = fs::read_to_string(&dataset_paths[0]).unwrap();

        // Verify UTF-8 characters are preserved (not escaped)
        assert!(content.contains("émojis"));
        assert!(content.contains("🚀"));
        assert!(content.contains("ñoñ"));
        assert!(content.contains("中文"));

        // Should NOT contain escaped Unicode sequences
        assert!(!content.contains("\\u"));
    }

    #[test]
    fn test_write_report() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), false);

        let report = UnknownReport::with_content(
            vec!["unknown-dir".to_string(), "temp".to_string()],
            vec!["random/file.txt".to_string()],
        );

        let report_path = writer.write_report(&report).unwrap();

        // Verify file was created
        assert!(report_path.exists());
        assert_eq!(report_path.file_name().unwrap(), "unknown_report.json");

        // Verify content
        let content = fs::read_to_string(&report_path).unwrap();
        let parsed: UnknownReport = serde_json::from_str(&content).unwrap();

        assert_eq!(parsed.unknown_folders.len(), 2);
        assert_eq!(parsed.unknown_files.len(), 1);
        assert!(parsed.unknown_folders.contains(&"unknown-dir".to_string()));
        assert!(parsed
            .unknown_files
            .contains(&"random/file.txt".to_string()));
    }

    #[test]
    fn test_write_report_empty() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), false);

        let report = UnknownReport::new();
        let report_path = writer.write_report(&report).unwrap();

        // Verify file was created
        assert!(report_path.exists());

        // Verify content has empty arrays
        let content = fs::read_to_string(&report_path).unwrap();
        let parsed: UnknownReport = serde_json::from_str(&content).unwrap();

        assert!(parsed.unknown_folders.is_empty());
        assert!(parsed.unknown_files.is_empty());
    }

    #[test]
    fn test_write_all_combined_mode() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), false);

        let entries = vec![
            create_test_entry("file1.rs", FileType::Boilerplate),
            create_test_entry("file2.md", FileType::BestPractice),
            create_test_entry("file3.txt", FileType::Example),
        ];

        let report = UnknownReport::with_content(
            vec!["unknown".to_string()],
            vec!["unknown/file.txt".to_string()],
        );

        let result = writer.write_all(entries, &report).unwrap();

        // Verify both files were created
        assert_eq!(result.dataset_paths.len(), 1);
        assert!(result.dataset_paths[0].exists());
        assert!(result.report_path.exists());
        assert_eq!(result.entry_count, 3);
        assert!(result.category_counts.is_none());

        // Verify dataset content
        let dataset_content = fs::read_to_string(&result.dataset_paths[0]).unwrap();
        assert_eq!(dataset_content.lines().count(), 3);

        // Verify report content
        let report_content = fs::read_to_string(&result.report_path).unwrap();
        let parsed_report: UnknownReport = serde_json::from_str(&report_content).unwrap();
        assert_eq!(parsed_report.unknown_folders.len(), 1);
        assert_eq!(parsed_report.unknown_files.len(), 1);
    }

    #[test]
    fn test_write_all_split_mode() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), true);

        let entries = vec![
            create_test_entry("file1.rs", FileType::Boilerplate),
            create_test_entry("file2.md", FileType::BestPractice),
            create_test_entry("file3.rs", FileType::Example),
            create_test_entry("file4.md", FileType::DesignAnalysis),
        ];

        let report = UnknownReport::new();

        let result = writer.write_all(entries, &report).unwrap();

        // Verify three dataset files were created
        assert_eq!(result.dataset_paths.len(), 3);
        assert_eq!(result.entry_count, 4);

        // Verify category counts
        let counts = result.category_counts.unwrap();
        assert_eq!(counts.shared, 2); // Boilerplate + BestPractice
        assert_eq!(counts.planner, 1); // DesignAnalysis
        assert_eq!(counts.coder, 1); // Example
    }

    #[test]
    fn test_overwrite_behavior_combined() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), false);

        // Write first dataset
        let entries1 = vec![create_test_entry("file1.rs", FileType::Boilerplate)];
        let dataset_paths1 = writer.write_dataset(entries1).unwrap();
        let content1 = fs::read_to_string(&dataset_paths1[0]).unwrap();
        assert_eq!(content1.lines().count(), 1);

        // Write second dataset (should overwrite)
        let entries2 = vec![
            create_test_entry("file2.rs", FileType::Boilerplate),
            create_test_entry("file3.rs", FileType::Boilerplate),
        ];
        let dataset_paths2 = writer.write_dataset(entries2).unwrap();

        // Paths should be the same
        assert_eq!(dataset_paths1[0], dataset_paths2[0]);

        // Content should be replaced, not appended
        let content2 = fs::read_to_string(&dataset_paths2[0]).unwrap();
        assert_eq!(content2.lines().count(), 2);
        assert!(!content2.contains("file1.rs"));
        assert!(content2.contains("file2.rs"));
        assert!(content2.contains("file3.rs"));
    }

    #[test]
    fn test_overwrite_behavior_split() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), true);

        // Write first dataset
        let entries1 = vec![create_test_entry("file1.rs", FileType::Boilerplate)];
        writer.write_dataset(entries1).unwrap();

        let shared_path = temp_dir.path().join("shared.jsonl");
        let content1 = fs::read_to_string(&shared_path).unwrap();
        assert_eq!(content1.lines().count(), 1);

        // Write second dataset (should overwrite)
        let entries2 = vec![
            create_test_entry("file2.rs", FileType::Boilerplate),
            create_test_entry("file3.rs", FileType::Boilerplate),
        ];
        writer.write_dataset(entries2).unwrap();

        // Content should be replaced, not appended
        let content2 = fs::read_to_string(&shared_path).unwrap();
        assert_eq!(content2.lines().count(), 2);
        assert!(!content2.contains("file1.rs"));
        assert!(content2.contains("file2.rs"));
        assert!(content2.contains("file3.rs"));
    }

    #[test]
    fn test_jsonl_format() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), false);

        let entries = vec![
            create_test_entry("file1.rs", FileType::Boilerplate),
            create_test_entry("file2.rs", FileType::Boilerplate),
        ];

        let dataset_paths = writer.write_dataset(entries).unwrap();
        let content = fs::read_to_string(&dataset_paths[0]).unwrap();

        // Each line should be a complete JSON object
        for line in content.lines() {
            assert!(line.starts_with('{'));
            assert!(line.ends_with('}'));

            // Should be parseable as JSON
            let parsed: serde_json::Value = serde_json::from_str(line).unwrap();
            assert!(parsed.is_object());
        }

        // Should end with newline
        assert!(content.ends_with('\n'));
    }

    #[test]
    fn test_categorize_entries() {
        let temp_dir = TempDir::new().unwrap();
        let writer = DatasetWriter::new(temp_dir.path().to_path_buf(), true);

        let entries = vec![
            create_test_entry("file1.rs", FileType::Boilerplate),
            create_test_entry("file2.md", FileType::BestPractice),
            create_test_entry("file3.rs", FileType::Example),
            create_test_entry("file4.md", FileType::DesignAnalysis),
            create_test_entry("file5.txt", FileType::Unknown),
        ];

        let (shared, planner, coder) = writer.categorize_entries(entries);

        // Verify counts
        assert_eq!(shared.len(), 2); // Boilerplate + BestPractice
        assert_eq!(planner.len(), 1); // DesignAnalysis
        assert_eq!(coder.len(), 1); // Example (file5 is Unknown, excluded)
                                    // Unknown should be excluded (not in any category)

        // Verify dataset_category field is set
        assert_eq!(
            shared[0].metadata.dataset_category,
            Some("shared".to_string())
        );
        assert_eq!(
            planner[0].metadata.dataset_category,
            Some("planner".to_string())
        );
        assert_eq!(
            coder[0].metadata.dataset_category,
            Some("coder".to_string())
        );
    }
}
