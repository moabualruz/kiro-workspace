# Quality Checks Automation Guide

## Overview

The Quality Checks Automation system provides integrated CI/CD quality verification through four complementary checks:

1. **Formatting Check** (rustfmt) - Ensures consistent code style
2. **Linting Check** (clippy) - Detects code quality issues and idiomatic patterns
3. **Compilation Check** (cargo check) - Verifies code compiles without errors
4. **Security Audit** (cargo audit) - Scans dependencies for known vulnerabilities

All checks execute in parallel for efficiency and implement a fail-fast strategy to stop on first failure.

## Quick Start

### Run All Quality Checks

```bash
cargo run --bin workspace-tools -- quality-checks run
```

### Run Specific Check

```bash
# Formatting check only
cargo run --bin workspace-tools -- quality-checks format

# Linting check only
cargo run --bin workspace-tools -- quality-checks lint

# Compilation check only
cargo run --bin workspace-tools -- quality-checks compile

# Security audit only
cargo run --bin workspace-tools -- quality-checks audit
```

### Output Formats

```bash
# Human-readable text (default)
cargo run --bin workspace-tools -- quality-checks run

# JSON format for automation
cargo run --bin workspace-tools -- quality-checks run --format json

# Verbose output with detailed information
cargo run --bin workspace-tools -- quality-checks run --verbose
```

## CLI Commands

### `quality-checks run`

Run all quality checks or a specific check.

**Options:**
- `--check <TYPE>` - Run specific check: `formatting`, `linting`, `compilation`, `security`
- `--verbose` - Enable verbose output with detailed information
- `--format <FORMAT>` - Output format: `text` (default) or `json`

**Examples:**
```bash
# Run all checks
cargo run --bin workspace-tools -- quality-checks run

# Run formatting check only
cargo run --bin workspace-tools -- quality-checks run --check formatting

# Run with verbose output
cargo run --bin workspace-tools -- quality-checks run --verbose

# Output as JSON
cargo run --bin workspace-tools -- quality-checks run --format json
```

### `quality-checks format`

Run formatting check only (rustfmt).

**Options:**
- `--verbose` - Enable verbose output
- `--format <FORMAT>` - Output format: `text` or `json`

**Examples:**
```bash
cargo run --bin workspace-tools -- quality-checks format
cargo run --bin workspace-tools -- quality-checks format --verbose
```

### `quality-checks lint`

Run linting check only (clippy).

**Options:**
- `--verbose` - Enable verbose output
- `--format <FORMAT>` - Output format: `text` or `json`

**Examples:**
```bash
cargo run --bin workspace-tools -- quality-checks lint
cargo run --bin workspace-tools -- quality-checks lint --format json
```

### `quality-checks compile`

Run compilation check only (cargo check).

**Options:**
- `--verbose` - Enable verbose output
- `--format <FORMAT>` - Output format: `text` or `json`

**Examples:**
```bash
cargo run --bin workspace-tools -- quality-checks compile
cargo run --bin workspace-tools -- quality-checks compile --verbose
```

### `quality-checks audit`

Run security audit only (cargo audit).

**Options:**
- `--verbose` - Enable verbose output
- `--format <FORMAT>` - Output format: `text` or `json`

**Examples:**
```bash
cargo run --bin workspace-tools -- quality-checks audit
cargo run --bin workspace-tools -- quality-checks audit --format json
```

## Configuration

Quality checks are configured in `.cargo/config.toml` under the `[quality-checks]` section.

### Formatting Configuration

```toml
[quality-checks.formatting]
edition = "2021"
max_width = 100
use_small_heuristics = "Default"
reorder_imports = true
reorder_modules = true
```

**Options:**
- `edition` - Rust edition to use (2015, 2018, 2021)
- `max_width` - Maximum line length (default: 100)
- `use_small_heuristics` - Heuristics for formatting (Default, Off, Box, Visual)
- `reorder_imports` - Automatically reorder imports (true/false)
- `reorder_modules` - Automatically reorder modules (true/false)

### Linting Configuration

```toml
[quality-checks.linting]
deny_warnings = true
all_lints = true
pedantic_as_warning = true
```

**Options:**
- `deny_warnings` - Treat all clippy warnings as errors (true/false)
- `all_lints` - Enable all clippy lints (true/false)
- `pedantic_as_warning` - Treat pedantic lints as warnings instead of errors (true/false)

### Compilation Configuration

```toml
[quality-checks.compilation]
all_targets = true
all_features = true
timeout = 300
```

**Options:**
- `all_targets` - Check all targets: lib, bin, tests, examples, benches (true/false)
- `all_features` - Check with all features enabled (true/false)
- `timeout` - Timeout in seconds (default: 300)

### Security Audit Configuration

```toml
[quality-checks.security]
database = "https://github.com/rustsec/advisory-db/raw/main/db.json.gz"
deny = true
timeout = 60
```

**Options:**
- `database` - URL to RUSTSEC vulnerability database
- `deny` - Fail on any vulnerability (true/false)
- `timeout` - Timeout in seconds (default: 60)

## Exit Codes

The quality checks CLI uses standard exit codes:

- `0` - All checks passed successfully
- `1` - One or more checks failed
- `2` - Invalid command-line arguments or usage error

## Output Formats

### Text Format (Default)

Human-readable output with clear structure:

```
Quality Check Results
====================

Formatting: ✓ PASSED (0.50s)
  ✓ No violations

Linting: ✗ FAILED (2.30s)
  ⚠ src/main.rs:42:10: unnecessary clone
      → Remove unnecessary clone to improve performance

Compilation: ✓ PASSED (1.80s)
  ✓ No violations

Security: ✓ PASSED (0.40s)
  ✓ No violations

Summary
-------
Failed: 1 checks failed with 1 violations in 5.00s
Total violations: 1
```

### JSON Format

Machine-readable JSON output for automation:

```json
{
  "overall_status": "Failed: 1 checks failed with 1 violations in 5.00s",
  "checks": {
    "formatting": {
      "check_type": "Formatting",
      "status": "Passed",
      "violations": [],
      "execution_time_ms": 500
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
      "execution_time_ms": 2300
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
      "execution_time_ms": 400
    }
  },
  "total_violations": 1
}
```

## CI/CD Integration

### GitHub Actions

Quality checks are automatically run on pull requests and commits to main branch via `.github/workflows/quality-checks.yml`:

```yaml
- name: Run quality checks
  run: cargo run --bin workspace-tools -- quality-checks run --format json
```

The workflow:
1. Runs on every pull request to main and develop branches
2. Runs on every push to main branch
3. Fails the workflow if any check fails (non-negotiable)
4. Reports results in PR comments with actionable feedback

### Local Pre-commit Hook

To run quality checks before committing:

```bash
#!/bin/bash
# .git/hooks/pre-commit

cargo run --bin workspace-tools -- quality-checks run
if [ $? -ne 0 ]; then
    echo "Quality checks failed. Commit aborted."
    exit 1
fi
```

## Troubleshooting

### Formatting Check Fails

**Problem:** `rustfmt` not found

**Solution:** Install rustfmt component:
```bash
rustup component add rustfmt
```

**Problem:** Files not formatted correctly

**Solution:** Run rustfmt to fix formatting:
```bash
cargo fmt --all
```

### Linting Check Fails

**Problem:** `clippy` not found

**Solution:** Install clippy component:
```bash
rustup component add clippy
```

**Problem:** Too many clippy warnings

**Solution:** Fix warnings or suppress with `#[allow(...)]` comments with justification:
```rust
#[allow(clippy::needless_collect)]
let items: Vec<_> = iter.collect();
```

### Compilation Check Fails

**Problem:** Compilation errors

**Solution:** Fix compilation errors:
```bash
cargo check --all-targets --all-features
```

### Security Audit Fails

**Problem:** Vulnerable dependencies detected

**Solution:** Update vulnerable dependencies:
```bash
cargo audit fix
```

**Problem:** `cargo-audit` not found

**Solution:** Install cargo-audit:
```bash
cargo install cargo-audit
```

## Performance

Quality checks are optimized for speed:

- **Formatting Check:** ~0.5 seconds
- **Linting Check:** ~2-3 seconds
- **Compilation Check:** ~2-5 seconds (depends on project size)
- **Security Audit:** ~0.5-1 second

**Total:** All checks complete in ~5-10 seconds

### Optimization Tips

1. **Use incremental compilation:** Enabled by default in `.cargo/config.toml`
2. **Cache dependencies:** GitHub Actions caches are configured in workflow
3. **Parallel execution:** All checks run in parallel for efficiency
4. **Fail-fast:** Pipeline stops on first failure to save time

## Best Practices

1. **Run locally before pushing:** Catch issues early
2. **Fix violations immediately:** Don't accumulate technical debt
3. **Review suggestions:** Clippy suggestions often improve code quality
4. **Keep dependencies updated:** Regular security audits prevent vulnerabilities
5. **Maintain consistent formatting:** Makes code reviews easier

## Related Documentation

- [Rust Code Quality Guide](../../best-practices/rust/)
- [Rust CLI Patterns](../../.kiro/steering/rust-cli-patterns.md)
- [Quality Standards](../../.kiro/steering/quality-standards.md)
- [Feature Specification](../../.kiro/specs/automation-refactor/milestones/m6-testing/features/f22-quality-checks/)

## Support

For issues or questions about quality checks:

1. Check this guide for troubleshooting
2. Review the feature specification
3. Check GitHub issues for known problems
4. Run with `--verbose` flag for detailed output
