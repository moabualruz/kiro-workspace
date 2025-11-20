# Snapshot Testing Guide

## Introduction

Snapshot testing is a powerful technique for verifying that your CLI tool's output remains consistent across changes. Instead of writing explicit assertions for every field, snapshot testing captures the complete output and compares it against a reference baseline.

### Why Snapshot Testing?

**Comprehensive Coverage**: Captures everything—stdout, stderr, exit codes, file contents, directory structures—without writing individual assertions.

**Easier Maintenance**: When output changes intentionally, you review the diff and approve it once. No need to update dozens of assertions.

**Better Change Detection**: Automatically catches formatting changes, new warnings, whitespace differences, and other subtle issues that manual assertions might miss.

**Faster Development**: Write tests faster by capturing output instead of manually asserting on each field.

## Quick Start (5 Minutes)

### 1. Install cargo-insta

```bash
cargo install cargo-insta
```

### 2. Write a Snapshot Test

```rust
#[test]
fn test_version_command() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("version_output", &["--version"]);
}
```

### 3. Run the Test

```bash
cargo test test_version_command
```

**Expected output**:

```
---- test_version_command stdout ----
No snapshot found for 'version_output'.

Run `cargo insta review` to review and approve the snapshot.
```

### 4. Review and Approve

```bash
cargo insta review
```

This opens an interactive review where you can:

- See the captured output
- Approve it (press `a`)
- Reject it (press `r`)
- Skip it (press `s`)

### 5. Verify the Test Passes

```bash
cargo test test_version_command
```

**Expected output**:

```
test test_version_command ... ok
```

That's it! You've written your first snapshot test.

## Snapshot Testing Concepts

### What is a Snapshot?

A snapshot is a file containing the expected output of a test. It serves as the reference baseline for future test runs.

**Example snapshot** (`tests/snapshots/integration_tests__version_output.snap`):

```yaml
---
source: tests/integration_tests.rs
expression: output
---
Exit Code: 0

--- STDOUT ---
wst 1.0.0

--- STDERR ---
```

### How Snapshot Testing Works

1. **First Run**: Test captures output and creates a pending snapshot
2. **Review**: Developer reviews the snapshot with `cargo insta review`
3. **Approval**: Developer approves the snapshot (it becomes the baseline)
4. **Future Runs**: Test compares output against the approved snapshot
5. **Changes**: If output changes, test fails and shows the diff
6. **Review Again**: Developer reviews the diff and approves or rejects

### Snapshot Storage

Snapshots are stored in `tests/snapshots/` organized by test module:

```
tests/snapshots/
├── integration_tests/
│   ├── test_version_output.snap
│   ├── test_help_output.snap
│   └── ...
├── end_to_end_workflows_test/
│   ├── test_scaffold_command.snap
│   └── ...
└── ...
```

### Normalization

Snapshot testing automatically normalizes volatile data so tests remain stable:

- **Timestamps**: `2024-11-18T10:30:00Z` → `[timestamp]`
- **UUIDs**: `550e8400-e29b-41d4-a716-446655440000` → `[uuid]`
- **Paths**: `/home/user/project` → `[home]/project`
- **Temp Dirs**: `/tmp/test_abc123` → `[temp]`

This means your tests pass consistently even when timestamps or IDs change.

## Common Patterns

### Pattern 1: CLI Output

Test command-line output:

```rust
#[test]
fn test_help_command() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("help_output", &["--help"]);
}
```

**Snapshot captures**:

- Exit code
- stdout
- stderr

### Pattern 2: Command with Arguments

Test commands with specific arguments:

```rust
#[test]
fn test_list_json_format() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.create_file("test.txt", "sample");
    workspace.assert_command_snapshot("list_json", &["list", "--format", "json"]);
}
```

### Pattern 3: Error Output

Test error messages:

```rust
#[test]
fn test_invalid_command_error() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("invalid_command", &["invalid"]);
}
```

The snapshot captures the error exit code and error message.

### Pattern 4: File Generation

Test that files are generated correctly:

```rust
#[test]
fn test_generate_config() {
    use automation::testing::assert_file_snapshot;
    
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.run_command(&["generate", "config"]);
    
    assert_file_snapshot!("generated_config", workspace.path("config.toml"));
}
```

### Pattern 5: Directory Structure

Test that directory structures are created correctly:

```rust
#[test]
fn test_project_creation() {
    use automation::testing::assert_dir_snapshot;
    
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.run_command(&["create", "project", "test-api"]);
    
    assert_dir_snapshot!("project_structure", workspace.path("projects/test-api"));
}
```

## Approval Workflow

### Understanding the Workflow

1. **Write Test**: Create a test using `assert_command_snapshot()`
2. **Run Test**: `cargo test` (test fails with "No snapshot found")
3. **Review**: `cargo insta review` (interactive review)
4. **Approve**: Press `a` to approve the snapshot
5. **Verify**: `cargo test` (test passes)

### Reviewing Snapshots

When you run `cargo insta review`, you see:

```
Snapshot: version_output

Exit Code: 0

--- STDOUT ---
wst 1.0.0

--- STDERR ---

Accept? (a/r/s) [s]
```

**Options**:

- `a` (approve): Accept this snapshot as the baseline
- `r` (reject): Reject this snapshot (keep the old one)
- `s` (skip): Skip this snapshot for now

### Approving Changes

When output changes and the test fails:

```bash
cargo insta review
```

You see the diff:

```
Snapshot: version_output

--- Expected
+++ Actual
@@ -1,3 +1,3 @@
 Exit Code: 0
 
 --- STDOUT ---
-wst 1.0.0
+wst 1.1.0

Accept? (a/r/s) [s]
```

Review the diff carefully:

- If the change is intentional: press `a` to approve
- If the change is a bug: press `r` to reject, then fix the code

### Batch Approval

To approve all pending snapshots at once:

```bash
cargo insta accept
```

To reject all pending snapshots:

```bash
cargo insta reject
```

**Warning**: Use batch approval carefully! Always review individual snapshots first.

## Normalization Configuration

### Default Normalization Rules

The system automatically normalizes common volatile data:

#### Timestamps

**Pattern**: ISO 8601 format (`YYYY-MM-DDTHH:MM:SSZ`)

**Example**:

```
Input:  Created at 2024-11-18T10:30:00Z
Output: Created at [timestamp]
```

#### UUIDs

**Pattern**: Standard UUID format (`8-4-4-4-12` hex digits)

**Example**:

```
Input:  ID: 550e8400-e29b-41d4-a716-446655440000
Output: ID: [uuid]
```

#### Home Paths

**Pattern**: Unix (`/home/user/...`) or Windows (`C:\Users\user\...`)

**Example**:

```
Input:  /home/alice/projects/test-api
Output: [home]/projects/test-api
```

#### Temp Directories

**Pattern**: `/tmp/...` directories

**Example**:

```
Input:  /tmp/rust_test_abc123
Output: [temp]
```

### Verifying Normalization

When reviewing snapshots, check that:

1. Volatile data is replaced with placeholders
2. Snapshot is still readable
3. Context is preserved

**Good snapshot** (normalized):

```
Created: [timestamp]
ID: [uuid]
Path: [home]/projects/test-api
```

**Bad snapshot** (not normalized):

```
Created: 2024-11-18T10:30:00Z
ID: 550e8400-e29b-41d4-a716-446655440000
Path: /home/alice/projects/test-api
```

If you see non-normalized data, the test will be flaky (fail intermittently).

## Troubleshooting

### Issue: Test Fails with "No snapshot found"

**Cause**: First time running the test

**Solution**:

1. Run `cargo insta review`
2. Review the captured output
3. Press `a` to approve
4. Re-run the test

### Issue: Test Fails with Snapshot Mismatch

**Cause**: Output changed since snapshot was created

**Solution**:

1. Run `cargo insta review` to see the diff
2. If change is intentional: press `a` to approve
3. If change is a bug: press `r` to reject, fix the code, re-run test

### Issue: Test is Flaky (Fails Intermittently)

**Cause**: Output contains non-normalized volatile data

**Solution**:

1. Identify the volatile data (timestamps, UUIDs, paths, etc.)
2. Verify normalization is working
3. If normalization isn't catching it, add a custom rule
4. Re-run test multiple times to verify stability

### Issue: Snapshot Contains Sensitive Data

**Cause**: API keys, passwords, or other secrets in output

**Solution**:

1. **DO NOT** approve the snapshot
2. Add normalization rule to redact sensitive data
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

### Issue: Snapshot File Not Found in Git

**Cause**: Forgot to commit snapshot file

**Solution**:

```bash
git add tests/snapshots/*.snap
git commit -m "Add snapshot files"
```

**Prevention**: Always commit snapshots with tests

### Issue: Merge Conflict in Snapshot

**Cause**: Multiple developers changed same test

**Solution**:

1. Delete the conflicting snapshot file
2. Run the test to regenerate
3. Review and approve
4. Commit the resolved snapshot

## FAQ

### Q: How do I update a snapshot when output intentionally changes?

**A**: Run `cargo insta review`, review the diff, and press `a` to approve.

### Q: Can I approve all snapshots at once?

**A**: Yes, use `cargo insta accept`, but always review individual snapshots first.

### Q: What if my test output is truly random?

**A**: Snapshot testing isn't ideal for random output. Consider:
- Mocking the random source
- Using a fixed seed for tests
- Testing the logic separately from randomness

### Q: How do I test multiple commands in one test?

**A**: Create multiple snapshots:

```rust
#[test]
fn test_workflow() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    workspace.assert_command_snapshot("step1", &["init"]);
    workspace.assert_command_snapshot("step2", &["configure"]);
    workspace.assert_command_snapshot("step3", &["run"]);
}
```

### Q: Can I use snapshot testing with external APIs?

**A**: Not directly. Mock the API first, then use snapshots:

```rust
#[test]
fn test_with_mocked_api() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Mock the API
    workspace.mock_api_response("https://api.example.com", "{}");
    
    // Now test with snapshots
    workspace.assert_command_snapshot("api_call", &["fetch", "data"]);
}
```

### Q: How do I handle tests with different outputs on different platforms?

**A**: Use platform-specific snapshots:

```rust
#[test]
#[cfg(target_os = "windows")]
fn test_windows_output() {
    // Windows-specific test
}

#[test]
#[cfg(target_os = "unix")]
fn test_unix_output() {
    // Unix-specific test
}
```

### Q: Can I use snapshot testing for performance tests?

**A**: Not recommended. Snapshot testing is for output verification, not performance. Use benchmarks instead.

### Q: How do I test error conditions?

**A**: Snapshot testing captures exit codes and stderr:

```rust
#[test]
fn test_error_handling() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("error_case", &["invalid", "command"]);
}
```

The snapshot will show:

```
Exit Code: 1

--- STDOUT ---

--- STDERR ---
error: Unknown command 'invalid'
```

### Q: What's the difference between inline and external snapshots?

**A**: 

- **Inline**: Snapshot stored in test source code (not currently supported)
- **External**: Snapshot stored in separate `.snap` file (current approach)

External snapshots are recommended for large outputs.

### Q: How do I exclude certain files from directory snapshots?

**A**: Use glob patterns (future enhancement). For now, snapshot specific subdirectories:

```rust
// Instead of entire project
assert_dir_snapshot!("entire_project", workspace.path("."));

// Snapshot specific directories
assert_dir_snapshot!("src_files", workspace.path("src"));
assert_dir_snapshot!("config_files", workspace.path(".kiro"));
```

### Q: Can I use snapshot testing in CI/CD?

**A**: Yes! In CI, use `cargo insta test --check` to verify snapshots:

```bash
cargo insta test --check
```

This fails if there are unapproved snapshots, preventing merges with unexpected changes.

## Best Practices

### 1. Review Snapshots Carefully

Always review snapshots before approving:

- Check for sensitive data
- Verify normalization was applied
- Ensure output is correct
- Look for unexpected changes

### 2. Use Descriptive Snapshot Names

```rust
// ❌ Generic
workspace.assert_command_snapshot("test1", &["--version"]);

// ✅ Descriptive
workspace.assert_command_snapshot("version_with_build_info", &["--version"]);
```

### 3. Commit Snapshots with Tests

Always commit snapshot files:

```bash
git add tests/snapshot_tests.rs
git add tests/snapshots/snapshot_tests__*.snap
git commit -m "Add snapshot tests for version command"
```

### 4. Test Stability

Run tests multiple times to ensure they're stable:

```bash
for i in {1..5}; do
    cargo test || break
done
```

If tests fail intermittently, add more normalization rules.

### 5. Keep Snapshots Readable

Snapshots should be human-readable:

```yaml
# ✅ Good: Clear structure
Exit Code: 0

--- STDOUT ---
✓ Project created successfully
  Name: test-api
  ID: [uuid]
  Created: [timestamp]

--- STDERR ---
```

```yaml
# ❌ Bad: Unreadable
Exit Code: 0

--- STDOUT ---
{"status":"ok","project":{"name":"test-api","id":"[uuid]","created":"[timestamp]"}}

--- STDERR ---
```

### 6. Use Snapshots for Integration Tests

Snapshots are ideal for integration tests:

```rust
// ✅ Good: Integration test with snapshots
#[test]
fn test_complete_workflow() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("workflow_step1", &["init"]);
    workspace.assert_command_snapshot("workflow_step2", &["configure"]);
}

// ❌ Not ideal: Unit test with snapshots
#[test]
fn test_parse_config() {
    let config = parse_config("key: value");
    assert_snapshot!("parsed_config", config);
}
```

### 7. Document Special Cases

Add comments for tests with custom normalization:

```rust
#[test]
fn test_with_custom_normalization() {
    // This test uses custom normalization for generated IDs
    // See normalization-guide.md for details
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("custom_normalized", &["generate"]);
}
```

## Next Steps

- Read the [Migration Guide](migration-guide.md) to convert existing tests
- Read the [Normalization Guide](normalization-guide.md) for advanced normalization
- Check out the [examples](../tests/examples/) for runnable code
- Review the [API Documentation](api-reference.md) for detailed reference

## Summary

Snapshot testing provides:

- ✅ Comprehensive output capture
- ✅ Easier maintenance
- ✅ Better change detection
- ✅ Improved review process
- ✅ Automatic normalization
- ✅ Visual diffs

Use this guide to:

1. Write snapshot tests quickly
2. Review snapshots carefully
3. Use normalization effectively
4. Maintain test quality
5. Catch regressions automatically

Happy testing!
