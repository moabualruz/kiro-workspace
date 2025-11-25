# Example Reports and Scenarios

## Overview

This document provides example reports and scenarios to help you understand the output of the Dependency Updates feature and how to interpret the results.

## Example 1: Successful Update with Minor Breaking Changes

### Scenario

A project with 15 dependencies, 3 have available updates:
- `serde`: 1.0.0 → 1.1.0 (minor update, no breaking changes)
- `tokio`: 1.0.0 → 1.1.0 (minor update, no breaking changes)
- `hyper`: 0.14.0 → 0.15.0 (minor update, 1 breaking change)

### Report

```json
{
  "timestamp": "2025-01-15T10:30:45Z",
  "dependencies_scanned": 15,
  "dependencies_updated": 3,
  "breaking_changes_found": 1,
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
      "breaking_changes": [],
      "success": true,
      "error": null
    },
    {
      "dependency": {
        "name": "tokio",
        "current_version": "1.0.0",
        "latest_version": "1.1.0",
        "is_direct": true,
        "features": ["full"],
        "yanked": false
      },
      "breaking_changes": [],
      "success": true,
      "error": null
    },
    {
      "dependency": {
        "name": "hyper",
        "current_version": "0.14.0",
        "latest_version": "0.15.0",
        "is_direct": true,
        "features": [],
        "yanked": false
      },
      "breaking_changes": [
        {
          "dependency": "hyper",
          "from_version": "0.14.0",
          "to_version": "0.15.0",
          "category": "api_change",
          "description": "Request::new() now requires a method parameter",
          "migration_guide": "Update all Request::new() calls to include the HTTP method: Request::new(Method::GET, uri)",
          "severity": "medium"
        }
      ],
      "success": true,
      "error": null
    }
  ]
}
```

### Interpretation

✅ **Status**: All updates successful

- 3 dependencies updated
- 1 breaking change detected (medium severity)
- Build succeeded
- All tests passed

**Action**: Review the breaking change in hyper and update your code accordingly.

### Code Changes Needed

```rust
// Before
let req = Request::new(uri);

// After
let req = Request::new(Method::GET, uri);
```

---

## Example 2: Update with Build Failure

### Scenario

A project updating `serde` from 1.0.0 to 2.0.0, which has breaking changes that cause compilation errors.

### Report

```json
{
  "timestamp": "2025-01-15T11:45:30Z",
  "dependencies_scanned": 10,
  "dependencies_updated": 1,
  "breaking_changes_found": 2,
  "build_status": {
    "status": "failed",
    "errors": [
      "error[E0308]: mismatched types",
      "  expected `Result<String, serde::Error>`",
      "  found `String`",
      "  --> src/main.rs:42:20",
      "",
      "error[E0599]: no method named `serialize_with_options` found",
      "  --> src/lib.rs:15:10"
    ]
  },
  "test_status": {
    "status": "some_failed",
    "failures": []
  },
  "details": [
    {
      "dependency": {
        "name": "serde",
        "current_version": "1.0.0",
        "latest_version": "2.0.0",
        "is_direct": true,
        "features": ["derive"],
        "yanked": false
      },
      "breaking_changes": [
        {
          "dependency": "serde",
          "from_version": "1.0.0",
          "to_version": "2.0.0",
          "category": "api_change",
          "description": "serialize() now returns Result<String, Error> instead of String",
          "migration_guide": "Update all serialize() calls to handle the Result type:\n\nBefore:\n  let json = serde::serialize(&value);\n\nAfter:\n  let json = serde::serialize(&value)?;",
          "severity": "high"
        },
        {
          "dependency": "serde",
          "from_version": "1.0.0",
          "to_version": "2.0.0",
          "category": "feature_removal",
          "description": "serialize_with_options() method was removed",
          "migration_guide": "Use serialize() with a configuration object instead:\n\nBefore:\n  let json = serde::serialize_with_options(&value, options);\n\nAfter:\n  let json = serde::serialize_with_config(&value, &config)?;",
          "severity": "high"
        }
      ],
      "success": false,
      "error": "Build failed with 2 compilation errors"
    }
  ]
}
```

### Interpretation

❌ **Status**: Update failed due to breaking changes

- 1 dependency updated
- 2 breaking changes detected (both high severity)
- Build failed with 2 compilation errors
- Tests not run (build failed first)

**Action**: Fix the compilation errors by updating your code for the breaking changes.

### Code Changes Needed

```rust
// Error 1: serialize() now returns Result
// Before
let json = serde::serialize(&value);

// After
let json = serde::serialize(&value)?;

// Error 2: serialize_with_options() was removed
// Before
let json = serde::serialize_with_options(&value, options);

// After
let json = serde::serialize_with_config(&value, &config)?;
```

---

## Example 3: Update with Test Failures

### Scenario

A project updating `tokio` from 1.0.0 to 1.1.0. The build succeeds but tests fail due to behavior changes.

### Report

```json
{
  "timestamp": "2025-01-15T13:20:15Z",
  "dependencies_scanned": 12,
  "dependencies_updated": 1,
  "breaking_changes_found": 1,
  "build_status": {
    "status": "success"
  },
  "test_status": {
    "status": "some_failed",
    "failures": [
      "test test_timeout_behavior ... FAILED",
      "test test_spawn_behavior ... FAILED"
    ]
  },
  "details": [
    {
      "dependency": {
        "name": "tokio",
        "current_version": "1.0.0",
        "latest_version": "1.1.0",
        "is_direct": true,
        "features": ["full"],
        "yanked": false
      },
      "breaking_changes": [
        {
          "dependency": "tokio",
          "from_version": "1.0.0",
          "to_version": "1.1.0",
          "category": "behavior_change",
          "description": "Task timeout behavior changed: timeouts now trigger immediately instead of at the next yield point",
          "migration_guide": "Update tests that rely on the old timeout behavior:\n\nBefore:\n  tokio::time::timeout(Duration::from_millis(100), task).await\n  // Would wait until next yield point\n\nAfter:\n  tokio::time::timeout(Duration::from_millis(100), task).await\n  // Triggers immediately",
          "severity": "medium"
        }
      ],
      "success": true,
      "error": null
    }
  ]
}
```

### Interpretation

⚠️ **Status**: Update succeeded but tests failed

- 1 dependency updated
- 1 breaking change detected (medium severity, behavior change)
- Build succeeded
- 2 tests failed due to behavior change

**Action**: Update the failing tests to work with the new timeout behavior.

### Code Changes Needed

```rust
// Before: Test expected timeout at next yield point
#[tokio::test]
async fn test_timeout_behavior() {
    let result = tokio::time::timeout(
        Duration::from_millis(100),
        async {
            // Some work
            tokio::task::yield_now().await;
            "done"
        }
    ).await;
    
    assert!(result.is_ok());  // Would pass with old behavior
}

// After: Test expects immediate timeout
#[tokio::test]
async fn test_timeout_behavior() {
    let result = tokio::time::timeout(
        Duration::from_millis(100),
        async {
            // Some work
            tokio::task::yield_now().await;
            "done"
        }
    ).await;
    
    assert!(result.is_err());  // Now times out immediately
}
```

---

## Example 4: Dependency Conflict

### Scenario

A project trying to update dependencies but encountering version conflicts.

### Report

```json
{
  "timestamp": "2025-01-15T14:55:00Z",
  "dependencies_scanned": 20,
  "dependencies_updated": 0,
  "breaking_changes_found": 0,
  "build_status": {
    "status": "failed",
    "errors": [
      "error: dependency conflict",
      "  dependency-a requires bytes ^0.5",
      "  dependency-b requires bytes ^1.0",
      "  no version of bytes satisfies both constraints"
    ]
  },
  "test_status": {
    "status": "some_failed",
    "failures": []
  },
  "details": []
}
```

### Interpretation

❌ **Status**: Update failed due to dependency conflict

- 0 dependencies updated
- Dependency conflict detected
- Build failed
- Tests not run

**Action**: Resolve the version conflict by updating one of the conflicting dependencies.

### Resolution Steps

```bash
# 1. Visualize the dependency tree
cargo tree | grep bytes

# 2. Find versions that support the same bytes version
# Check dependency-a for versions supporting bytes ^1.0
cargo search dependency-a

# 3. Update to compatible versions
# Edit Cargo.toml
dependency-a = "2.0"  # Now supports bytes ^1.0
dependency-b = "3.0"  # Supports bytes ^1.0

# 4. Verify the fix
cargo tree | grep bytes
cargo build
```

---

## Example 5: Successful Audit (No Updates)

### Scenario

A project where all dependencies are already up to date.

### Report

```json
{
  "timestamp": "2025-01-15T15:30:20Z",
  "dependencies_scanned": 18,
  "dependencies_updated": 0,
  "breaking_changes_found": 0,
  "build_status": {
    "status": "success"
  },
  "test_status": {
    "status": "all_passed"
  },
  "details": []
}
```

### Interpretation

✅ **Status**: All dependencies are up to date

- 18 dependencies scanned
- 0 updates available
- 0 breaking changes
- Build succeeded
- All tests passed

**Action**: No action needed. Your dependencies are current.

---

## Example 6: Multiple Breaking Changes

### Scenario

A project updating multiple dependencies with several breaking changes.

### Report

```json
{
  "timestamp": "2025-01-15T16:45:10Z",
  "dependencies_scanned": 25,
  "dependencies_updated": 4,
  "breaking_changes_found": 5,
  "build_status": {
    "status": "failed",
    "errors": [
      "error[E0308]: mismatched types",
      "error[E0599]: no method named `old_method` found",
      "error[E0433]: cannot find function `old_function` in this scope"
    ]
  },
  "test_status": {
    "status": "some_failed",
    "failures": []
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
          "description": "serialize() return type changed",
          "migration_guide": "Update serialize() calls to handle Result",
          "severity": "high"
        }
      ],
      "success": false,
      "error": "Build failed"
    },
    {
      "dependency": {
        "name": "tokio",
        "current_version": "1.0.0",
        "latest_version": "1.1.0",
        "is_direct": true,
        "features": ["full"],
        "yanked": false
      },
      "breaking_changes": [
        {
          "dependency": "tokio",
          "from_version": "1.0.0",
          "to_version": "1.1.0",
          "category": "feature_removal",
          "description": "old_method() was removed",
          "migration_guide": "Use new_method() instead",
          "severity": "medium"
        }
      ],
      "success": false,
      "error": "Build failed"
    }
  ]
}
```

### Interpretation

❌ **Status**: Multiple breaking changes need attention

- 4 dependencies updated
- 5 breaking changes detected
- Build failed with 3 compilation errors
- Multiple dependencies have issues

**Action**: Fix each breaking change systematically, one at a time.

### Recommended Approach

1. **Fix serde breaking change first** (high severity)
2. **Test**: `cargo build`
3. **Fix tokio breaking change** (medium severity)
4. **Test**: `cargo build`
5. **Run full test suite**: `cargo test --all`
6. **Commit**: `git commit -m "Update dependencies with breaking changes"`

---

## Example 7: Dry Run Report

### Scenario

A project running a dry run to preview changes without actually updating.

### Report

```json
{
  "timestamp": "2025-01-15T17:20:00Z",
  "dependencies_scanned": 15,
  "dependencies_updated": 3,
  "breaking_changes_found": 1,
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
      "breaking_changes": [],
      "success": true,
      "error": null
    }
  ],
  "dry_run": true,
  "note": "This is a dry run. No changes were written to disk."
}
```

### Interpretation

ℹ️ **Status**: Dry run completed successfully

- 3 dependencies would be updated
- 1 breaking change would be detected
- Build would succeed
- Tests would pass
- **No changes were written to disk**

**Action**: Review the report and decide whether to proceed with the actual update.

---

## Report Formats

### JSON Format

```bash
cargo run -- dependency-updates --full --format json > report.json
```

**Use when**: Programmatic processing, CI/CD integration, automated analysis

### Markdown Format

```bash
cargo run -- dependency-updates --full --format markdown > report.md
```

**Use when**: Human review, documentation, sharing with team

### HTML Format

```bash
cargo run -- dependency-updates --full --format html > report.html
```

**Use when**: Web viewing, presentations, archival

### Text Format

```bash
cargo run -- dependency-updates --full --format text
```

**Use when**: Terminal viewing, quick review, piping to other tools

---

## See Also

- [User Guide](./m2-dependency-updates-user-guide.md)
- [Breaking Change Detection](./m2-dependency-updates-breaking-changes.md)
- [Error Handling and Recovery](./m2-dependency-updates-error-handling.md)
- [API Reference](./m2-api-reference.md)
