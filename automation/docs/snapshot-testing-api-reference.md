# Snapshot Testing API Reference

## Overview

This document provides detailed reference documentation for the snapshot testing API. For a getting started guide, see [Snapshot Testing Guide](snapshot-testing-guide.md).

## Table of Contents

1. [Macros](#macros)
2. [Structs](#structs)
3. [Functions](#functions)
4. [Configuration](#configuration)
5. [Error Handling](#error-handling)

## Macros

### `assert_snapshot!`

Re-exported from `insta` crate. Asserts that a value matches a snapshot.

**Signature**:

```rust
assert_snapshot!(name, value);
assert_snapshot!(name, value, @"inline snapshot");
```

**Parameters**:

- `name` (string): Unique name for this snapshot
- `value` (any serializable type): Value to snapshot
- `@"inline snapshot"` (optional): Inline snapshot for comparison

**Example**:

```rust
#[test]
fn test_output() {
    let output = "Hello, world!";
    assert_snapshot!("greeting", output);
}
```

**Snapshot File**:

```yaml
---
source: tests/example_test.rs
expression: output
---
Hello, world!
```

### `assert_file_snapshot!`

Asserts that a file's contents match a snapshot with automatic normalization.

**Signature**:

```rust
assert_file_snapshot!(name, path);
```

**Parameters**:

- `name` (string): Unique name for this snapshot
- `path` (string or Path): Path to the file to snapshot

**Example**:

```rust
#[test]
fn test_generated_code() {
    assert_file_snapshot!("generated_entity", "src/entities/user.rs");
}
```

**Features**:

- Automatically reads file contents
- Applies default normalization rules
- Compares against approved snapshot
- Fails if file doesn't exist

### `assert_file_snapshot_with_normalizer!`

Asserts that a file's contents match a snapshot with custom normalization.

**Signature**:

```rust
assert_file_snapshot_with_normalizer!(name, path, normalizer);
```

**Parameters**:

- `name` (string): Unique name for this snapshot
- `path` (string or Path): Path to the file to snapshot
- `normalizer` (Normalizer): Custom normalizer with additional rules

**Example**:

```rust
#[test]
fn test_generated_code_custom_normalization() {
    let mut normalizer = Normalizer::new();
    normalizer.add_rule(
        r"version:\s*\d+\.\d+\.\d+",
        "version: [version]",
        "Version numbers"
    ).expect("Valid regex");
    
    assert_file_snapshot_with_normalizer!(
        "generated_entity",
        "src/entities/user.rs",
        normalizer
    );
}
```

### `assert_dir_snapshot!`

Asserts that a directory structure matches a snapshot with automatic normalization.

**Signature**:

```rust
assert_dir_snapshot!(name, path);
```

**Parameters**:

- `name` (string): Unique name for this snapshot
- `path` (string or Path): Path to the directory to snapshot

**Example**:

```rust
#[test]
fn test_project_structure() {
    assert_dir_snapshot!("project_structure", "projects/test-api");
}
```

**Features**:

- Recursively captures directory tree
- Includes file contents (text files)
- Hashes large binary files
- Applies default normalization rules
- Compares against approved snapshot

### `assert_dir_snapshot_with_normalizer!`

Asserts that a directory structure matches a snapshot with custom normalization.

**Signature**:

```rust
assert_dir_snapshot_with_normalizer!(name, path, normalizer);
```

**Parameters**:

- `name` (string): Unique name for this snapshot
- `path` (string or Path): Path to the directory to snapshot
- `normalizer` (Normalizer): Custom normalizer with additional rules

**Example**:

```rust
#[test]
fn test_project_structure_custom_normalization() {
    let mut normalizer = Normalizer::new();
    normalizer.add_rule(
        r"version:\s*\d+\.\d+\.\d+",
        "version: [version]",
        "Version numbers"
    ).expect("Valid regex");
    
    assert_dir_snapshot_with_normalizer!(
        "project_structure",
        "projects/test-api",
        normalizer
    );
}
```

## Structs

### `CommandOutput`

Represents the output of a CLI command execution.

**Fields**:

```rust
pub struct CommandOutput {
    pub stdout: String,      // Standard output
    pub stderr: String,      // Standard error
    pub exit_code: i32,      // Exit code
}
```

**Methods**:

#### `new(stdout, stderr, exit_code) -> CommandOutput`

Create a new CommandOutput.

**Example**:

```rust
let output = CommandOutput::new(
    "Success!".to_string(),
    "".to_string(),
    0
);
```

#### `to_snapshot_string() -> String`

Format output as a snapshot string.

**Returns**: Formatted string with exit code, stdout, and stderr sections

**Example**:

```rust
let output = CommandOutput::new(
    "Success!".to_string(),
    "Warning".to_string(),
    0
);

let snapshot = output.to_snapshot_string();
// Output:
// Exit Code: 0
//
// --- STDOUT ---
// Success!
//
// --- STDERR ---
// Warning
```

#### `is_success() -> bool`

Check if the command was successful (exit code 0).

**Example**:

```rust
let output = CommandOutput::new("".to_string(), "".to_string(), 0);
assert!(output.is_success());
```

#### `is_failure() -> bool`

Check if the command failed (non-zero exit code).

**Example**:

```rust
let output = CommandOutput::new("".to_string(), "error".to_string(), 1);
assert!(output.is_failure());
```

### `Normalizer`

Manages a collection of normalization rules for snapshot testing.

**Methods**:

#### `new() -> Normalizer`

Create a new normalizer with default rules.

**Default Rules**:

- ISO 8601 timestamps → `[timestamp]`
- UUIDs → `[uuid]`
- Unix home paths → `[home]`
- Windows home paths → `[home]`
- Temp directories → `[temp]`

**Example**:

```rust
let normalizer = Normalizer::new();
let normalized = normalizer.normalize("Created at 2024-11-18T10:30:00Z");
// Result: "Created at [timestamp]"
```

#### `empty() -> Normalizer`

Create an empty normalizer with no rules.

**Example**:

```rust
let normalizer = Normalizer::empty();
// No default rules applied
```

#### `add_rule(pattern, replacement, description) -> Result<(), regex::Error>`

Add a custom normalization rule.

**Parameters**:

- `pattern` (string): Regex pattern to match
- `replacement` (string): Replacement string
- `description` (string): Human-readable description

**Example**:

```rust
let mut normalizer = Normalizer::new();
normalizer.add_rule(
    r"password:\s*\S+",
    "password: [REDACTED]",
    "Passwords"
)?;

let normalized = normalizer.normalize("password: secret123");
// Result: "password: [REDACTED]"
```

#### `normalize(text) -> String`

Apply all normalization rules to text.

**Parameters**:

- `text` (string): Text to normalize

**Returns**: Normalized text with all rules applied

**Example**:

```rust
let normalizer = Normalizer::new();
let output = "User 550e8400-e29b-41d4-a716-446655440000 created at 2024-11-18T10:30:00Z";
let normalized = normalizer.normalize(output);
// Result: "User [uuid] created at [timestamp]"
```

#### `rules() -> &[NormalizationRule]`

Get all normalization rules.

**Returns**: Slice of all rules in the normalizer

**Example**:

```rust
let normalizer = Normalizer::new();
for rule in normalizer.rules() {
    println!("Rule: {}", rule.description());
}
```

### `FileSystemSnapshot`

Captures and represents a directory structure snapshot.

**Methods**:

#### `capture(root) -> Result<FileSystemSnapshot, Error>`

Capture a snapshot of a directory structure.

**Parameters**:

- `root` (Path): Root directory to capture

**Returns**: FileSystemSnapshot containing the captured structure

**Example**:

```rust
let snapshot = FileSystemSnapshot::capture(Path::new("./test-dir"))?;
let snapshot_str = snapshot.to_snapshot_string();
```

#### `capture_with_validation(root, validate) -> Result<FileSystemSnapshot, Error>`

Capture a snapshot with optional file format validation.

**Parameters**:

- `root` (Path): Root directory to capture
- `validate` (bool): Whether to validate file formats

**Example**:

```rust
// Capture without validation
let snapshot = FileSystemSnapshot::capture_with_validation(
    Path::new("./test-dir"),
    false
)?;
```

#### `to_snapshot_string() -> String`

Format the snapshot as a human-readable string.

**Returns**: Formatted string with directory tree and file contents

**Example**:

```rust
let snapshot = FileSystemSnapshot::capture(Path::new("./test-dir"))?;
let snapshot_str = snapshot.to_snapshot_string();
// Output:
// 📁 test-dir/
//   📁 src/
//     📄 main.rs (245 bytes)
//       | fn main() {}
//   📄 README.md (50 bytes)
//     | # Test Project
```

### `NormalizationRule`

Represents a single normalization rule.

**Methods**:

#### `new(pattern, replacement, description) -> Result<NormalizationRule, regex::Error>`

Create a new normalization rule.

**Parameters**:

- `pattern` (string): Regex pattern to match
- `replacement` (string): Replacement string
- `description` (string): Human-readable description

**Example**:

```rust
let rule = NormalizationRule::new(
    r"\d{4}-\d{2}-\d{2}",
    "[date]",
    "Date patterns"
)?;
```

#### `apply(text) -> String`

Apply this rule to text.

**Parameters**:

- `text` (string): Text to apply rule to

**Returns**: Text with rule applied

**Example**:

```rust
let rule = NormalizationRule::new(r"\d+", "[number]", "Numbers")?;
let result = rule.apply("I have 42 apples");
// Result: "I have [number] apples"
```

#### `description() -> &str`

Get the description of this rule.

**Example**:

```rust
let rule = NormalizationRule::new(r"\d+", "[number]", "Numbers")?;
println!("Rule: {}", rule.description()); // Output: "Rule: Numbers"
```

#### `pattern_str() -> &str`

Get the regex pattern as a string.

**Example**:

```rust
let rule = NormalizationRule::new(r"\d+", "[number]", "Numbers")?;
println!("Pattern: {}", rule.pattern_str()); // Output: "Pattern: \d+"
```

#### `replacement() -> &str`

Get the replacement string.

**Example**:

```rust
let rule = NormalizationRule::new(r"\d+", "[number]", "Numbers")?;
println!("Replacement: {}", rule.replacement()); // Output: "Replacement: [number]"
```

## Functions

### `apply_normalization(normalizer, text) -> String`

Apply normalization to text using a normalizer.

**Parameters**:

- `normalizer` (Normalizer): Normalizer with rules to apply
- `text` (string): Text to normalize

**Returns**: Normalized text

**Example**:

```rust
use automation::testing::normalization::{Normalizer, apply_normalization};

let normalizer = Normalizer::new();
let output = "Created at 2024-11-18T10:30:00Z";
let normalized = apply_normalization(&normalizer, output);
// Result: "Created at [timestamp]"
```

### `get_insta_filters(normalizer) -> Vec<(&str, &str)>`

Convert normalizer rules to insta filter tuples.

**Parameters**:

- `normalizer` (Normalizer): Normalizer to convert

**Returns**: Vector of (pattern, replacement) tuples for use with insta

**Example**:

```rust
use automation::testing::normalization::{Normalizer, get_insta_filters};

let normalizer = Normalizer::new();
let filters = get_insta_filters(&normalizer);

insta::with_settings!({filters => filters}, {
    let output = "ID: 550e8400-e29b-41d4-a716-446655440000";
    insta::assert_snapshot!("output", output);
});
```

### `default_normalizer() -> &'static Normalizer`

Get a global default normalizer instance.

**Returns**: Reference to a static default normalizer

**Example**:

```rust
use automation::testing::normalization::default_normalizer;

let normalizer = default_normalizer();
let normalized = normalizer.normalize("Created at 2024-11-18T10:30:00Z");
// Result: "Created at [timestamp]"
```

## Configuration

### insta.yaml

Optional configuration file for insta snapshot testing.

**Location**: `automation/insta.yaml`

**Example**:

```yaml
# Snapshot storage path
snapshot_path: "tests/snapshots"

# Snapshot update behavior
# - "new": Only create new snapshots (default)
# - "always": Always update snapshots
# - "unseen": Update unseen snapshots
snapshot_update: "new"

# Prepend module name to snapshot file names
prepend_module_to_snapshot: true
```

### Environment Variables

**`INSTA_UPDATE`**: Override snapshot update behavior

```bash
# Accept all pending snapshots
INSTA_UPDATE=always cargo test

# Reject all pending snapshots
INSTA_UPDATE=no cargo test
```

## Error Handling

### Common Errors

#### "No snapshot found"

**Cause**: First time running the test

**Solution**:

1. Run `cargo insta review`
2. Review and approve the snapshot
3. Re-run the test

#### "Snapshot mismatch"

**Cause**: Output changed since snapshot was created

**Solution**:

1. Run `cargo insta review` to see the diff
2. If change is intentional: approve
3. If change is a bug: fix the code and re-run

#### "Failed to read file"

**Cause**: File doesn't exist or can't be read

**Solution**:

1. Verify file path is correct
2. Check file permissions
3. Ensure file exists before test runs

#### "Invalid regex pattern"

**Cause**: Regex pattern in normalization rule is invalid

**Solution**:

1. Check regex syntax
2. Test regex pattern separately
3. Use raw strings for backslashes: `r"\d+"`

## Best Practices

### 1. Use Descriptive Snapshot Names

```rust
// ❌ Generic
assert_snapshot!("test1", output);

// ✅ Descriptive
assert_snapshot!("version_with_build_info", output);
```

### 2. Review Snapshots Carefully

Always review snapshots before approving:

```bash
cargo insta review
```

### 3. Commit Snapshots with Tests

```bash
git add tests/snapshot_tests.rs
git add tests/snapshots/snapshot_tests__*.snap
git commit -m "Add snapshot tests"
```

### 4. Use Normalization for Volatile Data

```rust
let mut normalizer = Normalizer::new();
normalizer.add_rule(r"port:\s*\d+", "port: [port]", "Port numbers")?;
```

### 5. Test Stability

Run tests multiple times to ensure they're stable:

```bash
for i in {1..5}; do
    cargo test || break
done
```

## See Also

- [Snapshot Testing Guide](snapshot-testing-guide.md) - Getting started guide
- [Migration Guide](migration-guide.md) - Converting existing tests
- [Normalization Guide](normalization-guide.md) - Advanced normalization
- [insta Documentation](https://insta.rs/) - Official insta documentation
