# Requirements Document

## Introduction

This specification defines a dataset builder subcommand for the Rust automation tool that generates training datasets from workspace files. The Dataset Builder recursively scans specified directories, classifies files by type based on directory structure, and produces JSONL datasets suitable for AI model fine-tuning along with reports of unknown/unclassified content.

## Glossary

- **Dataset Builder**: The Rust subcommand that generates training datasets from workspace files
- **Training Dataset**: A JSONL file containing instruction-response pairs for AI model training
- **Allowlist**: A predefined list of directories that MUST be scanned for dataset generation
- **Blocklist**: A predefined list of directories that MUST be completely ignored during scanning
- **Unknown Directory**: A directory that exists but is neither in the allowlist nor blocklist
- **Unknown File**: A file that cannot be classified by the existing classification rules
- **File Classification**: The process of determining a file's type based on its directory path
- **Instruction-Response Pair**: A training example consisting of a task instruction and the expected output
- **JSONL Format**: JSON Lines format where each line is a valid JSON object
- **SHA1 Hash**: A cryptographic hash function used to generate unique file identifiers

## Requirements

### Requirement 1: Directory Scanning and Filtering

**User Story:** As a dataset curator, I want the Dataset Builder to scan only approved directories and ignore sensitive folders, so that I can generate clean training data without exposing private information.

#### Acceptance Criteria

1. WHEN the Dataset Builder executes without a target directory argument, THE Dataset Builder SHALL scan the current workspace root directory

2. WHEN the Dataset Builder executes with a target directory argument, THE Dataset Builder SHALL scan the specified directory instead of the current workspace

3. WHEN the Dataset Builder scans a directory, THE Dataset Builder SHALL scan only the directories listed in the allowlist: `boilerplates/`, `language_ecosystem_boilerplate_templates/`, `best-practices/`, `automated_workspace_population/`, `.kiro/specs/`, `rust-auto-correction/`, `examples/`, `templates/`, and `docs/analysis/`

4. WHEN the Dataset Builder encounters a directory in the blocklist (`.kiro/hooks/` or `projects/`), THE Dataset Builder SHALL skip that directory and all its contents without scanning, classifying, or reporting

5. WHEN the Dataset Builder encounters a directory that is neither in the allowlist nor blocklist, THE Dataset Builder SHALL classify it as an unknown directory and include it in the unknown report

6. WHEN an allowlisted directory does not exist in the target directory, THE Dataset Builder SHALL skip it silently without generating errors

7. THE Dataset Builder SHALL treat blocklisted directories as if they do not exist in the filesystem

### Requirement 2: File Inclusion and Exclusion

**User Story:** As a dataset curator, I want the Dataset Builder to filter out binary and log files, so that the training dataset contains only meaningful text content.

#### Acceptance Criteria

1. THE Dataset Builder SHALL include all files within allowlisted directories except those with excluded extensions

2. THE Dataset Builder SHALL exclude files with the following extensions: `.log`, `.lock`, `.exe`, `.dll`, `.o`, `.so`, `.png`, `.jpg`, `.jpeg`, `.gif`, `.zip`

3. WHEN the Dataset Builder encounters a file with an unknown extension in an allowlisted directory, THE Dataset Builder SHALL classify it as unknown and include it in the unknown report

4. WHEN the Dataset Builder cannot read a file due to permissions or encoding issues, THE Dataset Builder SHALL skip that file and continue processing

5. THE Dataset Builder SHALL replace invalid UTF-8 sequences with valid replacement characters when reading file content

### Requirement 3: File Classification by Directory Path

**User Story:** As a dataset curator, I want files to be automatically classified based on their directory location, so that instruction prompts are contextually appropriate for each file type.

#### Acceptance Criteria

1. WHEN a file path contains `/boilerplates/`, THE Dataset Builder SHALL classify it as type "boilerplate"

2. WHEN a file path contains `/language_ecosystem_boilerplate_templates/`, THE Dataset Builder SHALL classify it as type "framework_template"

3. WHEN a file path contains `/best-practices/`, THE Dataset Builder SHALL classify it as type "best_practice"

4. WHEN a file path contains `/examples/`, THE Dataset Builder SHALL classify it as type "example"

5. WHEN a file path contains `/templates/`, THE Dataset Builder SHALL classify it as type "template"

6. WHEN a file path contains `/rust-auto-correction/`, THE Dataset Builder SHALL classify it as type "auto_correction_logic"

7. WHEN a file path contains `/automated_workspace_population/`, THE Dataset Builder SHALL classify it as type "workspace_population_rule"

8. WHEN a file path contains `/.kiro/specs/`, THE Dataset Builder SHALL classify it as type "design_analysis_example"

9. WHEN a file path contains `/docs/analysis/`, THE Dataset Builder SHALL classify it as type "design_analysis"

10. WHEN a file in an allowlisted directory does not match any classification rule, THE Dataset Builder SHALL classify it as type "unknown"

### Requirement 4: Instruction Generation

**User Story:** As a model trainer, I want each file to have a contextually appropriate instruction prompt, so that the AI model learns the correct usage patterns for different file types.

#### Acceptance Criteria

1. WHEN a file is classified as "boilerplate", THE Dataset Builder SHALL generate the instruction: "Generate files following the boilerplate conventions shown in: {path}"

2. WHEN a file is classified as "framework_template", THE Dataset Builder SHALL generate the instruction: "Generate framework-specific boilerplates using the structural rules in: {path}"

3. WHEN a file is classified as "best_practice", THE Dataset Builder SHALL generate the instruction: "Explain and enforce the best-practice rules described in: {path}"

4. WHEN a file is classified as "example", THE Dataset Builder SHALL generate the instruction: "Generate similar code following the example patterns in: {path}"

5. WHEN a file is classified as "template", THE Dataset Builder SHALL generate the instruction: "Use this file as a template for structuring similar files: {path}"

6. WHEN a file is classified as "design_analysis_example", THE Dataset Builder SHALL generate the instruction: "Learn how to break down user requests into requirements, design, and tasks based on the example in: {path}"

7. WHEN a file is classified as "design_analysis", THE Dataset Builder SHALL generate the instruction: "Generate requirements, analysis breakdowns, and architectural steps following: {path}"

8. WHEN a file is classified as "workspace_population_rule", THE Dataset Builder SHALL generate the instruction: "Follow these rules when generating new project structures: {path}"

9. WHEN a file is classified as "auto_correction_logic", THE Dataset Builder SHALL generate the instruction: "Apply auto-correction rules and logical transformations defined in: {path}"

10. WHEN a file is classified as "unknown", THE Dataset Builder SHALL generate the instruction: "Review and categorize this file: {path}"

### Requirement 5: Dataset Output Format

**User Story:** As a model trainer, I want the dataset in JSONL format with complete metadata, so that I can easily import it into training pipelines and track data provenance.

#### Acceptance Criteria

1. THE Dataset Builder SHALL generate a file named `dataset.jsonl` in the workspace root

2. THE Dataset Builder SHALL format each entry as a single-line JSON object with fields: `id`, `timestamp`, `path`, `type`, `instruction`, `response`, and `metadata`

3. WHEN generating the `id` field, THE Dataset Builder SHALL compute the SHA1 hash of the file path

4. WHEN generating the `timestamp` field, THE Dataset Builder SHALL use ISO8601 UTC format

5. THE Dataset Builder SHALL include the full file content in the `response` field

6. THE Dataset Builder SHALL include metadata with fields: `language` (file extension without dot), `folder` (parent directory name), `full_path`, and `category` (same as type)

7. THE Dataset Builder SHALL write JSON with UTF-8 encoding and preserve non-ASCII characters

8. THE Dataset Builder SHALL append a newline character after each JSON object

### Requirement 6: Unknown Content Reporting

**User Story:** As a dataset curator, I want a report of all unknown directories and files, so that I can review and update classification rules to improve dataset coverage.

#### Acceptance Criteria

1. THE Dataset Builder SHALL generate a file named `unknown_report.json` in the workspace root

2. THE Dataset Builder SHALL include an `unknown_folders` array listing all directory names that are neither allowlisted nor blocklisted

3. THE Dataset Builder SHALL include an `unknown_files` array listing all file paths that could not be classified

4. THE Dataset Builder SHALL format the unknown report as valid JSON with UTF-8 encoding

5. WHEN no unknown content is found, THE Dataset Builder SHALL generate an empty report with empty arrays

### Requirement 7: Regeneration Behavior

**User Story:** As a dataset curator, I want each execution to produce a fresh dataset, so that I can regenerate data after updating workspace files without manual cleanup.

#### Acceptance Criteria

1. WHEN the Dataset Builder executes, THE Dataset Builder SHALL overwrite any existing `dataset.jsonl` file

2. WHEN the Dataset Builder executes, THE Dataset Builder SHALL overwrite any existing `unknown_report.json` file

3. THE Dataset Builder SHALL NOT append to existing output files

4. THE Dataset Builder SHALL NOT merge with previous dataset versions

5. THE Dataset Builder SHALL produce identical output when run multiple times on unchanged workspace content

### Requirement 8: Error Handling and Robustness

**User Story:** As a dataset curator, I want the Dataset Builder to handle errors gracefully, so that one problematic file does not prevent dataset generation from completing.

#### Acceptance Criteria

1. WHEN the Dataset Builder cannot read a file, THE Dataset Builder SHALL skip that file and continue processing remaining files

2. WHEN the Dataset Builder encounters invalid UTF-8 content, THE Dataset Builder SHALL replace invalid sequences with Unicode replacement characters

3. WHEN an allowlisted directory does not exist, THE Dataset Builder SHALL skip it without generating errors or warnings

4. THE Dataset Builder SHALL NOT terminate execution due to individual file read failures

5. THE Dataset Builder SHALL complete execution and generate output files even when some files cannot be processed

### Requirement 9: Performance and Scalability

**User Story:** As a dataset curator, I want the Dataset Builder to handle large workspaces efficiently, so that I can generate datasets from repositories with thousands of files.

#### Acceptance Criteria

1. THE Dataset Builder SHALL process at least 10,000 files without excessive memory consumption

2. THE Dataset Builder SHALL process at least 20,000 files without crashing

3. THE Dataset Builder SHALL use memory proportional to individual file sizes, not total workspace size

4. THE Dataset Builder SHALL process files sequentially without requiring concurrent execution

5. THE Dataset Builder SHALL complete execution on a typical workspace (1,000-5,000 files) within 60 seconds

### Requirement 10: Security Constraints

**User Story:** As a security-conscious user, I want the Dataset Builder to operate safely on untrusted workspace content, so that malicious files cannot compromise my system.

#### Acceptance Criteria

1. THE Dataset Builder SHALL NOT execute any files during scanning or processing

2. THE Dataset Builder SHALL NOT load or evaluate dynamic modules from workspace files

3. THE Dataset Builder SHALL NOT make network requests or access external resources

4. THE Dataset Builder SHALL treat all file content as plain text data

5. THE Dataset Builder SHALL NOT follow symbolic links outside the workspace directory

### Requirement 11: Configuration File Support

**User Story:** As a dataset curator, I want to customize allowlists, blocklists, and file extensions via a configuration file, so that I can adapt the Dataset Builder to different workspace structures without modifying code.

#### Acceptance Criteria

1. THE Dataset Builder SHALL support loading configuration from a YAML or TOML file specified via `--config` CLI option

2. WHEN no configuration file is provided, THE Dataset Builder SHALL use default configuration values

3. THE Dataset Builder SHALL load allowlisted directories from the configuration file's `allowlist` field

4. THE Dataset Builder SHALL load blocklisted directories from the configuration file's `blocklist` field

5. THE Dataset Builder SHALL load ignored file extensions from the configuration file's `ignore_extensions` field

6. THE Dataset Builder SHALL load file classification rules from the configuration file's `classification_rules` field

7. THE Dataset Builder SHALL load instruction templates from the configuration file's `instruction_templates` field

8. WHEN a configuration file contains invalid syntax, THE Dataset Builder SHALL fail with a clear error message indicating the syntax error

9. WHEN a configuration file is missing required fields, THE Dataset Builder SHALL use default values for those fields

10. THE Dataset Builder SHALL validate that allowlist and blocklist entries are valid directory path patterns

11. THE Dataset Builder SHALL validate that ignore_extensions entries start with a dot (e.g., `.log`)

### Requirement 12: Default Configuration Values

**User Story:** As a dataset curator, I want sensible default configuration values, so that I can use the Dataset Builder immediately without creating a configuration file.

#### Acceptance Criteria

1. THE Dataset Builder SHALL use the following default allowlist: `boilerplates/`, `language_ecosystem_boilerplate_templates/`, `best-practices/`, `automated_workspace_population/`, `.kiro/specs/`, `rust-auto-correction/`, `examples/`, `templates/`, `docs/analysis/`

2. THE Dataset Builder SHALL use the following default blocklist: `.kiro/hooks/`, `projects/`

3. THE Dataset Builder SHALL use the following default ignored extensions: `.log`, `.lock`, `.exe`, `.dll`, `.o`, `.so`, `.png`, `.jpg`, `.jpeg`, `.gif`, `.zip`

4. THE Dataset Builder SHALL use the default classification rules mapping directory patterns to file types as specified in Requirement 3

5. THE Dataset Builder SHALL use the default instruction templates as specified in Requirement 4

6. WHEN a configuration file provides partial configuration, THE Dataset Builder SHALL merge user-provided values with defaults for missing fields

### Requirement 13: Split-Mode Dataset Output

**User Story:** As a model trainer, I want the option to generate separate datasets for shared knowledge, planning tasks, and coding tasks, so that I can train specialized models for different AI agent roles while maintaining a shared knowledge base.

#### Acceptance Criteria

1. THE Dataset Builder SHALL support a split-mode option via `--split-mode` CLI flag or configuration file setting

2. WHEN split-mode is disabled (default), THE Dataset Builder SHALL generate a single file named `training-data.jsonl` containing all training examples

3. WHEN split-mode is enabled, THE Dataset Builder SHALL generate three separate files: `shared.jsonl`, `planner.jsonl`, and `coder.jsonl`

4. WHEN split-mode is enabled, THE Dataset Builder SHALL NOT generate a `training-data.jsonl` file

5. WHEN split-mode is disabled, THE Dataset Builder SHALL NOT generate `shared.jsonl`, `planner.jsonl`, or `coder.jsonl` files

6. THE Dataset Builder SHALL maintain backward compatibility such that existing workflows without split-mode produce identical output to previous versions

### Requirement 14: Dataset Category Classification

**User Story:** As a model trainer, I want files automatically categorized into shared, planner, or coder datasets based on their content type, so that each specialized model receives appropriate training data.

#### Acceptance Criteria

1. WHEN a file is classified as "best_practice", "boilerplate", "framework_template", "template", or "workspace_population_rule", THE Dataset Builder SHALL assign it to the Shared dataset category

2. WHEN a file is classified as "design_analysis_example" or "design_analysis", THE Dataset Builder SHALL assign it to the Planner dataset category

3. WHEN a file is classified as "example" or "auto_correction_logic", THE Dataset Builder SHALL assign it to the Coder dataset category

4. WHEN a file is classified as "unknown", THE Dataset Builder SHALL exclude it from all dataset categories

5. THE Dataset Builder SHALL ensure each training example appears in exactly one dataset category (no duplication across categories)

6. THE Dataset Builder SHALL include a `category` field in each dataset entry indicating whether it belongs to "shared", "planner", or "coder"

### Requirement 15: Split-Mode File Structure

**User Story:** As a model trainer, I want split-mode datasets to have consistent structure and naming, so that I can easily integrate them into my training pipelines.

#### Acceptance Criteria

1. WHEN split-mode is enabled, THE Dataset Builder SHALL write the shared dataset to `shared.jsonl` in JSONL format

2. WHEN split-mode is enabled, THE Dataset Builder SHALL write the planner dataset to `planner.jsonl` in JSONL format

3. WHEN split-mode is enabled, THE Dataset Builder SHALL write the coder dataset to `coder.jsonl` in JSONL format

4. THE Dataset Builder SHALL use the same JSON structure for entries in all three split-mode files as used in the combined `training-data.jsonl` file

5. THE Dataset Builder SHALL overwrite existing split-mode files on each execution (same regeneration behavior as Requirement 7)

6. WHEN split-mode is enabled and a category has zero entries, THE Dataset Builder SHALL create an empty file for that category

### Requirement 16: Split-Mode Determinism and Extensibility

**User Story:** As a model trainer, I want split-mode output to be deterministic and extensible, so that I can reliably reproduce datasets and add new categories in the future.

#### Acceptance Criteria

1. THE Dataset Builder SHALL produce identical split-mode output when run multiple times on unchanged workspace content with the same configuration

2. THE Dataset Builder SHALL centralize category assignment rules in the configuration module for easy maintenance

3. THE Dataset Builder SHALL support future addition of new dataset categories without requiring changes to the scanner or writer modules

4. THE Dataset Builder SHALL document category assignment rules in code comments and configuration files

5. THE Dataset Builder SHALL validate that all file types have assigned categories during configuration validation

