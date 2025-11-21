# CI/CD Integration Guide for Snapshot Testing

## Overview

This guide explains how to integrate snapshot testing into your CI/CD pipeline. The regression testing system is designed to work seamlessly with continuous integration workflows, automatically detecting unapproved snapshot changes and preventing regressions from being merged.

## Quick Start

### GitHub Actions

Add the following workflow to `.github/workflows/snapshot-testing.yml`:

```yaml
name: Snapshot Testing

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main, develop ]

jobs:
  snapshot-tests:
    runs-on: ubuntu-latest
    
    steps:
      - name: Checkout code
        uses: actions/checkout@v3
      
      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          override: true

      - name: Cache dependencies
        uses: actions/cache@v3
        with:
          path: |
            ~/.cargo/registry
            ~/.cargo/git
            target
          key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}

      - name: Run tests
        run: cargo test --all-features
        env:
          INSTA_UPDATE: no

      - name: Check snapshots
        run: cargo insta test --check
        env:
          INSTA_UPDATE: no

      - name: Report results
        if: failure()
        run: |
          echo "::error::Snapshot changes detected"
          echo "Run 'cargo insta review' locally to approve changes"
          exit 1
```

### GitLab CI

Add the following to `.gitlab-ci.yml`:

```yaml
snapshot_tests:
  image: rust:latest
  script:
    - cargo test --all-features
    - cargo insta test --check
  variables:
    INSTA_UPDATE: "no"
  allow_failure: false
  cache:
    paths:
      - target/
      - .cargo/
```

## How It Works

### 1. Test Execution

When your CI pipeline runs, it executes all tests with `cargo test`. The snapshot testing system automatically:

- Captures stdout and stderr from CLI commands
- Captures generated files and directory structures
- Compares outputs against approved snapshots
- Fails tests if snapshots don't match

### 2. Snapshot Checking

After tests complete, the pipeline runs `cargo insta test --check` to verify all snapshots are approved:

- **Approved snapshots**: Tests pass, pipeline continues
- **Unapproved snapshots**: Tests fail, pipeline stops
- **New snapshots**: Treated as unapproved, pipeline stops

### 3. Failure Handling

When snapshot changes are detected:

1. CI pipeline fails with clear error message
2. Developer is instructed to run `cargo insta review` locally
3. Developer reviews and approves/rejects changes
4. Developer commits updated snapshots
5. Developer pushes to branch
6. CI pipeline re-runs and passes

## Environment Variables

### INSTA_UPDATE

Controls how snapshots are updated:

- `INSTA_UPDATE=no` (recommended for CI): Strict mode, no automatic updates
- `INSTA_UPDATE=new`: Only update new snapshots
- `INSTA_UPDATE=always`: Update all snapshots (not recommended for CI)

**Set in CI configuration:**

```yaml
# GitHub Actions
env:
  INSTA_UPDATE: no

# GitLab CI
variables:
  INSTA_UPDATE: "no"
```

### Other Environment Variables

- `INSTA_FORCE_ACCEPT`: Force accept all snapshots (use with caution)
- `INSTA_FORCE_REJECT`: Force reject all snapshots
- `INSTA_SNAPSHOT_SUFFIX`: Custom suffix for snapshot files

## Snapshot Size Management

### Monitoring Snapshot Sizes

The system automatically warns about large snapshots:

- **Individual snapshot > 100 KB**: Warning displayed
- **Total snapshots > 10 MB**: Warning displayed with guidance

### Reducing Snapshot Size

If snapshots become too large:

1. **Truncate large outputs**: Limit captured output to essential parts
2. **Use binary hashing**: For binary files, capture hash instead of content
3. **Split tests**: Break large tests into smaller, focused tests
4. **Compress data**: Use compression for large text snapshots

Example of truncating output:

```rust
let output = command_output.lines().take(100).collect::<Vec<_>>().join("\n");
assert_snapshot!("command_output", output);
```

## Failure Reporting

### GitHub Actions

When snapshots fail, GitHub Actions displays:

- Error annotation in the workflow run
- Clear message indicating snapshot changes
- Instructions for local approval

Example error message:

```
::error::Snapshot changes detected
Run 'cargo insta review' locally to approve changes
```

### GitLab CI

When snapshots fail, GitLab CI displays:

- Failed job status
- Error output in job logs
- Merge request comment (if configured)

## Parallel Test Execution

The snapshot testing system supports parallel test execution:

```bash
# Run tests with 4 threads
cargo test -- --test-threads=4

# Run tests with all available threads
cargo test -- --test-threads=0
```

Snapshots are isolated per test, so parallelization is safe and improves CI performance.

## Caching Strategies

### Cargo Cache

Cache Rust dependencies to speed up builds:

```yaml
# GitHub Actions
- uses: actions/cache@v3
  with:
    path: |
      ~/.cargo/registry
      ~/.cargo/git
      target
    key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
```

### Snapshot Cache

**Important**: Do NOT cache snapshot files. Snapshots should be:

- Stored in version control (Git)
- Updated through the approval workflow
- Never cached in CI

## Machine-Readable Reports

### JSON Test Output

Generate machine-readable test results:

```bash
cargo test -- --format json > test-results.json
```

Use for:

- Dashboard integration
- Automated notifications
- Analysis and trending
- CI/CD platform integration

### Snapshot Reports

Generate snapshot size reports:

```bash
# In your test code
let reporter = SnapshotSizeReporter::new();
let stats = reporter.calculate_stats(Path::new("tests/snapshots"))?;
println!("{}", stats.generate_report());
```

## Troubleshooting

### Issue: "Pending snapshots detected"

**Cause**: Snapshots have changed but not been approved

**Solution**:

1. Run `cargo insta review` locally
2. Review each snapshot change
3. Approve or reject changes
4. Commit and push updated snapshots

### Issue: "Snapshot comparison failed"

**Cause**: Test output differs from approved snapshot

**Solution**:

1. Check if change is intentional
2. If intentional, run `cargo insta review` to approve
3. If unintentional, fix the code to match expected output

### Issue: "Large snapshot warning"

**Cause**: Snapshot file exceeds 100 KB or total exceeds 10 MB

**Solution**:

1. Review snapshot content
2. Consider truncating large outputs
3. Use binary hashing for large files
4. Split large tests into smaller ones

### Issue: "Snapshot directory not found"

**Cause**: Snapshots directory doesn't exist

**Solution**:

1. Ensure `tests/snapshots/` directory exists
2. Create directory if needed: `mkdir -p tests/snapshots`
3. Commit empty `.gitkeep` file to preserve directory

### Issue: "INSTA_UPDATE not working"

**Cause**: Environment variable not set correctly

**Solution**:

1. Verify environment variable is set: `echo $INSTA_UPDATE`
2. Check CI configuration for correct syntax
3. Ensure variable is set before running tests

## Best Practices

### 1. Always Use Strict Mode in CI

```yaml
env:
  INSTA_UPDATE: no
```

This prevents accidental snapshot updates in CI.

### 2. Review Snapshots Locally

Always review snapshot changes locally before committing:

```bash
cargo insta review
```

### 3. Commit Snapshots with Code

Snapshots should be committed alongside code changes:

```bash
git add tests/snapshots/
git commit -m "Update snapshots for feature X"
```

### 4. Monitor Snapshot Size

Regularly check snapshot sizes to prevent bloat:

```bash
du -sh tests/snapshots/
find tests/snapshots -name "*.snap" -size +100k
```

### 5. Use Normalization for Volatile Data

Normalize timestamps, UUIDs, and paths to avoid false failures:

```rust
let normalizer = Normalizer::new();
let normalized = normalizer.normalize(&output);
assert_snapshot!("output", normalized);
```

### 6. Document Snapshot Expectations

Add comments explaining what each snapshot tests:

```rust
#[test]
fn test_scaffold_command() {
    // Snapshot captures the complete project structure
    // generated by the scaffold command
    workspace.assert_workspace_snapshot("scaffold_output");
}
```

## Integration with Other Tools

### Pre-commit Hooks

Prevent committing unapproved snapshots:

```bash
#!/bin/bash
# .git/hooks/pre-commit

cargo insta test --check
if [ $? -ne 0 ]; then
    echo "Unapproved snapshots detected. Run 'cargo insta review' to approve."
    exit 1
fi
```

### GitHub Branch Protection

Require snapshot tests to pass before merging:

1. Go to repository Settings
2. Select "Branches"
3. Add branch protection rule
4. Require "Snapshot Testing" workflow to pass

### Merge Request Approvals

In GitLab, require approval when snapshots change:

```yaml
snapshot_tests:
  script:
    - cargo insta test --check
  allow_failure: false
```

## Performance Optimization

### Parallel Execution

Run tests in parallel to speed up CI:

```bash
cargo test -- --test-threads=4
```

### Incremental Compilation

Enable incremental compilation for faster builds:

```yaml
env:
  CARGO_INCREMENTAL: 1
```

### Caching

Cache dependencies and build artifacts:

```yaml
- uses: actions/cache@v3
  with:
    path: target
    key: ${{ runner.os }}-target-${{ hashFiles('**/Cargo.lock') }}
```

## Examples

### Complete GitHub Actions Workflow

See `.github/workflows/snapshot-testing.yml` for a complete example.

### Complete GitLab CI Configuration

```yaml
stages:
  - test

snapshot_tests:
  stage: test
  image: rust:latest
  script:
    - cargo test --all-features
    - cargo insta test --check
  variables:
    INSTA_UPDATE: "no"
  cache:
    paths:
      - target/
      - .cargo/
  artifacts:
    paths:
      - tests/snapshots/
    expire_in: 1 week
  allow_failure: false
```

## Related Documentation

- [Snapshot Testing Guide](./snapshot-testing-guide.md)
- [Normalization Guide](./normalization-guide.md)
- [Migration Guide](./migration-guide.md)
- [Troubleshooting Guide](./snapshot-testing-troubleshooting.md)

## Support

For issues or questions:

1. Check the [Troubleshooting Guide](./snapshot-testing-troubleshooting.md)
2. Review the [insta documentation](https://insta.rs/)
3. Check GitHub Issues for similar problems
4. Create a new issue with detailed information
