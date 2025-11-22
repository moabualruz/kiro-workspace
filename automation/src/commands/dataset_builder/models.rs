//! Data models for the Dataset Builder
//!
//! This module defines the core data structures used for generating training datasets:
//! - `DatasetEntry`: A single training example with instruction-response pair
//! - `EntryMetadata`: Additional metadata about each dataset entry
//! - `UnknownReport`: Report of unclassified directories and files
//!
//! Note: This module is part of the public API and will be used by the writer module.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::path::Path;

/// File type classification based on directory structure
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileType {
    Boilerplate,
    FrameworkTemplate,
    BestPractice,
    Example,
    Template,
    AutoCorrectionLogic,
    WorkspacePopulationRule,
    DesignAnalysisExample,
    DesignAnalysis,
    Unknown,
}

/// A single dataset entry for training
#[derive(Debug, Serialize)]
pub struct DatasetEntry {
    /// Unique identifier (SHA1 hash of file path)
    pub id: String,

    /// ISO8601 UTC timestamp of when the entry was created
    pub timestamp: String,

    /// Relative path to the file from workspace root
    pub path: String,

    /// File type classification
    #[serde(rename = "type")]
    pub file_type: FileType,

    /// Instruction prompt for the AI model
    pub instruction: String,

    /// The file content (expected response)
    pub response: String,

    /// Additional metadata about the entry
    pub metadata: EntryMetadata,
}

/// Metadata for a dataset entry
#[derive(Debug, Serialize)]
pub struct EntryMetadata {
    /// File extension without the dot (e.g., "rs", "md", "json")
    pub language: String,

    /// Parent directory name
    pub folder: String,

    /// Full relative path (same as parent's path field)
    pub full_path: String,

    /// File type classification (same as parent's file_type)
    pub category: FileType,

    /// Dataset category for split-mode output (shared, planner, or coder)
    /// Only present when split-mode is enabled
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dataset_category: Option<String>,
}

/// Report of unknown/unclassified content
#[derive(Debug, Serialize, Deserialize)]
pub struct UnknownReport {
    /// Directories that are neither allowlisted nor blocklisted
    pub unknown_folders: Vec<String>,

    /// Files that could not be classified by existing rules
    pub unknown_files: Vec<String>,
}

impl DatasetEntry {
    /// Create a new dataset entry
    ///
    /// # Arguments
    ///
    /// * `path` - Relative path to the file from workspace root
    /// * `file_type` - Classification of the file
    /// * `instruction` - Instruction prompt for the AI model
    /// * `response` - The file content
    /// * `dataset_category` - Optional category for split-mode output (e.g., "shared", "planner", "coder")
    ///
    /// # Example
    ///
    /// ```no_run
    /// use workspace_tools::commands::dataset_builder::models::{DatasetEntry, FileType};
    ///
    /// // Without category (combined mode)
    /// let entry = DatasetEntry::new(
    ///     "boilerplates/rust-axum/src/main.rs",
    ///     FileType::Boilerplate,
    ///     "Generate files following the boilerplate conventions shown in: boilerplates/rust-axum/src/main.rs".to_string(),
    ///     "// File content here...".to_string(),
    ///     None
    /// );
    ///
    /// // With category (split mode)
    /// let entry = DatasetEntry::new(
    ///     "boilerplates/rust-axum/src/main.rs",
    ///     FileType::Boilerplate,
    ///     "Generate files following the boilerplate conventions shown in: boilerplates/rust-axum/src/main.rs".to_string(),
    ///     "// File content here...".to_string(),
    ///     Some("shared".to_string())
    /// );
    /// ```
    pub fn new(
        path: &str,
        file_type: FileType,
        instruction: String,
        response: String,
        dataset_category: Option<String>,
    ) -> Self {
        let id = Self::generate_id(path);
        let timestamp = Self::current_timestamp();
        let metadata = EntryMetadata::from_path(path, file_type.clone(), dataset_category.clone());

        Self {
            id,
            timestamp,
            path: path.to_string(),
            file_type,
            instruction,
            response,
            metadata,
        }
    }

    /// Create a dataset entry from a classified file
    ///
    /// This is a convenience method used by the command orchestration to convert
    /// classified files into dataset entries. The dataset_category field is left
    /// as None here and will be set later by the writer module if split-mode is enabled.
    ///
    /// # Arguments
    ///
    /// * `classified` - A classified file with type and instruction
    /// * `split_mode` - Whether split-mode is enabled (affects category field)
    ///
    /// # Returns
    ///
    /// A new `DatasetEntry` ready to be written to the dataset
    pub fn from_classified(
        classified: crate::commands::dataset_builder::classifier::ClassifiedFile,
        _split_mode: bool,
    ) -> Self {
        Self::new(
            &classified.file.relative_path,
            classified.file_type,
            classified.instruction,
            classified.file.content,
            None, // Category will be set by writer if needed
        )
    }

    /// Generate a unique SHA1 hash for a file path
    ///
    /// # Arguments
    ///
    /// * `path` - The file path to hash
    ///
    /// # Returns
    ///
    /// A hexadecimal string representation of the SHA1 hash
    fn generate_id(path: &str) -> String {
        let mut hasher = Sha1::new();
        hasher.update(path.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// Get the current UTC timestamp in ISO8601 format
    ///
    /// # Returns
    ///
    /// A string in the format "YYYY-MM-DDTHH:MM:SS.sssZ"
    fn current_timestamp() -> String {
        Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
    }
}

impl EntryMetadata {
    /// Create metadata from a file path
    ///
    /// # Arguments
    ///
    /// * `path` - Relative path to the file
    /// * `file_type` - Classification of the file
    /// * `dataset_category` - Optional category for split-mode output
    fn from_path(path: &str, file_type: FileType, dataset_category: Option<String>) -> Self {
        let path_obj = Path::new(path);

        let language = path_obj
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("")
            .to_string();

        let folder = path_obj
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_string();

        Self {
            language,
            folder,
            full_path: path.to_string(),
            category: file_type,
            dataset_category,
        }
    }
}

impl UnknownReport {
    /// Create a new empty unknown report
    pub fn new() -> Self {
        Self {
            unknown_folders: Vec::new(),
            unknown_files: Vec::new(),
        }
    }

    /// Create a report with known unknown folders and files
    pub fn with_content(unknown_folders: Vec<String>, unknown_files: Vec<String>) -> Self {
        Self {
            unknown_folders,
            unknown_files,
        }
    }
}

impl Default for UnknownReport {
    fn default() -> Self {
        Self::new()
    }
}
