# Snapshot Approval Workflow Guide

## Overview

This guide explains how to review, approve, and reject snapshot changes using the regression testing system. The system uses `cargo insta`, the industry-standard snapshot testing tool for Rust, to manage the approval workflow.

## Quick Start

### 1. Run Tests

```bash
cargo test
```

If snapshots don't match, tests will fail with a message like:

```
---- test_scaffold_command stdout ----
Snapshot mismatch for 'scaffold_typescript_nestjs':

--- Expected
+++ Actual
@@ -1,5 +1,5 @@
 Exit Code: 0
 
 --- STDOUT ---
-✓ Project scaffolded successfully
+✓ Project created successfully

Run `cargo insta review` to review and approve changes.
```

### 2. Review Pending Changes

```bash
cargo insta review
```

This launches an interactive review tool where you can:

- View diffs for each changed snapshot
- Accept (approve) individual snapshots
- Reject (keep current) individual snapshots
- Skip snapshots to review later
- Navigate between snapshots

### 3. Approve or Reject

For each snapshot, you'll see:

```
Snapshot: test_scaffold_command
File: tests/snapshots/integration_tests/test_scaffold_command.snap

--- Expected
+++ Actual
@@ -1,5 +1,5 @@
 Exit Code: 0
 
 --- STDOUT ---
-✓ Project scaffolded successfully
+✓ Project created successfully

Accept? [y/n/s/q]
```

**Options**:

- `y` (yes): Accept this snapshot - update the approved version
- `n` (no): Reject this snapshot - keep the current approved version
- `s` (skip): Skip this snapshot - review it later
- `q` (quit): Exit review tool - pending snapshots remain

### 4. Verify Changes

After approving snapshots, run tests again to confirm they pass:

```bash
cargo test
```

All tests should now pass.

## Detailed Workflow

### Interactive Review: cargo insta review

The interactive review tool is the primary way to approve snapshots.

#### Starting Review

```bash
cargo insta review
```

#### Navigation

- **Next snapshot**: Press `Enter` or `n`
- **Previous snapshot**: Press `p`
- **Jump to snapshot**: Press `j` and enter snapshot number
- **Quit**: Press `q`

#### Viewing Diffs

The diff shows:

- **File path**: Where the snapshot is stored
- **Unified diff**: Standard diff format with context
- **Statistics**: Number of lines added/removed
- **Progress**: Current snapshot number and total

#### Making Decisions

For each snapshot, decide:

1. **Accept** (`y`): The new output is correct
   - Updates the approved snapshot file
   - Test will pass on next run
   - Change is recorded in Git

2. **Reject** (`n`): The new output is wrong
   - Keeps the current approved snapshot
   - Test will still fail on next run
   - No changes made

3. **Skip** (`s`): Review later
   - Leaves snapshot pending
   - Can review again with `cargo insta review`
   - Useful when you need to investigate

### Batch Operations

For efficiency, you can approve or reject all pending snapshots at once.

#### Accept All Snapshots

```bash
cargo insta accept
```

**Use when**:

- You've reviewed all changes and they're all correct
- You want to approve all pending snapshots at once
- You're confident in the changes

**Caution**: This approves ALL pending snapshots without review. Use with care.

#### Reject All Snapshots

```bash
cargo insta reject
```

**Use when**:

- You want to discard all pending changes
- You need to revert to the previous approved snapshots
- You made a mistake and want to start over

**Caution**: This rejects ALL pending snapshots. Use with care.

### Filtering by Pattern

You can filter snapshots by test name pattern before approving.

#### Accept Snapshots Matching Pattern

```bash
cargo insta accept --test-name "scaffold*"
```

This approves only snapshots from tests matching the pattern `scaffold*`.

**Examples**:

```bash
# Accept all scaffolding tests
cargo insta accept --test-name "scaffold*"

# Accept all generation tests
cargo insta accept --test-name "*generation*"

# Accept specific test
cargo insta accept --test-name "test_scaffold_typescript_nestjs"
```

#### Review Snapshots Matching Pattern

```bash
cargo insta review --test-name "scaffold*"
```

This reviews only snapshots from tests matching the pattern.

## Common Workflows

### Workflow 1: Single Feature Development

You're developing a new feature and want to approve the snapshot changes.

```bash
# 1. Run tests
cargo test

# 2. Review changes
cargo insta review

# 3. For each snapshot:
#    - View the diff
#    - Verify the change is correct
#    - Press 'y' to accept
#    - Press 'n' to reject

# 4. Verify tests pass
cargo test
```

### Workflow 2: Bulk Approval

You've made many changes and want to approve all snapshots at once.

```bash
# 1. Run tests
cargo test

# 2. Review all changes (optional, for verification)
cargo insta review

# 3. Accept all pending snapshots
cargo insta accept

# 4. Verify tests pass
cargo test
```

### Workflow 3: Selective Approval

You've made changes to multiple features and want to approve only specific ones.

```bash
# 1. Run tests
cargo test

# 2. Accept only scaffolding tests
cargo insta accept --test-name "scaffold*"

# 3. Review generation tests
cargo insta review --test-name "*generation*"

# 4. Verify tests pass
cargo test
```

### Workflow 4: Investigating Failures

A test is failing and you need to understand why.

```bash
# 1. Run tests
cargo test

# 2. Review the failing snapshot
cargo insta review

# 3. Examine the diff carefully
#    - What changed?
#    - Is it expected?
#    - Is it a bug?

# 4. If it's a bug:
#    - Press 'n' to reject
#    - Fix the code
#    - Run tests again

# 5. If it's expected:
#    - Press 'y' to accept
#    - Commit the change
```

### Workflow 5: Reverting Changes

You approved snapshots but realized they were wrong.

```bash
# 1. Revert the snapshot files in Git
git checkout tests/snapshots/

# 2. Run tests again
cargo test

# 3. The tests should fail again with the original snapshots
```

## Understanding Snapshot Files

### Snapshot File Format

Snapshots are stored in `.snap` files in the `tests/snapshots/` directory.

**Example**: `tests/snapshots/integration_tests/test_scaffold_command.snap`

**Format**:

```yaml
---
source: tests/integration_tests.rs
expression: output
---
Exit Code: 0

--- STDOUT ---
✓ Project scaffolded successfully
  Created: test-api/
  Created: test-api/src/
  Created: test-api/Cargo.toml

--- STDERR ---
```

**Structure**:

- **Header**: Metadata about the snapshot (source file, expression)
- **Content**: The actual snapshot data

### Snapshot Organization

Snapshots are organized by test module and test name:

```
tests/snapshots/
├── integration_tests/
│   ├── test_scaffold_command.snap
│   ├── test_scaffold_command@typescript_nestjs.snap
│   └── test_scaffold_command@python_fastapi.snap
├── end_to_end_workflows_test/
│   ├── test_project_creation_workflow.snap
│   └── test_code_generation_workflow.snap
└── ...
```

### Viewing Snapshot Files

You can view snapshot files directly:

```bash
# View a snapshot file
cat tests/snapshots/integration_tests/test_scaffold_command.snap

# Search for specific content
grep -r "Project scaffolded" tests/snapshots/
```

## Troubleshooting

### Issue: "No pending snapshots to review"

**Cause**: All snapshots are already approved or there are no changes.

**Solution**:

1. Run tests to generate pending snapshots: `cargo test`
2. Check if tests are actually failing
3. Verify snapshot files exist in `tests/snapshots/`

### Issue: "Snapshot review failed"

**Cause**: Error running `cargo insta review`.

**Solution**:

1. Verify `cargo insta` is installed: `cargo insta --version`
2. Check file permissions on snapshot files
3. Ensure you're in the project root directory
4. Try running `cargo test` first to generate pending snapshots

### Issue: "Failed to approve snapshot"

**Cause**: Error writing snapshot file.

**Solution**:

1. Check file permissions: `ls -la tests/snapshots/`
2. Ensure disk space is available
3. Verify Git is not in a conflicted state
4. Try running with elevated permissions if needed

### Issue: "Snapshot file not found"

**Cause**: Snapshot file was deleted or moved.

**Solution**:

1. Run tests to regenerate snapshot files: `cargo test`
2. Review and approve the new snapshots: `cargo insta review`
3. Commit the changes to Git

### Issue: "Too many snapshots to review"

**Cause**: Many tests are failing and you have many pending snapshots.

**Solution**:

1. Use pattern filtering to review specific tests:

   ```bash
   cargo insta review --test-name "scaffold*"
   ```

2. Review in batches:
   - Review and approve some snapshots
   - Run tests again
   - Review remaining snapshots

3. Use batch operations if you're confident:

   ```bash
   cargo insta accept --test-name "scaffold*"
   ```

## Best Practices

### 1. Review Before Approving

Always review snapshot changes before approving:

```bash
cargo insta review
```

Don't use batch operations without understanding the changes.

### 2. Commit Snapshot Changes

Snapshot files should be committed to Git:

```bash
git add tests/snapshots/
git commit -m "Update snapshots for feature X"
```

### 3. One Approval Per Commit

Approve snapshots for one feature per commit:

```bash
# Feature 1
cargo insta accept --test-name "scaffold*"
git add tests/snapshots/
git commit -m "Update scaffolding snapshots"

# Feature 2
cargo insta accept --test-name "generation*"
git add tests/snapshots/
git commit -m "Update generation snapshots"
```

### 4. Use Meaningful Commit Messages

Include what changed in the commit message:

```bash
git commit -m "Update snapshots: improve error messages in scaffold command"
```

### 5. Verify Tests Pass

Always verify tests pass after approving:

```bash
cargo test
```

### 6. Review Diffs in Git

Review snapshot changes in Git before pushing:

```bash
git diff tests/snapshots/
```

### 7. Use Pattern Filtering

Use pattern filtering to manage large numbers of snapshots:

```bash
# Review only specific tests
cargo insta review --test-name "scaffold*"

# Approve only specific tests
cargo insta accept --test-name "scaffold*"
```

## Integration with CI/CD

### In CI Pipeline

In continuous integration, snapshot testing works as follows:

```bash
# Run tests - fail if snapshots don't match
cargo test

# In CI, we don't approve - we just report
# Developers must approve locally and push
```

**CI Behavior**:

- Tests fail if snapshots don't match
- CI reports which snapshots changed
- Developers must approve locally
- Approved snapshots are committed to Git
- CI passes when all snapshots are approved

### Preventing Unapproved Changes

To prevent merging unapproved snapshot changes:

1. **Require approval**: Set up branch protection rules
2. **Run tests in CI**: Ensure `cargo test` passes
3. **Review snapshots**: Require code review of snapshot changes
4. **Commit snapshots**: Ensure snapshot files are committed

## Advanced Usage

### Inline Snapshots

You can also use inline snapshots stored directly in test code:

```rust
#[test]
fn test_example() {
    let output = run_command();
    insta::assert_snapshot!(@"expected output", output);
}
```

To review inline snapshots:

```bash
cargo insta review
```

### Custom Snapshot Names

You can give snapshots custom names:

```rust
#[test]
fn test_scaffold_typescript_nestjs() {
    let output = run_command();
    insta::assert_snapshot!("scaffold_typescript_nestjs", output);
}
```

### Snapshot Settings

You can configure snapshot behavior:

```rust
#[test]
fn test_with_settings() {
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_suffix("custom");
    settings.bind(|| {
        insta::assert_snapshot!("test", output);
    });
}
```

## Related Documentation

- **Snapshot Testing Guide**: See `snapshot-testing-guide.md`
- **Normalization Guide**: See `snapshot-normalization-guide.md`
- **Migration Guide**: See `snapshot-migration-guide.md`
- **insta Documentation**: <https://insta.rs/>

## Summary

The snapshot approval workflow is simple:

1. **Run tests**: `cargo test`
2. **Review changes**: `cargo insta review`
3. **Approve or reject**: Press `y` or `n` for each snapshot
4. **Verify**: `cargo test` again to confirm

For batch operations:

- **Accept all**: `cargo insta accept`
- **Reject all**: `cargo insta reject`
- **Filter by pattern**: `cargo insta accept --test-name "pattern*"`

Always review before approving, and commit snapshot changes to Git.
