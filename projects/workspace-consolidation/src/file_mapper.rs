// File Mapper: Maps files from extra folders to canonical destinations
// Requirement 4.1: Map each file to canonical destination based on content type and topic

use std::collections::HashMap;

/// Content type classification for files
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContentType {
    ArchitectureGuide,
    BestPractice,
    CodingStandard,
    Checklist,
    Template,
    Workflow,
    SteeringRule,
    Other,
}

/// Topic classification for files
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Topic {
    Architecture,
    BestPractices,
    Standards,
    Guidelines,
    Templates,
    Checklists,
    Workflows,
    SecurityCompliance,
    Testing,
    Observability,
    Other,
}

/// Canonical folder destinations
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CanonicalFolder {
    BestPractices,
    Boilerplates,
    Checklists,
    KnowledgeBase,
    Operations,
    Projects,
    Shared,
    StyleGuides,
    Templates,
    SteeringDocs,
}

impl CanonicalFolder {
    pub fn path(&self) -> &'static str {
        match self {
            CanonicalFolder::BestPractices => "best-practices",
            CanonicalFolder::Boilerplates => "boilerplates",
            CanonicalFolder::Checklists => "checklists",
            CanonicalFolder::KnowledgeBase => "knowledge-base",
            CanonicalFolder::Operations => "operations",
            CanonicalFolder::Projects => "projects",
            CanonicalFolder::Shared => "shared",
            CanonicalFolder::StyleGuides => "style-guides",
            CanonicalFolder::Templates => "templates",
            CanonicalFolder::SteeringDocs => ".kiro/steering",
        }
    }
}

/// File metadata for mapping
#[derive(Debug, Clone)]
pub struct FileMetadata {
    pub path: String,
    pub topics: Vec<Topic>,
    pub content_type: ContentType,
    pub is_duplicate: bool,
    pub conflicts: Vec<String>,
}

/// Mapping result for a single file
#[derive(Debug, Clone)]
pub struct FileMapping {
    pub source_path: String,
    pub destination_folder: CanonicalFolder,
    pub destination_path: String,
    pub content_type: ContentType,
    pub topics: Vec<Topic>,
    pub has_conflicts: bool,
    pub conflict_files: Vec<String>,
}

/// Result of file mapping operation
#[derive(Debug, Clone)]
pub struct FileMappingResult {
    pub mappings: Vec<FileMapping>,
    pub unmapped_files: Vec<String>,
    pub mapping_errors: Vec<String>,
}

/// File Mapper: Maps files from extra folders to canonical destinations
pub struct FileMapper;

impl FileMapper {
    /// Map a file to its canonical destination
    pub fn map_file(
        source_path: &str,
        metadata: &FileMetadata,
    ) -> Result<FileMapping, String> {
        let destination_folder = Self::determine_destination(&metadata.topics, &metadata.content_type)?;
        let destination_path = Self::construct_destination_path(
            source_path,
            &destination_folder,
            &metadata.content_type,
        );

        Ok(FileMapping {
            source_path: source_path.to_string(),
            destination_folder,
            destination_path,
            content_type: metadata.content_type,
            topics: metadata.topics.clone(),
            has_conflicts: !metadata.conflicts.is_empty(),
            conflict_files: metadata.conflicts.clone(),
        })
    }

    /// Map multiple files
    pub fn map_files(
        files: &[(String, FileMetadata)],
    ) -> FileMappingResult {
        let mut mappings = Vec::new();
        let mut unmapped_files = Vec::new();
        let mut mapping_errors = Vec::new();

        for (source_path, metadata) in files {
            match Self::map_file(source_path, metadata) {
                Ok(mapping) => mappings.push(mapping),
                Err(e) => {
                    unmapped_files.push(source_path.clone());
                    mapping_errors.push(format!("{}: {}", source_path, e));
                }
            }
        }

        FileMappingResult {
            mappings,
            unmapped_files,
            mapping_errors,
        }
    }

    /// Determine canonical destination based on topics and content type
    fn determine_destination(
        topics: &[Topic],
        content_type: &ContentType,
    ) -> Result<CanonicalFolder, String> {
        // Map content type to primary destination
        let primary_destination = match content_type {
            ContentType::ArchitectureGuide => {
                if topics.contains(&Topic::Architecture) {
                    CanonicalFolder::KnowledgeBase
                } else {
                    CanonicalFolder::BestPractices
                }
            }
            ContentType::BestPractice => CanonicalFolder::BestPractices,
            ContentType::CodingStandard => CanonicalFolder::StyleGuides,
            ContentType::Checklist => CanonicalFolder::Checklists,
            ContentType::Template => CanonicalFolder::Templates,
            ContentType::Workflow => CanonicalFolder::KnowledgeBase,
            ContentType::SteeringRule => CanonicalFolder::SteeringDocs,
            ContentType::Other => {
                // Try to infer from topics
                if topics.contains(&Topic::Architecture) {
                    CanonicalFolder::KnowledgeBase
                } else if topics.contains(&Topic::BestPractices) {
                    CanonicalFolder::BestPractices
                } else if topics.contains(&Topic::Checklists) {
                    CanonicalFolder::Checklists
                } else if topics.contains(&Topic::Templates) {
                    CanonicalFolder::Templates
                } else {
                    CanonicalFolder::KnowledgeBase
                }
            }
        };

        Ok(primary_destination)
    }

    /// Construct destination path from source path and destination folder
    fn construct_destination_path(
        source_path: &str,
        destination_folder: &CanonicalFolder,
        content_type: &ContentType,
    ) -> String {
        // Extract filename from source path
        let filename = source_path
            .split('/')
            .last()
            .unwrap_or("document.md");

        // Construct destination path
        let base_path = destination_folder.path();

        // Add subdirectory based on content type
        let subdir = match content_type {
            ContentType::ArchitectureGuide => "architecture",
            ContentType::BestPractice => "best-practices",
            ContentType::CodingStandard => "standards",
            ContentType::Checklist => "checklists",
            ContentType::Template => "templates",
            ContentType::Workflow => "workflows",
            ContentType::SteeringRule => "steering",
            ContentType::Other => "other",
        };

        format!("{}/{}/{}", base_path, subdir, filename)
    }

    /// Validate that all files are mapped to exactly one destination
    pub fn validate_mappings(mappings: &[FileMapping]) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        // Check for duplicate source paths
        let mut seen_sources = HashMap::new();
        for mapping in mappings {
            if let Some(prev) = seen_sources.insert(&mapping.source_path, mapping) {
                errors.push(format!(
                    "File {} mapped to multiple destinations: {} and {}",
                    mapping.source_path,
                    prev.destination_path,
                    mapping.destination_path
                ));
            }
        }

        // Check for duplicate destination paths (unless they're intentional merges)
        let mut seen_destinations = std::collections::HashMap::new();
        for mapping in mappings {
            if let Some(_prev) = seen_destinations.insert(&mapping.destination_path, mapping) {
                // This is expected for merges, so we don't error here
                // but we could log it for review
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// Check if a file is in an extra folder
    pub fn is_in_extra_folder(path: &str) -> bool {
        let extra_folders = vec![
            "architecture-patterns/",
            "filesystem-structure/",
            "logging-and-observability/",
            "testing/",
            ".kiro/hooks/",
        ];

        extra_folders.iter().any(|folder| path.starts_with(folder))
    }

    /// Get all extra folders
    pub fn get_extra_folders() -> Vec<&'static str> {
        vec![
            "architecture-patterns",
            "filesystem-structure",
            "logging-and-observability",
            "testing",
            ".kiro/hooks",
        ]
    }

    /// Get canonical folders
    pub fn get_canonical_folders() -> Vec<&'static str> {
        vec![
            "best-practices",
            "boilerplates",
            "checklists",
            "knowledge-base",
            "operations",
            "projects",
            "shared",
            "style-guides",
            "templates",
            ".kiro/steering",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_architecture_guide() {
        let metadata = FileMetadata {
            path: "architecture-patterns/rust/trait-based-polymorphism.md".to_string(),
            topics: vec![Topic::Architecture],
            content_type: ContentType::ArchitectureGuide,
            is_duplicate: false,
            conflicts: vec![],
        };

        let result = FileMapper::map_file(
            "architecture-patterns/rust/trait-based-polymorphism.md",
            &metadata,
        );

        assert!(result.is_ok());
        let mapping = result.unwrap();
        assert_eq!(mapping.destination_folder, CanonicalFolder::KnowledgeBase);
        assert!(!mapping.has_conflicts);
    }

    #[test]
    fn test_map_best_practice() {
        let metadata = FileMetadata {
            path: "best-practices/testing/unit-testing.md".to_string(),
            topics: vec![Topic::BestPractices],
            content_type: ContentType::BestPractice,
            is_duplicate: false,
            conflicts: vec![],
        };

        let result = FileMapper::map_file("best-practices/testing/unit-testing.md", &metadata);

        assert!(result.is_ok());
        let mapping = result.unwrap();
        assert_eq!(mapping.destination_folder, CanonicalFolder::BestPractices);
    }

    #[test]
    fn test_map_checklist() {
        let metadata = FileMetadata {
            path: "checklists/code-review.md".to_string(),
            topics: vec![Topic::Checklists],
            content_type: ContentType::Checklist,
            is_duplicate: false,
            conflicts: vec![],
        };

        let result = FileMapper::map_file("checklists/code-review.md", &metadata);

        assert!(result.is_ok());
        let mapping = result.unwrap();
        assert_eq!(mapping.destination_folder, CanonicalFolder::Checklists);
    }

    #[test]
    fn test_is_in_extra_folder() {
        assert!(FileMapper::is_in_extra_folder(
            "architecture-patterns/rust/trait.md"
        ));
        assert!(FileMapper::is_in_extra_folder(
            "logging-and-observability/metrics.md"
        ));
        assert!(!FileMapper::is_in_extra_folder(
            "best-practices/testing/unit.md"
        ));
    }

    #[test]
    fn test_validate_mappings_no_duplicates() {
        let mappings = vec![
            FileMapping {
                source_path: "file1.md".to_string(),
                destination_folder: CanonicalFolder::BestPractices,
                destination_path: "best-practices/file1.md".to_string(),
                content_type: ContentType::BestPractice,
                topics: vec![Topic::BestPractices],
                has_conflicts: false,
                conflict_files: vec![],
            },
            FileMapping {
                source_path: "file2.md".to_string(),
                destination_folder: CanonicalFolder::Checklists,
                destination_path: "checklists/file2.md".to_string(),
                content_type: ContentType::Checklist,
                topics: vec![Topic::Checklists],
                has_conflicts: false,
                conflict_files: vec![],
            },
        ];

        let result = FileMapper::validate_mappings(&mappings);
        assert!(result.is_ok());
    }
}
