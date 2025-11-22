// Migration Plan: Documents all file mappings and conflict resolutions
// Requirement 4.1, 4.2: Create migration plan with all mappings and resolutions

use crate::file_mapper::{FileMapping, CanonicalFolder};
use crate::conflict_resolver::{ConflictResolution, ResolutionStrategy};
use std::collections::HashMap;

/// Status of a migration record
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrationStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
}

/// Record of a single file migration
#[derive(Debug, Clone)]
pub struct MigrationRecord {
    pub source_path: String,
    pub destination_path: String,
    pub destination_folder: CanonicalFolder,
    pub status: MigrationStatus,
    pub has_conflict: bool,
    pub conflict_resolution: Option<ConflictResolution>,
    pub merge_strategy: String,
    pub notes: String,
}

/// Complete migration plan
#[derive(Debug, Clone)]
pub struct MigrationPlan {
    pub records: Vec<MigrationRecord>,
    pub total_files: usize,
    pub files_with_conflicts: usize,
    pub files_to_merge: usize,
    pub files_to_delete: usize,
    pub canonical_folders_affected: Vec<CanonicalFolder>,
    pub extra_folders_to_delete: Vec<String>,
    pub summary: String,
}

impl MigrationPlan {
    /// Create a new migration plan
    pub fn new() -> Self {
        MigrationPlan {
            records: Vec::new(),
            total_files: 0,
            files_with_conflicts: 0,
            files_to_merge: 0,
            files_to_delete: 0,
            canonical_folders_affected: Vec::new(),
            extra_folders_to_delete: Vec::new(),
            summary: String::new(),
        }
    }

    /// Add a migration record
    pub fn add_record(&mut self, record: MigrationRecord) {
        if record.has_conflict {
            self.files_with_conflicts += 1;
        }

        if record.merge_strategy == "merge" {
            self.files_to_merge += 1;
        }

        if !self.canonical_folders_affected.contains(&record.destination_folder) {
            self.canonical_folders_affected.push(record.destination_folder.clone());
        }

        self.total_files += 1;
        self.records.push(record);
    }

    /// Add multiple records from file mappings
    pub fn add_from_mappings(&mut self, mappings: &[FileMapping]) {
        for mapping in mappings {
            let record = MigrationRecord {
                source_path: mapping.source_path.clone(),
                destination_path: mapping.destination_path.clone(),
                destination_folder: mapping.destination_folder.clone(),
                status: MigrationStatus::Pending,
                has_conflict: mapping.has_conflicts,
                conflict_resolution: None,
                merge_strategy: if mapping.has_conflicts {
                    "resolve".to_string()
                } else {
                    "move".to_string()
                },
                notes: format!(
                    "Topics: {:?}, Type: {:?}",
                    mapping.topics, mapping.content_type
                ),
            };

            self.add_record(record);
        }
    }

    /// Add conflict resolutions to plan
    pub fn add_conflict_resolutions(&mut self, resolutions: &[ConflictResolution]) {
        for resolution in resolutions {
            // Find records for both files
            for record in &mut self.records {
                if record.source_path == resolution.file1
                    || record.source_path == resolution.file2
                {
                    record.conflict_resolution = Some(resolution.clone());
                    record.merge_strategy = match resolution.strategy {
                        ResolutionStrategy::KeepPrimary => "keep_primary".to_string(),
                        ResolutionStrategy::MergeBoth => "merge_both".to_string(),
                        ResolutionStrategy::CombineUnique => "combine_unique".to_string(),
                        ResolutionStrategy::ManualReview => "manual_review".to_string(),
                    };
                    record.notes = resolution.rationale.clone();
                }
            }
        }
    }

    /// Add extra folders to delete
    pub fn add_extra_folders_to_delete(&mut self, folders: Vec<String>) {
        self.extra_folders_to_delete = folders;
        self.files_to_delete = self.extra_folders_to_delete.len();
    }

    /// Generate summary
    pub fn generate_summary(&mut self) {
        let summary = format!(
            "Migration Plan Summary:\n\
             - Total files to migrate: {}\n\
             - Files with conflicts: {}\n\
             - Files to merge: {}\n\
             - Extra folders to delete: {}\n\
             - Canonical folders affected: {}\n\
             - Status: Ready for execution",
            self.total_files,
            self.files_with_conflicts,
            self.files_to_merge,
            self.files_to_delete,
            self.canonical_folders_affected.len()
        );

        self.summary = summary;
    }

    /// Validate the migration plan
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        // Check that all records have valid destinations
        for record in &self.records {
            if record.destination_path.is_empty() {
                errors.push(format!(
                    "Record for {} has no destination path",
                    record.source_path
                ));
            }

            if record.source_path.is_empty() {
                errors.push("Record has no source path".to_string());
            }
        }

        // Check for duplicate source paths
        let mut seen_sources = HashMap::new();
        for record in &self.records {
            if let Some(prev) = seen_sources.insert(&record.source_path, record) {
                errors.push(format!(
                    "Duplicate source path: {} mapped to both {} and {}",
                    record.source_path, prev.destination_path, record.destination_path
                ));
            }
        }

        // Check that conflict resolutions are valid
        for record in &self.records {
            if record.has_conflict && record.conflict_resolution.is_none() {
                errors.push(format!(
                    "Record {} has conflict but no resolution",
                    record.source_path
                ));
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// Get records by status
    pub fn get_records_by_status(&self, status: MigrationStatus) -> Vec<&MigrationRecord> {
        self.records
            .iter()
            .filter(|r| r.status == status)
            .collect()
    }

    /// Get records with conflicts
    pub fn get_conflicted_records(&self) -> Vec<&MigrationRecord> {
        self.records.iter().filter(|r| r.has_conflict).collect()
    }

    /// Get records by destination folder
    pub fn get_records_by_destination(
        &self,
        folder: &CanonicalFolder,
    ) -> Vec<&MigrationRecord> {
        self.records
            .iter()
            .filter(|r| r.destination_folder == *folder)
            .collect()
    }

    /// Export plan as markdown
    pub fn export_as_markdown(&self) -> String {
        let mut output = String::from("# Migration Plan\n\n");

        output.push_str(&format!("## Summary\n\n{}\n\n", self.summary));

        output.push_str("## File Mappings\n\n");
        output.push_str("| Source | Destination | Status | Conflicts | Strategy |\n");
        output.push_str("|--------|-------------|--------|-----------|----------|\n");

        for record in &self.records {
            let status_str = match record.status {
                MigrationStatus::Pending => "Pending",
                MigrationStatus::InProgress => "In Progress",
                MigrationStatus::Completed => "Completed",
                MigrationStatus::Failed => "Failed",
            };

            let conflicts_str = if record.has_conflict { "Yes" } else { "No" };

            output.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                record.source_path,
                record.destination_path,
                status_str,
                conflicts_str,
                record.merge_strategy
            ));
        }

        output.push_str("\n## Folders to Delete\n\n");
        for folder in &self.extra_folders_to_delete {
            output.push_str(&format!("- {}\n", folder));
        }

        output.push_str("\n## Conflict Resolutions\n\n");
        for record in self.get_conflicted_records() {
            if let Some(resolution) = &record.conflict_resolution {
                output.push_str(&format!(
                    "### {} vs {}\n\n",
                    resolution.file1, resolution.file2
                ));
                output.push_str(&format!("**Strategy**: {:?}\n\n", resolution.strategy));
                output.push_str(&format!(
                    "**Authoritative**: {}\n\n",
                    resolution.authoritative_version
                ));
                output.push_str(&format!("**Rationale**: {}\n\n", resolution.rationale));
            }
        }

        output
    }
}

impl Default for MigrationPlan {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_mapper::ContentType;

    #[test]
    fn test_create_migration_plan() {
        let plan = MigrationPlan::new();
        assert_eq!(plan.total_files, 0);
        assert_eq!(plan.files_with_conflicts, 0);
    }

    #[test]
    fn test_add_migration_record() {
        let mut plan = MigrationPlan::new();

        let record = MigrationRecord {
            source_path: "file1.md".to_string(),
            destination_path: "best-practices/file1.md".to_string(),
            destination_folder: CanonicalFolder::BestPractices,
            status: MigrationStatus::Pending,
            has_conflict: false,
            conflict_resolution: None,
            merge_strategy: "move".to_string(),
            notes: "No conflicts".to_string(),
        };

        plan.add_record(record);
        assert_eq!(plan.total_files, 1);
        assert_eq!(plan.files_with_conflicts, 0);
    }

    #[test]
    fn test_add_conflicted_record() {
        let mut plan = MigrationPlan::new();

        let record = MigrationRecord {
            source_path: "file1.md".to_string(),
            destination_path: "best-practices/file1.md".to_string(),
            destination_folder: CanonicalFolder::BestPractices,
            status: MigrationStatus::Pending,
            has_conflict: true,
            conflict_resolution: None,
            merge_strategy: "resolve".to_string(),
            notes: "Has conflicts".to_string(),
        };

        plan.add_record(record);
        assert_eq!(plan.total_files, 1);
        assert_eq!(plan.files_with_conflicts, 1);
    }

    #[test]
    fn test_validate_plan() {
        let mut plan = MigrationPlan::new();

        let record = MigrationRecord {
            source_path: "file1.md".to_string(),
            destination_path: "best-practices/file1.md".to_string(),
            destination_folder: CanonicalFolder::BestPractices,
            status: MigrationStatus::Pending,
            has_conflict: false,
            conflict_resolution: None,
            merge_strategy: "move".to_string(),
            notes: "No conflicts".to_string(),
        };

        plan.add_record(record);
        let result = plan.validate();
        assert!(result.is_ok());
    }

    #[test]
    fn test_get_records_by_status() {
        let mut plan = MigrationPlan::new();

        let record1 = MigrationRecord {
            source_path: "file1.md".to_string(),
            destination_path: "best-practices/file1.md".to_string(),
            destination_folder: CanonicalFolder::BestPractices,
            status: MigrationStatus::Pending,
            has_conflict: false,
            conflict_resolution: None,
            merge_strategy: "move".to_string(),
            notes: "No conflicts".to_string(),
        };

        let mut record2 = record1.clone();
        record2.source_path = "file2.md".to_string();
        record2.status = MigrationStatus::Completed;

        plan.add_record(record1);
        plan.add_record(record2);

        let pending = plan.get_records_by_status(MigrationStatus::Pending);
        assert_eq!(pending.len(), 1);

        let completed = plan.get_records_by_status(MigrationStatus::Completed);
        assert_eq!(completed.len(), 1);
    }

    #[test]
    fn test_export_as_markdown() {
        let mut plan = MigrationPlan::new();

        let record = MigrationRecord {
            source_path: "file1.md".to_string(),
            destination_path: "best-practices/file1.md".to_string(),
            destination_folder: CanonicalFolder::BestPractices,
            status: MigrationStatus::Pending,
            has_conflict: false,
            conflict_resolution: None,
            merge_strategy: "move".to_string(),
            notes: "No conflicts".to_string(),
        };

        plan.add_record(record);
        plan.generate_summary();

        let markdown = plan.export_as_markdown();
        assert!(markdown.contains("# Migration Plan"));
        assert!(markdown.contains("file1.md"));
        assert!(markdown.contains("best-practices/file1.md"));
    }
}
