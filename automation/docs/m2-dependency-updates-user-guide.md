# Dependency Updates User Guide

## Overview

The Dependency Updates feature provides a systematic approach to auditing, updating, and verifying project dependencies. It ensures that your Rust project benefits from security patches, performance improvements, and new features while maintaining compatibility and stability.

## Quick Start

### Full Workflow

To perform a complete dependency audit, update, and verification:

```bash
cargo run -- dependency-updates --full
```

This will:
1. Scan all dependencies (direct and transitive)
2. Identify available updates and breaking changes
3. Update `Cargo.toml` with new versions
4. Run `cargo build --release` to verify compilation
5. Run `cargo test --all` to verify functionality
6. Generate a comprehensive report

### Audit Only

To audit dependencies without making changes:

```bash
cargo run -- dependency-updates --audit
```

This will:
1. Scan all dependencies
2. Identify available updates
3. Detect breaking changes
4. Generate a report with recommendations
5. **No changes are made to your project**

### Dry Run

To preview changes without writing to disk:

```bash
cargo run -- dependency-updates --dry-run
```

This will:
1. Perform all phases (audit, update, verify)
2. Generate a report showing what would happen
3. **No changes are written to disk**

## Understanding the Report

### Report Structure

The generated report includes:

#### Summary Section
- Total dependencies scanned
- Number of dependencies with available updates
- Number of breaking changes detected
- Build and test status

#### Dependency List
- Current version
- Latest available version
- Whether it's a direct or transitive dependency
- Features enabled

#### Breaking Changes
- Dependency name and versions affected
- Category (API Change, Behavior Change, Feature Removal, Dependency Change)
- Severity (Low, Medium, High, Critical)
- Description of the change
- Migration guide with code examples

#### Build Results
- Success or failure status
- Compilation errors (if any)
- Warnings (if any)
- Build duration

#### Test Results
- Number of tests passed/failed
- Failed test names (if any)
- Test execution duration

### Example Report

```json
{
  "timestamp": "2025-01-15T10:30:45Z",
  "dependencies_scanned": 42,
  "dependencies_updated": 8,
  "breaking_changes_found": 2,
  "build_status": {
    "status": "success"
  },
  "test_status": {
    "status": "all_passed"
  },
  "details": [
    {
      "dependency": {
        "name": "serde",
        "current_version": "1.0.0",
        "latest_version": "1.1.0",
        "is_direct": true,
        "features": ["derive"],
        "yanked": false
      },
      "breaking_changes": [
        {
          "dependency": "serde",
          "from_version": "1.0.0",
          "to_version": "1.1.0",
          "category": "api_change",
          "description": "Serializer trait signature changed",
          "migration_guide": "Update your custom serializers to use the new trait signature",
          "severity": "high"
        }
      ],
      "success": true,
      "error": null
    }
  ]
}
```

## Breaking Changes

### What Are Breaking Changes?

Breaking changes are modifications to a dependency that require code changes to maintain compatibility. The module detects four types:

#### 1. API Changes
Changes to function signatures, trait definitions, or public types.

**Example**: A function parameter type changed from `&str` to `&[u8]`

**Migration**: Update all call sites to pass the new type

#### 2. Behavior Changes
Changes in how functions behave or what they return.

**Example**: A function now returns `Result<T>` instead of `Option<T>`

**Migration**: Update error handling to use the new return type

#### 3. Feature Removals
Features or APIs that were removed entirely.

**Example**: A deprecated function was removed

**Migration**: Use the recommended replacement function

#### 4. Dependency Changes
Changes in transitive dependencies that affect your code.

**Example**: A dependency updated its own dependencies in a breaking way

**Migration**: May require updates to your code if you use affected types

### Severity Levels

Each breaking change has a severity level:

- **Low**: Minor impact, easy to fix
- **Medium**: Moderate impact, requires some code changes
- **High**: Significant impact, requires substantial code changes
- **Critical**: Breaking impact, may require major refactoring

## Error Handling and Recovery

### Common Errors

#### 1. Cargo.toml Parse Error

**Error**: `Failed to parse Cargo.toml: ...`

**Cause**: Your `Cargo.toml` file has invalid TOML syntax

**Recovery**:
1. Check your `Cargo.toml` for syntax errors
2. Validate using `cargo check`
3. Fix any issues and retry

#### 2. Network Error

**Error**: `Failed to fetch latest version from crates.io: ...`

**Cause**: Cannot reach crates.io (network issue or crates.io is down)

**Recovery**:
1. Check your internet connection
2. Verify crates.io is accessible: `curl https://crates.io`
3. Retry after network is restored
4. Use cached data if available

#### 3. Build Failure

**Error**: `Build failed with errors: ...`

**Cause**: Updated dependencies introduced compilation errors

**Recovery**:
1. Review the compilation errors
2. Check the breaking change migration guides
3. Update your code to fix the errors
4. Run `cargo build` to verify fixes
5. Retry the dependency update

#### 4. Test Failure

**Error**: `Tests failed: ...`

**Cause**: Updated dependencies broke existing tests or functionality

**Recovery**:
1. Review which tests failed
2. Check the breaking change migration guides
3. Update your code to fix the failures
4. Run `cargo test` to verify fixes
5. Retry the dependency update

#### 5. Version Conflict

**Error**: `Dependency conflict: cannot resolve versions for ...`

**Cause**: Two dependencies require incompatible versions of the same transitive dependency

**Recovery**:
1. Review the conflicting dependencies
2. Check if newer versions of the conflicting dependencies are available
3. Consider updating the conflicting dependencies separately
4. Use `cargo tree` to visualize the dependency graph
5. Manually edit `Cargo.toml` if needed

### Rollback Procedure

If something goes wrong, you can rollback changes:

```bash
# Restore from git
git checkout Cargo.toml Cargo.lock

# Or manually restore from backup
cp Cargo.toml.backup Cargo.toml
cp Cargo.lock.backup Cargo.lock

# Verify the rollback
cargo build
cargo test
```

### Getting Help

If you encounter issues:

1. **Check the migration guides** in the report for each breaking change
2. **Review the error messages** carefully - they often suggest fixes
3. **Check the dependency's changelog** on crates.io
4. **Search for similar issues** on GitHub or Stack Overflow
5. **Ask for help** in the Rust community forums

## Best Practices

### 1. Regular Updates

Update dependencies regularly (monthly or quarterly) rather than all at once:

```bash
# Monthly audit
cargo run -- dependency-updates --audit

# Quarterly full updates
cargo run -- dependency-updates --full
```

### 2. Test Thoroughly

Always run the full test suite after updates:

```bash
cargo test --all
cargo test --all --release
cargo test --doc
```

### 3. Review Breaking Changes

Carefully review all breaking changes before applying updates:

1. Read the migration guide for each breaking change
2. Understand the impact on your code
3. Plan code changes needed
4. Test thoroughly after making changes

### 4. Update One at a Time

For major updates, consider updating dependencies one at a time:

```bash
# Update one dependency
cargo update serde

# Test thoroughly
cargo test --all

# Then update the next one
cargo update tokio
```

### 5. Keep Backups

Always keep backups of your `Cargo.toml` and `Cargo.lock`:

```bash
cp Cargo.toml Cargo.toml.backup
cp Cargo.lock Cargo.lock.backup
```

### 6. Use Version Constraints

Use appropriate version constraints in `Cargo.toml`:

```toml
# Allow patch updates only (recommended for stable)
serde = "1.0.0"

# Allow minor and patch updates
serde = "1.0"

# Allow major, minor, and patch updates (use with caution)
serde = "*"
```

## Advanced Usage

### Custom Configuration

You can customize the update process:

```bash
# Audit only, no updates
cargo run -- dependency-updates --audit-only

# Dry run to preview changes
cargo run -- dependency-updates --dry-run

# Full workflow with verbose output
cargo run -- dependency-updates --full --verbose

# Generate report in specific format
cargo run -- dependency-updates --full --format json > report.json
cargo run -- dependency-updates --full --format markdown > report.md
```

### Filtering Dependencies

Update only specific dependencies:

```bash
# Update only direct dependencies
cargo run -- dependency-updates --direct-only

# Update only specific dependency
cargo run -- dependency-updates --include serde,tokio

# Exclude specific dependencies
cargo run -- dependency-updates --exclude dev-dependencies
```

### Performance Tuning

For large projects with many dependencies:

```bash
# Use parallel processing
cargo run -- dependency-updates --parallel

# Limit concurrent operations
cargo run -- dependency-updates --max-concurrent 4

# Cache crates.io responses
cargo run -- dependency-updates --cache-dir ~/.cargo/dependency-updates-cache
```

## Troubleshooting

### Slow Updates

If updates are taking too long:

1. Check your internet connection
2. Use `--cache-dir` to cache crates.io responses
3. Use `--parallel` for faster processing
4. Consider updating fewer dependencies at once

### Memory Issues

If you run out of memory:

1. Close other applications
2. Use `--max-concurrent 1` to reduce memory usage
3. Update dependencies in smaller batches

### Disk Space Issues

If you run out of disk space:

1. Clean up old builds: `cargo clean`
2. Remove old reports: `rm -rf reports/`
3. Free up disk space and retry

## Integration with CI/CD

### GitHub Actions

```yaml
name: Dependency Updates

on:
  schedule:
    - cron: '0 0 1 * *'  # Monthly

jobs:
  update-dependencies:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - name: Run dependency updates
        run: cargo run -- dependency-updates --full
      - name: Create pull request
        uses: peter-evans/create-pull-request@v3
        with:
          commit-message: 'chore: update dependencies'
          title: 'Dependency Updates'
          body: 'See attached report for details'
```

### GitLab CI

```yaml
dependency-updates:
  stage: maintenance
  script:
    - cargo run -- dependency-updates --full
  artifacts:
    paths:
      - report.json
    reports:
      dependency_scanning: report.json
  only:
    - schedules
```

## FAQ

### Q: Will updating dependencies break my code?

**A**: Possibly, but the module helps you identify and fix issues:
- Breaking changes are detected and documented
- Build validation catches compilation errors
- Test execution verifies functionality
- Migration guides help you fix issues

### Q: How often should I update dependencies?

**A**: It depends on your project:
- **Security patches**: Apply immediately
- **Bug fixes**: Apply monthly
- **New features**: Apply quarterly
- **Major versions**: Apply carefully, one at a time

### Q: Can I update only specific dependencies?

**A**: Yes, use the `--include` flag:
```bash
cargo run -- dependency-updates --include serde,tokio
```

### Q: What if a dependency has no updates?

**A**: It will be listed in the report but not updated. The module only updates dependencies with available newer versions.

### Q: Can I automate dependency updates?

**A**: Yes, use CI/CD integration (see above) or cron jobs:
```bash
# Add to crontab for monthly updates
0 0 1 * * cd /path/to/project && cargo run -- dependency-updates --full
```

### Q: What if I disagree with a breaking change classification?

**A**: You can:
1. Review the dependency's changelog
2. Check the migration guide
3. Adjust your code accordingly
4. Report issues to the dependency maintainers

## See Also

- [Breaking Change Detection Guide](./m2-dependency-updates-breaking-changes.md)
- [Error Handling and Recovery Guide](./m2-dependency-updates-error-handling.md)
- [Example Reports](./m2-dependency-updates-examples.md)
- [API Reference](./m2-api-reference.md)
