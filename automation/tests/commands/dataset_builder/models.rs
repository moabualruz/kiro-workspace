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
        assert!(
            timestamp.contains('T'),
            "Timestamp should contain 'T' separator"
        );
        assert!(timestamp.ends_with('Z'), "Timestamp should end with 'Z'");

        // Should be parseable as RFC3339
        assert!(
            chrono::DateTime::parse_from_rfc3339(&timestamp).is_ok(),
            "Timestamp should be valid RFC3339/ISO8601 format"
        );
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
        assert!(
            !json.contains("dataset_category"),
            "JSON should not contain dataset_category field when it is None"
        );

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
        assert!(
            json.contains("\"dataset_category\""),
            "JSON should contain dataset_category field when it is Some"
        );
        assert!(
            json.contains(&format!("\"dataset_category\":\"{}\"", category)),
            "JSON should contain the correct category value"
        );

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
        assert_eq!(
            entry_shared.metadata.dataset_category,
            Some("shared".to_string())
        );

        // Test with "planner" category
        let entry_planner = DatasetEntry::new(
            path,
            FileType::DesignAnalysis,
            "instruction".to_string(),
            "response".to_string(),
            Some("planner".to_string()),
        );
        assert_eq!(
            entry_planner.metadata.dataset_category,
            Some("planner".to_string())
        );

        // Test with "coder" category
        let entry_coder = DatasetEntry::new(
            path,
            FileType::Example,
            "instruction".to_string(),
            "response".to_string(),
            Some("coder".to_string()),
        );
        assert_eq!(
            entry_coder.metadata.dataset_category,
            Some("coder".to_string())
        );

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

