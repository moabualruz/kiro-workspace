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
    pub fn from_classified(classified: crate::commands::dataset_builder::classifier::ClassifiedFile, _split_mode: bool) -> Self {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_id_consistency() {
        let path = "boilerplates/rust-axum/src/main.rs";
        let id1 = DatasetEntry::generate_id(path);
        let id2 = DatasetEntry::generate_id(path);
        
        assert_eq!(id1, id2, "SHA1 hash should be consistent for the same path");
        assert_eq!(id1.len(), 40, "SHA1 hash should be 40 characters long");
    }

    #[test]
    fn test_generate_id_uniqueness() {
        let path1 = "boilerplates/rust-axum/src/main.rs";
        let path2 = "boilerplates/rust-actix/src/main.rs";
        let id1 = DatasetEntry::generate_id(path1);
        let id2 = DatasetEntry::generate_id(path2);
        
        assert_ne!(id1, id2, "Different paths should produce different hashes");
    }

    #[test]
    fn test_current_timestamp_format() {
        let timestamp = DatasetEntry::current_timestamp();
        
        // Should be in ISO8601 format with 'T' separator and 'Z' suffix
        assert!(timestamp.contains('T'), "Timestamp should contain 'T' separator");
        assert!(timestamp.ends_with('Z'), "Timestamp should end with 'Z'");
        
        // Should be parseable as RFC3339
        assert!(chrono::DateTime::parse_from_rfc3339(&timestamp).is_ok(),
                "Timestamp should be valid RFC3339/ISO8601 format");
    }

    #[test]
    fn test_metadata_from_path() {
        let path = "boilerplates/rust-axum/src/main.rs";
        let metadata = EntryMetadata::from_path(path, FileType::Boilerplate, None);
        
        assert_eq!(metadata.language, "rs");
        assert_eq!(metadata.folder, "src");
        assert_eq!(metadata.full_path, path);
        assert_eq!(metadata.category, FileType::Boilerplate);
    }

    #[test]
    fn test_metadata_from_path_no_extension() {
        let path = "templates/README";
        let metadata = EntryMetadata::from_path(path, FileType::Template, None);
        
        assert_eq!(metadata.language, "");
        assert_eq!(metadata.folder, "templates");
    }

    #[test]
    fn test_dataset_entry_creation() {
        let path = "boilerplates/rust-axum/src/main.rs";
        let instruction = "Generate files following the boilerplate conventions shown in: boilerplates/rust-axum/src/main.rs";
        let response = "// File content";
        
        let entry = DatasetEntry::new(
            path,
            FileType::Boilerplate,
            instruction.to_string(),
            response.to_string(),
            None,
        );
        
        assert_eq!(entry.path, path);
        assert_eq!(entry.file_type, FileType::Boilerplate);
        assert_eq!(entry.instruction, instruction);
        assert_eq!(entry.response, response);
        assert_eq!(entry.metadata.language, "rs");
        assert_eq!(entry.metadata.category, FileType::Boilerplate);
        assert!(!entry.id.is_empty());
        assert!(!entry.timestamp.is_empty());
        assert!(entry.metadata.dataset_category.is_none());
    }

    #[test]
    fn test_unknown_report_creation() {
        let report = UnknownReport::new();
        assert!(report.unknown_folders.is_empty());
        assert!(report.unknown_files.is_empty());
        
        let folders = vec!["drafts".to_string(), "temp".to_string()];
        let files = vec!["random/file.txt".to_string()];
        let report = UnknownReport::with_content(folders.clone(), files.clone());
        
        assert_eq!(report.unknown_folders, folders);
        assert_eq!(report.unknown_files, files);
    }

    #[test]
    fn test_file_type_serialization() {
        let file_type = FileType::Boilerplate;
        let json = serde_json::to_string(&file_type).unwrap();
        assert_eq!(json, "\"boilerplate\"");
        
        let file_type = FileType::FrameworkTemplate;
        let json = serde_json::to_string(&file_type).unwrap();
        assert_eq!(json, "\"framework_template\"");
    }

    #[test]
    fn test_dataset_entry_serialization_without_category() {
        let path = "boilerplates/rust-axum/src/main.rs";
        let instruction = "Generate files following the boilerplate conventions";
        let response = "// File content";
        
        let entry = DatasetEntry::new(
            path,
            FileType::Boilerplate,
            instruction.to_string(),
            response.to_string(),
            None,
        );
        
        let json = serde_json::to_string(&entry).unwrap();
        
        // Verify that dataset_category field is NOT present in JSON when None
        assert!(!json.contains("dataset_category"), 
                "JSON should not contain dataset_category field when it is None");
        
        // Verify other fields are present
        assert!(json.contains("\"id\""));
        assert!(json.contains("\"timestamp\""));
        assert!(json.contains("\"path\""));
        assert!(json.contains("\"type\""));
        assert!(json.contains("\"instruction\""));
        assert!(json.contains("\"response\""));
        assert!(json.contains("\"metadata\""));
    }

    #[test]
    fn test_dataset_entry_serialization_with_category() {
        let path = "boilerplates/rust-axum/src/main.rs";
        let instruction = "Generate files following the boilerplate conventions";
        let response = "// File content";
        let category = "shared";
        
        let entry = DatasetEntry::new(
            path,
            FileType::Boilerplate,
            instruction.to_string(),
            response.to_string(),
            Some(category.to_string()),
        );
        
        let json = serde_json::to_string(&entry).unwrap();
        
        // Verify that dataset_category field IS present in JSON when Some
        assert!(json.contains("\"dataset_category\""), 
                "JSON should contain dataset_category field when it is Some");
        assert!(json.contains(&format!("\"dataset_category\":\"{}\"", category)),
                "JSON should contain the correct category value");
        
        // Verify other fields are present
        assert!(json.contains("\"id\""));
        assert!(json.contains("\"timestamp\""));
        assert!(json.contains("\"path\""));
        assert!(json.contains("\"type\""));
        assert!(json.contains("\"instruction\""));
        assert!(json.contains("\"response\""));
        assert!(json.contains("\"metadata\""));
    }

    #[test]
    fn test_dataset_entry_with_different_categories() {
        let path = "examples/sample.rs";
        
        // Test with "shared" category
        let entry_shared = DatasetEntry::new(
            path,
            FileType::Boilerplate,
            "instruction".to_string(),
            "response".to_string(),
            Some("shared".to_string()),
        );
        assert_eq!(entry_shared.metadata.dataset_category, Some("shared".to_string()));
        
        // Test with "planner" category
        let entry_planner = DatasetEntry::new(
            path,
            FileType::DesignAnalysis,
            "instruction".to_string(),
            "response".to_string(),
            Some("planner".to_string()),
        );
        assert_eq!(entry_planner.metadata.dataset_category, Some("planner".to_string()));
        
        // Test with "coder" category
        let entry_coder = DatasetEntry::new(
            path,
            FileType::Example,
            "instruction".to_string(),
            "response".to_string(),
            Some("coder".to_string()),
        );
        assert_eq!(entry_coder.metadata.dataset_category, Some("coder".to_string()));
        
        // Test without category
        let entry_none = DatasetEntry::new(
            path,
            FileType::Unknown,
            "instruction".to_string(),
            "response".to_string(),
            None,
        );
        assert_eq!(entry_none.metadata.dataset_category, None);
    }
}
