# Quality Checks CLI Usage Guide

## Overview

The Quality Checks CLI provides a command-line interface for running quality checks on your Rust codebase. This guide covers all available commands, options, and usage patterns.

## Installation

The quality checks CLI is built into the workspace-tools binary:

```bash
cd automation
cargo build --bin workspace-tools
```

## Basic Usage

### Run All Checks

```bash
cargo run --bin workspace-tools -- quality-checks run
```

This executes all four checks (formatting, linting, compilation, security) in parallel and reports results.

**Output**:
```
Quality Check Results
====================

Formatting: ✓ PASSED (0.45s)
  ✓ No violations

Linting: ✓ PASSED (2.15s)
  ✓ No violations

Compilation: ✓ PASSED (1.80s)
  ✓ No violations

Security: ✓ PASSED (0.30s)
  ✓ No violations

Summary
-------
Success: 4 checks passed in 4.70s
Total violations: 0
```

### Run Specific Check

Run only the formatting check:

```bash
cargo run --bin workspace-tools -- quality-checks format
```

Run only the linting check:

```bash
cargo run --bin workspace-tools -- quality-checks lint
```

Run only the compilation check:

```bash
cargo run --bin workspace-tools -- quality-checks compile
```

Run only the security audit:

```bash
cargo run --bin workspace-tools -- quality-checks audit
```

### Run Specific Check via `run` Command

```bash
cargo run --bin workspace-tools -- quality-checks run --check formatting
cargo run --bin workspace-tools -- quality-checks run --check linting
cargo run --bin workspace-tools -- quality-checks run --check compilation
cargo run --bin workspace-tools -- quality-checks run --check security
```

## Command Reference

### `quality-checks run`

Run all quality checks or a specific check.

**Syntax**:
```bash
cargo run --bin workspace-tools -- quality-checks run [OPTIONS]
```

**Options**:

| Option | Short | Long | Values | Description |
|--------|-------|------|--------|-------------|
| Check Type | | `--check` | formatting, linting, compilation, security | Run specific check (optional) |
| Verbose | `-v` | `--verbose` | | Enable verbose output with detailed information |
| Format | | `--format` | text, json | Output format (default: text) |

**Examples**:

```bash
# Run all checks with default output
cargo run --bin workspace-tools -- quality-checks run

# Run specific check
cargo run --bin workspace-tools -- quality-checks run --check linting

# Run with verbose output
cargo run --bin workspace-tools -- quality-checks run --verbose

# Run with JSON output
cargo run --bin workspace-tools -- quality-checks run --format json

# Run specific check with verbose JSON output
cargo run --bin workspace-tools -- quality-checks run --check formatting --verbose --format json
```

### `quality-checks format`

Run formatting check only.

**Syntax**:
```bash
cargo run --bin workspace-tools -- quality-checks format [OPTIONS]
```

**Options**:

| Option | Short | Long | Values | Description |
|--------|-------|------|--------|-------------|
| Verbose | `-v` | `--verbose` | | Enable verbose output |
| Format | | `--format` | text, json | Output format (default: text) |

**Examples**:

```bash
# Run formatting check
cargo run --bin workspace-tools -- quality-checks format

# Run with verbose output
cargo run --bin workspace-tools -- quality-checks format --verbose

# Run with JSON output
cargo run --bin workspace-tools -- quality-checks format --format json
```

### `quality-checks lint`

Run linting check only.

**Syntax**:
```bash
cargo run --bin workspace-tools -- quality-checks lint [OPTIONS]
```

**Options**:

| Option | Short | Long | Values | Description |
|--------|-------|------|--------|-------------|
| Verbose | `-v` | `--verbose` | | Enable verbose output |
| Format | | `--format` | text, json | Output format (default: text) |

**Examples**:

```bash
# Run linting check
cargo run --bin workspace-tools -- quality-checks lint

# Run with verbose output
cargo run --bin workspace-tools -- quality-checks lint --verbose

# Run with JSON output
cargo run --bin workspace-tools -- quality-checks lint --format json
```

### `quality-checks compile`

Run compilation check only.

**Syntax**:
```bash
cargo run --bin workspace-tools -- quality-checks compile [OPTIONS]
```

**Options**:

| Option | Short | Long | Values | Description |
|--------|-------|------|--------|-------------|
| Verbose | `-v` | `--verbose` | | Enable verbose output |
| Format | | `--format` | text, json | Output format (default: text) |

**Examples**:

```bash
# Run compilation check
cargo run --bin workspace-tools -- quality-checks compile

# Run with verbose output
cargo run --bin workspace-tools -- quality-checks compile --verbose

# Run with JSON output
cargo run --bin workspace-tools -- quality-checks compile --format json
```

### `quality-checks audit`

Run security audit only.

**Syntax**:
```bash
cargo run --bin workspace-tools -- quality-checks audit [OPTIONS]
```

**Options**:

| Option | Short | Long | Values | Description |
|--------|-------|------|--------|-------------|
| Verbose | `-v` | `--verbose` | | Enable verbose output |
| Format | | `--format` | text, json | Output format (default: text) |

**Examples**:

```bash
# Run security audit
cargo run --bin workspace-tools -- quality-checks audit

# Run with verbose output
cargo run --bin workspace-tools -- quality-checks audit --verbose

# Run with JSON output
cargo run --bin workspace-tools -- quality-checks audit --format json
```

## Output Formats

### Text Format (Default)

Human-readable output suitable for terminal display:

```
Quality Check Results
====================

Formatting: ✓ PASSED (0.45s)
  ✓ No violations

Linting: ✗ FAILED (2.15s)
  ⚠ src/main.rs:42:10: unnecessary clone
      → Remove unnecessary clone to improve performance

Compilation: ✓ PASSED (1.80s)
  ✓ No violations

Security: ✓ PASSED (0.30s)
  ✓ No violations

Summary
-------
Failed: 1 checks failed with 1 violations in 4.70s
Total violations: 1
```

### JSON Format

Machine-readable JSON output suitable for automation and CI/CD integration:

```json
{
  "overall_status": "Failed: 1 checks failed with 1 violations in 4.70s",
  "checks": {
    "formatting": {
      "check_type": "Formatting",
      "status": "Passed",
      "violations": [],
      "execution_time_ms": 450
    },
    "linting": {
      "check_type": "Linting",
      "status": "Failed",
      "violations": [
        {
          "file": "src/main.rs",
          "line": 42,
          "column": 10,
          "severity": "warning",
          "message": "unnecessary clone",
          "suggestion": "Remove unnecessary clone to improve performance"
        }
      ],
      "execution_time_ms": 2150
    },
    "compilation": {
      "check_type": "Compilation",
      "status": "Passed",
      "violations": [],
      "execution_time_ms": 1800
    },
    "security": {
      "check_type": "Security",
      "status": "Passed",
      "violations": [],
      "execution_time_ms": 300
    }
  },
  "total_violations": 1
}
```

## Exit Codes

The CLI uses standard exit codes:

| Code | Meaning | Example |
|------|---------|---------|
| 0 | All checks passed | All violations fixed |
| 1 | One or more checks failed | Formatting violations detected |
| 2 | Invalid command-line arguments | Unknown check type |

**Example**:

```bash
cargo run --bin workspace-tools -- quality-checks run
echo $?  # Prints 0 if all checks passed, 1 if any failed
```

## Common Usage Patterns

### Pre-Commit Hook

Run checks before committing:

```bash
#!/bin/bash
# .git/hooks/pre-commit

cd automation
cargo run --bin workspace-tools -- quality-checks run
if [ $? -ne 0 ]; then
  echo "Quality checks failed. Fix issues and try again."
  exit 1
fi
```

### CI/CD Integration

Run checks in CI/CD pipeline:

```bash
# In your CI/CD script
cd automation
cargo run --bin workspace-tools -- quality-checks run --format json > quality-check-results.json

# Check exit code
if [ $? -ne 0 ]; then
  echo "Quality checks failed"
  cat quality-check-results.json
  exit 1
fi
```

### Automated Fixing

Run checks and automatically fix some issues:

```bash
# Fix formatting
cargo fmt --all

# Fix some linting issues
cargo clippy --fix

# Re-run checks
cargo run --bin workspace-tools -- quality-checks run
```

### Verbose Debugging

Get detailed output for troubleshooting:

```bash
cargo run --bin workspace-tools -- quality-checks run --verbose
```

### JSON Output for Parsing

Get machine-readable output for automation:

```bash
# Run checks and save JSON output
cargo run --bin workspace-tools -- quality-checks run --format json > results.json

# Parse with jq
cat results.json | jq '.total_violations'
```

## Troubleshooting

### Command Not Found

**Problem**: `quality-checks: command not found`

**Solution**:
```bash
# Make sure you're in the automation directory
cd automation

# Build the binary
cargo build --bin workspace-tools

# Run with full path
cargo run --bin workspace-tools -- quality-checks run
```

### Invalid Check Type

**Problem**: `Invalid check type: foo`

**Solution**:
```bash
# Use valid check types: formatting, linting, compilation, security
cargo run --bin workspace-tools -- quality-checks run --check formatting
```

### Tool Not Found

**Problem**: `Tool not found: rustfmt`

**Solution**:
```bash
# Install the missing tool
rustup component add rustfmt
rustup component add clippy

# Or install cargo-audit
cargo install cargo-audit
```

### Permission Denied

**Problem**: `Permission denied` when running checks

**Solution**:
```bash
# Make sure you have read/write permissions in the project directory
chmod -R u+rw .

# Or run with appropriate permissions
sudo cargo run --bin workspace-tools -- quality-checks run
```

## See Also

- [Feature Overview](./quality-checks-feature-overview.md)
- [CI/CD Integration Guide](./quality-checks-cicd-guide.md)
- [Troubleshooting Guide](./quality-checks-troubleshooting.md)
