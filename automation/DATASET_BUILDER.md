# Dataset Builder Documentation

## Overview

The Dataset Builder is a command-line tool for generating training datasets from workspace files. It recursively scans directories, classifies files based on their location, and produces JSONL-formatted datasets suitable for fine-tuning AI models.

## Table of Contents

- [Quick Start](#quick-start)
- [Command-Line Interface](#command-line-interface)
- [Configuration](#configuration)
- [Output Formats](#output-formats)
- [File Classification](#file-classification)
- [Split-Mode Datasets](#split-mode-datasets)
- [Examples](#examples)
- [Extensibility](#extensibility)
- [Security](#security)
- [Troubleshooting](#troubleshooting)

## Quick Start

Generate a dataset from your current workspace:

```bash
wst dataset-builder
```

This will:

1. Scan the current directory
2. Classify files based on default rules
3. Generate `training-data.jsonl` with all training examples
4. Generate `unknown_report.json` with unclassified content

## Command-Line Interface

### Basic Usage

```bash
wst dataset-builder [TARGET_DIR] [OPTIONS]
```

### Arguments

- `[TARGET_DIR]` - Optional target directory to scan (defaults to current directory)

### Options

- `-o, --output-dir <PATH>` - Output directory for generated files (defaults to target directory)
- `-c, --config <PATH>` - Path to YAML or TOML configuration file
- `-s, --split-mode` - Enable split-mode output (three separate datasets)
- `-v, --verbose` - Show detailed progress information
- `-h, --help` - Show help information

### Examples

```bash
# Scan current workspace with defaults
wst dataset-builder

# Scan specific directory
wst dataset-builder /path/to/workspace

# Use custom output directory
wst dataset-builder --output-dir ./datasets

# Use custom configuration
wst dataset-builder --config my-config.yaml

# Enable split-mode with verbose output
wst dataset-builder --split-mode --verbose

# Full example with all options
wst dataset-builder /path/to/workspace \
  --output-dir ./output \
  --config custom.yaml \
  --split-mode \
  --verbose
```

## Configuration

The Dataset Builder can be configured using YAML or TOML files. Configuration files allow you to customize:

- Allowlisted directories (which directories to scan)
- Blocklisted directories (which directories to ignore completely)
- Ignored file extensions (which file types to skip)
- Classification rules (how to classify files based on path)
- Instruction templates (what instruction to generate for each file type)
- Split-mode setting (whether to generate separate datasets)

### Configuration File Formats

#### YAML Configuration

```yaml
# Directories to scan (overrides defaults)
allowlist:
  - "boilerplates/"
  - "best-practices/"
  - "examples/"
  - "templates/"

# Directories to completely ignore (overrides defaults)
blocklist:
  - ".kiro/hooks/"
  - "projects/"
  - "node_modules/"

# File extensions to ignore (overrides defaults)
ignore_extensions:
  - ".log"
  - ".lock"
  - ".exe"
  - ".png"
  - ".jpg"

# Enable split-mode output
split_mode: true

# Classification rules (directory pattern -> file type)
classification_rules:
  - pattern: "/boilerplates/"
    file_type: "boilerplate"
  - pattern: "/best-practices/"
    file_type: "best_practice"
  - pattern: "/examples/"
    file_type: "example"

# Instruction templates (file type -> instruction)
instruction_templates:
  boilerplate: "Generate files following the boilerplate conventions shown in: {path}"
  best_practice: "Explain and enforce the best-practice rules described in: {path}"
  example: "Generate similar code following the example patterns in: {path}"
```

#### TOML Configuration

```toml
# Directories to scan
allowlist = [
  "boilerplates/",
  "best-practices/",
  "examples/",
  "templates/"
]

# Directories to ignore
blocklist = [
  ".kiro/hooks/",
  "projects/",
  "node_modules/"
]

# File extensions to ignore
ignore_extensions = [
  ".log",
  ".lock",
  ".exe",
  ".png",
  ".jpg"
]

# Enable split-mode output
split_mode = true

# Classification rules
[[classification_rules]]
pattern = "/boilerplates/"
file_type = "boilerplate"

[[classification_rules]]
pattern = "/best-practices/"
file_type = "best_practice"

[[classification_rules]]
pattern = "/examples/"
file_type = "example"

# Instruction templates
[instruction_templates]
boilerplate = "Generate files following the boilerplate conventions shown in: {path}"
best_practice = "Explain and enforce the best-practice rules described in: {path}"
example = "Generate similar code following the example patterns in: {path}"
```

### Default Configuration

If no configuration file is provided, the Dataset Builder uses these defaults:

**Allowlist:**

- `boilerplates/`
- `language_ecosystem_boilerplate_templates/`
- `best-practices/`
- `automated_workspace_population/`
- `.kiro/specs/`
- `rust-auto-correction/`
- `examples/`
- `templates/`
- `docs/analysis/`

**Blocklist:**

- `.kiro/hooks/`
- `projects/`

**Ignored Extensions:**

- `.log`, `.lock`, `.exe`, `.dll`, `.o`, `.so`
- `.png`, `.jpg`, `.jpeg`, `.gif`, `.zip`

**Split Mode:**

- `false` (combined mode)

### Partial Configuration

You can provide partial configuration files that override only specific settings. Any missing fields will use default values.

Example (override only allowlist):

```yaml
allowlist:
  - "custom-dir/"
  - "another-dir/"
```

All other settings (blocklist, extensions, rules, templates) will use defaults.

### Configuration Validation

The Dataset Builder validates configuration files at startup:

- Extensions must start with a dot (e.g., `.log` not `log`)
- Classification rules must have both pattern and file_type
- Instruction templates must contain `{path}` placeholder
- Invalid syntax in YAML/TOML files will produce clear error messages

## Output Formats

### Combined Mode (Default)

Generates a single file: `training-data.jsonl`

Each line is a JSON object representing one training example:

```json
{
  "id": "a1b2c3d4e5f6789...",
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
  }
}
```

### Split Mode

Generates three separate files:

1. `shared.jsonl` - Shared knowledge (best practices, boilerplates, templates)
2. `planner.jsonl` - Planning tasks (requirements, design, analysis)
3. `coder.jsonl` - Coding tasks (examples, implementations)

Each entry includes a `dataset_category` field:

```json
{
  "id": "a1b2c3d4e5f6789...",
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

### Unknown Report

Both modes generate `unknown_report.json`:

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

This report helps you identify content that wasn't classified by existing rules.

## File Classification

Files are classified based on their directory path using pattern matching.

### Default Classification Rules

| Directory Pattern | File Type | Category (Split Mode) |
|------------------|-----------|----------------------|
| `/boilerplates/` | boilerplate | Shared |
| `/language_ecosystem_boilerplate_templates/` | framework_template | Shared |
| `/best-practices/` | best_practice | Shared |
| `/templates/` | template | Shared |
| `/automated_workspace_population/` | workspace_population_rule | Shared |
| `.kiro/specs/` | design_analysis_example | Planner |
| `/docs/analysis/` | design_analysis | Planner |
| `/examples/` | example | Coder |
| `/rust-auto-correction/` | auto_correction_logic | Coder |

### Instruction Templates

Each file type has an associated instruction template:

- **boilerplate**: "Generate files following the boilerplate conventions shown in: {path}"
- **framework_template**: "Generate framework-specific boilerplates using the structural rules in: {path}"
- **best_practice**: "Explain and enforce the best-practice rules described in: {path}"
- **example**: "Generate similar code following the example patterns in: {path}"
- **template**: "Use this file as a template for structuring similar files: {path}"
- **design_analysis_example**: "Learn how to break down user requests into requirements, design, and tasks based on the example in: {path}"
- **design_analysis**: "Generate requirements, analysis breakdowns, and architectural steps following: {path}"
- **workspace_population_rule**: "Follow these rules when generating new project structures: {path}"
- **auto_correction_logic**: "Apply auto-correction rules and logical transformations defined in: {path}"
- **unknown**: "Review and categorize this file: {path}"

## Split-Mode Datasets

Split-mode is designed for training specialized AI models for different roles.

### When to Use Split Mode

Use split-mode when you want to:

- Train separate models for planning vs. coding tasks
- Create specialized datasets for different AI agent roles
- Maintain a shared knowledge base used by multiple models
- Fine-tune models with role-specific examples

### Category Breakdown

**Shared Dataset** (`shared.jsonl`):

- Universal knowledge applicable to both planning and coding
- Best practices, coding standards, conventions
- Boilerplates and project templates
- Framework-specific templates
- Workspace setup rules

**Planner Dataset** (`planner.jsonl`):

- Requirements analysis and specification
- Design documents and architecture
- Feature breakdowns and task planning
- Analysis examples from `.kiro/specs/`

**Coder Dataset** (`coder.jsonl`):

- Code examples and implementations
- Auto-correction rules and transformations
- Implementation patterns
- Code generation logic

### Unknown Files

Files classified as "unknown" are excluded from all datasets in split mode. Review the `unknown_report.json` to identify these files and update your classification rules if needed.

## Examples

### Example 1: Basic Dataset Generation

```bash
# Generate dataset from current workspace
wst dataset-builder

# Output:
# - training-data.jsonl (all examples)
# - unknown_report.json (unclassified content)
```

### Example 2: Custom Configuration

Create `dataset-config.yaml`:

```yaml
allowlist:
  - "boilerplates/"
  - "best-practices/"
  - "custom-examples/"

ignore_extensions:
  - ".log"
  - ".tmp"

classification_rules:
  - pattern: "/custom-examples/"
    file_type: "example"

instruction_templates:
  example: "Follow these patterns when generating code: {path}"
```

Run with configuration:

```bash
wst dataset-builder --config dataset-config.yaml --verbose
```

### Example 3: Split-Mode for Specialized Models

```bash
# Generate three separate datasets
wst dataset-builder --split-mode --verbose

# Output:
# - shared.jsonl (2,450 entries)
# - planner.jsonl (180 entries)
# - coder.jsonl (320 entries)
# - unknown_report.json
```

### Example 4: External Directory Scanning

```bash
# Scan a different workspace
wst dataset-builder /path/to/other/workspace \
  --output-dir ./datasets/other-workspace \
  --verbose

# Output files will be in ./datasets/other-workspace/
```

### Example 5: CI/CD Integration

```yaml
# .github/workflows/generate-datasets.yml
name: Generate Training Datasets

on:
  push:
    branches: [main]
    paths:
      - 'boilerplates/**'
      - 'best-practices/**'
      - 'examples/**'

jobs:
  generate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      
      - name: Build dataset-builder
        run: |
          cd automation
          cargo build --release
      
      - name: Generate datasets
        run: |
          ./automation/target/release/wst dataset-builder \
            --split-mode \
            --output-dir ./datasets \
            --verbose
      
      - name: Upload datasets
        uses: actions/upload-artifact@v3
        with:
          name: training-datasets
          path: datasets/*.jsonl
```

## Extensibility

### Adding New File Types

To add a new file type:

1. Create a configuration file with a new classification rule:

```yaml
classification_rules:
  - pattern: "/my-custom-dir/"
    file_type: "custom_type"

instruction_templates:
  custom_type: "Custom instruction for {path}"
```

1. Run with the configuration:

```bash
wst dataset-builder --config custom-config.yaml
```

### Custom Instruction Templates

Customize instruction templates to match your training objectives:

```yaml
instruction_templates:
  boilerplate: "You are a code generator. Generate production-ready code following the patterns in: {path}"
  best_practice: "You are a code reviewer. Enforce the standards described in: {path}"
  example: "You are a coding assistant. Learn from the example in: {path}"
```

### Extending for New Categories (Split Mode)

To add a new category in split mode, you would need to:

1. Modify the source code to add a new `DatasetCategory` variant
2. Update the `from_file_type()` mapping
3. Add the new filename in `filename()` method
4. Recompile the tool

This is an advanced use case. For most scenarios, the three default categories (shared, planner, coder) are sufficient.

## Security

The Dataset Builder implements strict security constraints:

### No Code Execution

- Files are never executed or evaluated
- All content is treated as plain text
- No dynamic module loading or code interpretation

### Filesystem Isolation

- Symbolic links are not followed (prevents access outside workspace)
- All paths are validated to be within workspace root
- Path traversal attacks are prevented

### No Network Access

- The tool performs no network operations
- All processing is purely local

### Resource Limits

- Large files (> 10 MB) trigger warnings but are still processed
- Memory usage is proportional to individual file sizes, not total workspace size

### Error Handling

- Individual file read errors don't stop the entire scan
- Invalid UTF-8 content is handled with lossy conversion
- Write errors fail fast with clear error messages

## Troubleshooting

### Issue: Configuration file not found

**Error:** `Configuration file not found: config.yaml`

**Solution:** Ensure the path to the configuration file is correct and the file exists.

```bash
# Use absolute path
wst dataset-builder --config /full/path/to/config.yaml

# Or relative path from current directory
wst dataset-builder --config ./config.yaml
```

### Issue: Invalid YAML/TOML syntax

**Error:** `Invalid YAML syntax: ...`

**Solution:** Validate your configuration file syntax:

```bash
# For YAML, use a validator
yamllint config.yaml

# For TOML, use a validator
taplo check config.toml
```

### Issue: Extensions must start with dot

**Error:** `Invalid extension 'log': extensions must start with a dot`

**Solution:** Add a dot prefix to all extensions:

```yaml
# Wrong
ignore_extensions:
  - "log"

# Correct
ignore_extensions:
  - ".log"
```

### Issue: No files found

**Output:** `Total entries: 0`

**Possible causes:**

1. Target directory is empty or doesn't contain allowlisted directories
2. All files have ignored extensions
3. Blocklist is too broad

**Solution:** Use verbose mode to see what's happening:

```bash
wst dataset-builder --verbose
```

Check the unknown_report.json to see if directories are being classified as unknown.

### Issue: Too many unknown files

**Symptom:** Large number of files in `unknown_report.json`

**Solution:** Add classification rules for these files:

```yaml
classification_rules:
  - pattern: "/your-directory/"
    file_type: "example"  # or appropriate type
```

### Issue: Large file warnings

**Warning:** `Warning: Large file detected (15.23 MB): path/to/file`

**Explanation:** This is informational. Files larger than 10 MB trigger warnings but are still processed.

**Solution:** If you want to exclude large files, add them to the blocklist or ignore their extensions.

### Issue: Permission denied

**Error:** `Failed to read file: Permission denied`

**Solution:** Ensure you have read permissions for the target directory:

```bash
# On Unix-like systems
chmod -R +r /path/to/workspace

# Or run with appropriate permissions
sudo wst dataset-builder /path/to/workspace
```

### Issue: Out of memory

**Symptom:** Process crashes or system becomes unresponsive

**Possible causes:**

1. Scanning a very large workspace (> 100,000 files)
2. Many very large files (> 100 MB each)

**Solution:**

1. Use a more specific target directory
2. Add large directories to the blocklist
3. Increase system memory or use a machine with more RAM

### Issue: Inconsistent output between runs

**Symptom:** Running the same command twice produces different results

**Possible causes:**

1. Files were modified between runs
2. Timestamps are different (expected behavior)

**Solution:** This is normal behavior. The tool generates fresh timestamps for each run. If file content hasn't changed, the `id` (SHA1 hash) will be the same.

## Performance Considerations

### Scalability

The Dataset Builder is designed to handle:

- **10,000 files**: < 500 MB memory, < 30 seconds
- **20,000 files**: < 1 GB memory, < 60 seconds
- **Typical workspace (1,000-5,000 files)**: < 60 seconds

### Optimization Tips

1. **Use specific target directories** instead of scanning entire filesystem
2. **Add unnecessary directories to blocklist** to skip them entirely
3. **Use appropriate ignore_extensions** to skip binary and generated files
4. **Run on SSD** for faster file I/O
5. **Use verbose mode** only when debugging (reduces output overhead)

## Additional Resources

- [Main README](README.md) - Overview of all workspace tools
- [Build Instructions](BUILD.md) - How to build from source
- [Requirements Document](.kiro/specs/dataset-builder/requirements.md) - Detailed requirements
- [Design Document](.kiro/specs/dataset-builder/design.md) - Technical design and architecture
