# M4-1: Standards Validation — CLI Commands Reference

## Overview

This document provides complete reference for Standards Validation CLI commands. These commands allow you to validate code, manage standards configuration, and view validation results from the command line.

## Table of Contents

1. [Command Overview](#command-overview)
2. [Validate Command](#validate-command)
3. [List Command](#list-command)
4. [Show Command](#show-command)
5. [Config Command](#config-command)
6. [Check Command](#check-command)
7. [Options and Flags](#options-and-flags)
8. [Exit Codes](#exit-codes)
9. [Examples](#examples)
10. [Integration with CI/CD](#integration-with-cicd)

---

## Command Overview

Standards Validation provides the following CLI commands:

| Command | Purpose | Usage |
|---------|---------|-------|
| `validate` | Validate code against standards | `wst standards validate <file>` |
| `list` | List available standards | `wst standards list` |
| `show` | Show details of a standard | `wst standards show <standard-id>` |
| `config` | Manage standards configuration | `wst standards config <action>` |
| `check` | Check configuration validity | `wst standards check <config-file>` |

---

## Validate Command

Validates code against configured standards.

### Syntax

```bash
wst standards validate <file> [OPTIONS]
```

### Arguments

- `<file>`: Path to the file to validate (required)

### Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--language` | `-l` | Programming language | Auto-detect from extension |
| `--config` | `-c` | Path to standards configuration file | `.kiro/standards.yaml` |
| `--format` | `-f` | Output format (text, json, html, markdown) | `text` |
| `--severity` | `-s` | Minimum severity to report (error, warning, info) | `info` |
| `--rules` | `-r` | Comma-separated list of rules to check | All enabled rules |
| `--exclude-rules` | | Comma-separated list of rules to exclude | None |
| `--fix` | | Automatically fix violations where possible | `false` |
| `--dry-run` | | Show what would be fixed without applying changes | `false` |
| `--output` | `-o` | Output file path (if not specified, prints to stdout) | stdout |
| `--verbose` | `-v` | Verbose output with additional details | `false` |
| `--quiet` | `-q` | Suppress non-error output | `false` |
| `--no-color` | | Disable colored output | `false` |

### Examples

#### Basic Validation

```bash
# Validate a TypeScript file
wst standards validate src/main.ts

# Output:
# ✓ Validation complete
# 
# Violations found: 3
#   - 1 error
#   - 2 warnings
#   - 0 info
#
# File: src/main.ts
#   Line 42, Column 8: ts-naming-convention (warning)
#     Variable name should use camelCase
#     Suggestion: Rename to 'userName'
#
#   Line 55, Column 1: ts-line-length (warning)
#     Line exceeds 100 characters (115 chars)
#
#   Line 78, Column 5: ts-no-any (error)
#     Avoid using 'any' type
```

#### Validate with Custom Configuration

```bash
# Use custom standards configuration
wst standards validate src/main.ts --config .kiro/standards-strict.yaml

# Use specific language
wst standards validate src/main.ts --language typescript
```

#### Filter by Severity

```bash
# Only show errors
wst standards validate src/main.ts --severity error

# Show errors and warnings
wst standards validate src/main.ts --severity warning
```

#### Specific Rules

```bash
# Check only naming convention rules
wst standards validate src/main.ts --rules ts-naming-convention

# Check multiple specific rules
wst standards validate src/main.ts --rules ts-naming-convention,ts-line-length

# Exclude specific rules
wst standards validate src/main.ts --exclude-rules ts-line-length
```

#### Output Formats

```bash
# JSON output for programmatic processing
wst standards validate src/main.ts --format json

# HTML report for viewing in browser
wst standards validate src/main.ts --format html --output report.html

# Markdown report for documentation
wst standards validate src/main.ts --format markdown --output report.md
```

#### Auto-Fix Violations

```bash
# Show what would be fixed (dry-run)
wst standards validate src/main.ts --fix --dry-run

# Actually fix violations
wst standards validate src/main.ts --fix

# Output:
# ✓ Fixed 2 violations
# ✗ Cannot fix 1 violation (requires manual intervention)
#
# Fixed:
#   - Line 42: Renamed 'UserName' to 'userName'
#   - Line 55: Reformatted line to 100 characters
#
# Requires manual fix:
#   - Line 78: Remove 'any' type (requires code review)
```

#### Verbose Output

```bash
# Show detailed information
wst standards validate src/main.ts --verbose

# Output includes:
# - Configuration loaded from: .kiro/standards.yaml
# - Language detected: typescript
# - Validators applied: SyntaxValidator, StyleValidator, ComplexityValidator
# - Parsing time: 45ms
# - Validation time: 120ms
# - Total time: 165ms
```

#### Save to File

```bash
# Save validation report to file
wst standards validate src/main.ts --output validation-report.txt

# Save as JSON for processing
wst standards validate src/main.ts --format json --output validation-report.json
```

---

## List Command

Lists all available standards for configured languages.

### Syntax

```bash
wst standards list [OPTIONS]
```

### Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--language` | `-l` | Filter by language | All languages |
| `--category` | `-c` | Filter by category (style, complexity, security, etc.) | All categories |
| `--enabled` | `-e` | Show only enabled standards | `false` |
| `--format` | `-f` | Output format (text, json, table) | `table` |
| `--verbose` | `-v` | Show detailed information | `false` |

### Examples

#### List All Standards

```bash
# List all available standards
wst standards list

# Output:
# Standards Available
# 
# TypeScript (5 standards)
#   ✓ ts-naming-convention (style, warning)
#   ✓ ts-line-length (style, warning)
#   ✓ ts-jsdoc-required (documentation, warning)
#   ✓ ts-max-complexity (complexity, warning)
#   ✓ ts-no-any (type-safety, error)
#
# Rust (4 standards)
#   ✓ rust-naming-convention (style, warning)
#   ✓ rust-doc-comments (documentation, warning)
#   ✓ rust-max-complexity (complexity, warning)
#   ✓ rust-unsafe-blocks (safety, warning)
#
# Python (4 standards)
#   ✓ py-naming-convention (style, warning)
#   ✓ py-docstring-required (documentation, warning)
#   ✓ py-max-complexity (complexity, warning)
#   ✓ py-type-hints (type-safety, info)
```

#### Filter by Language

```bash
# List TypeScript standards only
wst standards list --language typescript

# Output:
# TypeScript Standards
# 
#   ✓ ts-naming-convention (style, warning)
#   ✓ ts-line-length (style, warning)
#   ✓ ts-jsdoc-required (documentation, warning)
#   ✓ ts-max-complexity (complexity, warning)
#   ✓ ts-no-any (type-safety, error)
```

#### Filter by Category

```bash
# List security standards
wst standards list --category security

# Output:
# Security Standards
# 
# TypeScript
#   ✓ ts-no-eval (security, error)
#   ✓ ts-no-any (type-safety, error)
#
# Rust
#   ✓ rust-unsafe-blocks (safety, warning)
#
# Python
#   ✓ py-no-eval (security, error)
```

#### Show Enabled Standards Only

```bash
# List only enabled standards
wst standards list --enabled

# Output:
# Enabled Standards
# 
# TypeScript (5 standards)
#   ✓ ts-naming-convention (style, warning)
#   ✓ ts-line-length (style, warning)
#   ✓ ts-jsdoc-required (documentation, warning)
#   ✓ ts-max-complexity (complexity, warning)
#   ✓ ts-no-any (type-safety, error)
```

#### JSON Output

```bash
# Get standards as JSON
wst standards list --format json

# Output:
# {
#   "standards": [
#     {
#       "id": "ts-naming-convention",
#       "name": "Naming Convention",
#       "language": "typescript",
#       "category": "style",
#       "severity": "warning",
#       "enabled": true
#     },
#     ...
#   ]
# }
```

#### Verbose Output

```bash
# Show detailed information
wst standards list --verbose

# Output includes:
# - Full descriptions
# - Parameters for each standard
# - Examples of violations
# - Correction suggestions
```

---

## Show Command

Shows detailed information about a specific standard.

### Syntax

```bash
wst standards show <standard-id> [OPTIONS]
```

### Arguments

- `<standard-id>`: ID of the standard to show (required)

### Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--format` | `-f` | Output format (text, json) | `text` |
| `--examples` | `-e` | Show violation examples | `false` |

### Examples

#### Show Standard Details

```bash
# Show details of a standard
wst standards show ts-naming-convention

# Output:
# Standard: ts-naming-convention
# Name: Naming Convention
# Language: TypeScript
# Category: style
# Severity: warning
# Enabled: true
#
# Description:
#   Variables and functions must use camelCase to maintain consistency
#   across the codebase.
#
# Parameters:
#   pattern: camelCase
#   exclude: ["_", "CONSTANT"]
#
# Rationale:
#   Consistent naming conventions improve code readability and reduce
#   cognitive load when reading code.
#
# References:
#   - Google TypeScript Style Guide
#   - Airbnb JavaScript Style Guide
```

#### Show with Examples

```bash
# Show standard with violation examples
wst standards show ts-naming-convention --examples

# Output:
# Standard: ts-naming-convention
# ...
#
# Violation Examples:
#
#   ✗ Violation:
#     const UserName = 'John';
#     Suggestion: Rename to 'userName'
#
#   ✗ Violation:
#     function GetUser() { }
#     Suggestion: Rename to 'getUser'
#
# Correct Examples:
#
#   ✓ const userName = 'John';
#   ✓ function getUser() { }
```

#### JSON Output

```bash
# Get standard details as JSON
wst standards show ts-naming-convention --format json

# Output:
# {
#   "id": "ts-naming-convention",
#   "name": "Naming Convention",
#   "language": "typescript",
#   "category": "style",
#   "severity": "warning",
#   "enabled": true,
#   "description": "Variables and functions must use camelCase...",
#   "parameters": {
#     "pattern": "camelCase",
#     "exclude": ["_", "CONSTANT"]
#   },
#   "rationale": "Consistent naming conventions improve...",
#   "references": [...]
# }
```

---

## Config Command

Manages standards configuration.

### Syntax

```bash
wst standards config <action> [OPTIONS]
```

### Actions

| Action | Description |
|--------|-------------|
| `show` | Show current configuration |
| `load` | Load configuration from file |
| `save` | Save configuration to file |
| `reset` | Reset to default configuration |
| `enable` | Enable a standard |
| `disable` | Disable a standard |
| `set` | Set a configuration value |

### Examples

#### Show Current Configuration

```bash
# Show current standards configuration
wst standards config show

# Output:
# Current Standards Configuration
# 
# File: .kiro/standards.yaml
# Version: 1.0
# 
# Enabled Languages:
#   - typescript (5 standards)
#   - rust (4 standards)
#   - python (4 standards)
#
# Severity Levels:
#   - error (blocks generation)
#   - warning (does not block)
#   - info (does not block)
#
# Critical Rules:
#   - security-*
#   - compilation-error
#   - type-error
```

#### Load Configuration

```bash
# Load configuration from file
wst standards config load --file .kiro/standards-strict.yaml

# Output:
# ✓ Configuration loaded successfully
# ✓ 13 standards loaded
# ✓ Configuration is valid
```

#### Save Configuration

```bash
# Save current configuration to file
wst standards config save --file .kiro/standards-backup.yaml

# Output:
# ✓ Configuration saved to .kiro/standards-backup.yaml
```

#### Reset to Default

```bash
# Reset to default configuration
wst standards config reset

# Output:
# ✓ Configuration reset to defaults
# ✓ 13 standards loaded
```

#### Enable/Disable Standards

```bash
# Enable a standard
wst standards config enable ts-jsdoc-required

# Output:
# ✓ Standard 'ts-jsdoc-required' enabled

# Disable a standard
wst standards config disable ts-line-length

# Output:
# ✓ Standard 'ts-line-length' disabled
```

#### Set Configuration Value

```bash
# Set a configuration value
wst standards config set ts-max-complexity.max_complexity 15

# Output:
# ✓ Configuration updated
# ✓ ts-max-complexity.max_complexity = 15
```

---

## Check Command

Validates standards configuration file.

### Syntax

```bash
wst standards check <config-file> [OPTIONS]
```

### Arguments

- `<config-file>`: Path to configuration file to check (required)

### Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--verbose` | `-v` | Verbose output with details | `false` |
| `--fix` | | Attempt to fix configuration issues | `false` |

### Examples

#### Check Configuration

```bash
# Check configuration validity
wst standards check .kiro/standards.yaml

# Output:
# ✓ Configuration is valid
# ✓ All referenced standards are available
# ✓ All severity levels are defined
# ✓ All critical rules exist
# ✓ Configuration version: 1.0
```

#### Check with Verbose Output

```bash
# Check with detailed information
wst standards check .kiro/standards.yaml --verbose

# Output:
# ✓ Configuration is valid
#
# Details:
#   - File: .kiro/standards.yaml
#   - Format: YAML
#   - Version: 1.0
#   - Languages: 3 (typescript, rust, python)
#   - Standards: 13
#   - Severity levels: 3
#   - Critical rules: 3
#
# Standards loaded:
#   TypeScript:
#     ✓ ts-naming-convention
#     ✓ ts-line-length
#     ✓ ts-jsdoc-required
#     ✓ ts-max-complexity
#     ✓ ts-no-any
#   Rust:
#     ✓ rust-naming-convention
#     ✓ rust-doc-comments
#     ✓ rust-max-complexity
#     ✓ rust-unsafe-blocks
#   Python:
#     ✓ py-naming-convention
#     ✓ py-docstring-required
#     ✓ py-max-complexity
#     ✓ py-type-hints
```

#### Check Invalid Configuration

```bash
# Check invalid configuration
wst standards check .kiro/standards-invalid.yaml

# Output:
# ✗ Configuration is invalid
#
# Errors:
#   Line 15: Unknown severity level 'critical'
#     Expected: error, warning, info
#
#   Line 28: Unknown standard 'ts-unknown-rule'
#     Available standards: ts-naming-convention, ts-line-length, ...
#
#   Line 42: Missing required field 'name' in rule definition
#
# Warnings:
#   Line 55: Unused severity level 'debug'
#
# Suggestions:
#   - Use 'error' instead of 'critical'
#   - Check available standards with: wst standards list
#   - See configuration schema: https://docs.example.com/standards-schema
```

#### Fix Configuration

```bash
# Attempt to fix configuration issues
wst standards check .kiro/standards.yaml --fix

# Output:
# ✓ Configuration fixed
#
# Changes made:
#   - Removed unknown severity level 'critical'
#   - Removed unknown standard 'ts-unknown-rule'
#   - Added missing 'name' field to rule at line 42
#
# ✓ Configuration is now valid
```

---

## Options and Flags

### Global Options

These options work with all commands:

| Option | Description |
|--------|-------------|
| `--help` | Show help message |
| `--version` | Show version information |
| `--config` | Path to standards configuration file |
| `--workspace` | Path to workspace root |
| `--verbose` | Verbose output |
| `--quiet` | Suppress non-error output |
| `--no-color` | Disable colored output |

### Output Format Options

| Format | Description | Use Case |
|--------|-------------|----------|
| `text` | Human-readable text | Terminal output |
| `json` | JSON format | Programmatic processing |
| `html` | HTML report | Browser viewing |
| `markdown` | Markdown format | Documentation |
| `table` | Table format | Terminal display |

### Severity Options

| Severity | Description |
|----------|-------------|
| `error` | Critical issues that must be fixed |
| `warning` | Important issues that should be addressed |
| `info` | Informational issues for awareness |

---

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Success (no violations or only info-level violations) |
| `1` | Warnings found (non-critical violations) |
| `2` | Errors found (critical violations) |
| `3` | Configuration error |
| `4` | File not found |
| `5` | Invalid arguments |
| `127` | Command not found |

### Examples

```bash
# Check exit code
wst standards validate src/main.ts
echo $?  # Prints exit code

# Use in scripts
if wst standards validate src/main.ts; then
  echo "Validation passed"
else
  echo "Validation failed with exit code $?"
fi
```

---

## Examples

### Validate Single File

```bash
wst standards validate src/services/user.service.ts
```

### Validate Multiple Files

```bash
# Validate all TypeScript files
for file in src/**/*.ts; do
  wst standards validate "$file"
done

# Or use shell globbing
wst standards validate src/**/*.ts
```

### Validate with Custom Configuration

```bash
# Use strict configuration for critical files
wst standards validate src/security/auth.ts --config .kiro/standards-strict.yaml

# Use lenient configuration for generated code
wst standards validate src/generated/api.ts --config .kiro/standards-lenient.yaml
```

### Generate Reports

```bash
# Generate HTML report
wst standards validate src/main.ts --format html --output report.html

# Generate JSON report for CI/CD
wst standards validate src/main.ts --format json --output report.json

# Generate Markdown report for documentation
wst standards validate src/main.ts --format markdown --output report.md
```

### Auto-Fix Violations

```bash
# Preview fixes
wst standards validate src/main.ts --fix --dry-run

# Apply fixes
wst standards validate src/main.ts --fix

# Verify fixes
wst standards validate src/main.ts
```

### Check Configuration

```bash
# Validate configuration file
wst standards check .kiro/standards.yaml

# Fix configuration issues
wst standards check .kiro/standards.yaml --fix

# Show configuration details
wst standards config show
```

---

## Integration with CI/CD

### GitHub Actions

```yaml
name: Standards Validation

on: [push, pull_request]

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Validate Standards
        run: |
          wst standards validate src/**/*.ts --format json --output report.json
          
      - name: Upload Report
        if: always()
        uses: actions/upload-artifact@v3
        with:
          name: standards-report
          path: report.json
```

### GitLab CI

```yaml
standards_validation:
  stage: validate
  script:
    - wst standards validate src/**/*.ts --format json --output report.json
  artifacts:
    reports:
      junit: report.json
    when: always
```

### Pre-commit Hook

```bash
#!/bin/bash
# .git/hooks/pre-commit

# Validate staged files
for file in $(git diff --cached --name-only --diff-filter=ACM); do
  if [[ $file == *.ts ]]; then
    wst standards validate "$file" || exit 1
  fi
done
```

### Build Script

```bash
#!/bin/bash
# scripts/validate.sh

echo "Validating standards..."

# Validate all source files
wst standards validate src/**/*.ts --format json --output build/standards-report.json

# Check exit code
if [ $? -eq 2 ]; then
  echo "✗ Critical violations found"
  exit 1
elif [ $? -eq 1 ]; then
  echo "⚠ Warnings found (non-blocking)"
else
  echo "✓ All standards passed"
fi
```

---

## Troubleshooting

### Command Not Found

```bash
# Error: wst: command not found

# Solution: Ensure automation tool is in PATH
export PATH="$PATH:$(pwd)/automation/target/release"

# Or use full path
./automation/target/release/wst standards validate src/main.ts
```

### Configuration File Not Found

```bash
# Error: Configuration file not found: .kiro/standards.yaml

# Solution: Specify configuration file path
wst standards validate src/main.ts --config .kiro/standards.yaml

# Or create default configuration
wst standards config reset
```

### Invalid Language

```bash
# Error: Unsupported language: xyz

# Solution: Check supported languages
wst standards list

# Use supported language
wst standards validate src/main.ts --language typescript
```

### No Violations Found

```bash
# Output: No violations found

# This is success! Code passes all standards.
# Exit code will be 0.
```

---

## See Also

- [Configuration Examples](m4-standards-validation-configuration-examples.md)
- [API Reference](m4-standards-validation-api.md)
- [Best Practices](m4-standards-validation-best-practices.md)
- [Troubleshooting](m4-standards-validation-troubleshooting.md)

---

**Last Updated**: November 20, 2024
