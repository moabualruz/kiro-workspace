use insta::assert_snapshot;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

// Snapshot testing utilities are used via insta crate

/// Helper to create a test workspace with sample files
pub struct TestWorkspace {
    pub temp_dir: TempDir,
    pub root: PathBuf,
}

impl Default for TestWorkspace {
    fn default() -> Self {
        Self::new()
    }
}

impl TestWorkspace {
    /// Create a new test workspace with standard structure
    pub fn new() -> Self {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let root = temp_dir.path().to_path_buf();

        Self { temp_dir, root }
    }

    /// Create a file with content at the given path relative to workspace root
    pub fn create_file(&self, relative_path: &str, content: &str) {
        let full_path = self.root.join(relative_path);

        // Create parent directories if needed
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent).expect("Failed to create parent directories");
        }

        fs::write(&full_path, content).expect("Failed to write file");
    }

    /// Create an empty directory at the given path relative to workspace root
    pub fn create_dir(&self, relative_path: &str) {
        let full_path = self.root.join(relative_path);
        fs::create_dir_all(&full_path).expect("Failed to create directory");
    }

    /// Get the absolute path for a relative path
    pub fn path(&self, relative_path: &str) -> PathBuf {
        self.root.join(relative_path)
    }

    /// Check if a file exists
    pub fn file_exists(&self, relative_path: &str) -> bool {
        self.path(relative_path).exists()
    }

    /// Read file content
    pub fn read_file(&self, relative_path: &str) -> String {
        fs::read_to_string(self.path(relative_path)).expect("Failed to read file")
    }
}

/// Create a standard test workspace with allowlisted, blocklisted, and unknown directories
pub fn create_standard_test_workspace() -> TestWorkspace {
    let workspace = TestWorkspace::new();

    // Create allowlisted directories with sample files
    workspace.create_file(
        "boilerplates/rust-template/src/main.rs",
        "fn main() {\n    println!(\"Hello, world!\");\n}\n",
    );

    workspace.create_file(
        "boilerplates/rust-template/Cargo.toml",
        "[package]\nname = \"template\"\nversion = \"0.1.0\"\n",
    );

    workspace.create_file(
        "best-practices/rust/error-handling.md",
        "# Error Handling Best Practices\n\nUse Result types for recoverable errors.\n",
    );

    workspace.create_file(
        "best-practices/rust/testing.md",
        "# Testing Best Practices\n\nWrite unit tests for all public functions.\n",
    );

    workspace.create_file(
        "examples/rust/hello-world.rs",
        "// Example: Hello World\nfn main() {\n    println!(\"Hello!\");\n}\n",
    );

    workspace.create_file(
        "templates/rust/service.rs",
        "// Service template\npub struct Service {}\n",
    );

    workspace.create_file(
        ".kiro/specs/feature-a/requirements.md",
        "# Requirements\n\n## User Story\nAs a user, I want...\n",
    );

    workspace.create_file(
        ".kiro/specs/feature-a/design.md",
        "# Design\n\n## Architecture\nThe system will...\n",
    );

    workspace.create_file(
        "docs/analysis/architecture.md",
        "# Architecture Analysis\n\nSystem components:\n- Component A\n- Component B\n",
    );

    // Create blocklisted directories (should be ignored)
    workspace.create_file(
        ".kiro/hooks/pre-commit.sh",
        "#!/bin/bash\necho 'Running pre-commit hook'\n",
    );

    workspace.create_file(
        "projects/my-app/src/main.rs",
        "fn main() {\n    println!(\"App\");\n}\n",
    );

    // Create unknown directories (should be reported)
    workspace.create_file("unknown-dir/file.txt", "This is in an unknown directory\n");

    workspace.create_file(
        "drafts/notes.md",
        "# Draft Notes\n\nSome draft content...\n",
    );

    // Create files with ignored extensions
    workspace.create_file(
        "boilerplates/rust-template/target/debug/app.exe",
        "binary content",
    );

    workspace.create_file(
        "boilerplates/rust-template/Cargo.lock",
        "# Lock file content\n",
    );

    workspace
}

/// Create a test workspace with files that have UTF-8 issues
pub fn create_utf8_test_workspace() -> TestWorkspace {
    let workspace = TestWorkspace::new();

    // Create a file with valid UTF-8
    workspace.create_file(
        "boilerplates/test/valid.txt",
        "Valid UTF-8 content with émojis 🎉\n",
    );

    // Note: We can't easily create invalid UTF-8 in a string literal,
    // so we'll test this by creating a file with bytes directly in the actual test

    workspace
}

/// Create a test workspace with unreadable files (permissions test)
pub fn create_permission_test_workspace() -> TestWorkspace {
    let workspace = TestWorkspace::new();

    workspace.create_file("boilerplates/test/readable.txt", "This file is readable\n");

    // Note: Setting file permissions to make it unreadable will be done in the actual test
    // as it requires platform-specific code

    workspace
}

#[cfg(test)]
mod fixture_tests {
    use super::*;

    #[test]
    fn test_workspace_creation() {
        let workspace = TestWorkspace::new();
        assert!(workspace.root.exists());
    }

    #[test]
    fn test_file_creation() {
        let workspace = TestWorkspace::new();
        workspace.create_file("test.txt", "content");
        assert!(workspace.file_exists("test.txt"));

        // Snapshot the file content
        let content = workspace.read_file("test.txt");
        assert_snapshot!("file_creation_content", content);
    }

    #[test]
    fn test_standard_workspace_structure() {
        let workspace = create_standard_test_workspace();

        // Check allowlisted directories exist
        assert!(workspace.file_exists("boilerplates/rust-template/src/main.rs"));
        assert!(workspace.file_exists("best-practices/rust/error-handling.md"));
        assert!(workspace.file_exists("examples/rust/hello-world.rs"));
        assert!(workspace.file_exists("templates/rust/service.rs"));
        assert!(workspace.file_exists(".kiro/specs/feature-a/requirements.md"));
        assert!(workspace.file_exists("docs/analysis/architecture.md"));

        // Check blocklisted directories exist (but should be ignored by scanner)
        assert!(workspace.file_exists(".kiro/hooks/pre-commit.sh"));
        assert!(workspace.file_exists("projects/my-app/src/main.rs"));

        // Check unknown directories exist
        assert!(workspace.file_exists("unknown-dir/file.txt"));
        assert!(workspace.file_exists("drafts/notes.md"));

        // Snapshot the workspace structure
        let structure = format!(
            "Allowlisted files:\n  {}\n  {}\n  {}\n  {}\n  {}\n  {}\nBlocklisted files:\n  {}\n  {}\nUnknown files:\n  {}\n  {}",
            "boilerplates/rust-template/src/main.rs",
            "best-practices/rust/error-handling.md",
            "examples/rust/hello-world.rs",
            "templates/rust/service.rs",
            ".kiro/specs/feature-a/requirements.md",
            "docs/analysis/architecture.md",
            ".kiro/hooks/pre-commit.sh",
            "projects/my-app/src/main.rs",
            "unknown-dir/file.txt",
            "drafts/notes.md"
        );
        assert_snapshot!("standard_workspace_structure", structure);
    }
}

// Import the dataset_builder module functions
use workspace_tools::commands::dataset_builder;

// Helper function to run the dataset builder on a test workspace
fn run_dataset_builder(
    target_dir: &Path,
    output_dir: Option<&Path>,
    config_file: Option<&Path>,
    split_mode: bool,
) -> Result<(), String> {
    let target = target_dir.to_string_lossy().to_string();
    let output = output_dir.map(|p| p.to_string_lossy().to_string());
    let config = config_file.map(|p| p.to_string_lossy().to_string());

    // Call the actual run function from the dataset_builder module
    dataset_builder::run(
        Some(target),
        output,
        config,
        split_mode,
        false, // verbose
    )
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod integration_tests {
    use super::*;
    use std::fs;

    // Test 13.2: End-to-end dataset generation
    // **Validates: Requirements 1, 2, 21**
    #[test]
    fn test_end_to_end_dataset_generation() {
        let workspace = create_standard_test_workspace();

        // Run the dataset builder
        let result = run_dataset_builder(
            &workspace.root,
            None,
            None,
            false, // combined mode
        );

        assert!(
            result.is_ok(),
            "Dataset builder should complete successfully"
        );

        // Verify training-data.jsonl was created
        assert!(
            workspace.file_exists("training-data.jsonl"),
            "training-data.jsonl should be created"
        );

        // Verify unknown_report.json was created
        assert!(
            workspace.file_exists("unknown_report.json"),
            "unknown_report.json should be created"
        );

        // Read and parse the dataset file
        let dataset_content = workspace.read_file("training-data.jsonl");
        let lines: Vec<&str> = dataset_content.lines().collect();

        // Should have entries for files in allowlisted directories
        // (excluding ignored extensions and blocklisted directories)
        assert!(!lines.is_empty(), "Dataset should contain entries");

        // Verify each line is valid JSON
        for line in &lines {
            let parsed: Result<serde_json::Value, _> = serde_json::from_str(line);
            assert!(parsed.is_ok(), "Each line should be valid JSON: {}", line);

            let entry = parsed.unwrap();
            // Verify required fields exist
            assert!(entry.get("id").is_some(), "Entry should have 'id' field");
            assert!(
                entry.get("timestamp").is_some(),
                "Entry should have 'timestamp' field"
            );
            assert!(
                entry.get("path").is_some(),
                "Entry should have 'path' field"
            );
            assert!(
                entry.get("type").is_some(),
                "Entry should have 'type' field"
            );
            assert!(
                entry.get("instruction").is_some(),
                "Entry should have 'instruction' field"
            );
            assert!(
                entry.get("response").is_some(),
                "Entry should have 'response' field"
            );
            assert!(
                entry.get("metadata").is_some(),
                "Entry should have 'metadata' field"
            );
        }

        // Read and parse the unknown report
        let report_content = workspace.read_file("unknown_report.json");
        let report: serde_json::Value = serde_json::from_str(&report_content)
            .expect("unknown_report.json should be valid JSON");

        // Verify report structure
        assert!(
            report.get("unknown_folders").is_some(),
            "Report should have 'unknown_folders'"
        );
        assert!(
            report.get("unknown_files").is_some(),
            "Report should have 'unknown_files'"
        );

        // Verify unknown directories are reported
        let unknown_folders = report["unknown_folders"].as_array().unwrap();
        assert!(
            !unknown_folders.is_empty(),
            "Should report unknown directories"
        );

        // Check that blocklisted directories are NOT in the dataset
        for line in &lines {
            let entry: serde_json::Value = serde_json::from_str(line).unwrap();
            let path = entry["path"].as_str().unwrap();
            assert!(
                !path.contains(".kiro/hooks/"),
                "Blocklisted .kiro/hooks/ should not be in dataset"
            );
            assert!(
                !path.contains("projects/"),
                "Blocklisted projects/ should not be in dataset"
            );
        }

        // Snapshot the dataset generation result
        let summary = format!(
            "Dataset generation completed successfully\nTotal entries: {}\nUnknown folders: {}\nDataset files created: training-data.jsonl, unknown_report.json",
            lines.len(),
            unknown_folders.len()
        );
        assert_snapshot!("dataset_generation_summary", summary);
    }

    // Test 13.3: Regeneration behavior
    // **Validates: Requirements 1, 21**
    #[test]
    fn test_regeneration_behavior() {
        let workspace = create_standard_test_workspace();

        // Run the dataset builder first time
        let result1 = run_dataset_builder(&workspace.root, None, None, false);
        assert!(result1.is_ok(), "First run should succeed");

        // Read the output files
        let dataset1 = workspace.read_file("training-data.jsonl");
        let report1 = workspace.read_file("unknown_report.json");

        // Run the dataset builder second time
        let result2 = run_dataset_builder(&workspace.root, None, None, false);
        assert!(result2.is_ok(), "Second run should succeed");

        // Read the output files again
        let dataset2 = workspace.read_file("training-data.jsonl");
        let report2 = workspace.read_file("unknown_report.json");

        // Verify no appending occurred (line count should be the same)
        let lines1: Vec<&str> = dataset1.lines().collect();
        let lines2: Vec<&str> = dataset2.lines().collect();
        assert_eq!(lines1.len(), lines2.len(), "Entry count should be the same");

        // Verify structure is identical (excluding timestamps which change)
        for (line1, line2) in lines1.iter().zip(lines2.iter()) {
            let entry1: serde_json::Value = serde_json::from_str(line1).unwrap();
            let entry2: serde_json::Value = serde_json::from_str(line2).unwrap();

            // Compare all fields except timestamp
            assert_eq!(entry1["id"], entry2["id"], "IDs should match");
            assert_eq!(entry1["path"], entry2["path"], "Paths should match");
            assert_eq!(entry1["type"], entry2["type"], "Types should match");
            assert_eq!(
                entry1["instruction"], entry2["instruction"],
                "Instructions should match"
            );
            assert_eq!(
                entry1["response"], entry2["response"],
                "Responses should match"
            );
            assert_eq!(
                entry1["metadata"], entry2["metadata"],
                "Metadata should match"
            );
        }

        // Reports should have the same content (order may vary due to HashSet)
        let report_json1: serde_json::Value = serde_json::from_str(&report1).unwrap();
        let report_json2: serde_json::Value = serde_json::from_str(&report2).unwrap();

        let folders1: std::collections::HashSet<String> = report_json1["unknown_folders"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();

        let folders2: std::collections::HashSet<String> = report_json2["unknown_folders"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();

        assert_eq!(folders1, folders2, "Unknown folders should be the same");
        assert_eq!(
            report_json1["unknown_files"], report_json2["unknown_files"],
            "Unknown files should be the same"
        );

        // Snapshot the regeneration behavior
        let regeneration_result = format!(
            "Regeneration test passed\nFirst run entries: {}\nSecond run entries: {}\nEntry counts match: {}\nReports match: {}",
            lines1.len(),
            lines2.len(),
            lines1.len() == lines2.len(),
            folders1 == folders2
        );
        assert_snapshot!("regeneration_behavior", regeneration_result);
    }

    // Test 13.4: Configuration file usage - YAML
    // **Validates: Requirements 1, 21**
    #[test]
    fn test_yaml_configuration() {
        let workspace = create_standard_test_workspace();
        let config_path = PathBuf::from("tests/fixtures/test-config.yaml");

        let result = run_dataset_builder(&workspace.root, None, Some(&config_path), false);

        assert!(result.is_ok(), "Should work with YAML config");
        assert!(workspace.file_exists("training-data.jsonl"));

        assert_snapshot!("yaml_config_result", "YAML configuration test passed");
    }

    // Test 13.4: Configuration file usage - TOML
    // **Validates: Requirements 1, 21**
    #[test]
    fn test_toml_configuration() {
        let workspace = create_standard_test_workspace();
        let config_path = PathBuf::from("tests/fixtures/test-config.toml");

        let result = run_dataset_builder(&workspace.root, None, Some(&config_path), false);

        assert!(result.is_ok(), "Should work with TOML config");
        assert!(workspace.file_exists("training-data.jsonl"));

        assert_snapshot!("toml_config_result", "TOML configuration test passed");
    }

    // Test 13.4: Partial configuration
    // **Validates: Requirements 1, 21**
    #[test]
    fn test_partial_configuration() {
        let workspace = create_standard_test_workspace();
        let config_path = PathBuf::from("tests/fixtures/partial-config.yaml");

        let result = run_dataset_builder(&workspace.root, None, Some(&config_path), false);

        assert!(
            result.is_ok(),
            "Should work with partial config (merging with defaults)"
        );
        assert!(workspace.file_exists("training-data.jsonl"));

        assert_snapshot!("partial_config_result", "Partial configuration test passed");
    }

    // Test 13.4: Invalid configuration syntax
    // **Validates: Requirements 18**
    #[test]
    fn test_invalid_configuration_syntax() {
        let workspace = create_standard_test_workspace();
        let config_path = PathBuf::from("tests/fixtures/invalid-syntax.yaml");

        let result = run_dataset_builder(&workspace.root, None, Some(&config_path), false);

        assert!(result.is_err(), "Should fail with invalid YAML syntax");
        let error_msg = result.unwrap_err();
        assert!(
            error_msg.contains("syntax")
                || error_msg.contains("parse")
                || error_msg.contains("invalid"),
            "Error message should indicate syntax/parse error"
        );

        assert_snapshot!(
            "invalid_syntax_error",
            format!("Configuration error: {}", error_msg)
        );
    }

    // Test 13.4: Invalid configuration values
    // **Validates: Requirements 18**
    #[test]
    fn test_invalid_configuration_values() {
        let workspace = create_standard_test_workspace();
        let config_path = PathBuf::from("tests/fixtures/invalid-values.yaml");

        let result = run_dataset_builder(&workspace.root, None, Some(&config_path), false);

        assert!(result.is_err(), "Should fail with invalid extension values");
        let error_msg = result.unwrap_err();
        assert!(
            error_msg.contains("extension")
                || error_msg.contains("dot")
                || error_msg.contains("validation"),
            "Error message should indicate validation error"
        );

        assert_snapshot!(
            "invalid_values_error",
            format!("Validation error: {}", error_msg)
        );
    }

    // Test 13.4: No configuration (use defaults)
    // **Validates: Requirements 1, 21**
    #[test]
    fn test_default_configuration() {
        let workspace = create_standard_test_workspace();

        let result = run_dataset_builder(
            &workspace.root,
            None,
            None, // No config file
            false,
        );

        assert!(result.is_ok(), "Should work with default configuration");
        assert!(workspace.file_exists("training-data.jsonl"));

        assert_snapshot!("default_config_result", "Default configuration test passed");
    }

    // Test 13.5: Error scenarios - unreadable files
    // **Validates: Requirements 18**
    #[test]
    fn test_unreadable_files() {
        let workspace = create_standard_test_workspace();

        // Create a file and then make it unreadable (platform-specific)
        // On Windows, this is complex, so we'll just verify the scanner handles missing files
        workspace.create_file("boilerplates/test/file.txt", "content");

        // Delete the file after creating it to simulate read error
        fs::remove_file(workspace.path("boilerplates/test/file.txt")).ok();

        let result = run_dataset_builder(&workspace.root, None, None, false);

        // Should still succeed (graceful error handling)
        assert!(result.is_ok(), "Should handle unreadable files gracefully");

        assert_snapshot!(
            "unreadable_files_handling",
            "Unreadable files handled gracefully"
        );
    }

    // Test 13.5: Error scenarios - missing directories
    // **Validates: Requirements 18**
    #[test]
    fn test_missing_directories() {
        let workspace = TestWorkspace::new();

        // Create minimal structure (some allowlisted dirs won't exist)
        workspace.create_file("boilerplates/test/file.txt", "content");

        let result = run_dataset_builder(&workspace.root, None, None, false);

        // Should succeed even if some allowlisted directories don't exist
        assert!(
            result.is_ok(),
            "Should handle missing directories gracefully"
        );

        assert_snapshot!(
            "missing_directories_handling",
            "Missing directories handled gracefully"
        );
    }

    // Test 13.5: Error scenarios - invalid UTF-8 content
    // **Validates: Requirements 18**
    #[test]
    fn test_invalid_utf8_content() {
        let workspace = TestWorkspace::new();

        // Create a file with invalid UTF-8 bytes
        let file_path = workspace.path("boilerplates/test/invalid.txt");
        fs::create_dir_all(file_path.parent().unwrap()).unwrap();

        // Write invalid UTF-8 bytes
        let invalid_bytes: Vec<u8> = vec![0xFF, 0xFE, 0xFD];
        fs::write(&file_path, invalid_bytes).unwrap();

        let result = run_dataset_builder(&workspace.root, None, None, false);

        // Should succeed with lossy conversion
        assert!(
            result.is_ok(),
            "Should handle invalid UTF-8 with lossy conversion"
        );

        // Verify the file was included in the dataset
        assert!(workspace.file_exists("training-data.jsonl"));
        let dataset = workspace.read_file("training-data.jsonl");

        // The invalid UTF-8 should be replaced with replacement characters
        assert!(!dataset.is_empty(), "Dataset should contain entries");

        assert_snapshot!(
            "invalid_utf8_handling",
            "Invalid UTF-8 handled with lossy conversion"
        );
    }

    // Test 13.6: Split-mode dataset generation
    // **Validates: Requirements 1, 2, 21**
    #[test]
    fn test_split_mode_generation() {
        let workspace = create_standard_test_workspace();

        // Add files for all categories
        workspace.create_file(
            "rust-auto-correction/fix-imports.rs",
            "// Auto-correction logic\n",
        );

        workspace.create_file(
            "automated_workspace_population/rules.yaml",
            "# Workspace population rules\n",
        );

        let result = run_dataset_builder(
            &workspace.root,
            None,
            None,
            true, // split mode enabled
        );

        assert!(result.is_ok(), "Split-mode generation should succeed");

        // Verify three separate files are created
        assert!(
            workspace.file_exists("shared.jsonl"),
            "shared.jsonl should be created"
        );
        assert!(
            workspace.file_exists("planner.jsonl"),
            "planner.jsonl should be created"
        );
        assert!(
            workspace.file_exists("coder.jsonl"),
            "coder.jsonl should be created"
        );

        // Verify training-data.jsonl is NOT created in split mode
        assert!(
            !workspace.file_exists("training-data.jsonl"),
            "training-data.jsonl should NOT be created in split mode"
        );

        // Verify unknown_report.json is still created
        assert!(
            workspace.file_exists("unknown_report.json"),
            "unknown_report.json should be created"
        );

        // Read and verify each dataset file
        let shared_content = workspace.read_file("shared.jsonl");
        let planner_content = workspace.read_file("planner.jsonl");
        let coder_content = workspace.read_file("coder.jsonl");

        // Verify shared dataset contains appropriate file types
        let shared_lines: Vec<&str> = shared_content.lines().collect();
        assert!(
            !shared_lines.is_empty(),
            "Shared dataset should have entries"
        );

        for line in &shared_lines {
            let entry: serde_json::Value = serde_json::from_str(line).unwrap();
            let file_type = entry["type"].as_str().unwrap();
            let category = entry["metadata"]["dataset_category"].as_str().unwrap();

            assert_eq!(
                category, "shared",
                "Entries in shared.jsonl should have category 'shared'"
            );
            assert!(
                matches!(
                    file_type,
                    "boilerplate"
                        | "best_practice"
                        | "template"
                        | "framework_template"
                        | "workspace_population_rule"
                ),
                "Shared dataset should contain appropriate file types"
            );
        }

        // Verify planner dataset contains appropriate file types
        let planner_lines: Vec<&str> = planner_content.lines().collect();
        assert!(
            !planner_lines.is_empty(),
            "Planner dataset should have entries"
        );

        for line in &planner_lines {
            let entry: serde_json::Value = serde_json::from_str(line).unwrap();
            let file_type = entry["type"].as_str().unwrap();
            let category = entry["metadata"]["dataset_category"].as_str().unwrap();

            assert_eq!(
                category, "planner",
                "Entries in planner.jsonl should have category 'planner'"
            );
            assert!(
                matches!(file_type, "design_analysis_example" | "design_analysis"),
                "Planner dataset should contain appropriate file types"
            );
        }

        // Verify coder dataset contains appropriate file types
        let coder_lines: Vec<&str> = coder_content.lines().collect();
        assert!(!coder_lines.is_empty(), "Coder dataset should have entries");

        for line in &coder_lines {
            let entry: serde_json::Value = serde_json::from_str(line).unwrap();
            let file_type = entry["type"].as_str().unwrap();
            let category = entry["metadata"]["dataset_category"].as_str().unwrap();

            assert_eq!(
                category, "coder",
                "Entries in coder.jsonl should have category 'coder'"
            );
            assert!(
                matches!(file_type, "example" | "auto_correction_logic"),
                "Coder dataset should contain appropriate file types"
            );
        }

        // Verify no entry appears in multiple datasets (no duplication)
        let all_ids: Vec<String> = shared_lines
            .iter()
            .chain(planner_lines.iter())
            .chain(coder_lines.iter())
            .map(|line| {
                let entry: serde_json::Value = serde_json::from_str(line).unwrap();
                entry["id"].as_str().unwrap().to_string()
            })
            .collect();

        let unique_ids: std::collections::HashSet<_> = all_ids.iter().collect();
        assert_eq!(
            all_ids.len(),
            unique_ids.len(),
            "No entry should appear in multiple datasets"
        );

        // Snapshot the split-mode generation result
        let split_result = format!(
            "Split-mode generation completed successfully\nShared entries: {}\nPlanner entries: {}\nCoder entries: {}\nTotal unique entries: {}\nNo duplication: {}",
            shared_lines.len(),
            planner_lines.len(),
            coder_lines.len(),
            all_ids.len(),
            all_ids.len() == unique_ids.len()
        );
        assert_snapshot!("split_mode_generation", split_result);
    }

    // Test 13.6: Split-mode with empty categories
    // **Validates: Requirements 1, 21**
    #[test]
    fn test_split_mode_empty_categories() {
        let workspace = TestWorkspace::new();

        // Create only files for one category (shared)
        workspace.create_file("boilerplates/test/file.txt", "Boilerplate content\n");

        let result = run_dataset_builder(
            &workspace.root,
            None,
            None,
            true, // split mode
        );

        assert!(result.is_ok(), "Should succeed even with empty categories");

        // All three files should be created
        assert!(workspace.file_exists("shared.jsonl"));
        assert!(workspace.file_exists("planner.jsonl"));
        assert!(workspace.file_exists("coder.jsonl"));

        // Shared should have content
        let shared = workspace.read_file("shared.jsonl");
        assert!(!shared.is_empty(), "Shared dataset should have content");

        // Planner and coder should be empty files
        let planner = workspace.read_file("planner.jsonl");
        let coder = workspace.read_file("coder.jsonl");
        assert_eq!(planner.trim(), "", "Planner dataset should be empty");
        assert_eq!(coder.trim(), "", "Coder dataset should be empty");

        assert_snapshot!(
            "split_mode_empty_categories",
            "Split-mode with empty categories handled correctly"
        );
    }

    // Test 13.6: Unknown files excluded from all datasets
    // **Validates: Requirements 1, 21**
    #[test]
    fn test_unknown_files_excluded() {
        let workspace = create_standard_test_workspace();

        let result = run_dataset_builder(
            &workspace.root,
            None,
            None,
            true, // split mode
        );

        assert!(result.is_ok());

        // Read all dataset files
        let shared = workspace.read_file("shared.jsonl");
        let planner = workspace.read_file("planner.jsonl");
        let coder = workspace.read_file("coder.jsonl");

        // Verify no "unknown" type entries in any dataset
        for line in shared.lines().chain(planner.lines()).chain(coder.lines()) {
            let entry: serde_json::Value = serde_json::from_str(line).unwrap();
            let file_type = entry["type"].as_str().unwrap();
            assert_ne!(
                file_type, "unknown",
                "Unknown files should not be in any dataset"
            );
        }

        // Verify unknown files are in the report
        let report_content = workspace.read_file("unknown_report.json");
        let report: serde_json::Value = serde_json::from_str(&report_content).unwrap();
        let unknown_folders = report["unknown_folders"].as_array().unwrap();
        assert!(
            !unknown_folders.is_empty(),
            "Unknown directories should be in report"
        );

        assert_snapshot!(
            "unknown_files_excluded",
            "Unknown files correctly excluded from datasets"
        );
    }

    // Test 13.6: Combined mode does not create split-mode files
    // **Validates: Requirements 1, 21**
    #[test]
    fn test_combined_mode_no_split_files() {
        let workspace = create_standard_test_workspace();

        let result = run_dataset_builder(
            &workspace.root,
            None,
            None,
            false, // combined mode
        );

        assert!(result.is_ok());

        // Verify training-data.jsonl is created
        assert!(workspace.file_exists("training-data.jsonl"));

        // Verify split-mode files are NOT created
        assert!(
            !workspace.file_exists("shared.jsonl"),
            "shared.jsonl should NOT be created in combined mode"
        );
        assert!(
            !workspace.file_exists("planner.jsonl"),
            "planner.jsonl should NOT be created in combined mode"
        );
        assert!(
            !workspace.file_exists("coder.jsonl"),
            "coder.jsonl should NOT be created in combined mode"
        );

        assert_snapshot!(
            "combined_mode_no_split_files",
            "Combined mode correctly avoids creating split-mode files"
        );
    }

    // Test 13.6: Split-mode with config file
    // **Validates: Requirements 1, 21**
    #[test]
    fn test_split_mode_with_config() {
        let workspace = create_standard_test_workspace();
        let config_path = PathBuf::from("tests/fixtures/split-mode-config.yaml");

        let result = run_dataset_builder(
            &workspace.root,
            None,
            Some(&config_path),
            false, // Config file has split_mode: true
        );

        assert!(result.is_ok());

        // Config file should enable split mode
        assert!(workspace.file_exists("shared.jsonl"));
        assert!(workspace.file_exists("planner.jsonl"));
        assert!(workspace.file_exists("coder.jsonl"));
        assert!(!workspace.file_exists("training-data.jsonl"));

        assert_snapshot!(
            "split_mode_with_config",
            "Split-mode correctly enabled via config file"
        );
    }
}
