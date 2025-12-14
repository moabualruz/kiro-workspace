# Structure Validation Guide

## Overview

The Structure Validation feature provides comprehensive validation of workspace structure, test file locations, documentation completeness, and import dependencies. It ensures that projects follow consistent organizational patterns, making codebases maintainable and predictable across the workspace.

## Features

The structure validation system includes four independent validators:

1. **Workspace Structure Validator** - Verifies that required directories exist and follow expected layout patterns
2. **Test File Location Validator** - Verifies that test files follow language-specific naming conventions and are located in appropriate directories
3. **Documentation Validator** - Verifies that required documentation files are present and complete
4. **Import Validator** - Detects circular imports and invalid references

## Installation

The structure validation feature is built into the workspace-tools CLI. No additional installation is required.

## Usage

### Basic Usage

Run structure validation on the current project:

```bash
wst structure-validate
```

### Specify Project Root

Validate a specific project directory:

```bash
wst structure-validate --project-root /path/to/project
```

### Run Specific Validator

Run only the workspace structure validator:

```bash
wst structure-validate --validator workspace
```

Available validators:
- `workspace` - Workspace structure validation
- `test_files` - Test file location validation
- `documentation` - Documentation verification
- `imports` - Import validation

### Output Formats

#### Console Output (Default)

Human-readable format with color-coded results:

```bash
wst structure-validate --format console
```

#### JSON Output

Machine-readable format for CI/CD integration:

```bash
wst structure-validate --format json
```

#### GitHub Actions Format

GitHub Actions annotation format for PR comments:

```bash
wst structure-validate --format github
```

### Configuration

#### Using Configuration File

Specify a configuration file (YAML or JSON):

```bash
wst structure-validate --config config.yaml
```

#### Configuration File Format

YAML example:

```yaml
workspace:
  language: rust
  framework: null
  required_directories:
    - src
    - tests
    - benches
    - docs

tests:
  patterns: {}
  expected_directory: tests

documentation:
  required_files:
    - README.md
    - CONTRIBUTING.md
    - CHANGELOG.md

imports:
  enabled: true
  allowed_circular: []
```

JSON example:

```json
{
  "workspace": {
    "language": "rust",
    "required_directories": ["src", "tests", "benches", "docs"]
  },
  "tests": {
    "patterns": {},
    "expected_directory": "tests"
  },
  "documentation": {
    "required_files": ["README.md", "CONTRIBUTING.md", "CHANGELOG.md"]
  },
  "imports": {
    "enabled": true,
    "allowed_circular": []
  }
}
```

## Supported Languages

The structure validation system supports the following languages:

- **Rust** - Default directories: src, tests, benches, docs
- **TypeScript** - Default directories: src, tests, docs
- **Python** - Default directories: src, tests, docs
- **Go** - Default directories: cmd, pkg, internal, test
- **Java/Kotlin** - Default directories: src/main, src/test, docs
- **PHP** - Default directories: src, tests, docs
- **Dart** - Default directories: lib, test, docs

## Exit Codes

The structure validation command returns the following exit codes:

- `0` - All validations passed
- `1` - Validation failed (violations found)
- `2` - Configuration error
- `3` - File system error
- `4` - Parse error

## Examples

### Example 1: Validate Rust Project

```bash
# Create a valid Rust project structure
mkdir -p my-project/{src,tests,benches,docs}
cd my-project
touch README.md CONTRIBUTING.md CHANGELOG.md

# Run validation
wst structure-validate
```

Output:
```
Structure Validation Report
===========================

workspace: pass
  ✓ No violations found

test_files: pass
  ✓ No violations found

documentation: pass
  ✓ No violations found

imports: pass
  ✓ No violations found

Overall Status: pass
Total Violations: 0 (Errors: 0, Warnings: 0)
Duration: 2ms
```

### Example 2: Validate with Missing Directories

```bash
# Create incomplete project structure
mkdir -p my-project/src
cd my-project

# Run validation
wst structure-validate
```

Output:
```
Structure Validation Report
===========================

workspace: fail
  [error] missing_directory: Required directory 'tests' not found
      Location: ./tests
      Suggestion: Create directory: mkdir -p tests
  [error] missing_directory: Required directory 'benches' not found
      Location: ./benches
      Suggestion: Create directory: mkdir -p benches
  [error] missing_directory: Required directory 'docs' not found
      Location: ./docs
      Suggestion: Create directory: mkdir -p docs

...

Overall Status: fail
Total Violations: 3 (Errors: 3, Warnings: 0)
Duration: 1ms
```

### Example 3: JSON Output for CI/CD

```bash
wst structure-validate --format json > validation-report.json
```

The JSON output can be parsed by CI/CD systems for automated processing.

### Example 4: GitHub Actions Integration

```bash
wst structure-validate --format github
```

Output:
```
::error file=./README.md,title=documentation::Required documentation file 'README.md' not found
::error file=./CONTRIBUTING.md,title=documentation::Required documentation file 'CONTRIBUTING.md' not found
```

These annotations will appear as comments on pull requests in GitHub Actions.

## Troubleshooting

### Issue: "Project root not found"

**Solution**: Ensure the project root path exists and is accessible. Use `--project-root` to specify the correct path.

### Issue: "Configuration file not found"

**Solution**: Ensure the configuration file path is correct and the file exists. Use absolute paths if relative paths don't work.

### Issue: "Unknown validator"

**Solution**: Check the validator name. Valid validators are: `workspace`, `test_files`, `documentation`, `imports`.

### Issue: "Invalid configuration file format"

**Solution**: Ensure the configuration file is valid YAML or JSON. Check for syntax errors.

## Best Practices

1. **Run validation regularly** - Include structure validation in your CI/CD pipeline to catch issues early
2. **Use configuration files** - Create project-specific configuration files for consistent validation
3. **Monitor exit codes** - Use exit codes in scripts to determine validation success/failure
4. **Review violations** - Address all violations to maintain consistent project structure
5. **Document standards** - Keep documentation files up-to-date with project information

## Integration with CI/CD

### GitHub Actions Example

```yaml
name: Structure Validation

on: [push, pull_request]

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - name: Run structure validation
        run: wst structure-validate --format github
```

### GitLab CI Example

```yaml
structure_validation:
  script:
    - wst structure-validate --format console
  allow_failure: false
```

## See Also

- [Architecture Standards](../../.kiro/steering/architecture-standards.md)
- [Quality Standards](../../.kiro/steering/quality-standards.md)
- [Workspace Governance](../../.kiro/steering/workspace-governance.md)
