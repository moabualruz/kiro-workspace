# Error Handling and Recovery Guide

## Overview

The Dependency Updates module provides comprehensive error handling to help you identify and resolve issues during the audit, update, and verification phases. This guide explains common errors, their causes, and recovery procedures.

## Error Categories

### 1. Audit Phase Errors

Errors that occur during dependency scanning and analysis.

#### Cargo.toml Parse Error

**Error Message**:
```
Error: Failed to parse Cargo.toml: expected key at line 5, column 3
```

**Causes**:
- Invalid TOML syntax in `Cargo.toml`
- Incorrect indentation
- Missing quotes around strings
- Invalid version specifiers

**Recovery Steps**:

1. **Validate TOML syntax**:
   ```bash
   cargo check
   ```

2. **Check for common issues**:
   - Ensure all strings are quoted: `name = "my-crate"` not `name = my-crate`
   - Ensure version specifiers are valid: `"1.0.0"` or `"^1.0"` not `"1.0.0.0"`
   - Ensure tables are properly formatted: `[dependencies]` not `[dependencies }`

3. **Use a TOML validator**:
   ```bash
   # Online: https://www.toml-lint.com/
   # Or use an editor with TOML support
   ```

4. **Fix the issue** and retry:
   ```bash
   cargo run -- dependency-updates --audit
   ```

#### Cargo.lock Parse Error

**Error Message**:
```
Error: Failed to parse Cargo.lock: expected key at line 42, column 1
```

**Causes**:
- Corrupted `Cargo.lock` file
- Invalid TOML syntax in `Cargo.lock`
- File encoding issues

**Recovery Steps**:

1. **Regenerate Cargo.lock**:
   ```bash
   rm Cargo.lock
   cargo update
   ```

2. **Or restore from backup**:
   ```bash
   git checkout Cargo.lock
   ```

3. **Verify the fix**:
   ```bash
   cargo build
   ```

4. **Retry the update**:
   ```bash
   cargo run -- dependency-updates --audit
   ```

#### Network Error

**Error Message**:
```
Error: Failed to fetch latest version from crates.io: connection timeout
```

**Causes**:
- No internet connection
- crates.io is unreachable
- Network firewall blocking access
- DNS resolution failure

**Recovery Steps**:

1. **Check internet connection**:
   ```bash
   ping 8.8.8.8
   ```

2. **Verify crates.io is accessible**:
   ```bash
   curl https://crates.io
   ```

3. **Check DNS resolution**:
   ```bash
   nslookup crates.io
   ```

4. **Try with a proxy** (if behind corporate firewall):
   ```bash
   cargo config set http.proxy "http://proxy.example.com:8080"
   ```

5. **Use cached data** (if available):
   ```bash
   cargo run -- dependency-updates --audit --use-cache
   ```

6. **Retry when network is restored**:
   ```bash
   cargo run -- dependency-updates --audit
   ```

#### Version Not Found

**Error Message**:
```
Error: Version 2.0.0 not found for dependency 'serde'
```

**Causes**:
- Dependency version doesn't exist on crates.io
- Typo in dependency name
- Dependency was yanked
- Dependency was removed

**Recovery Steps**:

1. **Check the dependency on crates.io**:
   ```bash
   # Visit https://crates.io/crates/serde
   # Or use cargo search
   cargo search serde
   ```

2. **Verify the version exists**:
   ```bash
   # Check available versions
   cargo search serde --limit 100
   ```

3. **If version is yanked**, use a different version:
   ```toml
   # Instead of
   serde = "2.0.0"  # yanked
   
   # Use
   serde = "2.0.1"  # or another available version
   ```

4. **If dependency was removed**, find a replacement:
   ```bash
   # Search for alternatives
   cargo search serialization
   ```

### 2. Update Phase Errors

Errors that occur during dependency version updates.

#### Dependency Conflict

**Error Message**:
```
Error: Dependency conflict: cannot resolve versions for 'bytes'
  - dependency-a requires bytes ^0.5
  - dependency-b requires bytes ^1.0
```

**Causes**:
- Two dependencies require incompatible versions of the same transitive dependency
- Version constraints are too strict
- Dependency versions are not compatible

**Recovery Steps**:

1. **Visualize the dependency tree**:
   ```bash
   cargo tree
   ```

2. **Identify the conflicting dependencies**:
   ```bash
   cargo tree | grep bytes
   ```

3. **Check for newer versions** of the conflicting dependencies:
   ```bash
   cargo search dependency-a
   cargo search dependency-b
   ```

4. **Update the conflicting dependencies** to versions that support the same transitive dependency:
   ```toml
   dependency-a = "2.0"  # supports bytes ^1.0
   dependency-b = "3.0"  # supports bytes ^1.0
   ```

5. **Or relax version constraints**:
   ```toml
   # Instead of
   dependency-a = "1.0"
   
   # Use
   dependency-a = "1.0 || 2.0"
   ```

6. **Verify the fix**:
   ```bash
   cargo tree
   cargo build
   ```

#### File Write Error

**Error Message**:
```
Error: Failed to write Cargo.toml: Permission denied
```

**Causes**:
- File permissions issue
- Disk is full
- File is locked by another process
- File system is read-only

**Recovery Steps**:

1. **Check file permissions**:
   ```bash
   ls -la Cargo.toml
   ```

2. **Fix permissions** (if needed):
   ```bash
   chmod 644 Cargo.toml
   ```

3. **Check disk space**:
   ```bash
   df -h
   ```

4. **Free up disk space** (if needed):
   ```bash
   cargo clean
   rm -rf target/
   ```

5. **Check for locked files**:
   ```bash
   # Close any editors or IDEs that have Cargo.toml open
   ```

6. **Retry the update**:
   ```bash
   cargo run -- dependency-updates --update
   ```

#### Incompatible Version

**Error Message**:
```
Error: No compatible version found for 'serde' with constraints '^1.0, <1.5'
```

**Causes**:
- Version constraints are too restrictive
- No version exists that satisfies all constraints
- Dependency was removed or abandoned

**Recovery Steps**:

1. **Review version constraints**:
   ```toml
   serde = "^1.0, <1.5"  # Too restrictive
   ```

2. **Relax constraints**:
   ```toml
   serde = "^1.0"  # Allow any 1.x version
   ```

3. **Or specify exact version**:
   ```toml
   serde = "1.0.0"  # Use specific version
   ```

4. **Check available versions**:
   ```bash
   cargo search serde --limit 100
   ```

5. **Verify the fix**:
   ```bash
   cargo build
   ```

### 3. Verification Phase Errors

Errors that occur during build and test validation.

#### Build Failure

**Error Message**:
```
Error: Build failed with errors:
  error[E0308]: mismatched types
    expected `Result<String, Error>`
    found `String`
```

**Causes**:
- Breaking changes in updated dependencies
- Code incompatible with new dependency versions
- Missing imports or type changes

**Recovery Steps**:

1. **Review the compilation error**:
   ```bash
   cargo build
   ```

2. **Check the breaking change migration guide**:
   - Review the report for breaking changes
   - Check the dependency's changelog
   - Look for migration guides

3. **Update your code** to fix the error:
   ```rust
   // Before
   let result = serialize(&value);
   
   // After (if serialize now returns Result)
   let result = serialize(&value)?;
   ```

4. **Verify the fix**:
   ```bash
   cargo build
   ```

5. **Repeat for each compilation error**

#### Test Failure

**Error Message**:
```
Error: Tests failed:
  test test_serialization ... FAILED
  
  thread 'test_serialization' panicked at 'assertion failed: ...'
```

**Causes**:
- Behavior changes in updated dependencies
- Tests expecting old behavior
- Functionality regressions

**Recovery Steps**:

1. **Run the failing test** with more details:
   ```bash
   cargo test test_serialization -- --nocapture
   ```

2. **Review the test failure**:
   - What was expected?
   - What actually happened?
   - Did a dependency change cause this?

3. **Check the breaking change migration guide**:
   - Review the report for behavior changes
   - Check the dependency's changelog

4. **Update the test** or your code:
   ```rust
   // Before
   assert_eq!(serialize(&value), "expected");
   
   // After (if serialize now returns Result)
   assert_eq!(serialize(&value)?, "expected");
   ```

5. **Verify the fix**:
   ```bash
   cargo test
   ```

#### Regression Detection

**Error Message**:
```
Error: Regression detected:
  - test_feature_x: PASSED before, FAILED after
  - test_feature_y: PASSED before, FAILED after
```

**Causes**:
- Behavior changes in updated dependencies
- Unintended side effects of updates
- Incomplete migration of breaking changes

**Recovery Steps**:

1. **Identify which tests regressed**:
   ```bash
   cargo test
   ```

2. **Run each failing test individually**:
   ```bash
   cargo test test_feature_x -- --nocapture
   ```

3. **Determine the root cause**:
   - Is it a breaking change?
   - Is it a behavior change?
   - Is it a bug in the updated dependency?

4. **Fix the issue**:
   - Update your code for breaking changes
   - Adjust tests for behavior changes
   - Report bugs to dependency maintainers

5. **Verify all tests pass**:
   ```bash
   cargo test --all
   ```

## Recovery Procedures

### Rollback Procedure

If something goes wrong and you need to revert changes:

#### Option 1: Git Rollback

```bash
# Revert to previous state
git checkout Cargo.toml Cargo.lock

# Verify
cargo build
cargo test
```

#### Option 2: Manual Restore

```bash
# Restore from backup
cp Cargo.toml.backup Cargo.toml
cp Cargo.lock.backup Cargo.lock

# Verify
cargo build
cargo test
```

#### Option 3: Partial Rollback

```bash
# Revert only specific dependencies
git checkout Cargo.toml  # Revert all
# Then manually edit to keep some updates

# Or use cargo update to revert specific dependency
cargo update serde --precise 1.0.0
```

### Partial Recovery

If only some dependencies have issues:

```bash
# Revert problematic dependency
cargo update serde --precise 1.0.0

# Keep other updates
# Verify
cargo build
cargo test
```

### Incremental Recovery

If you have many issues, fix them incrementally:

1. **Fix one issue at a time**:
   ```bash
   cargo build  # See first error
   # Fix the error
   cargo build  # See next error
   ```

2. **Test after each fix**:
   ```bash
   cargo test
   ```

3. **Commit after each fix**:
   ```bash
   git add .
   git commit -m "Fix breaking change in serde"
   ```

## Prevention Strategies

### 1. Regular Updates

Update dependencies regularly instead of all at once:

```bash
# Monthly audit
cargo run -- dependency-updates --audit

# Quarterly updates
cargo run -- dependency-updates --full
```

### 2. Dry Run First

Always do a dry run before actual updates:

```bash
# Preview changes
cargo run -- dependency-updates --dry-run

# Review the report
cat report.json

# Then do actual update
cargo run -- dependency-updates --full
```

### 3. Test Coverage

Maintain high test coverage to catch regressions:

```bash
# Check coverage
cargo tarpaulin --out Html

# Aim for 80%+ coverage
```

### 4. Dependency Pinning

Pin critical dependencies to stable versions:

```toml
# Pin to specific version
serde = "=1.0.0"

# Or use conservative constraints
tokio = "1.0"  # Allow 1.x but not 2.x
```

### 5. Staged Rollout

Update dependencies in stages:

```bash
# Stage 1: Update dev dependencies
cargo update --dev-dependencies

# Stage 2: Update build dependencies
cargo update --build-dependencies

# Stage 3: Update regular dependencies
cargo update
```

## Getting Help

### Resources

1. **Dependency Documentation**:
   - Check the dependency's official documentation
   - Look for migration guides
   - Review the changelog

2. **Community Resources**:
   - [Rust Forum](https://users.rust-lang.org/)
   - [Stack Overflow](https://stackoverflow.com/questions/tagged/rust)
   - [Reddit r/rust](https://www.reddit.com/r/rust/)

3. **Issue Trackers**:
   - Check the dependency's GitHub issues
   - Search for similar problems
   - Report new issues if needed

### Asking for Help

When asking for help, provide:

1. **Error message** (full output)
2. **Dependency versions** (before and after)
3. **Relevant code** (minimal example)
4. **Steps to reproduce** (how to trigger the error)
5. **Environment** (OS, Rust version, etc.)

Example:

```
I'm updating serde from 1.0.0 to 2.0.0 and getting this error:

Error: Build failed with errors:
  error[E0308]: mismatched types
    expected `Result<String, Error>`
    found `String`
    --> src/main.rs:42:20

My code:
  let json = serde::serialize(&value);

Environment:
  - OS: Ubuntu 20.04
  - Rust: 1.70.0
  - serde: 1.0.0 → 2.0.0
```

## Troubleshooting Checklist

- [ ] Read the error message carefully
- [ ] Check the dependency's changelog
- [ ] Review the breaking change migration guide
- [ ] Try a dry run first
- [ ] Update one dependency at a time
- [ ] Run tests after each update
- [ ] Check for similar issues online
- [ ] Ask for help if stuck
- [ ] Document the solution for future reference

## See Also

- [User Guide](./m2-dependency-updates-user-guide.md)
- [Breaking Change Detection](./m2-dependency-updates-breaking-changes.md)
- [Example Reports](./m2-dependency-updates-examples.md)
- [API Reference](./m2-api-reference.md)
