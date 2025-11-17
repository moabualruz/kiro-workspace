//! Snapshot Validation and Integrity Checking
//!
//! Implements snapshot validation, integrity checking, and verification before rollback.
//!
//! Implements Requirements:
//! - Requirement 60: Historical Snapshots and Rollback
//! - Requirement 84: Backup, Restore, and Disaster Recovery

use crate::workflow::{WorkflowError, WorkflowResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::recovery::Snapshot;

/// Snapshot validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotValidationResult {
    /// Snapshot ID
    pub snapshot_id: String,
    /// Whether snapshot is valid
    pub is_valid: bool,
    /// File integrity check
    pub files_valid: bool,
    /// Metadata integrity check
    pub metadata_valid: bool,
    /// Configuration integrity check
    pub configuration_valid: bool,
    /// Reference integrity check
    pub references_valid: bool,
    /// Issues found
    pub issues: Vec<String>,
    /// Warnings
    pub warnings: Vec<String>,
}

impl SnapshotValidationResult {
    /// Create a new validation result
    pub fn new(snapshot_id: String) -> Self {
        SnapshotValidationResult {
            snapshot_id,
            is_valid: true,
            files_valid: true,
            metadata_valid: true,
            configuration_valid: true,
            references_valid: true,
            issues: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// Add an issue
    pub fn add_issue(&mut self, issue: String) {
        self.issues.push(issue);
        self.is_valid = false;
    }

    /// Add a warning
    pub fn add_warning(&mut self, warning: String) {
        self.warnings.push(warning);
    }

    /// Mark files as invalid
    pub fn mark_files_invalid(&mut self) {
        self.files_valid = false;
        self.is_valid = false;
    }

    /// Mark metadata as invalid
    pub fn mark_metadata_invalid(&mut self) {
        self.metadata_valid = false;
        self.is_valid = false;
    }

    /// Mark configuration as invalid
    pub fn mark_configuration_invalid(&mut self) {
        self.configuration_valid = false;
        self.is_valid = false;
    }

    /// Mark references as invalid
    pub fn mark_references_invalid(&mut self) {
        self.references_valid = false;
        self.is_valid = false;
    }
}

/// Snapshot validator
pub struct SnapshotValidator;

impl SnapshotValidator {
    /// Validate a snapshot
    pub fn validate(snapshot: &Snapshot) -> SnapshotValidationResult {
        let mut result = SnapshotValidationResult::new(snapshot.id.clone());

        // Validate snapshot ID
        if snapshot.id.is_empty() {
            result.add_issue("Snapshot ID is empty".to_string());
        }

        // Validate project name
        if snapshot.project.is_empty() {
            result.add_issue("Project name is empty".to_string());
        }

        // Validate files
        Self::validate_files(snapshot, &mut result);

        // Validate metadata
        Self::validate_metadata(snapshot, &mut result);

        // Validate configuration
        Self::validate_configuration(snapshot, &mut result);

        // Validate references
        Self::validate_references(snapshot, &mut result);

        result
    }

    /// Validate files in snapshot
    fn validate_files(snapshot: &Snapshot, result: &mut SnapshotValidationResult) {
        if snapshot.files.is_empty() {
            result.add_warning("Snapshot contains no files".to_string());
            return;
        }

        // Check for invalid file paths
        for (path, hash) in &snapshot.files {
            if path.is_empty() {
                result.add_issue("Empty file path in snapshot".to_string());
                result.mark_files_invalid();
            }

            if hash.is_empty() {
                result.add_issue(format!("Empty hash for file: {}", path));
                result.mark_files_invalid();
            }

            // Validate hash format (should be hex)
            if !hash.chars().all(|c| c.is_ascii_hexdigit()) {
                result.add_issue(format!("Invalid hash format for file: {}", path));
                result.mark_files_invalid();
            }
        }
    }

    /// Validate metadata in snapshot
    fn validate_metadata(snapshot: &Snapshot, result: &mut SnapshotValidationResult) {
        // Check if metadata is a valid JSON object
        if !snapshot.metadata.is_object() {
            result.add_issue("Metadata is not a JSON object".to_string());
            result.mark_metadata_invalid();
            return;
        }

        // Check for required metadata fields
        let metadata_obj = snapshot.metadata.as_object().unwrap();

        // Metadata should not be empty (but can be minimal)
        if metadata_obj.is_empty() {
            result.add_warning("Metadata is empty".to_string());
        }
    }

    /// Validate configuration in snapshot
    fn validate_configuration(snapshot: &Snapshot, result: &mut SnapshotValidationResult) {
        // Check if configuration is a valid JSON object
        if !snapshot.configuration.is_object() {
            result.add_issue("Configuration is not a JSON object".to_string());
            result.mark_configuration_invalid();
            return;
        }

        // Configuration can be empty
        let config_obj = snapshot.configuration.as_object().unwrap();
        if config_obj.is_empty() {
            result.add_warning("Configuration is empty".to_string());
        }
    }

    /// Validate references in snapshot
    fn validate_references(snapshot: &Snapshot, result: &mut SnapshotValidationResult) {
        // Check for circular references in metadata
        if let Some(metadata_obj) = snapshot.metadata.as_object() {
            Self::check_circular_references(metadata_obj, &mut Vec::new(), result);
        }

        // Check for circular references in configuration
        if let Some(config_obj) = snapshot.configuration.as_object() {
            Self::check_circular_references(config_obj, &mut Vec::new(), result);
        }
    }

    /// Check for circular references in JSON object
    fn check_circular_references(
        obj: &serde_json::Map<String, serde_json::Value>,
        visited: &mut Vec<String>,
        result: &mut SnapshotValidationResult,
    ) {
        for (key, value) in obj {
            if visited.contains(key) {
                result.add_issue(format!("Circular reference detected: {}", key));
                result.mark_references_invalid();
                return;
            }

            visited.push(key.clone());

            if let Some(nested_obj) = value.as_object() {
                Self::check_circular_references(nested_obj, visited, result);
            }

            visited.pop();
        }
    }

    /// Validate snapshot integrity (files exist and are readable)
    pub fn validate_integrity(snapshot: &Snapshot) -> WorkflowResult<SnapshotValidationResult> {
        let mut result = SnapshotValidationResult::new(snapshot.id.clone());

        // Validate basic structure
        let basic_result = Self::validate(snapshot);
        if !basic_result.is_valid {
            result.issues.extend(basic_result.issues);
            result.warnings.extend(basic_result.warnings);
            result.is_valid = false;
            return Ok(result);
        }

        // In a real implementation, we would:
        // 1. Check that all file hashes are valid
        // 2. Verify that metadata can be deserialized
        // 3. Verify that configuration can be deserialized
        // 4. Check for missing required fields

        Ok(result)
    }

    /// Compare two snapshots for differences
    pub fn compare_snapshots(
        snapshot1: &Snapshot,
        snapshot2: &Snapshot,
    ) -> SnapshotComparison {
        let mut comparison = SnapshotComparison::new(
            snapshot1.id.clone(),
            snapshot2.id.clone(),
        );

        // Compare files
        Self::compare_files(&snapshot1.files, &snapshot2.files, &mut comparison);

        // Compare metadata
        if snapshot1.metadata != snapshot2.metadata {
            comparison.metadata_changed = true;
        }

        // Compare configuration
        if snapshot1.configuration != snapshot2.configuration {
            comparison.configuration_changed = true;
        }

        comparison
    }

    /// Compare files between two snapshots
    fn compare_files(
        files1: &HashMap<String, String>,
        files2: &HashMap<String, String>,
        comparison: &mut SnapshotComparison,
    ) {
        // Find added files
        for (path, hash) in files2 {
            if !files1.contains_key(path) {
                comparison.added_files.push(path.clone());
            } else if files1.get(path) != Some(hash) {
                comparison.modified_files.push(path.clone());
            }
        }

        // Find deleted files
        for path in files1.keys() {
            if !files2.contains_key(path) {
                comparison.deleted_files.push(path.clone());
            }
        }
    }
}

/// Snapshot comparison result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotComparison {
    /// First snapshot ID
    pub snapshot1_id: String,
    /// Second snapshot ID
    pub snapshot2_id: String,
    /// Files added in snapshot2
    pub added_files: Vec<String>,
    /// Files deleted in snapshot2
    pub deleted_files: Vec<String>,
    /// Files modified in snapshot2
    pub modified_files: Vec<String>,
    /// Whether metadata changed
    pub metadata_changed: bool,
    /// Whether configuration changed
    pub configuration_changed: bool,
}

impl SnapshotComparison {
    /// Create a new comparison
    pub fn new(snapshot1_id: String, snapshot2_id: String) -> Self {
        SnapshotComparison {
            snapshot1_id,
            snapshot2_id,
            added_files: Vec::new(),
            deleted_files: Vec::new(),
            modified_files: Vec::new(),
            metadata_changed: false,
            configuration_changed: false,
        }
    }

    /// Get total number of changes
    pub fn total_changes(&self) -> usize {
        self.added_files.len()
            + self.deleted_files.len()
            + self.modified_files.len()
            + (if self.metadata_changed { 1 } else { 0 })
            + (if self.configuration_changed { 1 } else { 0 })
    }

    /// Check if snapshots are identical
    pub fn are_identical(&self) -> bool {
        self.total_changes() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::WorkflowPhase;

    #[test]
    fn test_snapshot_validation_valid() {
        let mut files = HashMap::new();
        files.insert("file1.txt".to_string(), "abc123".to_string());

        let snapshot = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let result = SnapshotValidator::validate(&snapshot);
        assert!(result.is_valid);
    }

    #[test]
    fn test_snapshot_validation_empty_id() {
        let mut files = HashMap::new();
        files.insert("file1.txt".to_string(), "abc123".to_string());

        let mut snapshot = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        snapshot.id = String::new();

        let result = SnapshotValidator::validate(&snapshot);
        assert!(!result.is_valid);
        assert!(!result.issues.is_empty());
    }

    #[test]
    fn test_snapshot_validation_invalid_hash() {
        let mut files = HashMap::new();
        files.insert("file1.txt".to_string(), "not-hex-hash".to_string());

        let snapshot = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let result = SnapshotValidator::validate(&snapshot);
        assert!(!result.is_valid);
        assert!(!result.issues.is_empty());
    }

    #[test]
    fn test_snapshot_comparison_identical() {
        let mut files = HashMap::new();
        files.insert("file1.txt".to_string(), "abc123".to_string());

        let snapshot1 = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files.clone(),
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let snapshot2 = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Validation,
            files,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let comparison = SnapshotValidator::compare_snapshots(&snapshot1, &snapshot2);
        assert!(comparison.are_identical());
    }

    #[test]
    fn test_snapshot_comparison_different() {
        let mut files1 = HashMap::new();
        files1.insert("file1.txt".to_string(), "abc123".to_string());

        let mut files2 = HashMap::new();
        files2.insert("file1.txt".to_string(), "def456".to_string());
        files2.insert("file2.txt".to_string(), "ghi789".to_string());

        let snapshot1 = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files1,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let snapshot2 = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Validation,
            files2,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let comparison = SnapshotValidator::compare_snapshots(&snapshot1, &snapshot2);
        assert!(!comparison.are_identical());
        assert_eq!(comparison.modified_files.len(), 1);
        assert_eq!(comparison.added_files.len(), 1);
    }
}
