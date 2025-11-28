# Quality Checks Automation Feature Guide

## Overview

The Quality Checks Automation feature provides integrated CI/CD quality verification through four complementary checks: formatting (rustfmt), linting (clippy), compilation (cargo check), and security auditing (cargo audit). The system executes these checks in a fail-fast pipeline, providing clear, actionable error reporting and preventing low-quality code from reaching code review.

**Key Features:**
- Automated formatting verification with rustfmt
- Static code quality analysis with clippy
- Compilation error detection with cargo check
- Dependency vulnerability scanning with cargo audit
- Fail-fast strategy: any check failure stops the pipeline
- Multiple output formats: human-readable text and JSON
- CLI interface for manual execution
- GitHub Actions integration for CI/CD

## Quick Start

### Running Quality Checks Manually

Run all quality checks:
```bash
cargo run --bin workspace-tools -- quality-checks run
```

Run a specific check:
```bash
cargo run --bin workspace-tools -- quality-checks run --check formatting
cargo run --bin workspace-tools -- quality-checks run --check linting
cargo run --bin workspace-tools -- quality-checks run --check compilation
cargo run --bin workspace-tools -- quality-checks run --check security
```

Run individual check subcommands:
```bash
cargo run --bin workspace-tools -- quality-checks format
cargo run --bin workspace-tools -- quality-checks lint
cargo run --bin workspace-tools -- quality-checks compile
cargo run --bin workspace-tools -- quality-checks audit
```

### Output Formats

Default (human-readable text):
```bash
cargo run --bin workspace-tools -- quality-checks run
```

JSON format (for automation):
```bash
cargo run --bin workspace-tools -- quality-checks run --format json
```

Verbose output with detailed information:
```bash
cargo run --bin workspace-tools -- quality-checks run --verbose
```

## Check Types

### 1. Formatting Check (rustfmt)

Verifies that code follows consistent style guidelines using rustfmt.

**What it checks:**
- Code indentation and spacing
- Line length compliance
- Bracket and brace placement
- Import organization

**Command:**
```bash
cargo run --bin workspace-tools -- quality-checks format
```

**Configuration:**
- Configured in `rustfmt.toml` or `.rustfmt.toml`
- Default settings enforce consistent formatting across the codebase
- Run `rustfmt --help` for all available options

**Fixing violations:**
```bash
# Auto-fix formatting issues
cargo fmt --all
```

### 2. Linting Check (clippy)

Performs static code quality analysis to detect potential issues and enforce idiomatic Rust patterns.

**What it checks:**
- Code quality issues and anti-patterns
- Performance problems
- Idiomatic Rust patterns
- Potential bugs and unsafe code

**Command:**
```bash
cargo run --bin workspace-tools -- quality-checks lint
```

**Configuration:**
- Configured in `Cargo.toml` under `[lints.clippy]`
- All clippy warnings are treated as errors (deny-all policy)
- Pedantic lints are warnings to encourage best practices

**Fixing violations:**
```bash
# Run clippy to see suggestions
cargo clippy --all-targets --all-features -- -D warnings

# Most issues can be auto-fixed
cargo clippy --fix --all-targets --all-features
```

### 3. Compilation Check (cargo check)

Verifies that code compiles successfully without errors.

**What it checks:**
- Type errors and mismatches
- Missing imports and definitions
- Lifetime issues
- Trait bound violations

**Command:**
```bash
cargo run --bin workspace-tools -- quality-checks compile
```

**Configuration:**
- Runs with `--all-targets --all-features` to check all code paths
- Includes tests, examples, and benchmarks

**Fixing violations:**
```bash
# Check for compilation errors
cargo check --all-targets --all-features

# Build to see detailed error messages
cargo build --all-targets --all-features
```

### 4. Security Audit (cargo audit)

Scans dependencies for known vulnerabilities using the official RUSTSEC database.

**What it checks:**
- Known vulnerabilities in direct dependencies
- Known vulnerabilities in transitive dependencies
- Severity levels (critical, high, medium, low)

**Command:**
```bash
cargo run --bin workspace-tools -- quality-checks audit
```

**Configuration:**
- Uses official RUSTSEC database
- Database is automatically updated when running cargo audit
- Can be configured to deny specific advisory IDs

**Fixing violations:**
```bash
# Update vulnerable dependencies
cargo update

# Check for vulnerabilities
cargo audit

# Generate audit report
cargo audit --json
```

## CLI Commands Reference

### Main Command: `quality-checks`

```bash
cargo run --bin workspace-tools -- quality-checks [SUBCOMMAND] [OPTIONS]
```

### Subcommands

#### `run` - Run quality checks

```bash
cargo run --bin workspace-tools -- quality-checks run [OPTIONS]
```

**Options:**
- `--check <CHECK>` - Run specific check (formatting, linting, compilation, security)
- `--verbose, -v` - Enable verbose output with detailed information
- `--format <FORMAT>` - Output format (text, json) [default: text]

**Examples:**
```bash
# Run all checks
cargo run --bin workspace-tools -- quality-checks run

# Run specific check
cargo run --bin workspace-tools -- quality-checks run --check linting

# JSON output for automation
cargo run --bin workspace-tools -- quality-checks run --format json

# Verbose output
cargo run --bin workspace-tools -- quality-checks run --verbose
```

#### `format` - Run formatting check only

```bash
cargo run --bin workspace-tools -- quality-checks format [OPTIONS]
```

**Options:**
- `--verbose, -v` - Enable verbose output
- `--format <FORMAT>` - Output format (text, json) [default: text]

#### `lint` - Run linting check only

```bash
cargo run --bin workspace-tools -- quality-checks lint [OPTIONS]
```

**Options:**
- `--verbose, -v` - Enable verbose output
- `--format <FORMAT>` - Output format (text, json) [default: text]

#### `compile` - Run compilation check only

```bash
cargo run --bin workspace-tools -- quality-checks compile [OPTIONS]
```

**Options:**
- `--verbose, -v` - Enable verbose output
- `--format <FORMAT>` - Output format (text, json) [default: text]

#### `audit` - Run security audit only

```bash
cargo run --bin workspace-tools -- quality-checks audit [OPTIONS]
```

**Options:**
- `--verbose, -v` - Enable verbose output
- `--format <FORMAT>` - Output format (text, json) [default: text]

## CI/CD Integration

### GitHub Actions

Quality checks are automatically run on every pull request and commit to the main branch.

**Workflow file:** `.github/workflows/quality-checks.yml`

**What happens:**
1. Code is checked out
2. Rust toolchain is installed with rustfmt and clippy
3. Formatting check runs (fails if code is not formatted)
4. Linting check runs (fails if clippy warnings exist)
5. Compilation check runs (fails if code doesn't compile)
6. Security audit runs (warns if vulnerabilities exist)
7. Results are reported in PR comments

**Viewing results:**
- Check the "Checks" tab in your pull request
- Look for the "Quality Checks" job
- Click "Details" to see full output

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

Make it executable:
```bash
chmod +x .git/hooks/pre-commit
```

## Configuration

### Rustfmt Configuration

File: `rustfmt.toml` or `.rustfmt.toml`

```toml
# Edition to use
edition = "2021"

# Maximum line length
max_width = 100

# Indentation size
tab_spaces = 4

# Use small heuristics
use_small_heuristics = "Default"

# Reorder imports
reorder_imports = true

# Reorder modules
reorder_modules = true
```

### Clippy Configuration

File: `Cargo.toml`

```toml
[lints.clippy]
all = "deny"
pedantic = "warn"
nursery = "warn"

# Allow specific lints if needed
cargo = "allow"
```

### Cargo Check Configuration

File: `Cargo.toml`

```toml
[profile.check]
opt-level = 0
```

### Cargo Audit Configuration

File: `.cargo/audit.toml` (optional)

```toml
# Deny specific advisories
deny = [
    # "RUSTSEC-2021-0001",
]

# Ignore specific advisories
ignore = [
    # "RUSTSEC-2021-0002",
]
```

## Troubleshooting

### Formatting Check Fails

**Problem:** Code is not formatted according to rustfmt standards

**Solution:**
```bash
# Auto-fix formatting
cargo fmt --all

# Then run quality checks again
cargo run --bin workspace-tools -- quality-checks format
```

### Linting Check Fails

**Problem:** Clippy detects code quality issues

**Solution:**
```bash
# See detailed clippy warnings
cargo clippy --all-targets --all-features -- -D warnings

# Auto-fix some issues
cargo clippy --fix --all-targets --all-features

# Manually fix remaining issues following clippy suggestions
```

### Compilation Check Fails

**Problem:** Code doesn't compile

**Solution:**
```bash
# See detailed compilation errors
cargo check --all-targets --all-features

# Build to get more context
cargo build --all-targets --all-features

# Fix compilation errors in your code
```

### Security Audit Fails

**Problem:** Dependencies have known vulnerabilities

**Solution:**
```bash
# See which dependencies are vulnerable
cargo audit

# Update dependencies
cargo update

# Check if vulnerabilities are fixed
cargo audit
```

### All Checks Pass Locally but Fail in CI

**Problem:** Environment differences between local and CI

**Solution:**
1. Check Rust version: `rustc --version`
2. Update Rust: `rustup update`
3. Clear build cache: `cargo clean`
4. Run checks again: `cargo run --bin workspace-tools -- quality-checks run`

### Performance Issues

**Problem:** Quality checks take too long

**Solution:**
1. Check available disk space
2. Clear cargo cache: `cargo clean`
3. Update dependencies: `cargo update`
4. Check for background processes consuming resources

## Best Practices

### 1. Run Quality Checks Before Committing

Always run quality checks locally before pushing:
```bash
cargo run --bin workspace-tools -- quality-checks run
```

### 2. Fix Issues Immediately

Don't accumulate quality check violations. Fix them as soon as they appear:
```bash
# Format code
cargo fmt --all

# Fix clippy issues
cargo clippy --fix --all-targets --all-features

# Update vulnerable dependencies
cargo update
```

### 3. Use Verbose Output for Debugging

When checks fail, use verbose output to understand why:
```bash
cargo run --bin workspace-tools -- quality-checks run --verbose
```

### 4. Automate with Pre-commit Hooks

Set up pre-commit hooks to catch issues before they reach CI:
```bash
# Install pre-commit hook
chmod +x .git/hooks/pre-commit
```

### 5. Monitor CI Results

Check CI results regularly and fix failures promptly:
- Review PR check results
- Fix failing checks before code review
- Don't merge PRs with failing quality checks

### 6. Keep Dependencies Updated

Regularly update dependencies to avoid security vulnerabilities:
```bash
cargo update
cargo audit
```

## Exit Codes

- `0` - All checks passed
- `1` - One or more checks failed
- `2` - Invalid command-line arguments

## Output Examples

### Text Format (Default)

```
Quality Checks Results
======================

Formatting Check: PASSED
  - No formatting violations found
  - Execution time: 245ms

Linting Check: PASSED
  - No linting violations found
  - Execution time: 1234ms

Compilation Check: PASSED
  - Code compiles successfully
  - Execution time: 2156ms

Security Audit: PASSED
  - No known vulnerabilities found
  - Execution time: 567ms

Overall Status: SUCCESS
Total execution time: 4202ms
```

### JSON Format

```json
{
  "formatting": {
    "check_type": "Formatting",
    "status": "passed",
    "violations": [],
    "execution_time_ms": 245
  },
  "linting": {
    "check_type": "Linting",
    "status": "passed",
    "violations": [],
    "execution_time_ms": 1234
  },
  "compilation": {
    "check_type": "Compilation",
    "status": "passed",
    "violations": [],
    "execution_time_ms": 2156
  },
  "security": {
    "check_type": "Security",
    "status": "passed",
    "violations": [],
    "execution_time_ms": 567
  },
  "overall_status": "success",
  "total_execution_time_ms": 4202
}
```

## Related Documentation

- [Rust Code Quality Guide](../../best-practices/rust/)
- [CI/CD Integration Guide](ci-cd-integration-guide.md)
- [Quality Standards](../../style-guides/CODING-STANDARDS.md)
- [Troubleshooting Guide](quality-checks-troubleshooting.md)

## Support

For issues or questions:
1. Check the [Troubleshooting Guide](quality-checks-troubleshooting.md)
2. Review the [CI/CD Integration Guide](ci-cd-integration-guide.md)
3. Check existing issues in the repository
4. Create a new issue with detailed information
