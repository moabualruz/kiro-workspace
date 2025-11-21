# Training Guide: Regression Testing System

## Overview

This guide provides comprehensive training materials for the Regression Testing System. It covers concepts, best practices, and hands-on examples.

## Table of Contents

1. [Concepts](#concepts)
2. [Getting Started](#getting-started)
3. [Common Patterns](#common-patterns)
4. [Best Practices](#best-practices)
5. [Troubleshooting](#troubleshooting)
6. [FAQ](#faq)

## Concepts

### What is Snapshot Testing?

Snapshot testing is a technique where you capture the output of a function or command and store it as a "snapshot". On subsequent runs, the output is compared against the snapshot. If they match, the test passes. If they differ, the test fails and shows you the differences.

**Benefits**:

- ✅ Comprehensive coverage without writing assertions
- ✅ Easy to maintain - just approve changes
- ✅ Visual diffs make changes obvious
- ✅ Catches unintended changes automatically

**When to Use**:

- CLI output testing
- Generated file verification
- API response validation
- Configuration file generation
- Code generation verification

### Snapshots vs. Manual Assertions

**Manual Assertions**:

```rust
#[test]
fn test_scaffold() {
    let output = run_command("scaffold", &["--name", "test"]);
    assert!(output.contains("Project created"));
    assert!(output.contains("test/"));
    assert!(output.contains("Cargo.toml"));
    // ... many more assertions
}
```

**Snapshot Testing**:

```rust
#[test]
fn test_scaffold() {
    let output = run_command("scaffold", &["--name", "test"]);
    assert_snapshot!("scaffold_output", output);
}
```

**Advantages of Snapshots**:

- Fewer lines of code
- Easier to maintain
- Better change detection
- Visual diffs for review
- Comprehensive coverage

### Normalization

Normalization is the process of replacing volatile data with placeholders so that tests don't fail due to time-based or environment-specific changes.

**Example**:

```
Before: "Created at 2024-11-18T10:30:00Z with ID 550e8400-e29b-41d4-a716-446655440000"
After:  "Created at [timestamp] with ID [uuid]"
```

**Default Normalizations**:

- ISO 8601 timestamps → `[timestamp]`
- UUIDs → `[uuid]`
- Home directory paths → `[home]`
- Temporary directory paths → `[temp]`

## Getting Started

### Step 1: Write Your First Snapshot Test

```rust
use workspace_tools::testing::assert_snapshot;

#[test]
fn test_hello_world() {
    let output = "Hello, World!";
    assert_snapshot!("hello_world", output);
}
```

### Step 2: Run the Test

```bash
cargo test test_hello_world
```

**First Run**: Test will fail because no snapshot exists yet.

### Step 3: Review and Approve

```bash
cargo insta review
```

You'll see:

```
Snapshot: hello_world
Expected: (no snapshot)
Actual:   "Hello, World!"

Accept? (y/n)
```

Type `y` to approve.

### Step 4: Verify

```bash
cargo test test_hello_world
```

Test now passes!

### Step 5: Make a Change

Modify your code:

```rust
let output = "Hello, Rust!";
```

### Step 6: See the Diff

```bash
cargo test test_hello_world
```

Test fails with diff:

```
- "Hello, World!"
+ "Hello, Rust!"
```

### Step 7: Approve or Reject

```bash
cargo insta review
```

Choose to accept the change or reject it.

## Common Patterns

### Pattern 1: CLI Output Testing

```rust
use workspace_tools::testing::assert_snapshot;

#[test]
fn test_scaffold_command() {
    let output = run_command("scaffold", &["--name", "test-api"]);
    assert_snapshot!("scaffold_output", output);
}
```

### Pattern 2: File Content Testing

```rust
use workspace_tools::testing::assert_file_snapshot;

#[test]
fn test_generated_file() {
    let path = "generated/project.json";
    assert_file_snapshot!("generated_file", path);
}
```

### Pattern 3: Directory Structure Testing

```rust
use workspace_tools::testing::assert_dir_snapshot;

#[test]
fn test_project_structure() {
    let path = "generated/project";
    assert_dir_snapshot!("project_structure", path);
}
```

### Pattern 4: Normalization

```rust
use workspace_tools::testing::{Normalizer, assert_snapshot};

#[test]
fn test_with_timestamps() {
    let mut normalizer = Normalizer::new();
    let output = run_command("status");
    
    assert_snapshot!("status_output", normalizer.normalize(&output));
}
```

### Pattern 5: Custom Normalization

```rust
use workspace_tools::testing::Normalizer;

#[test]
fn test_with_custom_rules() {
    let mut normalizer = Normalizer::new();
    
    // Add custom rules
    normalizer.add_rule(
        r"api_key: [A-Za-z0-9]+",
        "api_key: [REDACTED]",
        "API keys"
    )?;
    
    let output = run_command("config");
    assert_snapshot!("config_output", normalizer.normalize(&output));
}
```

### Pattern 6: Multiple Snapshots in One Test

```rust
use workspace_tools::testing::assert_snapshot;

#[test]
fn test_complete_workflow() {
    // Phase 1
    let output1 = run_command("init");
    assert_snapshot!("workflow_init", output1);
    
    // Phase 2
    let output2 = run_command("generate");
    assert_snapshot!("workflow_generate", output2);
    
    // Phase 3
    let output3 = run_command("build");
    assert_snapshot!("workflow_build", output3);
}
```

## Best Practices

### 1. Review Snapshots Carefully

Always review snapshot diffs before approving:

```bash
cargo insta review
```

Look for:

- ✅ Expected changes
- ❌ Unexpected changes
- ❌ Secrets or sensitive data
- ❌ Formatting issues

### 2. Use Synthetic Test Data

Never use real user data:

```rust
// ❌ Bad
let user = User {
    email: "john.doe@company.com",
    phone: "555-1234",
};

// ✅ Good
let user = User {
    email: "test@example.com",
    phone: "555-0000",
};
```

### 3. Add Custom Normalization

Normalize application-specific volatile data:

```rust
let mut normalizer = Normalizer::new();

// Request IDs
normalizer.add_rule(
    r"request_id: [a-f0-9]+",
    "request_id: [id]",
    "Request IDs"
)?;

// Timestamps
normalizer.add_rule(
    r"timestamp: \d+",
    "timestamp: [ts]",
    "Timestamps"
)?;
```

### 4. Commit Snapshots to Git

Track snapshots in version control:

```bash
git add tests/snapshots/
git commit -m "Add snapshot files"
```

### 5. Review in Pull Requests

Include snapshot changes in code reviews:

```bash
git diff tests/snapshots/
```

### 6. Keep Snapshots Small

If snapshots get too large:

- Split into multiple tests
- Use file snapshots instead of inline
- Consider compression (future feature)

### 7. Document Custom Rules

Document why you added custom normalization:

```rust
// Normalize request IDs because they're generated per request
// and don't affect the actual functionality being tested
normalizer.add_rule(
    r"request_id: [a-f0-9]+",
    "request_id: [id]",
    "Request IDs"
)?;
```

## Troubleshooting

### Issue 1: Snapshot Not Generated

**Problem**: `cargo insta review` shows no snapshots

**Solution**:

1. Verify `insta.yaml` exists
2. Check that tests are running: `cargo test -- --nocapture`
3. Ensure snapshot directory exists: `mkdir -p tests/snapshots`

### Issue 2: Snapshot Comparison Fails

**Problem**: Tests fail with "snapshot mismatch"

**Solution**:

1. Review the diff: `cargo insta review`
2. If changes are expected, approve: `cargo insta accept`
3. If changes are unexpected, investigate the code change

### Issue 3: Normalization Not Working

**Problem**: Volatile data still causes test failures

**Solution**:

1. Verify the regex pattern is correct
2. Test the pattern at [regex101.com](https://regex101.com)
3. Add more specific rules if needed

### Issue 4: Performance Issues

**Problem**: Tests run slower with snapshots

**Solution**:

1. Check benchmarks: `cargo test --test snapshot_performance_benchmarks`
2. Verify caching is enabled
3. Use parallel execution: `cargo test -- --test-threads=4`

### Issue 5: Secrets in Snapshots

**Problem**: Sensitive data appears in snapshots

**Solution**:

1. Add custom normalization rules
2. Use synthetic test data
3. Review snapshots before committing

## FAQ

### Q: How do I update a snapshot?

**A**: Run `cargo insta review` and approve the changes.

### Q: Can I reject a snapshot change?

**A**: Yes, run `cargo insta review` and select "reject" to keep the old snapshot.

### Q: How do I delete a snapshot?

**A**: Delete the `.snap` file and run `cargo test` to regenerate it.

### Q: Can I have multiple snapshots in one test?

**A**: Yes, use different names for each snapshot:

```rust
assert_snapshot!("snapshot1", output1);
assert_snapshot!("snapshot2", output2);
```

### Q: How do I normalize custom data?

**A**: Add a custom normalization rule:

```rust
normalizer.add_rule(r"pattern", "replacement", "description")?;
```

### Q: Can I use snapshots in CI/CD?

**A**: Yes, use `cargo insta test --check` to verify snapshots without approval.

### Q: How do I handle binary files?

**A**: Binary files are automatically hashed. Use `assert_file_snapshot!` for binary files.

### Q: Can I inline snapshots in test code?

**A**: Currently, snapshots are stored in separate files. Inline snapshots are planned for v1.1.0.

### Q: How do I share snapshots between tests?

**A**: Each test has its own snapshot. If you need shared data, use fixtures or factories.

### Q: What if my snapshot is too large?

**A**: Consider splitting into multiple tests or using file snapshots instead of inline.

### Q: How do I debug snapshot failures?

**A**: Run `cargo insta review` to see the diff, or use `cargo test -- --nocapture` for detailed output.

## Hands-On Exercises

### Exercise 1: Basic Snapshot Test

Create a test that captures the output of a simple command:

```rust
#[test]
fn test_version_command() {
    let output = run_command("--version");
    assert_snapshot!("version_output", output);
}
```

**Steps**:

1. Write the test
2. Run `cargo test`
3. Run `cargo insta review`
4. Approve the snapshot
5. Verify the test passes

### Exercise 2: File Snapshot Test

Create a test that captures a generated file:

```rust
#[test]
fn test_generate_config() {
    generate_config("config.json");
    assert_file_snapshot!("generated_config", "config.json");
}
```

**Steps**:

1. Write the test
2. Run `cargo test`
3. Review the snapshot
4. Approve the snapshot
5. Verify the test passes

### Exercise 3: Custom Normalization

Create a test with custom normalization:

```rust
#[test]
fn test_with_custom_normalization() {
    let mut normalizer = Normalizer::new();
    normalizer.add_rule(r"id: \d+", "id: [id]", "IDs")?;
    
    let output = run_command("list");
    assert_snapshot!("list_output", normalizer.normalize(&output));
}
```

**Steps**:

1. Write the test
2. Run `cargo test`
3. Review the snapshot
4. Approve the snapshot
5. Verify the test passes

## Next Steps

1. **Read the Documentation**: Review [Snapshot Testing Guide](snapshot-testing-guide.md)
2. **Try the Examples**: Run [tests/examples/](../tests/examples/)
3. **Write Your First Test**: Create a snapshot test for your code
4. **Review and Approve**: Use `cargo insta review` to approve snapshots
5. **Share with Team**: Train your team on snapshot testing

## Resources

- [Snapshot Testing Guide](snapshot-testing-guide.md)
- [API Reference](snapshot-testing-api-reference.md)
- [Normalization Guide](snapshot-testing-normalization-guide.md)
- [Approval Workflow](snapshot-approval-workflow.md)
- [CI/CD Integration](ci-cd-integration-guide.md)
- [Release Notes](../RELEASE_NOTES_SNAPSHOT_TESTING.md)
- [Upgrade Guide](../UPGRADE_GUIDE_SNAPSHOT_TESTING.md)

## Questions?

If you have questions or need help:

1. Check the [Troubleshooting Guide](ci-cd-troubleshooting.md)
2. Review the [FAQ](#faq) above
3. Look at the [examples](../tests/examples/)
4. Create an issue on GitHub

---

**Happy testing!** 🎉
