# Design Document: Dataset Builder

## Overview

The Dataset Builder is a new subcommand for the `wst` (Workspace Tools) CLI that generates training datasets from workspace files. It scans specified directories, classifies files based on their location, and produces JSONL-formatted datasets suitable for fine-tuning AI models. The design emphasizes robustness, extensibility, and performance while maintaining security constraints.

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                        CLI Entry Point                       │
│                    (src/main.rs: Commands)                   │
└────────────────────────────┬────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────┐
│                   Dataset Builder Command                    │
│              (src/commands/dataset_builder.rs)               │
│                                                              │
│  • Parse CLI arguments                                       │
│  • Initialize configuration                                  │
│  • Orchestrate scanning and generation                       │
│  • Handle errors and reporting                               │
└────────────────────────────┬────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────┐
│                    Core Processing Modules                   │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  ┌──────────────────┐  ┌──────────────────┐                │
│  │  Configuration   │  │  File Scanner    │                │
│  │                  │  │                  │                │
│  │  • Allowlist     │  │  • Walk dirs     │                │
│  │  • Blocklist     │  │  • Filter files  │                │
│  │  • Extensions    │  │  • Read content  │                │
│  │  • Rules         │  │  • Error handle  │                │
│  └──────────────────┘  └──────────────────┘                │
│                                                              │
│  ┌──────────────────┐  ┌──────────────────┐                │
│  │  Classifier      │  │  Dataset Writer  │                │
│  │                  │  │                  │                │
│  │  • Match paths   │  │  • Generate ID   │                │
│  │  • Assign types  │  │  • Format JSONL  │                │
│  │  • Track unknown │  │  • Write files   │                │
│  └──────────────────┘  └──────────────────┘                │
│                                                              │
└─────────────────────────────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────┐
│                        Output Files                          │
│                                                              │
│  • dataset.jsonl (training data)                            │
│  • unknown_report.json (unclassified content)               │
└─────────────────────────────────────────────────────────────┘
```

### Module Structure

```
src/
├── commands/
│   ├── mod.rs                    (add dataset_builder module)
│   └── dataset_builder/
│       ├── mod.rs                (public interface)
│       ├── config.rs             (configuration structures)
│       ├── scanner.rs            (file system scanning)
│       ├── classifier.rs         (file type classification)
│       ├── writer.rs             (output file generation)
│       └── models.rs             (data structures)
└── main.rs                       (add DatasetBuilder command)
```

## Components and Interfaces

### 1. Configuration Module (`config.rs`)

**Purpose:** Define and manage all configuration data for the dataset builder.

**Structures:**

```rust
pub struct DatasetConfig {
    /// Directories to include in scanning
    pub allowlist: Vec<String>,
    
    /// Directories to completely ignore
    pub blocklist: Vec<String>,
    
    /// File extensions to ignore
    pub ignore_extensions: Vec<String>,
    
    /// Classification rules (directory pattern -> file type)
    pub classification_rules: Vec<ClassificationRule>,
    
    /// Instruction templates (file type -> instruction template)
    pub instruction_templates: HashMap<FileType, String>,
    
    /// Enable split-mode output (three separate datasets)
    pub split_mode: bool,
}

pub struct ClassificationRule {
    /// Directory path pattern to match (e.g., "/boilerplates/")
    pub pattern: String,
    
    /// File type to assign when pattern matches
    pub file_type: FileType,
}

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
```

**Interface:**

```rust
impl DatasetConfig {
    /// Create default configuration matching specification
    pub fn default() -> Self;
    
    /// Load configuration from YAML or TOML file
    pub fn from_file(path: &Path) -> Result<Self>;
    
    /// Merge user configuration with defaults
    pub fn merge_with_defaults(user_config: PartialConfig) -> Self;
    
    /// Validate configuration values
    pub fn validate(&self) -> Result<()>;
    
    /// Check if a directory should be ignored
    pub fn is_blocked(&self, path: &Path) -> bool;
    
    /// Check if a directory is in the allowlist
    pub fn is_allowed(&self, path: &Path) -> bool;
    
    /// Check if a file extension should be ignored
    pub fn should_ignore_extension(&self, path: &Path) -> bool;
}

/// Partial configuration for user-provided values
#[derive(Debug, Deserialize)]
pub struct PartialConfig {
    pub allowlist: Option<Vec<String>>,
    pub blocklist: Option<Vec<String>>,
    pub ignore_extensions: Option<Vec<String>>,
    pub classification_rules: Option<Vec<ClassificationRule>>,
    pub instruction_templates: Option<HashMap<FileType, String>>,
}
```

**Default Configuration Values:**

Based on Requirements 1.3, 1.4, and 2.2, the default configuration includes:

**Allowlist (Requirement 1.3):**

- `boilerplates/` → Classified as "boilerplate"
- `language_ecosystem_boilerplate_templates/` → Classified as "framework_template"
- `best-practices/` → Classified as "best_practice"
- `automated_workspace_population/` → Classified as "workspace_population_rule"
- `.kiro/specs/` → Classified as "design_analysis_example"
- `rust-auto-correction/` → Classified as "auto_correction_logic"
- `examples/` → Classified as "example"
- `templates/` → Classified as "template"
- `docs/analysis/` → Classified as "design_analysis"

**Blocklist (Requirement 1.4):**

- `.kiro/hooks/` - Completely ignored
- `projects/` - Completely ignored

**Ignored Extensions (Requirement 2.2):**

- `.log`, `.lock`, `.exe`, `.dll`, `.o`, `.so`, `.png`, `.jpg`, `.jpeg`, `.gif`, `.zip`

**Design Rationale - Configuration Structure:**

The configuration system supports both default values and external configuration files (Requirements 11, 12):

1. **Default Configuration:** Provides sensible defaults for immediate use without configuration files (Requirement 12.1-12.5)

2. **External Configuration:** Users can provide YAML or TOML files via `--config` option to customize behavior (Requirement 11.1)

3. **Partial Configuration:** Users can override only specific fields, with defaults used for missing values (Requirements 11.9, 12.6)

4. **Validation:** Configuration values are validated at load time to catch errors early (Requirements 11.8, 11.10, 11.11)

This design allows both quick usage (no config needed) and deep customization (config file) without code changes.

### 2. Scanner Module (`scanner.rs`)

**Purpose:** Traverse the file system and collect files for processing.

**Structures:**

```rust
pub struct FileScanner {
    config: Arc<DatasetConfig>,
    workspace_root: PathBuf,
}

pub struct ScannedFile {
    pub path: PathBuf,
    pub content: String,
    pub relative_path: String,
}

pub struct ScanResult {
    pub files: Vec<ScannedFile>,
    pub unknown_dirs: HashSet<String>,
    pub errors: Vec<ScanError>,
}

pub struct ScanError {
    pub path: PathBuf,
    pub error: String,
}
```

**Interface:**

```rust
impl FileScanner {
    pub fn new(config: Arc<DatasetConfig>, workspace_root: PathBuf) -> Self;
    
    /// Scan workspace and collect files
    pub fn scan(&self) -> Result<ScanResult>;
    
    /// Check if a path should be scanned
    fn should_scan_dir(&self, path: &Path) -> ScanDecision;
    
    /// Read file content with error handling
    fn read_file_content(&self, path: &Path) -> Result<String>;
    
    /// Normalize path for cross-platform compatibility
    fn normalize_path(&self, path: &Path) -> String;
}

enum ScanDecision {
    Include,      // In allowlist
    Block,        // In blocklist
    Unknown,      // Neither
}
```

**Implementation Notes:**

- Use `walkdir` crate for recursive directory traversal
- Use `ignore` crate for efficient path filtering
- Handle UTF-8 errors with lossy conversion (Requirement 2.5, 8.2)
- Track unknown directories during traversal (Requirement 1.5)
- Skip files that cannot be read without failing entire scan (Requirement 8.1, 8.4)
- Track files with unknown extensions for reporting (Requirement 2.3)

**Design Rationale - Unknown Detection:**

The scanner tracks two types of unknown content:

1. **Unknown Directories:** Directories that are neither allowlisted nor blocklisted (Requirement 1.5)
2. **Unknown Files:** Files with extensions not in the ignore list but also not explicitly handled (Requirement 2.3)

This dual tracking ensures comprehensive reporting while maintaining the distinction between structural unknowns (directories) and content unknowns (files).

### 3. Classifier Module (`classifier.rs`)

**Purpose:** Classify files based on their directory path and generate instructions.

**Structures:**

```rust
pub struct FileClassifier {
    config: Arc<DatasetConfig>,
}

pub struct ClassifiedFile {
    pub file: ScannedFile,
    pub file_type: FileType,
    pub instruction: String,
}

pub struct ClassificationResult {
    pub classified: Vec<ClassifiedFile>,
    pub unknown_files: Vec<String>,
}
```

**Interface:**

```rust
impl FileClassifier {
    pub fn new(config: Arc<DatasetConfig>) -> Self;
    
    /// Classify a batch of scanned files
    pub fn classify(&self, files: Vec<ScannedFile>) -> ClassificationResult;
    
    /// Classify a single file
    fn classify_file(&self, file: ScannedFile) -> ClassifiedFile;
    
    /// Determine file type based on path
    fn determine_type(&self, path: &str) -> FileType;
    
    /// Generate instruction for a file type
    fn generate_instruction(&self, file_type: &FileType, path: &str) -> String;
}
```

**Implementation Notes:**

- Match directory patterns in order of specificity
- Use case-insensitive path matching for cross-platform compatibility
- Normalize path separators to forward slashes for consistent matching
- Track files that don't match any classification rule (Requirement 3.10)
- Generate contextually appropriate instructions based on file type (Requirements 4.1-4.10)

**Design Rationale - Classification Strategy:**

The classifier uses simple path pattern matching (e.g., `contains("/boilerplates/")`) rather than complex regex patterns. This design decision prioritizes:

1. **Performance:** Simple string matching is faster than regex for large file sets (Requirement 9.5)
2. **Maintainability:** Clear, readable patterns that developers can easily modify (Requirement 11.6)
3. **Cross-platform compatibility:** Normalized paths ensure consistent behavior on Windows and Unix systems

Files that don't match any pattern are classified as "unknown" and tracked separately, ensuring no content is silently dropped (Requirement 3.10).

### 4. Models Module (`models.rs`)

**Purpose:** Define data structures for dataset entries and reports.

**Structures:**

```rust
#[derive(Debug, Serialize)]
pub struct DatasetEntry {
    pub id: String,
    pub timestamp: String,
    pub path: String,
    #[serde(rename = "type")]
    pub file_type: FileType,
    pub instruction: String,
    pub response: String,
    pub metadata: EntryMetadata,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dataset_category: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct EntryMetadata {
    pub language: String,
    pub folder: String,
    pub full_path: String,
    pub category: FileType,
}

#[derive(Debug, Serialize)]
pub struct UnknownReport {
    pub unknown_folders: Vec<String>,
    pub unknown_files: Vec<String>,
}
```

**Interface:**

```rust
impl DatasetEntry {
    /// Create a new dataset entry from classified file
    pub fn from_classified(file: ClassifiedFile) -> Self;
    
    /// Generate SHA1 hash for file path
    fn generate_id(path: &str) -> String;
    
    /// Get current UTC timestamp in ISO8601 format
    fn current_timestamp() -> String;
    
    /// Extract file extension without dot
    fn extract_language(path: &Path) -> String;
    
    /// Get parent directory name
    fn extract_folder(path: &Path) -> String;
}
```

### 5. Writer Module (`writer.rs`)

**Purpose:** Write dataset and report files to disk, supporting both combined and split-mode output.

**Structures:**

```rust
pub struct DatasetWriter {
    output_dir: PathBuf,
    split_mode: bool,
}

pub struct WriteResult {
    pub dataset_paths: Vec<PathBuf>,
    pub report_path: PathBuf,
    pub entry_count: usize,
    pub category_counts: Option<CategoryCounts>,
}

pub struct CategoryCounts {
    pub shared: usize,
    pub planner: usize,
    pub coder: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatasetCategory {
    Shared,
    Planner,
    Coder,
}
```

**Interface:**

```rust
impl DatasetWriter {
    pub fn new(output_dir: PathBuf, split_mode: bool) -> Self;
    
    /// Write dataset entries to file(s) based on mode
    /// - Combined mode: writes to training-data.jsonl
    /// - Split mode: writes to shared.jsonl, planner.jsonl, coder.jsonl
    pub fn write_dataset(&self, entries: Vec<DatasetEntry>) -> Result<Vec<PathBuf>>;
    
    /// Write unknown report to JSON file
    pub fn write_report(&self, report: UnknownReport) -> Result<PathBuf>;
    
    /// Write both dataset(s) and report, return summary
    pub fn write_all(
        &self,
        entries: Vec<DatasetEntry>,
        report: UnknownReport,
    ) -> Result<WriteResult>;
    
    /// Internal: Write entries to a single JSONL file
    fn write_jsonl(&self, path: &Path, entries: &[DatasetEntry]) -> Result<()>;
    
    /// Internal: Categorize entries for split mode
    fn categorize_entries(&self, entries: Vec<DatasetEntry>) 
        -> (Vec<DatasetEntry>, Vec<DatasetEntry>, Vec<DatasetEntry>);
}

impl DatasetCategory {
    /// Determine category from file type
    pub fn from_file_type(file_type: &FileType) -> Option<Self>;
    
    /// Get filename for this category
    pub fn filename(&self) -> &'static str;
}
```

**Implementation Notes:**

- Overwrite existing files (no append/merge) - Requirements 7.1, 7.2, 7.3, 15.5
- Use buffered writing for performance (Requirement 9.3)
- Ensure UTF-8 encoding without ASCII escaping (Requirement 5.7)
- Add newline after each JSON object (Requirement 5.8)
- Handle write errors gracefully - fail fast for critical errors
- Support both combined and split-mode output (Requirements 13.2, 13.3)

**Split-Mode Logic:**

When `split_mode` is enabled:

1. Categorize each entry using `DatasetCategory::from_file_type()`
2. Partition entries into three vectors: shared, planner, coder
3. Write each category to its own file: `shared.jsonl`, `planner.jsonl`, `coder.jsonl`
4. Create empty files for categories with zero entries (Requirement 15.6)
5. Do NOT create `training-data.jsonl` (Requirement 13.4)

When `split_mode` is disabled (default):

1. Write all entries to single file: `training-data.jsonl`
2. Do NOT create split-mode files (Requirement 13.5)
3. Maintain backward compatibility (Requirement 13.6)

**Category Assignment Rules (Requirement 14):**

```rust
impl DatasetCategory {
    pub fn from_file_type(file_type: &FileType) -> Option<Self> {
        match file_type {
            // Shared: Engineering principles, structures, conventions
            FileType::BestPractice => Some(Self::Shared),
            FileType::Boilerplate => Some(Self::Shared),
            FileType::FrameworkTemplate => Some(Self::Shared),
            FileType::Template => Some(Self::Shared),
            FileType::WorkspacePopulationRule => Some(Self::Shared),
            
            // Planner: Requirements, design, analysis
            FileType::DesignAnalysisExample => Some(Self::Planner),
            FileType::DesignAnalysis => Some(Self::Planner),
            
            // Coder: Implementation, examples, transformations
            FileType::Example => Some(Self::Coder),
            FileType::AutoCorrectionLogic => Some(Self::Coder),
            
            // Unknown: Excluded from all datasets
            FileType::Unknown => None,
        }
    }
}
```

**Design Rationale - Split-Mode Architecture:**

The split-mode design supports training specialized AI models while maintaining backward compatibility:

1. **Backward Compatibility:** Default behavior (split_mode=false) produces identical output to previous versions (Requirement 13.6)

2. **Category Separation:** File types are mapped to categories based on their purpose:
   - **Shared:** Universal knowledge applicable to both planning and coding
   - **Planner:** Requirements analysis, design, architecture
   - **Coder:** Implementation patterns, code examples, transformations

3. **No Duplication:** Each entry appears in exactly one category (Requirement 14.5)

4. **Extensibility:** New categories can be added by:
   - Adding enum variants to `DatasetCategory`
   - Updating `from_file_type()` mapping
   - No changes needed to scanner or classifier modules (Requirement 16.3)

5. **Determinism:** Category assignment is purely functional based on file type, ensuring reproducible output (Requirement 16.1)

**Design Rationale - Regeneration Behavior:**

The writer always overwrites existing output files rather than appending or merging (Requirements 7.1-7.4, 15.5). This design ensures:

1. **Consistency:** Each run produces a complete, self-contained dataset
2. **Simplicity:** No need to track previous state or handle merge conflicts
3. **Reproducibility:** Running on unchanged content produces identical output (Requirements 7.5, 16.1)

Write errors are treated as critical failures that halt execution, unlike read errors which are skipped. This distinction reflects that output generation is the primary goal - if we can't write results, the operation has fundamentally failed.

### 6. Command Module (`dataset_builder/mod.rs`)

**Purpose:** Orchestrate the entire dataset generation process.

**Interface:**

```rust
pub fn run(
    target_dir: Option<String>,
    output_dir: Option<String>,
    config_file: Option<String>,
    split_mode: bool,
    verbose: bool,
) -> Result<()>;

/// Main execution flow
async fn execute(
    target_root: PathBuf,
    output_root: PathBuf,
    config: DatasetConfig,
    verbose: bool,
) -> Result<()>;
```

**Execution Flow:**

1. Determine target directory (argument or current workspace)
2. Determine output directory (option or target directory root)
3. Load configuration (default or from file)
4. Override split_mode if CLI flag is provided (CLI takes precedence over config file)
5. Initialize scanner with target root
6. Scan file system and collect files
7. Classify collected files
8. Generate dataset entries
9. Write dataset file(s) based on split_mode setting:
   - Combined mode: Write training-data.jsonl
   - Split mode: Write shared.jsonl, planner.jsonl, coder.jsonl
10. Write unknown_report.json to output directory
11. Display summary statistics (including category counts in split mode)

**Design Rationale - Output Location:**

The requirements specify output files should be written to the "workspace root" (Requirements 5.1, 6.1). However, to support scanning external directories (Requirement 1.2), the design allows an optional `--output-dir` parameter. When not specified, output defaults to the target directory root, which satisfies the requirement for workspace scanning while enabling flexibility for external directory scanning.

## Data Models

### Dataset Entry JSON Schema

```json
{
  "id": "a1b2c3d4e5f6...",
  "timestamp": "2024-11-16T12:34:56.789Z",
  "path": "boilerplates/rust-axum/src/main.rs",
  "type": "boilerplate",
  "instruction": "Generate files following the boilerplate conventions shown in: boilerplates/rust-axum/src/main.rs",
  "response": "// Full file content here...",
  "metadata": {
    "language": "rs",
    "folder": "src",
    "full_path": "boilerplates/rust-axum/src/main.rs",
    "category": "boilerplate"
  },
  "dataset_category": "shared"
}
```

**Note:** The `dataset_category` field (Requirement 14.6) indicates which specialized dataset this entry belongs to in split mode:

- `"shared"` - Universal knowledge for both planner and coder
- `"planner"` - Requirements, design, analysis tasks
- `"coder"` - Implementation, examples, code patterns
- `null` - Unknown files excluded from all datasets

### Unknown Report JSON Schema

```json
{
  "unknown_folders": [
    "drafts",
    "private-notes"
  ],
  "unknown_files": [
    "random/script.sh",
    "notes/old_design.txt"
  ]
}
```

## Error Handling

### Error Types

```rust
#[derive(Debug, thiserror::Error)]
pub enum DatasetBuilderError {
    #[error("Failed to scan directory: {0}")]
    ScanError(String),
    
    #[error("Failed to read file {path}: {error}")]
    FileReadError { path: String, error: String },
    
    #[error("Failed to write output: {0}")]
    WriteError(String),
    
    #[error("Invalid configuration: {0}")]
    ConfigError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
```

### Error Handling Strategy

1. **File Read Errors:** Skip individual files, log error, continue processing (Requirements 8.1, 8.4)
2. **Directory Access Errors:** Skip directory, log error, continue processing (Requirement 8.3)
3. **UTF-8 Errors:** Use lossy conversion, include file with replacement characters (Requirements 2.5, 8.2)
4. **Write Errors:** Fail fast and report to user (critical error)
5. **Configuration Errors:** Fail fast at startup (critical error)

**Design Rationale - Error Handling Philosophy:**

The error handling strategy follows a "best effort" approach for input processing but "fail fast" for output generation:

- **Input Errors (Recoverable):** Individual file or directory failures don't prevent dataset generation. The tool continues processing and reports issues in the summary. This ensures maximum data collection even from imperfect workspaces (Requirement 8.5).

- **Output Errors (Critical):** Write failures indicate fundamental problems (disk full, permissions, etc.) that prevent achieving the primary goal. These halt execution immediately with clear error messages.

- **UTF-8 Handling:** Rather than skipping files with encoding issues, the tool uses lossy conversion to preserve as much content as possible. This is preferable for training data where partial content is better than no content (Requirement 2.5).

### Logging

Use `colored` crate for user-friendly output:

- **Info:** File counts, progress updates (when verbose)
- **Warning:** Skipped files, unknown directories
- **Error:** Critical failures that prevent completion
- **Success:** Final summary with statistics

## Testing Strategy

### Unit Tests

1. **Configuration Tests**
   - Default configuration values
   - Path matching (allowlist/blocklist)
   - Extension filtering

2. **Classification Tests**
   - Each classification rule
   - Unknown file detection
   - Instruction generation

3. **Path Normalization Tests**
   - Windows paths (backslashes)
   - Unix paths (forward slashes)
   - Mixed separators

4. **ID Generation Tests**
   - SHA1 hash consistency
   - Unique IDs for different paths

### Integration Tests

1. **End-to-End Scanning**
   - Create temporary workspace structure
   - Run scanner
   - Verify output files
   - Check entry counts

2. **Error Handling**
   - Unreadable files
   - Missing directories
   - Invalid UTF-8 content

3. **Regeneration**
   - Run twice on same workspace
   - Verify files are overwritten
   - Verify identical output

### Test Fixtures

Create test workspace structure:

```
tests/fixtures/
├── boilerplates/
│   └── test-template/
│       └── file.txt
├── best-practices/
│   └── guide.md
├── .kiro/
│   └── hooks/          # Should be ignored
│       └── hook.sh
├── projects/           # Should be ignored
│   └── app/
│       └── main.rs
└── unknown-dir/        # Should be reported
    └── file.txt
```

## Performance Considerations

### Memory Management

- **Streaming Processing:** Process files one at a time, don't load all into memory
- **Buffered Writing:** Use `BufWriter` for JSONL output
- **String Pooling:** Reuse instruction templates
- **Path Normalization:** Cache normalized paths

### Scalability Targets

- **10,000 files:** < 500 MB memory, < 30 seconds (Requirement 9.1)
- **20,000 files:** < 1 GB memory, < 60 seconds (Requirement 9.2)
- **Typical workspace (1,000-5,000 files):** < 60 seconds (Requirement 9.5)
- **File Size Limit:** No explicit limit, but warn on files > 10 MB

**Design Rationale - Performance Strategy:**

The design achieves scalability through:

1. **Sequential Processing:** Files are processed one at a time rather than loading all into memory (Requirements 9.3, 9.4). This keeps memory usage proportional to individual file sizes, not total workspace size.

2. **Streaming I/O:** Buffered writers and readers minimize memory allocations and system calls.

3. **Simple Pattern Matching:** Using `contains()` instead of regex for path matching reduces CPU overhead in the hot path.

4. **No Concurrency Required:** Sequential processing is sufficient for the performance targets (Requirement 9.4), avoiding complexity of parallel execution.

### Optimization Strategies

1. Use `walkdir` with `follow_links(false)` for safety
2. Use `ignore` crate for efficient gitignore-style filtering
3. Avoid regex for simple path matching (use `contains()`)
4. Batch write operations with buffering
5. Minimize allocations in hot paths

## Security Considerations

### Threat Model

**Threats:**

- Malicious files with executable content
- Symbolic links to sensitive system files
- Path traversal attacks
- Resource exhaustion (huge files, deep directories)

**Mitigations:**

1. **No Execution:** Never execute or evaluate file content (Requirement 10.1)
2. **No Dynamic Loading:** Treat all files as plain text (Requirements 10.2, 10.4)
3. **No Network Access:** Purely local file system operations (Requirement 10.3)
4. **Symlink Protection:** Don't follow symbolic links (Requirement 10.5)
5. **Path Validation:** Ensure all paths are within workspace root
6. **Resource Limits:** Warn on large files, limit directory depth

**Design Rationale - Security-First Approach:**

The Dataset Builder operates under a strict "read-only, text-only" security model:

- **No Code Execution:** Files are never executed, evaluated, or dynamically loaded. All content is treated as inert text data, regardless of file extension or content (Requirements 10.1, 10.2).

- **Filesystem Isolation:** Symbolic links are not followed, preventing access to files outside the target directory. This protects against path traversal attacks and accidental exposure of sensitive system files (Requirement 10.5).

- **Network Isolation:** The tool performs no network operations, eliminating entire classes of security risks (Requirement 10.3).

This conservative security posture is appropriate for a tool that processes potentially untrusted workspace content.

### Safe File Reading

```rust
fn read_file_safely(path: &Path) -> Result<String> {
    // Check file size before reading
    let metadata = fs::metadata(path)?;
    if metadata.len() > MAX_FILE_SIZE {
        warn!("File too large: {}", path.display());
        return Ok(String::new());
    }
    
    // Read with UTF-8 lossy conversion
    let content = fs::read_to_string(path)
        .or_else(|_| {
            // Fallback to lossy UTF-8
            let bytes = fs::read(path)?;
            Ok(String::from_utf8_lossy(&bytes).into_owned())
        })?;
    
    Ok(content)
}
```

## CLI Interface

### Command Syntax

```bash
wst dataset-builder [OPTIONS] [TARGET_DIR]
```

### Arguments

```text
[TARGET_DIR]             Target directory to scan (default: current workspace root)
```

### Options

```text
--output-dir <PATH>      Output directory for dataset files (default: target directory root)
--config <PATH>          Path to custom configuration file (YAML or TOML)
--split-mode             Generate separate datasets for shared, planner, and coder categories
--verbose, -v            Show detailed progress information
--help, -h               Show help information
```

**Design Rationale - CLI Interface:**

The CLI supports two primary use cases:

1. **Workspace Scanning (Default):** Running without arguments scans the current workspace and outputs to the workspace root (Requirements 1.1, 5.1, 6.1).

2. **External Directory Scanning:** Providing a target directory allows scanning any directory, with output defaulting to that directory's root (Requirement 1.2). The `--output-dir` option enables separating input and output locations.

This design balances simplicity for the common case (workspace scanning) with flexibility for advanced use cases (external directories, custom output locations).

### Example Usage

```bash
# Generate dataset from current workspace (outputs to workspace root)
wst dataset-builder

# Generate dataset from a specific directory (outputs to that directory root)
wst dataset-builder /path/to/other/workspace

# Generate with custom configuration file
wst dataset-builder --config my-config.yaml

# Generate with verbose output
wst dataset-builder --verbose

# Generate to specific output directory
wst dataset-builder --output-dir ./training-data

# Generate split-mode datasets (shared.jsonl, planner.jsonl, coder.jsonl)
wst dataset-builder --split-mode

# Scan external directory with custom config and output location
wst dataset-builder /path/to/external/repo --config custom.toml --output-dir ./datasets

# Full example with all options including split-mode
wst dataset-builder ~/projects/my-workspace --config dataset-config.yaml --output-dir ./output --split-mode --verbose
```

**Note:** When no `--output-dir` is specified, output files are written to the target directory root, satisfying Requirement 5.1 and 6.1 for workspace scanning.

### Output Example

**Combined Mode (Default):**

```text
🔍 Scanning workspace...
   ✓ Found 1,234 files in 9 directories
   ⚠ Skipped 3 unreadable files
   ⚠ Found 2 unknown directories

📝 Classifying files...
   ✓ Boilerplates: 456
   ✓ Best Practices: 123
   ✓ Examples: 234
   ✓ Templates: 89
   ✓ Design Analysis: 45
   ✓ Unknown: 12

💾 Writing dataset...
   ✓ training-data.jsonl (1,222 entries)
   ✓ unknown_report.json

✨ Dataset generation complete!
```

**Split Mode (--split-mode):**

```text
🔍 Scanning workspace...
   ✓ Found 1,234 files in 9 directories
   ⚠ Skipped 3 unreadable files
   ⚠ Found 2 unknown directories

📝 Classifying files...
   ✓ Boilerplates: 456
   ✓ Best Practices: 123
   ✓ Examples: 234
   ✓ Templates: 89
   ✓ Design Analysis: 45
   ✓ Unknown: 12

📊 Categorizing for split-mode...
   ✓ Shared: 668 entries
   ✓ Planner: 45 entries
   ✓ Coder: 509 entries
   ⚠ Excluded: 12 unknown entries

💾 Writing datasets...
   ✓ shared.jsonl (668 entries)
   ✓ planner.jsonl (45 entries)
   ✓ coder.jsonl (509 entries)
   ✓ unknown_report.json

✨ Dataset generation complete!
```

The output provides clear feedback on:

- Files processed and directories scanned
- Issues encountered (unreadable files, unknown directories)
- Classification breakdown by type
- Category distribution (in split mode)
- Output file locations and entry counts

## Configuration File Format

Users can customize the Dataset Builder behavior via YAML or TOML configuration files (Requirement 11).

### YAML Configuration Example

```yaml
# dataset-builder.yaml

# Enable split-mode output (optional, default: false)
split_mode: true

allowlist:
  - boilerplates/
  - custom-templates/
  - my-patterns/

blocklist:
  - .kiro/hooks/
  - projects/
  - private/
  - temp/

ignore_extensions:
  - .log
  - .lock
  - .tmp
  - .cache

classification_rules:
  - pattern: /custom-templates/
    type: custom_template
  - pattern: /my-patterns/
    type: pattern_library

instruction_templates:
  custom_template: "Use this custom template: {path}"
  pattern_library: "Apply the patterns defined in: {path}"
```

### TOML Configuration Example

```toml
# dataset-builder.toml

# Enable split-mode output (optional, default: false)
split_mode = true

allowlist = [
  "boilerplates/",
  "custom-templates/",
  "my-patterns/"
]

blocklist = [
  ".kiro/hooks/",
  "projects/",
  "private/",
  "temp/"
]

ignore_extensions = [
  ".log",
  ".lock",
  ".tmp",
  ".cache"
]

[[classification_rules]]
pattern = "/custom-templates/"
type = "custom_template"

[[classification_rules]]
pattern = "/my-patterns/"
type = "pattern_library"

[instruction_templates]
custom_template = "Use this custom template: {path}"
pattern_library = "Apply the patterns defined in: {path}"
```

### Configuration Loading Behavior

1. **No Config File:** Use all default values (Requirement 11.2)
2. **Partial Config:** Merge user values with defaults for missing fields (Requirements 11.9, 12.6)
3. **Full Config:** Use all user-provided values
4. **Invalid Syntax:** Fail with clear error message (Requirement 11.8)
5. **Invalid Values:** Fail validation with specific error (Requirements 11.10, 11.11)

### Validation Rules

- **Allowlist/Blocklist:** Must be valid directory path patterns (Requirement 11.10)
- **Extensions:** Must start with a dot (e.g., `.log`) (Requirement 11.11)
- **Classification Rules:** Pattern and type must both be present
- **Instruction Templates:** Must contain `{path}` placeholder

## Future Extensibility

### Plugin System

Future support for custom classifiers:

```rust
pub trait Classifier {
    fn classify(&self, path: &Path, content: &str) -> Option<FileType>;
    fn generate_instruction(&self, file_type: &FileType, path: &str) -> String;
}
```

### Incremental Updates

Track file hashes to only regenerate changed files:

```rust
pub struct IncrementalConfig {
    pub cache_file: PathBuf,
    pub force_regenerate: bool,
}
```

### Multi-Format Output

Support additional output formats:

- CSV for spreadsheet analysis
- Parquet for big data pipelines
- SQLite for queryable datasets

## Dependencies

### Required Crates

All dependencies already present in `Cargo.toml`:

- `walkdir` - Recursive directory traversal
- `serde` + `serde_json` - JSON serialization
- `anyhow` - Error handling
- `chrono` - Timestamp generation
- `sha1` or `sha2` - Hash generation (add if needed)
- `colored` - Terminal output formatting
- `clap` - CLI argument parsing

### New Dependencies (if needed)

```toml
[dependencies]
sha1 = "0.10"           # For generating file IDs
serde_yaml = "0.9"      # For YAML configuration parsing
toml = "0.8"            # For TOML configuration parsing
```

## Build and Test Instructions

**CRITICAL**: Due to Windows linker issues, always use WSL for building and testing.

### Quick Build Commands

```bash
# From WSL
cd /mnt/d/work/Kiro\ Workspace/automation

# Debug build (recommended for development)
bash build-windows.sh

# Release build
bash build-windows.sh --release
```

### Quick Test Commands

```bash
# Run all tests
cargo test --target x86_64-pc-windows-gnu

# Run specific module tests
cargo test --target x86_64-pc-windows-gnu scanner

# Run tests with logging
cargo test --target x86_64-pc-windows-gnu 2>&1 | tee logs/test-results.log
```

### Important Notes

- ✅ **Always use WSL** - native Windows builds fail with linker errors
- ✅ **Always specify target** - `--target x86_64-pc-windows-gnu`
- ✅ **Use build script** - `bash build-windows.sh` handles everything
- ✅ **Log test output** - tests are verbose, always log to files

**See**: `.kiro/specs/dataset-builder/context/build-and-test.md` for complete instructions

## Migration Path

### Phase 1: Core Implementation

- Implement basic scanning and classification
- Generate dataset.jsonl with required fields
- Generate unknown_report.json

### Phase 2: Error Handling & Testing

- Add comprehensive error handling
- Write unit and integration tests
- Add progress indicators

### Phase 3: Performance Optimization

- Profile with large workspaces
- Optimize memory usage
- Add caching where beneficial

### Phase 4: Extensibility

- Add configuration file support
- Support custom output directories
- Add filtering options

## Requirements Traceability

This section maps key requirements to their design implementations:

| Requirement | Design Component | Implementation Detail |
|------------|------------------|----------------------|
| 1.1, 1.2 - Target directory selection | Command Module | CLI accepts optional target directory argument |
| 1.3 - Allowlist scanning | Configuration Module | Default allowlist with 9 directories |
| 1.4 - Blocklist filtering | Scanner Module | `is_blocked()` check skips blocklisted paths |
| 1.5 - Unknown directory tracking | Scanner Module | `unknown_dirs` HashSet in ScanResult |
| 2.2 - Extension filtering | Configuration Module | `should_ignore_extension()` method |
| 2.3 - Unknown file reporting | Classifier Module | `unknown_files` Vec in ClassificationResult |
| 2.5, 8.2 - UTF-8 handling | Scanner Module | Lossy conversion in `read_file_content()` |
| 3.1-3.10 - File classification | Classifier Module | Pattern matching in `determine_type()` |
| 4.1-4.10 - Instruction generation | Classifier Module | Template mapping in `generate_instruction()` |
| 5.1-5.8 - JSONL output format | Models & Writer Modules | DatasetEntry structure and JSONL serialization |
| 6.1-6.5 - Unknown report | Models & Writer Modules | UnknownReport structure and JSON serialization |
| 7.1-7.5 - Regeneration behavior | Writer Module | Overwrite mode in `write_all()` |
| 8.1-8.5 - Error handling | All Modules | Skip-and-continue for reads, fail-fast for writes |
| 9.1-9.5 - Performance | Scanner & Writer Modules | Sequential processing, buffered I/O |
| 10.1-10.5 - Security | Scanner Module | No execution, no symlinks, text-only |
| 11.1-11.11 - Configuration file support | Configuration Module | YAML/TOML parsing, validation, merging with defaults |
| 12.1-12.6 - Default configuration | Configuration Module | Hardcoded defaults, partial config merging |
| 13.1-13.6 - Split-mode dataset output | Configuration & Writer Modules | `--split-mode` CLI flag, config file setting, conditional output logic |
| 14.1-14.6 - Dataset category classification | Writer Module | `DatasetCategory` enum with `from_file_type()` mapping |
| 15.1-15.6 - Split-mode file structure | Writer Module | Three separate JSONL files with consistent structure |
| 16.1-16.5 - Split-mode determinism | Configuration & Writer Modules | Functional category assignment, centralized rules |

## Success Criteria

1. ✅ Generates valid JSONL dataset from workspace files (Requirements 5.1-5.8)
2. ✅ Correctly classifies files based on directory structure (Requirements 3.1-3.10)
3. ✅ Produces unknown report for unclassified content (Requirements 6.1-6.5)
4. ✅ Handles 10,000+ files without excessive memory usage (Requirements 9.1-9.3)
5. ✅ Gracefully handles file read errors (Requirements 8.1-8.5)
6. ✅ Overwrites output files on each run (Requirements 7.1-7.4)
7. ✅ Provides clear user feedback and progress indication
8. ✅ Follows Rust best practices and workspace conventions
9. ✅ Operates securely on untrusted content (Requirements 10.1-10.5)
10. ✅ Supports configuration files (Requirements 11.1-11.11)
11. ✅ Provides sensible defaults (Requirements 12.1-12.6)
12. ✅ Supports split-mode output for specialized model training (Requirements 13.1-13.6)
13. ✅ Correctly categorizes entries into shared, planner, and coder datasets (Requirements 14.1-14.6)
14. ✅ Generates consistent split-mode file structure (Requirements 15.1-15.6)
15. ✅ Produces deterministic and extensible split-mode output (Requirements 16.1-16.5)
