# Migration Guide: Converting to Snapshot Testing

## Overview

This guide provides step-by-step instructions for converting existing assertion-based tests to snapshot-based tests. The migration is designed to be gradual, allowing old and new tests to coexist during the transition.

## Table of Contents

1. [Why Migrate to Snapshot Testing](#why-migrate-to-snapshot-testing)
2. [Before You Start](#before-you-start)
3. [Conversion Workflow](#conversion-workflow)
4. [Common Patterns](#common-patterns)
5. [Normalization Guide](#normalization-guide)
6. [Troubleshooting](#troubleshooting)
7. [Best Practices](#best-practices)

## Why Migrate to Snapshot Testing

### Benefits

**Comprehensive Coverage**:

- Captures complete output automatically
- Detects unexpected changes
- No need to write explicit assertions for every field

**Easier Maintenance**:

- Less code to write and maintain
- Visual diffs make changes easy to review
- Approval workflow is faster than updating assertions

**Better Change Detection**:

- Catches formatting changes
- Detects new warnings or messages
- Identifies whitespace changes

**Improved Review Process**:

- `cargo insta review` provides visual diffs
- Easy to approve or reject changes
- Clear audit trail of what changed

### When to Use Snapshot Testing

**Good Candidates**:

- ✅ CLI output verification
- ✅ File content verification
- ✅ Structured output (JSON, YAML)
- ✅ Error messages
- ✅ Generated code
- ✅ Directory structures

**Not Recommended**:

- ❌ Tests with truly random output
- ❌ Performance benchmarks
- ❌ Tests requiring specific assertions (use both)
- ❌ Tests with external API calls (mock first)

## Before You Start

### Prerequisites

1. **Install cargo-insta**:

   ```bash
   cargo install cargo-insta
   ```

2. **Verify snapshot infrastructure**:

   ```bash
   cargo test --test workspace_extension_test
   ```

3. **Understand the workflow**:
   - Write test with `assert_command_snapshot()`
   - Run test (fails with "No snapshot found")
   - Review snapshot with `cargo insta review`
   - Approve if correct
   - Re-run test (passes)

### Project Setup

Ensure your project has:

- `insta` dependency in `Cargo.toml`
- `tests/snapshots/` directory (created automatically)
- `E2ETestWorkspace` with snapshot extensions

## Conversion Workflow

### Step-by-Step Process

#### Step 1: Identify Test to Convert

Choose a test that:

- Has predictable output
- Is relatively simple
- Doesn't have complex state management

**Example**:

```rust
// Good candidate
#[test]
fn test_version_output() {
    let output = run_command(&["--version"]);
    assert_eq!(output.exit_code, 0);
    assert!(output.stdout.contains("wst"));
}

// Not ideal (too complex for first conversion)
#[test]
fn test_complex_workflow_with_state() {
    // Multiple commands, state management, etc.
}
```

#### Step 2: Understand What the Test Validates

Document:

- What command is being tested
- What output is expected
- What edge cases are covered
- Any special considerations

#### Step 3: Write the Snapshot Test

**Before**:

```rust
#[test]
fn test_version_output() {
    let output = run_command(&["--version"]);
    assert_eq!(output.exit_code, 0);
    assert!(output.stdout.contains("wst"));
    assert!(output.stdout.contains("version"));
}
```

**After**:

```rust
#[test]
fn test_version_output() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("version_output", &["--version"]);
}
```

**Key Changes**:

- Create `E2ETestWorkspace` instance
- Call `init()` to set up workspace
- Replace all assertions with single `assert_command_snapshot()` call
- Choose descriptive snapshot name

#### Step 4: Run the Test

```bash
cargo test test_version_output
```

**Expected Output**:

```
---- test_version_output stdout ----
No snapshot found for 'version_output'.

Run `cargo insta review` to review and approve the snapshot.
```

This is normal! The test creates a pending snapshot.

#### Step 5: Review the Snapshot

```bash
cargo insta review
```

**Interactive Review**:

- Shows the captured output
- Displays exit code, stdout, stderr
- Allows you to approve or reject

**What to Check**:

- Exit code is correct
- Output matches expectations
- Normalization was applied correctly
- No sensitive data in snapshot

#### Step 6: Approve the Snapshot

In the review interface:

- Press `a` to approve
- Press `r` to reject
- Press `s` to skip

**After Approval**:

- Snapshot file created in `tests/snapshots/`
- File named: `<module_name>__<test_name>.snap`

#### Step 7: Verify the Test Passes

```bash
cargo test test_version_output
```

**Expected Output**:

```
test test_version_output ... ok
```

#### Step 8: Commit Both Test and Snapshot

```bash
git add tests/snapshot_conversion_examples.rs
git add tests/snapshots/snapshot_conversion_examples__version_output.snap
git commit -m "Convert test_version_output to snapshot testing"
```

**Important**: Always commit snapshot files!

#### Step 9: Remove Old Test (Optional)

Once the new test is verified:

- Remove the old assertion-based test
- Or keep both temporarily for comparison

#### Step 10: Repeat for More Tests

Start with simple tests, gradually move to more complex ones.

## Common Patterns

### Pattern 1: Simple CLI Output

**Before**:

```rust
#[test]
fn test_help_output() {
    let output = run_command(&["--help"]);
    assert_eq!(output.exit_code, 0);
    assert!(output.stdout.contains("Usage:"));
    assert!(output.stdout.contains("Options:"));
}
```

**After**:

```rust
#[test]
fn test_help_output() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("help_output", &["--help"]);
}
```

### Pattern 2: Command with Arguments

**Before**:

```rust
#[test]
fn test_list_command() {
    let output = run_command(&["list", "--format", "json"]);
    assert_eq!(output.exit_code, 0);
    assert!(output.stdout.starts_with("["));
}
```

**After**:

```rust
#[test]
fn test_list_command() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.create_file("test-data.txt", "sample");
    workspace.assert_command_snapshot("list_json", &["list", "--format", "json"]);
}
```

### Pattern 3: Error Output

**Before**:

```rust
#[test]
fn test_invalid_command() {
    let output = run_command(&["invalid"]);
    assert_ne!(output.exit_code, 0);
    assert!(output.stderr.contains("error"));
}
```

**After**:

```rust
#[test]
fn test_invalid_command() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("invalid_command_error", &["invalid"]);
}
```

### Pattern 4: Multiple Assertions

**Before**:

```rust
#[test]
fn test_init_command() {
    let output = run_command(&["init", "--name", "test"]);
    assert_eq!(output.exit_code, 0);
    assert!(output.stdout.contains("Initialized"));
    assert!(output.stdout.contains("test"));
    assert!(output.stderr.is_empty());
}
```

**After**:

```rust
#[test]
fn test_init_command() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("init_command", &["init", "--name", "test"]);
}
```

### Pattern 5: File Existence Check

**Before**:

```rust
#[test]
fn test_generate_file() {
    let output = run_command(&["generate", "config"]);
    assert_eq!(output.exit_code, 0);
    assert!(workspace.file_exists("config.toml"));
}
```

**After**:

```rust
#[test]
fn test_generate_file() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("generate_config", &["generate", "config"]);
    // File existence can still be checked separately
    assert!(workspace.file_exists("config.toml"));
    // Or use file snapshots (Phase 2)
}
```

## Normalization Guide

### Default Normalization Rules

The snapshot system automatically normalizes volatile data:

#### 1. ISO 8601 Timestamps

**Input**:

```
Created at 2024-11-18T10:30:00Z
Updated: 2024-11-18T10:30:00.123Z
```

**Output**:

```
Created at [timestamp]
Updated: [timestamp]
```

**Pattern**: `\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z?`

#### 2. UUIDs

**Input**:

```
ID: 550e8400-e29b-41d4-a716-446655440000
Request ID: a1b2c3d4-e5f6-7890-abcd-ef1234567890
```

**Output**:

```
ID: [uuid]
Request ID: [uuid]
```

**Pattern**: `[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}`

#### 3. Unix Home Paths

**Input**:

```
/home/username/project/file.txt
/Users/username/workspace/src/main.rs
```

**Output**:

```
[home]/project/file.txt
[home]/workspace/src/main.rs
```

**Pattern**: `/(?:home|Users)/[^/\s]+`

#### 4. Windows Home Paths

**Input**:

```
C:\Users\username\project\file.txt
```

**Output**:

```
[home]\project\file.txt
```

**Pattern**: `C:\\Users\\[^\\]+`

#### 5. Temp Directories

**Input**:

```
/tmp/rust_temp_abc123
/tmp/test_workspace_xyz789
```

**Output**:

```
[temp]
[temp]
```

**Pattern**: `/tmp/[a-zA-Z0-9_-]+`

### Verifying Normalization

When reviewing snapshots:

1. **Check for volatile data**:
   - Look for `[timestamp]` instead of actual timestamps
   - Look for `[uuid]` instead of actual UUIDs
   - Look for `[home]` instead of user paths
   - Look for `[temp]` instead of temp directories

2. **Verify readability**:
   - Snapshot should still be human-readable
   - Placeholders should be clear
   - Context should be preserved

3. **Test stability**:
   - Run test multiple times
   - Should pass consistently
   - No flaky failures due to timestamps/UUIDs

### Custom Normalization (Phase 2)

For test-specific volatile data:

```rust
// Future enhancement
let mut normalizer = Normalizer::new();
normalizer.add_rule(r"port: \d+", "port: [PORT]", "Port numbers");
normalizer.add_rule(r"pid: \d+", "pid: [PID]", "Process IDs");
workspace.assert_command_snapshot_with_normalizer(
    "custom_normalized",
    &["status"],
    &normalizer
);
```

## Troubleshooting

### Issue: Test Fails with "No snapshot found"

**Cause**: First time running the test

**Solution**:

1. Run `cargo insta review`
2. Review and approve the snapshot
3. Re-run the test

### Issue: Test Fails with Snapshot Mismatch

**Cause**: Output changed since snapshot was created

**Solution**:

1. Run `cargo insta review` to see the diff
2. If change is intentional: approve
3. If change is a bug: fix the code
4. Re-run the test

### Issue: Timestamp Not Normalized

**Cause**: Timestamp format doesn't match regex

**Solution**:

- Check timestamp format (must be ISO 8601)
- Verify format: `YYYY-MM-DDTHH:MM:SSZ`
- Add custom normalization rule if needed

### Issue: UUID Not Normalized

**Cause**: UUID format doesn't match regex

**Solution**:

- Check UUID format (must be lowercase with hyphens)
- Format: `8-4-4-4-12` hex digits
- Add custom rule for uppercase UUIDs if needed

### Issue: Path Not Normalized

**Cause**: Path doesn't start with expected prefix

**Solution**:

- Check if path starts with `/home/` or `C:\Users\`
- Verify path separator (`/` vs `\`)
- Add custom rule for other path patterns

### Issue: Snapshot Contains Sensitive Data

**Cause**: Normalization didn't catch sensitive data

**Solution**:

1. **DO NOT** approve the snapshot
2. Add normalization rule for sensitive data
3. Re-run test to regenerate snapshot
4. Verify sensitive data is redacted
5. Then approve

**Example**:

```rust
// Add security-focused normalization
normalizer.add_rule(
    r"api[_-]?key[\s:=]+[^\s]+",
    "api_key: [REDACTED]",
    "API keys"
);
```

### Issue: Test is Flaky

**Cause**: Output contains non-deterministic data

**Solution**:

1. Identify the volatile data
2. Add normalization rule
3. If data is truly random, consider mocking
4. Re-run test multiple times to verify stability

### Issue: Snapshot File Not Found in Git

**Cause**: Forgot to commit snapshot file

**Solution**:

```bash
git add tests/snapshots/*.snap
git commit -m "Add missing snapshot files"
```

**Prevention**: Always commit snapshots with tests

### Issue: Merge Conflict in Snapshot

**Cause**: Multiple developers changed same test

**Solution**:

1. Delete the snapshot file
2. Run the test to regenerate
3. Review and approve
4. Commit the resolved snapshot

## Best Practices

### 1. Start Simple

- Begin with simple, isolated tests
- Avoid complex tests for initial conversions
- Build confidence with easy wins

### 2. One Test at a Time

- Convert one test completely before moving to the next
- Verify each conversion works
- Don't rush the process

### 3. Review Snapshots Carefully

- Always review snapshots before approving
- Check for sensitive data
- Verify normalization was applied
- Ensure output is correct

### 4. Keep Old Tests Temporarily

- Don't delete old tests immediately
- Run both old and new tests in parallel
- Remove old tests once new ones are verified

### 5. Commit Snapshots with Tests

- Always commit snapshot files
- Include snapshots in the same commit as tests
- Don't gitignore `.snap` files

### 6. Document Special Cases

- Add comments for tests with custom normalization
- Document why certain patterns are normalized
- Explain any non-obvious test setup

### 7. Use Descriptive Snapshot Names

```rust
// ❌ Bad: Generic name
workspace.assert_command_snapshot("test1", &["--version"]);

// ✅ Good: Descriptive name
workspace.assert_command_snapshot("version_output_with_build_info", &["--version"]);
```

### 8. Group Related Tests

```rust
// Group tests by feature
mod version_tests {
    #[test]
    fn test_version_short() { ... }
    
    #[test]
    fn test_version_verbose() { ... }
}
```

### 9. Test Normalization

- Run tests multiple times to verify stability
- Check that normalized values don't cause failures
- Verify snapshots are readable

### 10. Update Documentation

- Document conversion progress
- Update test documentation
- Share learnings with team

## Migration Strategy

### Phase 1: Foundation (Current)

**Goal**: Convert 2-3 simple tests

**Tasks**:

- ✅ Set up snapshot infrastructure
- ✅ Create example conversions
- ✅ Document conversion process
- ⏳ Convert simple CLI tests

**Success Criteria**:

- Tests run with snapshots
- `cargo insta review` works
- Team understands workflow

### Phase 2: File System Support (Next)

**Goal**: Convert tests with file generation

**Tasks**:

- Implement file snapshots
- Convert file generation tests
- Add file format validation

**Success Criteria**:

- File snapshots work
- Directory structure captured
- Validation catches errors

### Phase 3: Full Migration (Future)

**Goal**: Convert all remaining tests

**Tasks**:

- Convert integration tests
- Convert end-to-end tests
- Convert generator tests
- Remove obsolete helpers

**Success Criteria**:

- 100% test migration
- All tests passing
- Documentation complete

## Examples

### Example 1: Simple Conversion

**Before**:

```rust
#[test]
fn test_version() {
    let output = run_command(&["--version"]);
    assert_eq!(output.exit_code, 0);
    assert!(output.stdout.contains("wst"));
}
```

**After**:

```rust
#[test]
fn test_version() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("version", &["--version"]);
}
```

**Snapshot** (`tests/snapshots/examples__version.snap`):

```yaml
---
source: tests/snapshot_conversion_examples.rs
expression: output
---
Exit Code: 0

--- STDOUT ---
wst 1.0.0

--- STDERR ---
```

### Example 2: With Normalization

**Before**:

```rust
#[test]
fn test_create_project() {
    let output = run_command(&["create", "--name", "test"]);
    assert_eq!(output.exit_code, 0);
    // Can't assert on exact output due to timestamps
    assert!(output.stdout.contains("Created"));
}
```

**After**:

```rust
#[test]
fn test_create_project() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("create_project", &["create", "--name", "test"]);
}
```

**Snapshot**:

```yaml
---
source: tests/snapshot_conversion_examples.rs
expression: output
---
Exit Code: 0

--- STDOUT ---
✓ Project created successfully
  Name: test
  ID: [uuid]
  Created: [timestamp]
  Path: [home]/test

--- STDERR ---
```

### Example 3: Error Handling

**Before**:

```rust
#[test]
fn test_invalid_name() {
    let output = run_command(&["create", "--name", ""]);
    assert_ne!(output.exit_code, 0);
    assert!(output.stderr.contains("error"));
    assert!(output.stderr.contains("name"));
}
```

**After**:

```rust
#[test]
fn test_invalid_name() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("invalid_name_error", &["create", "--name", ""]);
}
```

**Snapshot**:

```yaml
---
source: tests/snapshot_conversion_examples.rs
expression: output
---
Exit Code: 1

--- STDOUT ---

--- STDERR ---
error: Project name cannot be empty
  
  Usage: wst create --name <NAME>
```

## Summary

Snapshot testing provides:

- ✅ Comprehensive output capture
- ✅ Easier maintenance
- ✅ Better change detection
- ✅ Improved review process
- ✅ Automatic normalization
- ✅ Visual diffs

Follow this guide to:

1. Convert tests gradually
2. Review snapshots carefully
3. Use normalization effectively
4. Maintain test quality

For questions or issues, refer to:

- Design document: `.kiro/specs/regression-testing-system/design.md`
- Requirements: `.kiro/specs/regression-testing-system/requirements.md`
- Examples: `automation/tests/snapshot_conversion_examples.rs`


---

## Phase 2: File Snapshot Migration Guide

### Overview

File snapshots extend snapshot testing to capture generated files and directory structures. This is essential for testing code generation, project scaffolding, and other file-producing workflows.

### When to Use File Snapshots

**Good Candidates**:

- ✅ Code generation tests
- ✅ Project scaffolding tests
- ✅ File generation workflows
- ✅ Directory structure verification
- ✅ Multi-file output validation

**Examples**:

- Entity generation (CRUD endpoints, GraphQL schema, migrations)
- Project creation (metadata, specs, configuration)
- Template-based code generation
- Configuration file generation

### File Snapshot Patterns

#### Pattern 1: Single File Snapshot

**Before**:

```rust
#[test]
fn test_generate_entity() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Generate code
    workspace.run_command(&["generate", "entity", "User"]);
    
    // Manual verification
    let code = workspace.read_file("src/entities/user.rs");
    assert!(code.contains("pub struct User"));
    assert!(code.contains("pub id: String"));
}
```

**After**:

```rust
#[test]
fn test_generate_entity() {
    use automation::testing::assert_file_snapshot;
    
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Generate code
    workspace.run_command(&["generate", "entity", "User"]);
    
    // Snapshot the generated file
    assert_file_snapshot!("generated_user_entity", workspace.path("src/entities/user.rs"));
}
```

**Snapshot** (`tests/snapshots/examples__generated_user_entity.snap`):

```yaml
---
source: tests/snapshot_conversion_examples.rs
expression: content
---
// Generated User entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

impl User {
    pub fn new(name: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            created_at: Utc::now(),
        }
    }
}
```

#### Pattern 2: Directory Structure Snapshot

**Before**:

```rust
#[test]
fn test_project_creation() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Create project
    workspace.run_command(&["create", "project", "test-api"]);
    
    // Manual verification
    assert!(workspace.file_exists("projects/test-api/.kiro/project.json"));
    assert!(workspace.file_exists("projects/test-api/src/main.rs"));
    assert!(workspace.file_exists(".kiro/specs/test-api/requirements.md"));
}
```

**After**:

```rust
#[test]
fn test_project_creation() {
    use automation::testing::assert_dir_snapshot;
    
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Create project
    workspace.run_command(&["create", "project", "test-api"]);
    
    // Snapshot the entire project structure
    assert_dir_snapshot!("created_project_structure", workspace.path("projects/test-api"));
    
    // Snapshot the specifications
    assert_dir_snapshot!("created_project_specs", workspace.path(".kiro/specs/test-api"));
}
```

**Snapshot Output**:

```
📁 projects/test-api/
  📁 .kiro/
    📄 project.json (245 bytes)
      | {
      |   "project": {
      |     "name": "test-api",
      |     "type": "microservice"
      |   }
      | }
  📁 src/
    📄 main.rs (156 bytes)
      | fn main() {
      |     println!("Hello, world!");
      | }
  📄 Cargo.toml (312 bytes)
    | [package]
    | name = "test-api"
    | version = "0.1.0"
```

#### Pattern 3: Multi-Format Generation

**Before**:

```rust
#[test]
fn test_entity_generation() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Generate entity
    workspace.run_command(&["generate", "entity", "User"]);
    
    // Verify multiple files
    assert!(workspace.file_exists("src/handlers/user.rs"));
    assert!(workspace.file_exists("schema/user.graphql"));
    assert!(workspace.file_exists("migrations/001_create_users.sql"));
    
    // Manual content checks
    let crud = workspace.read_file("src/handlers/user.rs");
    assert!(crud.contains("create_user"));
}
```

**After**:

```rust
#[test]
fn test_entity_generation() {
    use automation::testing::assert_dir_snapshot;
    
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Generate entity
    workspace.run_command(&["generate", "entity", "User"]);
    
    // Snapshot each component
    assert_dir_snapshot!("entity_handlers", workspace.path("src/handlers"));
    assert_dir_snapshot!("entity_schema", workspace.path("schema"));
    assert_dir_snapshot!("entity_migrations", workspace.path("migrations"));
}
```

### File Format Validation

File snapshots automatically validate file formats during capture:

#### Supported Formats

- **JSON**: Validates syntax, reports errors
- **YAML**: Validates syntax, reports errors
- **SQL**: Basic syntax validation
- **GraphQL**: Schema validation
- **Rust**: Syntax validation (if enabled)

#### Validation in Snapshots

When a file has validation errors, they appear in the snapshot:

```
📄 config.json (245 bytes)
  ✗ Validation Error: Invalid JSON: expected value at line 2 column 5
  | {
  |   "key": invalid
  | }
```

#### Disabling Validation

If validation is too strict:

```rust
// Capture without validation
let snapshot = FileSystemSnapshot::capture_with_validation(root, false)?;
```

### Normalization for Generated Code

Generated code often contains volatile data that needs normalization:

#### Common Patterns

**Generated UUIDs**:

```rust
// Input
id: "550e8400-e29b-41d4-a716-446655440000"

// Output (normalized)
id: "[uuid]"
```

**Generated Timestamps**:

```rust
// Input
created_at: "2024-11-18T10:30:00Z"

// Output (normalized)
created_at: "[timestamp]"
```

**Generated Paths**:

```rust
// Input
path: "/home/user/projects/test-api"

// Output (normalized)
path: "[home]/projects/test-api"
```

#### Custom Normalization for Generated Code

```rust
#[test]
fn test_generate_entity_with_normalization() {
    use automation::testing::{assert_file_snapshot_with_normalizer, Normalizer};
    
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Generate code
    workspace.run_command(&["generate", "entity", "User"]);
    
    // Create normalizer with custom rules
    let mut normalizer = Normalizer::new();
    let _ = normalizer.add_rule(
        r#"id: "[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}""#,
        r#"id: "[uuid]""#,
        "Generated UUIDs"
    );
    
    // Snapshot with custom normalization
    assert_file_snapshot_with_normalizer!(
        "generated_user_entity",
        workspace.path("src/entities/user.rs"),
        normalizer
    );
}
```

### Troubleshooting File Snapshots

#### Issue: Snapshot Too Large

**Cause**: Capturing too many files or large files

**Solution**:

1. Use glob patterns to filter files (future enhancement)
2. Snapshot subdirectories separately
3. Exclude binary files or large assets

**Example**:

```rust
// Instead of capturing entire project
assert_dir_snapshot!("entire_project", workspace.path("projects/test-api"));

// Capture specific directories
assert_dir_snapshot!("project_src", workspace.path("projects/test-api/src"));
assert_dir_snapshot!("project_specs", workspace.path(".kiro/specs/test-api"));
```

#### Issue: Validation Errors in Snapshot

**Cause**: Generated file has syntax errors

**Solution**:

1. Fix the code generation logic
2. Verify generated code is valid
3. Re-run test to regenerate snapshot
4. Review and approve

**Example**:

```
📄 config.json (245 bytes)
  ✗ Validation Error: Invalid JSON: expected value at line 2 column 5
```

This indicates the generated JSON is malformed. Fix the generator before approving.

#### Issue: Binary Files in Snapshot

**Cause**: Generated binary files (images, archives, etc.)

**Solution**:

Binary files are automatically handled:

```
📄 image.png (1.2 MB)
  [hash: a1b2c3d4e5f6...]
```

Large binary files are stored as hashes to avoid snapshot bloat.

#### Issue: Paths Not Normalized

**Cause**: Generated paths don't match normalization patterns

**Solution**:

Add custom normalization rules:

```rust
let mut normalizer = Normalizer::new();
let _ = normalizer.add_rule(
    r"/home/[^/]+/projects",
    "[home]/projects",
    "Project paths"
);
```

### Best Practices for File Snapshots

#### 1. Snapshot Incrementally

Don't snapshot the entire project at once:

```rust
// ❌ Too broad
assert_dir_snapshot!("entire_project", workspace.path("."));

// ✅ Better: Snapshot by component
assert_dir_snapshot!("generated_code", workspace.path("src"));
assert_dir_snapshot!("generated_specs", workspace.path(".kiro/specs"));
assert_dir_snapshot!("generated_config", workspace.path(".kiro"));
```

#### 2. Use Descriptive Names

```rust
// ❌ Generic
assert_dir_snapshot!("output", workspace.path("src"));

// ✅ Descriptive
assert_dir_snapshot!("entity_crud_handlers", workspace.path("src/handlers"));
assert_dir_snapshot!("entity_graphql_schema", workspace.path("schema"));
```

#### 3. Validate File Formats

Ensure generated files are valid:

```rust
// Validation happens automatically during snapshot capture
// Check snapshot output for validation results
assert_dir_snapshot!("generated_config", workspace.path(".kiro"));
// If validation errors appear, fix the generator
```

#### 4. Handle Volatile Data

Always normalize generated IDs and timestamps:

```rust
// Use custom normalizer for generated code
let mut normalizer = Normalizer::new();
// Add rules for generated patterns
assert_file_snapshot_with_normalizer!(
    "generated_entity",
    path,
    normalizer
);
```

#### 5. Test Stability

Run tests multiple times to ensure stability:

```bash
# Run test multiple times
for i in {1..5}; do
    cargo test test_entity_generation || break
done
```

If tests fail intermittently, add more normalization rules.

### Migration Checklist

- [ ] Identify file generation tests
- [ ] Understand what files are generated
- [ ] Plan snapshot strategy (single file vs. directory)
- [ ] Add normalization rules for volatile data
- [ ] Convert test to use `assert_file_snapshot!()` or `assert_dir_snapshot!()`
- [ ] Run test to generate initial snapshot
- [ ] Review snapshot for:
  - [ ] Correct file structure
  - [ ] Valid file formats
  - [ ] Normalized volatile data
  - [ ] No sensitive data
- [ ] Approve snapshot
- [ ] Verify test passes
- [ ] Commit test and snapshot
- [ ] Document any special considerations

### Examples

#### Example 1: Entity Generation

**Test**:

```rust
#[test]
fn test_entity_addition_workflow() {
    use automation::testing::assert_dir_snapshot;
    
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Generate entity
    workspace.run_command(&["generate", "entity", "User"]);
    
    // Snapshot generated files
    assert_dir_snapshot!("entity_metadata", workspace.path(".kiro/specs/test-api/entities"));
    assert_dir_snapshot!("entity_handlers", workspace.path("src/handlers"));
    assert_dir_snapshot!("entity_schema", workspace.path("schema"));
    assert_dir_snapshot!("entity_migrations", workspace.path("migrations"));
}
```

#### Example 2: Project Creation

**Test**:

```rust
#[test]
fn test_project_creation_workflow() {
    use automation::testing::assert_dir_snapshot;
    
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Create project
    workspace.run_command(&["create", "project", "test-api"]);
    
    // Snapshot project structure
    assert_dir_snapshot!("project_structure", workspace.path("projects/test-api"));
    assert_dir_snapshot!("project_specs", workspace.path(".kiro/specs/test-api"));
}
```

#### Example 3: Code Generation with Normalization

**Test**:

```rust
#[test]
fn test_code_generation_workflow() {
    use automation::testing::{assert_file_snapshot_with_normalizer, Normalizer};
    
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Generate code
    workspace.run_command(&["generate", "entity", "Product"]);
    
    // Create normalizer
    let mut normalizer = Normalizer::new();
    let _ = normalizer.add_rule(
        r#"id: "[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}""#,
        r#"id: "[uuid]""#,
        "Generated UUIDs"
    );
    
    // Snapshot with normalization
    assert_file_snapshot_with_normalizer!(
        "generated_product_entity",
        workspace.path("src/entities/product.rs"),
        normalizer
    );
}
```

### Performance Tips

#### 1. Snapshot Only What Matters

```rust
// ❌ Snapshots entire project (slow)
assert_dir_snapshot!("project", workspace.path("."));

// ✅ Snapshots specific directories (fast)
assert_dir_snapshot!("generated_code", workspace.path("src"));
```

#### 2. Use Separate Snapshots for Large Outputs

```rust
// ❌ One large snapshot
assert_dir_snapshot!("everything", workspace.path("."));

// ✅ Multiple focused snapshots
assert_dir_snapshot!("code", workspace.path("src"));
assert_dir_snapshot!("specs", workspace.path(".kiro/specs"));
assert_dir_snapshot!("config", workspace.path(".kiro"));
```

#### 3. Exclude Large Files

```rust
// Future enhancement: glob pattern support
// For now, snapshot subdirectories that don't contain large files
assert_dir_snapshot!("source_code", workspace.path("src"));
// Don't snapshot node_modules, target/, etc.
```

### Summary

File snapshots enable:

- ✅ Complete file structure verification
- ✅ Multi-file output validation
- ✅ Format validation (JSON, YAML, SQL, GraphQL)
- ✅ Automatic normalization of volatile data
- ✅ Easy change detection and approval

Use file snapshots for:

- Code generation tests
- Project scaffolding tests
- File generation workflows
- Directory structure verification
- Multi-file output validation

Follow this guide to:

1. Convert file generation tests
2. Validate generated file formats
3. Normalize volatile data
4. Maintain test quality
5. Ensure reproducibility

