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
