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
use std::path::{Path, PathBuf};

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
    pub fn new(output_dir: &Path, split_mode: bool) -> Self {
        Self {
            output_dir: output_dir.to_path_buf(),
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
    fn write_jsonl(&self, path: &Path, entries: &[DatasetEntry]) -> Result<()> {
        // Create file (overwrites if exists - Requirement 7.1, 7.3, 15.5)
        let file = File::create(path).map_err(|e| DatasetBuilderError::WriteError {
            path: path.to_path_buf(),
            error: format!("Failed to create file: {}", e),
        })?;

        // Use buffered writer for performance (Requirement 9.3)
        let mut writer = BufWriter::new(file);

        // Write each entry as a single-line JSON object
        entries.iter().try_for_each(|entry| {
            // Serialize without ASCII escaping (Requirement 5.7)
            let json = serde_json::to_string(entry)?;

            // Write JSON line with newline (Requirement 5.8)
            writeln!(writer, "{}", json).map_err(|e| DatasetBuilderError::WriteError {
                path: path.to_path_buf(),
                error: format!("Failed to write entry: {}", e),
            })
        })?;

        // Flush buffer to ensure all data is written
        writer
            .flush()
            .map_err(|e| DatasetBuilderError::WriteError {
                path: path.to_path_buf(),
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
