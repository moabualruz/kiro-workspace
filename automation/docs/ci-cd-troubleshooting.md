# CI/CD Snapshot Testing Troubleshooting Guide

## Common Issues and Solutions

### Issue: "Pending snapshots detected" in CI

**Error Message**:

```
error: 1 snapshot(s) were not approved
```

**Cause**: Snapshots have changed but not been approved locally.

**Solution**:

1. Pull the latest code locally
2. Run `cargo insta review`
3. Review each snapshot change
4. Approve or reject changes
5. Commit the updated snapshots
6. Push to your branch

**Prevention**:

- Always run `cargo insta review` before pushing
- Use pre-commit hooks to catch unapproved snapshots

### Issue: "Snapshot comparison failed" in CI

**Error Message**:

```
snapshot mismatch
```

**Cause**: Test output differs from approved snapshot.

**Solution**:

1. Run the test locally: `cargo test <test_name>`
2. Review the diff shown in the output
3. Determine if change is intentional:
   - **If intentional**: Run `cargo insta review` to approve
   - **If unintentional**: Fix the code to match expected output

**Prevention**:

- Run tests locally before pushing
- Review snapshot diffs carefully

### Issue: "Large snapshot warning" in CI

**Warning Message**:

```
⚠ Warning: Snapshot file exceeds 100 KB
```

**Cause**: Individual snapshot file is too large.

**Solution**:

1. Identify the large snapshot file
2. Review its content
3. Consider:
   - Truncating large outputs
   - Using binary hashing for large files
   - Splitting the test into smaller tests
   - Compressing the snapshot data

**Example - Truncate Output**:

```rust
let output = command_output.lines().take(100).collect::<Vec<_>>().join("\n");
assert_snapshot!("command_output", output);
```

### Issue: "Total snapshot size exceeds 10 MB" in CI

**Warning Message**:

```
⚠ Warning: Total snapshot size exceeds 10 MB
```

**Cause**: All snapshots combined exceed 10 MB.

**Solution**:

1. Check total snapshot size: `du -sh tests/snapshots/`
2. Find largest snapshots: `find tests/snapshots -name "*.snap" -size +100k`
3. Review and reduce large snapshots
4. Consider:
   - Removing unnecessary snapshots
   - Truncating large outputs
   - Using binary hashing
   - Splitting large tests

### Issue: "INSTA_UPDATE not working" in CI

**Problem**: Snapshots not updating even with `INSTA_UPDATE=always`

**Cause**: Environment variable not set correctly or CI running in strict mode.

**Solution**:

1. Verify environment variable is set:

   ```bash
   echo $INSTA_UPDATE
   ```

2. Check CI configuration for correct syntax:
   - GitHub Actions: `env: INSTA_UPDATE: no`
   - GitLab CI: `variables: INSTA_UPDATE: "no"`
3. Ensure variable is set before running tests
4. For CI, use `INSTA_UPDATE: no` (strict mode)

### Issue: "Snapshot directory not found" in CI

**Error Message**:

```
error: snapshot directory not found
```

**Cause**: `tests/snapshots/` directory doesn't exist.

**Solution**:

1. Create the directory: `mkdir -p tests/snapshots`
2. Add a `.gitkeep` file to preserve it: `touch tests/snapshots/.gitkeep`
3. Commit both to Git:

   ```bash
   git add tests/snapshots/.gitkeep
   git commit -m "Create snapshots directory"
   ```

### Issue: "Normalization failed" in CI

**Error Message**:

```
error: invalid normalization pattern
```

**Cause**: Regex pattern in normalization rule is invalid.

**Solution**:

1. Check the normalization rule in your code
2. Verify the regex pattern is valid
3. Test the pattern locally:

   ```rust
   let pattern = Regex::new(r"your_pattern")?;
   ```

4. Fix the pattern and re-run tests

**Example - Valid Pattern**:

```rust
normalizer.add_rule(
    r"\d{4}-\d{2}-\d{2}",  // Valid regex
    "[date]",
    "Date normalization"
)?;
```

### Issue: "Snapshot comparison timeout" in CI

**Problem**: Tests take too long to run in CI.

**Cause**: Snapshots are too large or tests are inefficient.

**Solution**:

1. Reduce snapshot size (see "Large snapshot warning" above)
2. Enable parallel test execution:

   ```bash
   cargo test -- --test-threads=4
   ```

3. Use incremental compilation:

   ```yaml
   env:
     CARGO_INCREMENTAL: 1
   ```

4. Cache dependencies properly

### Issue: "Snapshot file corruption" in CI

**Problem**: Snapshot files appear corrupted or unreadable.

**Cause**: File encoding issues or incomplete writes.

**Solution**:

1. Delete the corrupted snapshot file
2. Re-run the test to regenerate it
3. Review and approve the new snapshot
4. Commit the fixed snapshot

**Prevention**:

- Always commit snapshots with proper encoding (UTF-8)
- Use version control to track snapshot changes

### Issue: "Merge request blocked by snapshot check"

**Problem**: Merge request cannot be merged due to snapshot failures.

**Cause**: Snapshots have changed but not been approved.

**Solution**:

1. Check the CI pipeline status
2. Review the snapshot changes
3. If changes are intentional:
   - Run `cargo insta review` locally
   - Approve the snapshots
   - Commit and push the changes
4. If changes are unintentional:
   - Fix the code
   - Re-run tests
   - Commit the fix

### Issue: "Snapshot cache stale" in CI

**Problem**: CI uses old cached snapshots.

**Cause**: Snapshot cache not invalidated properly.

**Solution**:

1. **Important**: Do NOT cache snapshot files
2. Snapshots should be in version control (Git)
3. Only cache Rust dependencies:

   ```yaml
   cache:
     paths:
       - target/
       - .cargo/
   ```

4. Do NOT cache `tests/snapshots/`

### Issue: "Different results locally vs CI"

**Problem**: Tests pass locally but fail in CI (or vice versa).

**Cause**: Environment differences or normalization issues.

**Solution**:

1. Check environment variables:
   - `INSTA_UPDATE` should be `no` in CI
   - `CARGO_INCREMENTAL` might differ
2. Check for platform-specific issues:
   - Path separators (Windows vs Unix)
   - Line endings (CRLF vs LF)
3. Add normalization for platform-specific data:

   ```rust
   normalizer.add_rule(r"\\", "/", "Path separators")?;
   ```

4. Run tests with same configuration as CI locally

### Issue: "Snapshot approval history missing"

**Problem**: Cannot see who approved snapshots or when.

**Cause**: Approval history not tracked or Git history not available.

**Solution**:

1. Check Git commit history:

   ```bash
   git log --oneline tests/snapshots/
   ```

2. Review commit messages for approval information
3. Use `git blame` to see who changed snapshots:

   ```bash
   git blame tests/snapshots/test.snap
   ```

## Debugging Tips

### Enable Verbose Output

Run tests with verbose output to see more details:

```bash
RUST_LOG=debug cargo test -- --nocapture
```

### Check Snapshot Diffs

View the exact differences between snapshots:

```bash
cargo insta review
```

### Inspect Snapshot Files

Look at the actual snapshot content:

```bash
cat tests/snapshots/module_name/test_name.snap
```

### Test Normalization Rules

Test your normalization rules in isolation:

```rust
#[test]
fn test_normalization() {
    let normalizer = Normalizer::new();
    let input = "2024-01-15T10:30:00Z";
    let output = normalizer.normalize(input);
    assert_eq!(output, "[timestamp]");
}
```

### Check Environment Variables

Verify environment variables are set correctly:

```bash
echo "INSTA_UPDATE: $INSTA_UPDATE"
echo "CARGO_INCREMENTAL: $CARGO_INCREMENTAL"
```

## Performance Optimization

### Parallel Test Execution

Run tests in parallel to speed up CI:

```bash
cargo test -- --test-threads=4
```

### Incremental Compilation

Enable incremental compilation:

```yaml
env:
  CARGO_INCREMENTAL: 1
```

### Dependency Caching

Cache Rust dependencies:

```yaml
cache:
  paths:
    - ~/.cargo/registry
    - ~/.cargo/git
    - target/
```

### Reduce Snapshot Size

Smaller snapshots = faster comparisons:

```rust
// Truncate large outputs
let output = command_output.lines().take(100).collect::<Vec<_>>().join("\n");
assert_snapshot!("output", output);
```

## Getting Help

If you encounter issues not covered here:

1. **Check the documentation**:
   - [CI/CD Integration Guide](./ci-cd-integration-guide.md)
   - [Snapshot Testing Guide](./snapshot-testing-guide.md)
   - [insta documentation](https://insta.rs/)

2. **Review similar issues**:
   - Search GitHub Issues
   - Check GitLab Issues
   - Review project discussions

3. **Create a detailed issue**:
   - Include error message
   - Include CI configuration
   - Include test code
   - Include snapshot content
   - Include environment details

4. **Contact support**:
   - Create an issue in the project repository
   - Include all relevant information
   - Provide minimal reproducible example

## Related Documentation

- [CI/CD Integration Guide](./ci-cd-integration-guide.md)
- [Snapshot Testing Guide](./snapshot-testing-guide.md)
- [Normalization Guide](./normalization-guide.md)
- [Migration Guide](./migration-guide.md)
