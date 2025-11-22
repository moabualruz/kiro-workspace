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

