# Implementation Plan

## Build and Test Instructions

**CRITICAL**: Always use WSL for building and testing due to Windows linker issues.

### Quick Commands

```bash
# Build (from WSL)
cd /mnt/d/work/Kiro\ Workspace/automation
bash build-windows.sh

# Test (from WSL)
cargo test --target x86_64-pc-windows-gnu <module_name>

# Test with logging
cargo test --target x86_64-pc-windows-gnu 2>&1 | tee logs/test-results.log
```

**See**: `.kiro/specs/dataset-builder/context/build-and-test.md` for complete instructions

---

## Tasks

- [x] 1. Set up module structure and data models
  - Create `src/commands/dataset_builder/` directory with module files
  - Implement core data structures in `models.rs` (DatasetEntry, EntryMetadata, UnknownReport)
  - Add SHA1 hash generation for file IDs
  - Add ISO8601 timestamp generation
  - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.6, 6.1, 6.2_

- [x] 2. Implement configuration module
  - Create `config.rs` with DatasetConfig, PartialConfig, ClassificationRule, and FileType enum
  - Define default allowlist directories (boilerplates/, best-practices/, etc.)
  - Define default blocklist directories (.kiro/hooks/, projects/)
  - Define ignored file extensions (.log, .lock, .exe, etc.)
  - Implement classification rules mapping directory patterns to file types
  - Implement instruction templates for each file type
  - Add YAML configuration file parsing using `serde_yaml`
  - Add TOML configuration file parsing using `toml`
  - Implement `merge_with_defaults()` to combine user config with defaults
  - Implement `validate()` to check configuration values (extensions start with dot, valid paths)
  - Add helper methods: `is_blocked()`, `is_allowed()`, `should_ignore_extension()`
  - Handle missing configuration files gracefully (use defaults)
  - Handle partial configuration files (merge with defaults)
  - _Requirements: 11.1, 11.2, 11.3, 11.4, 11.5, 11.6, 11.7, 11.8, 11.9, 11.10, 11.11, 12.1, 12.2, 12.3, 12.4, 12.5, 12.6_

- [x] 2.1 Update configuration module for split-mode support





  - Add `split_mode: bool` field to DatasetConfig (default: false)
  - Add `split_mode: Option<bool>` field to PartialConfig
  - Update `merge_with_defaults()` to handle split_mode field
  - Update default() to set split_mode to false
  - Ensure YAML/TOML parsing supports split_mode field
  - _Requirements: 13.1, 13.2_

- [x] 3. Implement file scanner module
  - Create `scanner.rs` with FileScanner struct
  - Implement recursive directory traversal using `walkdir` crate
  - Add directory filtering logic (allowlist, blocklist, unknown detection)
  - Implement file content reading with UTF-8 error handling
  - Track unknown directories during scanning
  - Collect scan errors without failing entire process
  - Normalize paths for cross-platform compatibility (forward slashes)
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 2.1, 2.2, 2.3, 2.4, 8.1, 8.2, 8.3, 8.5_

- [x] 4. Implement file classifier module
  - Create `classifier.rs` with FileClassifier struct
  - Implement path-based classification logic matching directory patterns
  - Add instruction generation for each file type
  - Track files that don't match any classification rule
  - Handle case-insensitive path matching for cross-platform support
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7, 3.8, 3.9, 3.10, 4.1, 4.2, 4.3, 4.4, 4.5, 4.6, 4.7, 4.8, 4.9, 4.10_

- [x] 5. Update DatasetEntry model for split-mode support





  - Add optional `dataset_category` field to DatasetEntry struct (Option<String>)
  - Use `#[serde(skip_serializing_if = "Option::is_none")]` to omit null values from JSON
  - Update DatasetEntry::new() to accept optional category parameter
  - Add unit tests for DatasetEntry serialization with and without category
  - _Requirements: 14.6_

- [x] 6. Implement dataset writer module with split-mode support





  - Create `writer.rs` with DatasetWriter struct accepting `output_dir` and `split_mode` parameters
  - Add `DatasetCategory` enum with variants: Shared, Planner, Coder
  - Implement `DatasetCategory::from_file_type()` to map file types to categories:
    - Shared: BestPractice, Boilerplate, FrameworkTemplate, Template, WorkspacePopulationRule
    - Planner: DesignAnalysisExample, DesignAnalysis
    - Coder: Example, AutoCorrectionLogic
    - Unknown: None (excluded from all datasets)
  - Implement `DatasetCategory::filename()` to return appropriate filename for each category
  - Implement combined-mode output: write all entries to `training-data.jsonl`
  - Implement split-mode output: categorize entries and write to `shared.jsonl`, `planner.jsonl`, `coder.jsonl`
  - Ensure split-mode creates empty files for categories with zero entries
  - Set `dataset_category` field on entries based on their category
  - Implement JSONL writing with buffered output for performance
  - Ensure UTF-8 encoding without ASCII escaping
  - Add newline after each JSON object
  - Implement unknown report JSON writing (same for both modes)
  - Overwrite existing files (no append/merge behavior)
  - Handle write errors appropriately (fail fast)
  - Add `WriteResult` struct with `dataset_paths`, `report_path`, `entry_count`, and optional `category_counts`
  - Add `CategoryCounts` struct with shared, planner, coder counts
  - **⚠️ IMPORTANT**: Remove `#[allow(dead_code)]` attributes from classifier.rs, config.rs, models.rs, scanner.rs (see `.kiro/specs/dataset-builder/ALLOW-ATTRIBUTES-TRACKER.md`)
  - _Requirements: 5.1, 5.2, 5.7, 5.8, 6.1, 6.2, 6.3, 6.4, 6.5, 7.1, 7.2, 7.3, 7.4, 13.1, 13.2, 13.3, 13.4, 13.5, 13.6, 14.1, 14.2, 14.3, 14.4, 14.5, 14.6, 15.1, 15.2, 15.3, 15.4, 15.5, 15.6, 16.1, 16.2, 16.3, 16.4, 16.5_

- [x] 7. Implement command orchestration





  - Add public `run()` function to `dataset_builder/mod.rs` accepting target_dir, output_dir, config_file, split_mode, verbose arguments
  - Add CLI command definition to `main.rs` Commands enum:
    - Optional positional `[TARGET_DIR]` argument
    - `--output-dir <PATH>` option
    - `--config <PATH>` option for YAML/TOML configuration
    - `--split-mode` flag to enable split-mode output
    - `--verbose` / `-v` flag for detailed progress
  - Implement logic to use current workspace if no target directory provided
  - Implement logic to use target directory as output directory if no output-dir specified
  - Implement configuration loading: load from file if provided, otherwise use defaults
  - Override config file's split_mode setting if CLI flag is provided (CLI takes precedence)
  - Handle configuration file errors with clear error messages
  - Register command handler in `main.rs` match statement
  - Implement execution flow: determine directories → load config → validate config → scan → classify → write
  - Add progress indicators and user feedback using `colored` crate
  - Display summary statistics:
    - File counts by type
    - Unknown items (directories and files)
    - Target directory and config source
    - Category counts when split-mode is enabled
  - **⚠️ IMPORTANT**: Remove `#[allow(unused_imports)]` attributes from mod.rs (see `.kiro/specs/dataset-builder/ALLOW-ATTRIBUTES-TRACKER.md`)
  - **⚠️ VERIFY**: Run `cargo build --target x86_64-pc-windows-gnu` and confirm ZERO warnings
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 5.1, 6.1, 6.2, 11.1, 11.2, 11.8, 13.1, 13.2_

- [x] 8. Add error handling and robustness





  - Define DatasetBuilderError enum with appropriate error types
  - Implement graceful file read error handling (skip and continue)
  - Implement graceful directory access error handling
  - Add UTF-8 lossy conversion for invalid content
  - Ensure write errors fail fast with clear messages
  - Add logging for warnings and errors
  - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_

- [x] 9. Add security constraints





  - Ensure no file execution or dynamic module loading
  - Disable symbolic link following in walkdir
  - Validate all paths are within workspace root
  - Add file size warnings for large files (> 10 MB)
  - Treat all content as plain text
  - _Requirements: 10.1, 10.2, 10.3, 10.4, 10.5_

- [x] 10. Optimize for performance





  - Use buffered writing for JSONL output
  - Implement streaming file processing (one at a time)
  - Cache normalized paths where beneficial
  - Use simple string matching instead of regex for path patterns
  - Profile with test workspace of 10,000+ files
  - _Requirements: 9.1, 9.2, 9.3, 9.4, 9.5_

- [x] 11. Add CLI options and help text





  - Add optional positional `[TARGET_DIR]` argument for specifying directory to scan
  - Add `--output-dir` option for custom output location
  - Add `--config` option for YAML or TOML configuration file path
  - Add `--split-mode` flag to enable split-mode output (three separate dataset files)
  - Add `--verbose` flag for detailed progress information
  - Write comprehensive help text with examples showing:
    - Workspace scanning (default behavior)
    - External directory scanning
    - Custom configuration usage
    - Split-mode output generation
    - Combined usage of multiple options
  - Include example configuration file snippets in help text
  - _Requirements: 1.1, 1.2, 11.1, 13.1_

- [x] 12. Write unit tests





  - [x] 12.1 Test configuration default values and path matching


    - Test default allowlist/blocklist values
    - Test default extension filtering
    - Test default classification rule matching
    - Test YAML configuration file parsing
    - Test TOML configuration file parsing
    - Test partial configuration merging with defaults
    - Test configuration validation (invalid extensions, invalid paths)
    - Test configuration error handling (invalid syntax, missing file)
    - _Requirements: 11.1, 11.2, 11.3, 11.4, 11.5, 11.6, 11.7, 11.8, 11.9, 11.10, 11.11, 12.1, 12.2, 12.3, 12.4, 12.5, 12.6_

  - [x] 12.2 Test file classification logic


    - Test each classification rule (boilerplate, best_practice, etc.)
    - Test unknown file detection
    - Test instruction generation for each file type
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7, 3.8, 3.9, 3.10, 4.1, 4.2, 4.3, 4.4, 4.5, 4.6, 4.7, 4.8, 4.9, 4.10_

  - [x] 12.3 Test path normalization

    - Test Windows paths (backslashes)
    - Test Unix paths (forward slashes)
    - Test mixed separators
    - _Requirements: 1.1, 1.2_

  - [x] 12.4 Test ID generation

    - Test SHA1 hash consistency
    - Test unique IDs for different paths
    - _Requirements: 5.3_

  - [x] 12.5 Test error handling

    - Test file read error recovery
    - Test UTF-8 invalid sequence handling
    - Test missing directory handling
    - _Requirements: 8.1, 8.2, 8.3, 8.4_

- [x] 13. Write integration tests





  - [x] 13.1 Create test fixtures


    - Create temporary workspace structure with sample files
    - Include allowlisted directories (boilerplates/, best-practices/)
    - Include blocklisted directories (.kiro/hooks/, projects/)
    - Include unknown directories
    - Create sample YAML configuration files for testing
    - Create sample TOML configuration files for testing
    - _Requirements: 1.1, 1.2, 1.3, 2.1, 2.2, 2.3, 11.1_

  - [x] 13.2 Test end-to-end dataset generation

    - Run scanner on test workspace
    - Verify dataset.jsonl is created with correct entries
    - Verify unknown_report.json is created
    - Check entry counts match expected values
    - Verify JSON format is valid
    - _Requirements: 5.1, 5.2, 6.1, 6.2, 7.1, 7.2_

  - [x] 13.3 Test regeneration behavior

    - Run dataset builder twice on same workspace
    - Verify files are overwritten (not appended)
    - Verify output is identical on unchanged workspace
    - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_

  - [x] 13.4 Test configuration file usage

    - Test with YAML configuration file
    - Test with TOML configuration file
    - Test with partial configuration (some fields missing)
    - Test with invalid configuration syntax
    - Test with invalid configuration values
    - Verify defaults are used when no config provided
    - _Requirements: 11.1, 11.2, 11.8, 11.9, 12.6_

  - [x] 13.5 Test error scenarios

    - Test with unreadable files
    - Test with missing directories
    - Test with invalid UTF-8 content
    - Verify graceful error handling
    - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_

  - [x] 13.6 Test split-mode dataset generation

    - Test split-mode with files from all categories
    - Verify three separate output files are created
    - Verify category counts are correct
    - Verify entries have dataset_category field set
    - Test split-mode with empty categories (empty files created)
    - Test that unknown files are excluded from all datasets
    - Verify combined mode does not create split-mode files
    - Verify split-mode does not create training-data.jsonl
    - _Requirements: 13.1, 13.2, 13.3, 13.4, 13.5, 14.1, 14.2, 14.3, 14.4, 14.5, 14.6, 15.1, 15.2, 15.3, 15.4, 15.5, 15.6_

- [x] 14. Add documentation





  - Add module-level documentation for each file
  - Add function documentation with examples
  - Update main README with dataset-builder command usage
  - Add examples of generated dataset format
  - Document configuration extensibility points
  - _Requirements: 11.1, 11.2, 11.3, 11.4, 11.5, 11.6, 11.7_
