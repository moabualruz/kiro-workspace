# Upgrade Guide: Regression Testing System

## Overview

This guide helps you upgrade to the Regression Testing System v1.0.0 and migrate existing tests to use snapshot-based testing.

## Prerequisites

- Rust 1.70 or later
- Cargo
- Git
- Existing test suite using manual assertions

## Step 1: Update Dependencies

### Add to Cargo.toml

```toml
[dev-dependencies]
insta = { version = "1.34", features = ["yaml", "json", "redactions"] }
assert_cmd = "2.0"
predicates = "3.0"
tempfile = "3.8"
similar = "2.3"
sha2 = "0.10"
```

### Run cargo update

```bash
cargo update
```

## Step 2: Configure insta

### Create insta.yaml

Create `insta.yaml` in your project root:

```yaml
# Snapshot testing configuration
snapshot_path: tests/snapshots
prepend_module_to_snapshot: true
```

### Create snapshot directory

```bash
mkdir -p tests/snapshots
```

## Step 3: Update .gitignore

Add snapshot-related files to `.gitignore`:

```gitignore
# Pending snapshots (not approved)
*.snap.new
*.snap.pending

# Temporary test files
/tests/temp/
/tests/tmp/
```

## Step 4: Migrate Tests

### Phase 1: Simple CLI Output Tests

**Before**:

```rust
#[test]
fn test_scaffold_command() {
    let output = run_command("scaffold", &["--name", "test-api"]);
    assert!(output.contains("Project created"));
    assert!(output.contains("test-api/"));
    assert!(output.contains("Cargo.toml"));
}
```

**After**:

```rust
use workspace_tools::testing::assert_snapshot;

#[test]
fn test_scaffold_command() {
    let output = run_command("scaffold", &["--name", "test-api"]);
    assert_snapshot!("scaffold_output", output);
}
```

### Phase 2: File Generation Tests

**Before**:

```rust
#[test]
fn test_generate_entity() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    run_command_in_workspace(&workspace, "generate", &["--entity", "User"]);
    
    let content = workspace.read_file("src/entities/user.rs");
    assert!(content.contains("pub struct User"));
    assert!(content.contains("pub id: String"));
}
```

**After**:

```rust
use workspace_tools::testing::assert_file_snapshot;

#[test]
fn test_generate_entity() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    run_command_in_workspace(&workspace, "generate", &["--entity", "User"]);
    
    assert_file_snapshot!("generated_entity", workspace.path("src/entities/user.rs"));
}
```

### Phase 3: Directory Structure Tests

**Before**:

```rust
#[test]
fn test_project_structure() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    run_command_in_workspace(&workspace, "scaffold", &["--name", "test"]);
    
    assert!(workspace.file_exists("test/Cargo.toml"));
    assert!(workspace.file_exists("test/src/main.rs"));
    assert!(workspace.file_exists("test/README.md"));
    // ... many more assertions
}
```

**After**:

```rust
use workspace_tools::testing::assert_dir_snapshot;

#[test]
fn test_project_structure() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    run_command_in_workspace(&workspace, "scaffold", &["--name", "test"]);
    
    assert_dir_snapshot!("project_structure", workspace.path("test"));
}
```

## Step 5: Add Normalization

### For Tests with Volatile Data

**Before**:

```rust
#[test]
fn test_with_timestamps() {
    let output = run_command("status");
    // Output contains timestamps that change every run
    // Test fails because timestamps don't match
}
```

**After**:

```rust
use workspace_tools::testing::{Normalizer, assert_file_snapshot_with_normalizer};

#[test]
fn test_with_timestamps() {
    let normalizer = Normalizer::new();
    let output = run_command("status");
    
    assert_snapshot!("status_output", normalizer.normalize(&output));
}
```

### Custom Normalization Rules

```rust
use workspace_tools::testing::Normalizer;

#[test]
fn test_with_custom_normalization() {
    let mut normalizer = Normalizer::new();
    
    // Add custom rules for your application
    normalizer.add_rule(
        r"api_key: [A-Za-z0-9]+",
        "api_key: [REDACTED]",
        "API keys"
    )?;
    
    normalizer.add_rule(
        r"password: [^\s]+",
        "password: [REDACTED]",
        "Passwords"
    )?;
    
    let output = run_command("config");
    assert_snapshot!("config_output", normalizer.normalize(&output));
}
```

## Step 6: Generate Initial Snapshots

### Run Tests

```bash
cargo test
```

### Review Snapshots

```bash
cargo insta review
```

### Approve Snapshots

```bash
cargo insta accept
```

## Step 7: Verify Migration

### Run Full Test Suite

```bash
cargo test
```

### Check Snapshot Files

```bash
ls -la tests/snapshots/
```

### Verify Git Status

```bash
git status
```

## Step 8: Commit Changes

```bash
git add .
git commit -m "Migrate tests to snapshot-based testing"
git push
```

## Migration Checklist

- [ ] Updated Cargo.toml with dependencies
- [ ] Created insta.yaml configuration
- [ ] Created tests/snapshots directory
- [ ] Updated .gitignore
- [ ] Migrated simple CLI output tests
- [ ] Migrated file generation tests
- [ ] Migrated directory structure tests
- [ ] Added normalization for volatile data
- [ ] Generated initial snapshots
- [ ] Reviewed and approved snapshots
- [ ] Verified all tests pass
- [ ] Committed changes to Git
- [ ] Updated CI/CD configuration
- [ ] Trained team on new workflow

## Common Issues and Solutions

### Issue 1: Snapshots Not Generated

**Problem**: `cargo insta review` shows no snapshots

**Solution**:

1. Verify `insta.yaml` exists and is configured correctly
2. Check that tests are actually running: `cargo test -- --nocapture`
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

1. Verify normalization rule pattern is correct
2. Test the pattern: `regex101.com`
3. Add more specific rules if needed

### Issue 4: Performance Issues

**Problem**: Tests run slower with snapshots

**Solution**:

1. Check performance benchmarks: `cargo test --test snapshot_performance_benchmarks`
2. Verify caching is enabled
3. Consider using parallel test execution: `cargo test -- --test-threads=4`

## Best Practices

### 1. Review Snapshots Carefully

Always review snapshot diffs before approving:

```bash
cargo insta review
```

Look for:

- Unexpected changes
- Secrets or sensitive data
- Formatting issues

### 2. Use Synthetic Test Data

Never use real user data in tests:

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
normalizer.add_rule(r"request_id: \w+", "request_id: [id]", "Request IDs")?;
normalizer.add_rule(r"timestamp: \d+", "timestamp: [ts]", "Timestamps")?;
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

## CI/CD Integration

### GitHub Actions

Add to `.github/workflows/test.yml`:

```yaml
- name: Run tests
  run: cargo test

- name: Check snapshots
  run: cargo insta test --check
```

### GitLab CI

Add to `.gitlab-ci.yml`:

```yaml
test:
  script:
    - cargo test
    - cargo insta test --check
```

## Rollback Plan

If you need to rollback to manual assertions:

1. Keep old test files in a branch
2. Revert commits: `git revert <commit-hash>`
3. Remove snapshot files: `rm -rf tests/snapshots/`
4. Update .gitignore to remove snapshot entries

## Support

### Documentation

- [Snapshot Testing Guide](docs/snapshot-testing-guide.md)
- [API Reference](docs/snapshot-testing-api-reference.md)
- [Normalization Guide](docs/snapshot-testing-normalization-guide.md)

### Examples

See [tests/examples/](tests/examples/) for complete examples:

- `snapshot_basic_example.rs`
- `snapshot_file_example.rs`
- `snapshot_directory_example.rs`
- `snapshot_normalization_example.rs`
- `snapshot_approval_example.rs`

### Getting Help

1. Check the troubleshooting guide
2. Review examples
3. Search existing issues
4. Create a new issue with details

## Timeline

### Week 1: Preparation

- [ ] Review documentation
- [ ] Set up development environment
- [ ] Plan migration strategy

### Week 2: Migration

- [ ] Migrate simple tests
- [ ] Migrate file tests
- [ ] Migrate directory tests

### Week 3: Validation

- [ ] Generate snapshots
- [ ] Review and approve
- [ ] Verify all tests pass

### Week 4: Deployment

- [ ] Update CI/CD
- [ ] Train team
- [ ] Monitor adoption

## Success Criteria

- ✅ All tests migrated to snapshots
- ✅ All snapshots approved and committed
- ✅ CI/CD integration working
- ✅ Team trained on new workflow
- ✅ No test failures
- ✅ Performance meets targets

## Next Steps

1. Follow the step-by-step guide above
2. Review the documentation
3. Run the examples
4. Migrate your tests
5. Train your team
6. Monitor adoption

---

**Questions?** See the [Troubleshooting Guide](docs/ci-cd-troubleshooting.md) or create an issue.
