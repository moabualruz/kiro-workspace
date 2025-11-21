# M4-1: Standards Validation — Troubleshooting Guide

## Overview

This document provides solutions for common issues and problems encountered when using Standards Validation. Use this guide to diagnose and resolve issues quickly.

## Table of Contents

1. [Configuration Issues](#configuration-issues)
2. [Validation Issues](#validation-issues)
3. [Correction Suggestion Issues](#correction-suggestion-issues)
4. [Report Generation Issues](#report-generation-issues)
5. [Performance Issues](#performance-issues)
6. [Error Messages Reference](#error-messages-reference)
7. [FAQ](#faq)
8. [Debug Mode and Logging](#debug-mode-and-logging)
9. [Performance Optimization](#performance-optimization)

---

## Configuration Issues

### Configuration File Not Found

**Error Message**:

```
Error: Configuration file not found: .kiro/standards.yaml
```

**Causes**:

- Configuration file doesn't exist
- Wrong file path specified
- File is in wrong location

**Solutions**:

1. **Check file exists**:

   ```bash
   ls -la .kiro/standards.yaml
   ```

2. **Create default configuration**:

   ```bash
   wst standards config reset
   ```

3. **Specify correct path**:

   ```bash
   wst standards validate src/main.ts --config /path/to/standards.yaml
   ```

4. **Check working directory**:

   ```bash
   pwd  # Verify you're in workspace root
   ```

---

### Invalid YAML Syntax

**Error Message**:

```
Error: Invalid YAML syntax in .kiro/standards.yaml
  Line 15: Expected mapping value
```

**Causes**:

- Missing colons after keys
- Incorrect indentation
- Unclosed quotes
- Invalid characters

**Solutions**:

1. **Validate YAML syntax**:

   ```bash
   wst standards check .kiro/standards.yaml --verbose
   ```

2. **Check indentation**:

   ```yaml
   # ✗ Wrong: Inconsistent indentation
   standards:
     typescript:
       enabled: true
        rules:  # Extra space

   # ✓ Correct: Consistent indentation
   standards:
     typescript:
       enabled: true
       rules:
   ```

3. **Check colons**:

   ```yaml
   # ✗ Wrong: Missing colon
   standards
     typescript:

   # ✓ Correct: Colon present
   standards:
     typescript:
   ```

4. **Use YAML validator**:

   ```bash
   # Online: https://www.yamllint.com/
   # Or use yamllint tool
   yamllint .kiro/standards.yaml
   ```

---

### Unknown Severity Level

**Error Message**:

```
Error: Unknown severity level 'critical'
  Expected: error, warning, info
```

**Causes**:

- Typo in severity level name
- Using custom severity level not defined
- Case sensitivity issue

**Solutions**:

1. **Use standard severity levels**:

   ```yaml
   # ✗ Wrong
   severity: "critical"

   # ✓ Correct
   severity: "error"
   ```

2. **Check spelling**:

   ```yaml
   # ✗ Wrong
   severity: "Error"  # Capital E

   # ✓ Correct
   severity: "error"  # Lowercase
   ```

3. **Define custom severity levels**:

   ```yaml
   severity_levels:
     critical:
       blocks_generation: true
       color: "red"
   ```

---

### Unknown Standard

**Error Message**:

```
Error: Unknown standard 'ts-unknown-rule'
  Available standards: ts-naming-convention, ts-line-length, ...
```

**Causes**:

- Typo in standard ID
- Standard not available for language
- Standard not installed

**Solutions**:

1. **List available standards**:

   ```bash
   wst standards list
   ```

2. **Check standard ID spelling**:

   ```yaml
   # ✗ Wrong
   - id: "ts-naming_convention"  # Underscore instead of hyphen

   # ✓ Correct
   - id: "ts-naming-convention"
   ```

3. **Check language support**:

   ```bash
   wst standards list --language typescript
   ```

---

### Missing Required Field

**Error Message**:

```
Error: Missing required field 'name' in rule definition
  Line 42: Rule 'ts-naming-convention'
```

**Causes**:

- Required field not specified
- Field name misspelled
- Field indentation incorrect

**Solutions**:

1. **Add missing field**:

   ```yaml
   # ✗ Wrong: Missing 'name'
   - id: "ts-naming-convention"
     category: "style"
     severity: "warning"

   # ✓ Correct: All required fields
   - id: "ts-naming-convention"
     name: "Naming Convention"
     category: "style"
     severity: "warning"
   ```

2. **Check required fields**:

   ```yaml
   # Required fields for each rule:
   - id: string              # Required
     name: string            # Required
     category: string        # Required
     severity: string        # Required
     enabled: boolean        # Optional
     description: string     # Optional
     parameters: {}          # Optional
   ```

---

### Circular Dependency

**Error Message**:

```
Error: Circular dependency detected in standards configuration
  ts-rule-a depends on ts-rule-b
  ts-rule-b depends on ts-rule-a
```

**Causes**:

- Rules reference each other
- Configuration inheritance creates loop
- Conflicting rule dependencies

**Solutions**:

1. **Remove circular references**:

   ```yaml
   # ✗ Wrong: Circular dependency
   - id: "rule-a"
     depends_on: ["rule-b"]

   - id: "rule-b"
     depends_on: ["rule-a"]

   # ✓ Correct: Linear dependency
   - id: "rule-a"
     depends_on: ["rule-b"]

   - id: "rule-b"
     depends_on: []
   ```

2. **Simplify configuration**:
   - Remove unnecessary dependencies
   - Flatten configuration hierarchy

---

## Validation Issues

### Validation Timeout

**Error Message**:

```
Error: Validation timeout after 5 seconds
  File: src/main.ts
```

**Causes**:

- File is very large
- Validation is slow
- System is under heavy load
- Infinite loop in validator

**Solutions**:

1. **Increase timeout**:

   ```bash
   wst standards validate src/main.ts --timeout 30
   ```

2. **Validate smaller files**:

   ```bash
   # Split large file into smaller files
   wst standards validate src/main.ts
   wst standards validate src/utils.ts
   ```

3. **Disable slow validators**:

   ```bash
   wst standards validate src/main.ts --exclude-rules ts-max-complexity
   ```

4. **Check system resources**:

   ```bash
   # Check CPU and memory usage
   top
   ```

---

### Unsupported Language

**Error Message**:

```
Error: Unsupported language 'xyz'
  Supported languages: typescript, rust, python, go, kotlin
```

**Causes**:

- Language not supported
- Language name misspelled
- Language not installed

**Solutions**:

1. **Use supported language**:

   ```bash
   wst standards validate src/main.ts --language typescript
   ```

2. **Check supported languages**:

   ```bash
   wst standards list
   ```

3. **Auto-detect language**:

   ```bash
   # Language is auto-detected from file extension
   wst standards validate src/main.ts  # Detects TypeScript from .ts
   ```

---

### Parsing Failed

**Error Message**:

```
Error: Failed to parse file: src/main.ts
  Syntax error at line 42, column 8
```

**Causes**:

- File has syntax errors
- File is not valid code
- Parser doesn't support syntax
- File encoding issue

**Solutions**:

1. **Check file syntax**:

   ```bash
   # For TypeScript
   tsc --noEmit src/main.ts

   # For Python
   python -m py_compile src/main.py

   # For Rust
   rustc --crate-type lib src/main.rs
   ```

2. **Fix syntax errors**:
   - Review error message
   - Fix syntax in file
   - Re-run validation

3. **Check file encoding**:

   ```bash
   file src/main.ts  # Check file encoding
   ```

4. **Skip validation for problematic files**:

   ```bash
   wst standards validate src/main.ts --skip-on-error
   ```

---

### False Positives

**Error Message**:

```
Violation detected but code is correct:
  Line 42: ts-naming-convention
  Variable name should use camelCase
  Found: 'UserName'
```

**Causes**:

- Validator is too strict
- Rule parameters are incorrect
- Validator has a bug
- Code is intentionally different

**Solutions**:

1. **Adjust rule parameters**:

   ```yaml
   # ✗ Too strict
   - id: "ts-naming-convention"
     parameters:
       pattern: "camelCase"
       exclude: []

   # ✓ More reasonable
   - id: "ts-naming-convention"
     parameters:
       pattern: "camelCase"
       exclude: ["_", "CONSTANT"]
   ```

2. **Disable rule for specific code**:

   ```typescript
   // Disable rule for this line
   // @standards-ignore ts-naming-convention
   const UserName = 'John';
   ```

3. **Report bug**:
   - Document the false positive
   - Provide minimal reproduction
   - Report to development team

---

### Missed Violations

**Error Message**:

```
Violation not detected but should be:
  Line 42: Variable 'UserName' should use camelCase
```

**Causes**:

- Rule is disabled
- Rule parameters are too lenient
- Validator has a bug
- Syntax not supported

**Solutions**:

1. **Check rule is enabled**:

   ```bash
   wst standards list --language typescript
   ```

2. **Adjust rule parameters**:

   ```yaml
   # ✗ Too lenient
   - id: "ts-naming-convention"
     enabled: false

   # ✓ Enabled
   - id: "ts-naming-convention"
     enabled: true
   ```

3. **Check rule applies to code**:

   ```yaml
   # Rule might only apply to specific contexts
   - id: "ts-naming-convention"
     parameters:
       apply_to: ["variables", "functions"]
   ```

---

## Correction Suggestion Issues

### Incorrect Suggestion

**Error Message**:

```
Correction suggestion is incorrect:
  Violation: Variable 'UserName' should use camelCase
  Suggestion: Rename to 'userName'
  Result: Still violates rule
```

**Causes**:

- Suggestion generator has a bug
- Rule parameters changed
- Suggestion doesn't match rule

**Solutions**:

1. **Verify suggestion manually**:

   ```bash
   # Apply suggestion and re-validate
   wst standards validate src/main.ts --fix --dry-run
   ```

2. **Report bug**:
   - Document the incorrect suggestion
   - Provide minimal reproduction
   - Report to development team

3. **Disable auto-fix**:

   ```bash
   wst standards validate src/main.ts  # Don't use --fix
   ```

---

### Missing Suggestion

**Error Message**:

```
No correction suggestion available:
  Line 42: ts-max-complexity
  Function complexity exceeds 10
```

**Causes**:

- Violation doesn't have deterministic fix
- Suggestion generator not implemented
- Rule doesn't support suggestions

**Solutions**:

1. **Check if suggestion is available**:

   ```bash
   wst standards show ts-max-complexity
   ```

2. **Use guidance instead**:

   ```bash
   wst standards validate src/main.ts --verbose
   # Shows guidance for non-deterministic fixes
   ```

3. **Manually fix violation**:
   - Review guidance provided
   - Refactor code to reduce complexity
   - Re-validate

---

## Report Generation Issues

### Report File Not Created

**Error Message**:

```
Error: Failed to create report file: report.html
  Permission denied
```

**Causes**:

- Directory doesn't exist
- No write permissions
- Disk full
- Invalid file path

**Solutions**:

1. **Create output directory**:

   ```bash
   mkdir -p reports
   wst standards validate src/main.ts --output reports/report.html
   ```

2. **Check permissions**:

   ```bash
   ls -la reports/
   chmod 755 reports/
   ```

3. **Use different location**:

   ```bash
   wst standards validate src/main.ts --output /tmp/report.html
   ```

4. **Check disk space**:

   ```bash
   df -h  # Check available disk space
   ```

---

### Invalid Report Format

**Error Message**:

```
Error: Invalid report format 'xml'
  Supported formats: text, json, html, markdown
```

**Causes**:

- Unsupported format specified
- Format name misspelled
- Format not implemented

**Solutions**:

1. **Use supported format**:

   ```bash
   wst standards validate src/main.ts --format json
   ```

2. **Check available formats**:

   ```bash
   wst standards validate --help
   # Shows supported formats
   ```

---

### Report Missing Information

**Error Message**:

```
Report is incomplete:
  Missing: violation line numbers
  Missing: correction suggestions
```

**Causes**:

- Report format doesn't include all information
- Validation didn't collect all data
- Report generator has a bug

**Solutions**:

1. **Use verbose output**:

   ```bash
   wst standards validate src/main.ts --verbose
   ```

2. **Use JSON format for complete data**:

   ```bash
   wst standards validate src/main.ts --format json
   ```

3. **Check report generator**:

   ```bash
   wst standards validate src/main.ts --format text --verbose
   ```

---

## Performance Issues

### Slow Validation

**Error Message**:

```
Validation took 45 seconds for 1 file
```

**Causes**:

- File is very large
- Too many validators enabled
- System is under heavy load
- Inefficient validator implementation

**Solutions**:

1. **Disable unnecessary validators**:

   ```bash
   wst standards validate src/main.ts --exclude-rules ts-max-complexity
   ```

2. **Validate smaller files**:

   ```bash
   # Split large file into smaller files
   wst standards validate src/part1.ts
   wst standards validate src/part2.ts
   ```

3. **Use parallel validation**:

   ```bash
   # Validate multiple files in parallel
   find src -name "*.ts" | xargs -P 4 wst standards validate
   ```

4. **Check system resources**:

   ```bash
   top  # Check CPU and memory usage
   ```

---

### High Memory Usage

**Error Message**:

```
Validation process using 2GB of memory
```

**Causes**:

- File is very large
- Validator is caching too much data
- Memory leak in validator
- System has limited memory

**Solutions**:

1. **Validate smaller files**:

   ```bash
   # Split large file into smaller files
   wst standards validate src/part1.ts
   wst standards validate src/part2.ts
   ```

2. **Disable memory-intensive validators**:

   ```bash
   wst standards validate src/main.ts --exclude-rules ts-max-complexity
   ```

3. **Increase system memory**:
   - Add more RAM to system
   - Close other applications

4. **Report memory leak**:
   - Document memory usage over time
   - Report to development team

---

## Error Messages Reference

### Configuration Errors

| Error | Cause | Solution |
|-------|-------|----------|
| Configuration file not found | File doesn't exist | Create file or specify correct path |
| Invalid YAML syntax | YAML parsing error | Fix YAML syntax |
| Unknown severity level | Invalid severity | Use error, warning, or info |
| Unknown standard | Standard not available | Check available standards |
| Missing required field | Required field not specified | Add required field |
| Circular dependency | Rules reference each other | Remove circular references |

### Validation Errors

| Error | Cause | Solution |
|-------|-------|----------|
| Validation timeout | Validation took too long | Increase timeout or disable validators |
| Unsupported language | Language not supported | Use supported language |
| Parsing failed | File has syntax errors | Fix syntax errors |
| Validator not found | Validator not available | Check validator is installed |
| Invalid code | Code is not valid | Fix code syntax |

### Report Errors

| Error | Cause | Solution |
|-------|-------|----------|
| Report file not created | Permission or path issue | Check permissions and path |
| Invalid report format | Unsupported format | Use supported format |
| Report missing information | Incomplete data | Use verbose output |

---

## FAQ

### Q: How do I validate code without blocking on warnings?

**A**: Use the `--severity` flag to only report errors:

```bash
wst standards validate src/main.ts --severity error
```

---

### Q: How do I automatically fix all violations?

**A**: Use the `--fix` flag:

```bash
wst standards validate src/main.ts --fix
```

Preview changes first with `--dry-run`:

```bash
wst standards validate src/main.ts --fix --dry-run
```

---

### Q: How do I validate only specific rules?

**A**: Use the `--rules` flag:

```bash
wst standards validate src/main.ts --rules ts-naming-convention,ts-line-length
```

---

### Q: How do I exclude specific rules?

**A**: Use the `--exclude-rules` flag:

```bash
wst standards validate src/main.ts --exclude-rules ts-line-length
```

---

### Q: How do I validate multiple files?

**A**: Specify multiple files or use glob patterns:

```bash
wst standards validate src/**/*.ts
```

---

### Q: How do I generate a report in JSON format?

**A**: Use the `--format` flag:

```bash
wst standards validate src/main.ts --format json --output report.json
```

---

### Q: How do I check if my configuration is valid?

**A**: Use the `check` command:

```bash
wst standards check .kiro/standards.yaml
```

---

### Q: How do I list all available standards?

**A**: Use the `list` command:

```bash
wst standards list
```

---

### Q: How do I get details about a specific standard?

**A**: Use the `show` command:

```bash
wst standards show ts-naming-convention
```

---

### Q: How do I disable a standard?

**A**: Use the `config` command:

```bash
wst standards config disable ts-line-length
```

---

## Debug Mode and Logging

### Enable Debug Mode

```bash
# Enable debug output
wst standards validate src/main.ts --debug

# Output includes:
# - Configuration loaded from: .kiro/standards.yaml
# - Language detected: typescript
# - Validators applied: SyntaxValidator, StyleValidator, ComplexityValidator
# - Parsing time: 45ms
# - Validation time: 120ms
# - Total time: 165ms
```

### Enable Verbose Output

```bash
# Enable verbose output
wst standards validate src/main.ts --verbose

# Output includes:
# - Detailed violation information
# - Correction suggestions
# - Performance metrics
```

### Check Logs

```bash
# View validation logs
tail -f .kiro/logs/standards-validation.log

# View error logs
tail -f .kiro/logs/standards-validation-errors.log
```

### Set Log Level

```bash
# Set log level to debug
wst standards validate src/main.ts --log-level debug

# Set log level to info
wst standards validate src/main.ts --log-level info

# Set log level to error
wst standards validate src/main.ts --log-level error
```

---

## Performance Optimization

### 1. Cache Configuration

Configuration is automatically cached after loading. To clear cache:

```bash
wst standards config reset
```

### 2. Validate in Parallel

Validate multiple files in parallel:

```bash
find src -name "*.ts" | xargs -P 4 wst standards validate
```

### 3. Use Incremental Validation

Only validate changed files:

```bash
# Get changed files
git diff --name-only | grep "\.ts$" | xargs wst standards validate
```

### 4. Disable Unnecessary Validators

Disable validators you don't need:

```bash
wst standards validate src/main.ts --exclude-rules ts-max-complexity
```

### 5. Set Reasonable Timeouts

Set timeout for validation:

```bash
wst standards validate src/main.ts --timeout 30
```

---

## Getting Help

### Check Documentation

- [Configuration Examples](m4-standards-validation-configuration-examples.md)
- [API Reference](m4-standards-validation-api.md)
- [CLI Commands](m4-standards-validation-cli-commands.md)
- [Best Practices](m4-standards-validation-best-practices.md)

### Report Issues

1. Gather information:

   ```bash
   wst standards validate src/main.ts --debug > debug.log
   ```

2. Document the issue:
   - Error message
   - Steps to reproduce
   - Expected behavior
   - Actual behavior

3. Report to development team:
   - Include debug log
   - Include minimal reproduction
   - Include configuration file

---

## See Also

- [Configuration Examples](m4-standards-validation-configuration-examples.md)
- [API Reference](m4-standards-validation-api.md)
- [CLI Commands](m4-standards-validation-cli-commands.md)
- [Best Practices](m4-standards-validation-best-practices.md)

---

**Last Updated**: November 20, 2024
