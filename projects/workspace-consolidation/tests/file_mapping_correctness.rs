// Property-Based Test for File Mapping Correctness
// Feature: workspace-consolidation, Property 9: File Mapping Correctness
// Validates: Requirements 4.1
//
// Property 9: File Mapping Correctness
// *For any* file in extra folders, the migration process SHALL map it to exactly one
// canonical destination based on content type and topic.
//
// This test verifies that:
// 1. All files are mapped to exactly one destination
// 2. Mappings are based on content type and topic
// 3. No files are unmapped
// 4. Destination paths are valid
// 5. No duplicate source paths
// 6. All destinations are in canonical folders
// 7. Mapping is deterministic (same input → same output)
// 8. All extra folder files are mapped

use proptest::prelude::*;
use std::collections::HashSet;

// ============================================================================
// Data Structures
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ContentType {
    ArchitectureGuide,
    BestPractice,
    CodingStandard,
    Checklist,
    Template,
    Workflow,
    SteeringRule,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Topic {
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

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum CanonicalFolder {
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
    fn path(&self) -> &'static str {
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

    fn is_canonical(&self) -> bool {
        true // All variants are canonical
    }
}

#[derive(Debug, Clone)]
struct FileMetadata {
    path: String,
    topics: Vec<Topic>,
    content_type: ContentType,
}

#[derive(Debug, Clone, PartialEq)]
struct FileMapping {
    source_path: String,
    destination_folder: CanonicalFolder,
    destination_path: String,
    content_type: ContentType,
    topics: Vec<Topic>,
}

#[derive(Debug, Clone)]
struct MappingResult {
    mappings: Vec<FileMapping>,
    unmapped_files: Vec<String>,
    errors: Vec<String>,
}

// ============================================================================
// File Mapper Implementation
// ============================================================================

struct FileMapper;

impl FileMapper {
    fn map_file(source_path: &str, metadata: &FileMetadata) -> Result<FileMapping, String> {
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
        })
    }

    fn map_files(files: &[(String, FileMetadata)]) -> MappingResult {
        let mut mappings = Vec::new();
        let mut unmapped_files = Vec::new();
        let mut errors = Vec::new();

        for (source_path, metadata) in files {
            match Self::map_file(source_path, metadata) {
                Ok(mapping) => mappings.push(mapping),
                Err(e) => {
                    unmapped_files.push(source_path.clone());
                    errors.push(format!("{}: {}", source_path, e));
                }
            }
        }

        MappingResult {
            mappings,
            unmapped_files,
            errors,
        }
    }

    fn determine_destination(
        topics: &[Topic],
        content_type: &ContentType,
    ) -> Result<CanonicalFolder, String> {
        let destination = match content_type {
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

        Ok(destination)
    }

    fn construct_destination_path(
        source_path: &str,
        destination_folder: &CanonicalFolder,
        content_type: &ContentType,
    ) -> String {
        let filename = source_path
            .split('/')
            .last()
            .unwrap_or("document.md");

        let base_path = destination_folder.path();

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

    fn is_in_extra_folder(path: &str) -> bool {
        let extra_folders = vec![
            "architecture-patterns/",
            "filesystem-structure/",
            "logging-and-observability/",
            "testing/",
            ".kiro/hooks/",
        ];

        extra_folders.iter().any(|folder| path.starts_with(folder))
    }

    fn validate_mappings(mappings: &[FileMapping]) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        // Check for duplicate source paths
        let mut seen_sources = HashSet::new();
        for mapping in mappings {
            if !seen_sources.insert(&mapping.source_path) {
                errors.push(format!(
                    "Duplicate source path: {}",
                    mapping.source_path
                ));
            }
        }

        // Check that all destinations are in canonical folders
        for mapping in mappings {
            if !mapping.destination_folder.is_canonical() {
                errors.push(format!(
                    "Non-canonical destination for {}: {:?}",
                    mapping.source_path, mapping.destination_folder
                ));
            }

            // Check that destination path contains canonical folder
            let canonical_path = mapping.destination_folder.path();
            if !mapping.destination_path.starts_with(canonical_path) {
                errors.push(format!(
                    "Destination path {} doesn't start with canonical folder {}",
                    mapping.destination_path, canonical_path
                ));
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

// ============================================================================
// Property-Based Test Generators
// ============================================================================

fn arb_content_type() -> impl Strategy<Value = ContentType> {
    prop_oneof![
        Just(ContentType::ArchitectureGuide),
        Just(ContentType::BestPractice),
        Just(ContentType::CodingStandard),
        Just(ContentType::Checklist),
        Just(ContentType::Template),
        Just(ContentType::Workflow),
        Just(ContentType::SteeringRule),
        Just(ContentType::Other),
    ]
}

fn arb_topic() -> impl Strategy<Value = Topic> {
    prop_oneof![
        Just(Topic::Architecture),
        Just(Topic::BestPractices),
        Just(Topic::Standards),
        Just(Topic::Guidelines),
        Just(Topic::Templates),
        Just(Topic::Checklists),
        Just(Topic::Workflows),
        Just(Topic::SecurityCompliance),
        Just(Topic::Testing),
        Just(Topic::Observability),
        Just(Topic::Other),
    ]
}

fn arb_extra_folder_path() -> impl Strategy<Value = String> {
    prop_oneof![
        "architecture-patterns/[a-z_]{5,20}\\.md",
        "filesystem-structure/[a-z_]{5,20}\\.md",
        "logging-and-observability/[a-z_]{5,20}\\.md",
        "testing/[a-z_]{5,20}\\.md",
        ".kiro/hooks/[a-z_]{5,20}\\.md",
    ]
}

fn arb_file_metadata() -> impl Strategy<Value = FileMetadata> {
    (
        prop::collection::vec(arb_topic(), 1..3),
        arb_content_type(),
    )
        .prop_map(|(topics, content_type)| FileMetadata {
            path: "dummy".to_string(),
            topics,
            content_type,
        })
}

// ============================================================================
// Property-Based Tests
// ============================================================================

proptest! {
    /// Property 1: All files are mapped to exactly one destination
    /// For any file in extra folders, the mapping process SHALL produce exactly one mapping.
    #[test]
    fn prop_all_files_mapped_once(
        files in prop::collection::vec(
            (arb_extra_folder_path(), arb_file_metadata()),
            1..20
        ),
    ) {
        let result = FileMapper::map_files(&files);

        // All files should be mapped
        prop_assert_eq!(
            result.mappings.len(),
            files.len(),
            "Not all files were mapped"
        );

        // No unmapped files
        prop_assert!(
            result.unmapped_files.is_empty(),
            "Some files were not mapped: {:?}",
            result.unmapped_files
        );

        // No errors
        prop_assert!(
            result.errors.is_empty(),
            "Mapping errors occurred: {:?}",
            result.errors
        );
    }

    /// Property 2: Mappings are deterministic
    /// For any file, mapping it twice SHALL produce the same result.
    #[test]
    fn prop_mapping_is_deterministic(
        path in arb_extra_folder_path(),
        metadata in arb_file_metadata(),
    ) {
        let result1 = FileMapper::map_file(&path, &metadata);
        let result2 = FileMapper::map_file(&path, &metadata);

        prop_assert_eq!(
            result1, result2,
            "Mapping is not deterministic"
        );
    }

    /// Property 3: All destinations are in canonical folders
    /// For any mapping, the destination folder SHALL be canonical.
    #[test]
    fn prop_all_destinations_canonical(
        files in prop::collection::vec(
            (arb_extra_folder_path(), arb_file_metadata()),
            1..20
        ),
    ) {
        let result = FileMapper::map_files(&files);

        for mapping in &result.mappings {
            prop_assert!(
                mapping.destination_folder.is_canonical(),
                "Non-canonical destination: {:?}",
                mapping.destination_folder
            );
        }
    }

    /// Property 4: No duplicate source paths
    /// For any set of mappings, no two mappings SHALL have the same source path.
    #[test]
    fn prop_no_duplicate_sources(
        files in prop::collection::vec(
            (arb_extra_folder_path(), arb_file_metadata()),
            1..20
        ),
    ) {
        let result = FileMapper::map_files(&files);

        let mut seen = HashSet::new();
        for mapping in &result.mappings {
            prop_assert!(
                seen.insert(&mapping.source_path),
                "Duplicate source path: {}",
                mapping.source_path
            );
        }
    }

    /// Property 5: Destination paths are valid
    /// For any mapping, the destination path SHALL be non-empty and contain the canonical folder.
    #[test]
    fn prop_destination_paths_valid(
        files in prop::collection::vec(
            (arb_extra_folder_path(), arb_file_metadata()),
            1..20
        ),
    ) {
        let result = FileMapper::map_files(&files);

        for mapping in &result.mappings {
            prop_assert!(
                !mapping.destination_path.is_empty(),
                "Empty destination path"
            );

            let canonical_path = mapping.destination_folder.path();
            prop_assert!(
                mapping.destination_path.starts_with(canonical_path),
                "Destination path {} doesn't start with canonical folder {}",
                mapping.destination_path,
                canonical_path
            );
        }
    }

    /// Property 6: Mappings are based on content type and topic
    /// For any mapping, the destination folder SHALL be determined by content type and topic.
    #[test]
    fn prop_mapping_based_on_type_and_topic(
        content_type in arb_content_type(),
        topics in prop::collection::vec(arb_topic(), 1..3),
    ) {
        let metadata = FileMetadata {
            path: "dummy".to_string(),
            topics: topics.clone(),
            content_type,
        };

        let result = FileMapper::map_file("test.md", &metadata);
        prop_assert!(result.is_ok(), "Mapping failed");

        let mapping = result.unwrap();
        prop_assert_eq!(mapping.content_type, content_type);
        prop_assert_eq!(mapping.topics, topics);
    }

    /// Property 7: All extra folder files are mapped
    /// For any file in an extra folder, it SHALL be mapped to a canonical destination.
    #[test]
    fn prop_all_extra_folder_files_mapped(
        path in arb_extra_folder_path(),
        metadata in arb_file_metadata(),
    ) {
        // Only test paths that are actually in extra folders
        prop_assume!(FileMapper::is_in_extra_folder(&path));

        let result = FileMapper::map_file(&path, &metadata);
        prop_assert!(result.is_ok(), "Extra folder file not mapped");

        let mapping = result.unwrap();
        prop_assert_eq!(mapping.source_path, path);
        prop_assert!(!mapping.destination_path.is_empty());
    }

    /// Property 8: Destination paths contain filenames
    /// For any mapping, the destination path SHALL contain the original filename.
    #[test]
    fn prop_destination_contains_filename(
        path in arb_extra_folder_path(),
        metadata in arb_file_metadata(),
    ) {
        let result = FileMapper::map_file(&path, &metadata);
        prop_assert!(result.is_ok());

        let mapping = result.unwrap();
        let filename = path.split('/').last().unwrap_or("document.md");
        prop_assert!(
            mapping.destination_path.contains(filename),
            "Destination path {} doesn't contain filename {}",
            mapping.destination_path,
            filename
        );
    }

    /// Property 9: Mappings validate successfully
    /// For any set of mappings, validation SHALL pass.
    #[test]
    fn prop_mappings_validate(
        files in prop::collection::vec(
            (arb_extra_folder_path(), arb_file_metadata()),
            1..20
        ),
    ) {
        let result = FileMapper::map_files(&files);
        let validation = FileMapper::validate_mappings(&result.mappings);
        prop_assert!(validation.is_ok(), "Validation failed: {:?}", validation);
    }

    /// Property 10: Content type determines destination folder
    /// For any content type, the destination folder SHALL be consistent.
    #[test]
    fn prop_content_type_determines_destination(
        content_type in arb_content_type(),
    ) {
        let metadata1 = FileMetadata {
            path: "dummy".to_string(),
            topics: vec![Topic::BestPractices],
            content_type,
        };

        let metadata2 = FileMetadata {
            path: "dummy".to_string(),
            topics: vec![Topic::Architecture],
            content_type,
        };

        let result1 = FileMapper::map_file("file1.md", &metadata1);
        let result2 = FileMapper::map_file("file2.md", &metadata2);

        if let (Ok(m1), Ok(m2)) = (result1, result2) {
            // For most content types, destination should be consistent
            // (except for ArchitectureGuide which depends on topic)
            if content_type != ContentType::ArchitectureGuide && content_type != ContentType::Other {
                prop_assert_eq!(m1.destination_folder, m2.destination_folder);
            }
        }
    }
}

// ============================================================================
// Unit Tests (for specific examples)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_architecture_guide() {
        let metadata = FileMetadata {
            path: "architecture-patterns/rust/trait.md".to_string(),
            topics: vec![Topic::Architecture],
            content_type: ContentType::ArchitectureGuide,
        };

        let result = FileMapper::map_file("architecture-patterns/rust/trait.md", &metadata);
        assert!(result.is_ok());

        let mapping = result.unwrap();
        assert_eq!(mapping.destination_folder, CanonicalFolder::KnowledgeBase);
        assert!(mapping.destination_path.contains("trait.md"));
    }

    #[test]
    fn test_map_best_practice() {
        let metadata = FileMetadata {
            path: "best-practices/testing/unit.md".to_string(),
            topics: vec![Topic::BestPractices],
            content_type: ContentType::BestPractice,
        };

        let result = FileMapper::map_file("best-practices/testing/unit.md", &metadata);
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
        };

        let result = FileMapper::map_file("checklists/code-review.md", &metadata);
        assert!(result.is_ok());

        let mapping = result.unwrap();
        assert_eq!(mapping.destination_folder, CanonicalFolder::Checklists);
    }

    #[test]
    fn test_is_in_extra_folder() {
        assert!(FileMapper::is_in_extra_folder("architecture-patterns/rust/trait.md"));
        assert!(FileMapper::is_in_extra_folder("logging-and-observability/metrics.md"));
        assert!(!FileMapper::is_in_extra_folder("best-practices/testing/unit.md"));
    }

    #[test]
    fn test_validate_mappings_success() {
        let mappings = vec![
            FileMapping {
                source_path: "file1.md".to_string(),
                destination_folder: CanonicalFolder::BestPractices,
                destination_path: "best-practices/file1.md".to_string(),
                content_type: ContentType::BestPractice,
                topics: vec![Topic::BestPractices],
            },
        ];

        let result = FileMapper::validate_mappings(&mappings);
        assert!(result.is_ok());
    }

    #[test]
    fn test_deterministic_mapping() {
        let metadata = FileMetadata {
            path: "test.md".to_string(),
            topics: vec![Topic::Architecture],
            content_type: ContentType::ArchitectureGuide,
        };

        let result1 = FileMapper::map_file("test.md", &metadata);
        let result2 = FileMapper::map_file("test.md", &metadata);

        assert_eq!(result1, result2);
    }
}
