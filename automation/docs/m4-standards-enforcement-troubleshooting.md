# M4: Standards Enforcement — Troubleshooting Guide

## Overview

This guide provides solutions for common issues encountered when using the Standards Enforcement feature. Each section covers a specific problem, its root causes, and step-by-step resolution steps.

## Table of Contents

1. [Configuration Issues](#configuration-issues)
2. [Validation Issues](#validation-issues)
3. [Enforcement Issues](#enforcement-issues)
4. [Performance Issues](#performance-issues)
5. [Audit Logging Issues](#audit-logging-issues)
6. [Error Messages Reference](#error-messages-reference)
7. [FAQ](#faq)

---

## Configuration Issues

### Issue: Standards Configuration File Not Found

**Error Message**:

```
Configuration error: Standards configuration file not found at .kiro/standards.yaml
```

**Root Causes**:

- Configuration file doesn't exist
- Incorrect file path
- File permissions issue
- Working directory is wrong

**Resolution Steps**:

1. **Verify file exists**:

   ```bash
   ls -la .kiro/standards.yaml
   ```

2. **Check file path**:

   ```bash
   # Verify you're in the workspace root
   pwd
   
   # Check if .kiro directory exists
   ls -la .kiro/
   ```

3. **Create configuration file if missing**:

   ```bash
   mkdir -p .kiro
   cat > .kiro/standards.yaml << 'EOF'
   enforcement:
     critical_violations: block
     warnings: warn
     info_messages: report
   
   standards:
     - id: naming-conventions
       name: "Naming Conventions"
       enabled: true
       severity: critical
       applies_to:
         - typescript
       rules:
         - id: camel-case
           pattern: "^[a-z][a-zA-Z0-9]*$"
           applies_to:
             - variable
           message: "Variables must use camelCase"
   EOF
   ```

4. **Check file permissions**:

   ```bash
   # Ensure file is readable
   chmod 644 .kiro/standards.yaml
   ```

5. **Verify configuration path**:

   ```bash
   # Set explicit path if needed
   export STANDARDS_CONFIG_PATH=/path/to/.kiro/standards.yaml
   ```

---

### Issue: Invalid YAML Syntax in Configuration

**Error Message**:

```
Configuration error: Failed to parse standards configuration: invalid YAML syntax at line 5
```

**Root Causes**:

- Incorrect indentation
- Missing colons or quotes
- Invalid YAML structure
- Trailing spaces

**Resolution Steps**:

1. **Validate YAML syntax**:

   ```bash
   # Using yamllint (if installed)
   yamllint .kiro/standards.yaml
   
   # Or use online YAML validator
   # https://www.yamllint.com/
   ```

2. **Check indentation**:

   ```yaml
   # ❌ Wrong - inconsistent indentation
   standards:
     - id: naming
       name: "Naming"
        enabled: true  # Wrong indentation
   
   # ✅ Correct - consistent indentation
   standards:
     - id: naming
       name: "Naming"
       enabled: true
   ```

3. **Verify required fields**:

   ```yaml
   # Each standard must have these fields
   standards:
     - id: naming-conventions          # Required
       name: "Naming Conventions"      # Required
       description: "..."              # Optional
       enabled: true                   # Required
       severity: critical              # Required
       applies_to:                     # Required
         - typescript
       rules:                          # Required
         - id: camel-case              # Required
           pattern: "^[a-z].*$"        # Required
           applies_to:                 # Required
             - variable
           message: "..."              # Required
   ```

4. **Check for special characters**:

   ```yaml
   # ❌ Wrong - unquoted special characters
   message: Variables must use camelCase & follow conventions
   
   # ✅ Correct - quoted special characters
   message: "Variables must use camelCase & follow conventions"
   ```

5. **Validate configuration**:

   ```bash
   wst standards validate .kiro/standards.yaml
   ```

---

### Issue: Unknown Standard ID or Rule Type

**Error Message**:

```
Configuration error: Unknown rule type 'invalid_type' in standard 'naming-conventions'
```

**Root Causes**:

- Typo in rule type
- Unsupported rule type
- Incorrect field name

**Resolution Steps**:

1. **Check supported rule types**:

   ```
   Supported rule types:
   - pattern          (regex pattern matching)
   - line_length      (line length validation)
   - indentation      (indentation validation)
   - documentation    (documentation requirement)
   - architecture     (architecture pattern)
   ```

2. **Verify rule type spelling**:

   ```yaml
   # ❌ Wrong
   rules:
     - id: max-line
       type: line_lenght  # Typo
   
   # ✅ Correct
   rules:
     - id: max-line
       type: line_length
   ```

3. **Check applies_to values**:

   ```
   Supported applies_to values:
   - variable, function, method, class, interface, type
   - struct, enum, trait, module
   - constant, property, parameter
   - public_function, private_method, etc.
   ```

---

### Issue: Standards Not Reloading After Configuration Change

**Error Message**:

```
Standards not updated after configuration file change
```

**Root Causes**:

- Hot-reload disabled
- File watcher not working
- Configuration not saved properly
- Cache not cleared

**Resolution Steps**:

1. **Verify hot-reload is enabled**:

   ```rust
   let config = StandardsEngineConfig {
       enable_hot_reload: true,  // Must be true
       hot_reload_interval: Duration::from_secs(5),
       ..Default::default()
   };
   ```

2. **Check file watcher**:

   ```bash
   # Verify file is being watched
   # Check system file descriptor limits
   ulimit -n
   
   # If too low, increase it
   ulimit -n 4096
   ```

3. **Manually reload standards**:

   ```rust
   // Force reload
   engine.reload_standards().await?;
   ```

4. **Clear cache**:

   ```bash
   # Remove cache directory
   rm -rf .kiro/.standards-cache
   ```

5. **Verify file was saved**:

   ```bash
   # Check file modification time
   stat .kiro/standards.yaml
   
   # Ensure file is not locked
   lsof .kiro/standards.yaml
   ```

---

## Validation Issues

### Issue: Code Validation Takes Too Long

**Error Message**:

```
Validation timeout: Code validation exceeded 30 seconds
```

**Root Causes**:

- Complex regex patterns
- Large code files
- Too many standards
- Inefficient pattern matching

**Resolution Steps**:

1. **Simplify regex patterns**:

   ```yaml
   # ❌ Complex pattern
   pattern: "^(?!.*(?:_|[A-Z])){1}[a-z][a-z0-9]*(?:(?:_|[A-Z])[a-z0-9]*)*$"
   
   # ✅ Simpler pattern
   pattern: "^[a-z][a-z0-9]*$"
   ```

2. **Disable unnecessary standards**:

   ```yaml
   standards:
     - id: naming-conventions
       enabled: true   # Keep enabled
     - id: documentation
       enabled: false  # Disable if not needed
   ```

3. **Increase validation timeout**:

   ```rust
   let config = StandardsEngineConfig {
       validation_timeout: Duration::from_secs(60),
       ..Default::default()
   };
   ```

4. **Enable caching**:

   ```rust
   let config = StandardsEngineConfig {
       enable_caching: true,
       cache_size: 5000,
       ..Default::default()
   };
   ```

5. **Split large files**:

   ```bash
   # Validate smaller files separately
   wst standards validate --file src/services/user.service.ts
   ```

---

### Issue: False Positive Violations

**Error Message**:

```
Violation detected but code appears correct
```

**Root Causes**:

- Overly broad regex pattern
- Pattern matches unintended code
- Rule applies to wrong code elements
- Context not considered

**Resolution Steps**:

1. **Review pattern specificity**:

   ```yaml
   # ❌ Too broad - matches too much
   pattern: "^[a-z].*$"
   
   # ✅ More specific
   pattern: "^[a-z][a-zA-Z0-9]*$"
   ```

2. **Check applies_to restrictions**:

   ```yaml
   # ❌ Applies to everything
   rules:
     - id: camel-case
       pattern: "^[a-z][a-zA-Z0-9]*$"
       applies_to:
         - variable
         - function
         - class  # Wrong - classes should be PascalCase
   
   # ✅ Correct applies_to
   rules:
     - id: camel-case
       pattern: "^[a-z][a-zA-Z0-9]*$"
       applies_to:
         - variable
         - function
   ```

3. **Test pattern before deployment**:

   ```bash
   # Test regex pattern
   echo "myVariable" | grep -E "^[a-z][a-zA-Z0-9]*$"
   ```

4. **Add exclusions**:

   ```yaml
   rules:
     - id: camel-case
       pattern: "^[a-z][a-zA-Z0-9]*$"
       applies_to:
         - variable
       exclude_patterns:
         - "^_.*$"  # Exclude private variables
         - "^__.*$" # Exclude dunder variables
   ```

---

### Issue: Violations Not Detected

**Error Message**:

```
Expected violation not detected in code
```

**Root Causes**:

- Pattern doesn't match code
- Standard is disabled
- Rule doesn't apply to code element
- Pattern syntax error

**Resolution Steps**:

1. **Verify standard is enabled**:

   ```bash
   wst standards list
   # Check if standard shows as "enabled"
   ```

2. **Test pattern manually**:

   ```bash
   # Test regex pattern
   echo "createUser" | grep -E "^[a-z][a-zA-Z0-9]*$"
   
   # If no match, pattern is wrong
   ```

3. **Check applies_to**:

   ```yaml
   # Verify rule applies to the code element type
   rules:
     - id: camel-case
       pattern: "^[a-z][a-zA-Z0-9]*$"
       applies_to:
         - variable
         - function
   ```

4. **Enable debug logging**:

   ```bash
   RUST_LOG=debug wst standards validate src/main.ts
   ```

5. **Validate configuration**:

   ```bash
   wst standards validate --verbose .kiro/standards.yaml
   ```

---

## Enforcement Issues

### Issue: Generation Blocked Unexpectedly

**Error Message**:

```
Standards Enforcement Failed: Critical violations detected
```

**Root Causes**:

- Enforcement policy set to block
- Critical violations detected
- Standard severity too high
- Enforcement policy misconfigured

**Resolution Steps**:

1. **Check enforcement policy**:

   ```yaml
   enforcement:
     critical_violations: block  # This blocks generation
     warnings: warn
   ```

2. **Review violations**:

   ```bash
   # Get detailed violation information
   wst standards validate --verbose src/main.ts
   ```

3. **Adjust enforcement policy**:

   ```yaml
   # Option 1: Change to warn instead of block
   enforcement:
     critical_violations: warn
   
   # Option 2: Change standard severity
   standards:
     - id: naming-conventions
       severity: warning  # Changed from critical
   ```

4. **Disable specific standard**:

   ```yaml
   standards:
     - id: naming-conventions
       enabled: false  # Disable if not needed
   ```

5. **Override enforcement for specific file**:

   ```bash
   # Generate with override
   wst generate --skip-standards src/main.ts
   ```

---

### Issue: Auto-Fix Not Working

**Error Message**:

```
Auto-fix enabled but violations not corrected
```

**Root Causes**:

- Auto-fix disabled in configuration
- Standard not in auto_fix_standards list
- Auto-fix not supported for this violation type
- File permissions issue

**Resolution Steps**:

1. **Verify auto-fix is enabled**:

   ```yaml
   enforcement:
     auto_fix_enabled: true
     auto_fix_standards:
       - formatting
       - naming-conventions
   ```

2. **Check if standard supports auto-fix**:

   ```
   Standards that support auto-fix:
   - formatting (line length, indentation, whitespace)
   - naming-conventions (simple renames)
   
   Standards that don't support auto-fix:
   - documentation (requires manual addition)
   - architecture (requires refactoring)
   ```

3. **Enable auto-fix for specific standard**:

   ```yaml
   enforcement:
     auto_fix_enabled: true
     auto_fix_standards:
       - formatting
       - naming-conventions
   ```

4. **Check file permissions**:

   ```bash
   # Ensure file is writable
   chmod 644 src/main.ts
   ```

5. **Review auto-fixed code**:

   ```bash
   # Check what was changed
   git diff src/main.ts
   ```

---

## Performance Issues

### Issue: High Memory Usage

**Error Message**:

```
Memory usage exceeds threshold: 500MB
```

**Root Causes**:

- Large cache size
- Too many standards
- Large code files
- Memory leak in validation

**Resolution Steps**:

1. **Reduce cache size**:

   ```rust
   let config = StandardsEngineConfig {
       cache_size: 100,  // Reduced from 1000
       ..Default::default()
   };
   ```

2. **Disable caching**:

   ```rust
   let config = StandardsEngineConfig {
       enable_caching: false,
       ..Default::default()
   };
   ```

3. **Disable unnecessary standards**:

   ```yaml
   standards:
     - id: naming-conventions
       enabled: true
     - id: documentation
       enabled: false  # Disable if not needed
   ```

4. **Monitor memory usage**:

   ```bash
   # Monitor memory in real-time
   watch -n 1 'ps aux | grep wst'
   ```

---

### Issue: Slow Audit Log Queries

**Error Message**:

```
Audit log query timeout: Query exceeded 30 seconds
```

**Root Causes**:

- Large audit log files
- Inefficient query
- Missing indexes
- Disk I/O bottleneck

**Resolution Steps**:

1. **Archive old audit logs**:

   ```bash
   # Archive logs older than 90 days
   find .kiro/audit-logs -mtime +90 -exec gzip {} \;
   ```

2. **Reduce query scope**:

   ```rust
   // Instead of querying all logs
   let logs = auditor.query_by_standard(
       "naming-conventions",
       DateRange::last_7_days()  // Smaller range
   ).await?;
   ```

3. **Enable audit log indexing**:

   ```rust
   let config = StandardsEngineConfig {
       enable_audit_indexing: true,
       ..Default::default()
   };
   ```

4. **Export and analyze separately**:

   ```bash
   # Export logs to JSON for analysis
   wst standards audit export --format json --output audit-logs.json
   ```

---

## Audit Logging Issues

### Issue: Audit Logs Not Being Created

**Error Message**:

```
Audit logging failed: Cannot write to audit log directory
```

**Root Causes**:

- Audit logging disabled
- Directory doesn't exist
- Permission denied
- Disk full

**Resolution Steps**:

1. **Verify audit logging is enabled**:

   ```rust
   let config = StandardsEngineConfig {
       enable_audit_logging: true,
       ..Default::default()
   };
   ```

2. **Create audit log directory**:

   ```bash
   mkdir -p .kiro/audit-logs
   chmod 755 .kiro/audit-logs
   ```

3. **Check permissions**:

   ```bash
   # Verify directory is writable
   touch .kiro/audit-logs/test.txt
   rm .kiro/audit-logs/test.txt
   ```

4. **Check disk space**:

   ```bash
   # Check available disk space
   df -h
   
   # If full, archive old logs
   find .kiro/audit-logs -mtime +90 -delete
   ```

5. **Check audit log path**:

   ```rust
   let config = StandardsEngineConfig {
       audit_log_path: PathBuf::from(".kiro/audit-logs"),
       ..Default::default()
   };
   ```

---

### Issue: Audit Log Corruption

**Error Message**:

```
Audit log corruption detected: Invalid JSON format
```

**Root Causes**:

- Incomplete write
- Concurrent access
- File system error
- Manual file editing

**Resolution Steps**:

1. **Verify audit log integrity**:

   ```bash
   # Check JSON validity
   jq . .kiro/audit-logs/*.json > /dev/null
   ```

2. **Repair corrupted logs**:

   ```bash
   # Backup corrupted logs
   cp .kiro/audit-logs .kiro/audit-logs.backup
   
   # Remove corrupted entries
   jq -s 'map(select(.timestamp != null))' .kiro/audit-logs/*.json > repaired.json
   ```

3. **Enable audit log verification**:

   ```rust
   let config = StandardsEngineConfig {
       verify_audit_integrity: true,
       ..Default::default()
   };
   ```

4. **Rebuild audit logs**:

   ```bash
   # Regenerate audit logs from enforcement history
   wst standards audit rebuild
   ```

---

## Error Messages Reference

### Configuration Errors

| Error | Cause | Solution |
|-------|-------|----------|
| `Configuration file not found` | File doesn't exist | Create `.kiro/standards.yaml` |
| `Invalid YAML syntax` | YAML parsing error | Fix indentation and syntax |
| `Unknown rule type` | Unsupported rule type | Use supported rule types |
| `Missing required field` | Required field missing | Add required field to config |
| `Invalid pattern` | Regex syntax error | Fix regex pattern |

### Validation Errors

| Error | Cause | Solution |
|-------|-------|----------|
| `Validation timeout` | Validation too slow | Simplify patterns or disable standards |
| `Pattern match error` | Regex error | Fix regex pattern |
| `Invalid code location` | Location parsing error | Check code format |
| `Unsupported language` | Language not supported | Use supported language |

### Enforcement Errors

| Error | Cause | Solution |
|-------|-------|----------|
| `Generation blocked` | Critical violations | Fix violations or adjust policy |
| `Auto-fix failed` | Auto-fix error | Check file permissions |
| `Invalid enforcement policy` | Policy configuration error | Fix enforcement policy |

### Audit Errors

| Error | Cause | Solution |
|-------|-------|----------|
| `Audit log write failed` | Cannot write to disk | Check permissions and disk space |
| `Audit log corruption` | Corrupted log file | Repair or rebuild logs |
| `Query timeout` | Query too slow | Reduce query scope |

---

## FAQ

### Q: How do I disable standards enforcement temporarily?

**A**: You can disable enforcement in several ways:

```bash
# Option 1: Disable specific standard
wst standards disable naming-conventions

# Option 2: Change enforcement policy
# Edit .kiro/standards.yaml:
enforcement:
  critical_violations: warn  # Changed from block

# Option 3: Skip standards for specific generation
wst generate --skip-standards src/main.ts
```

### Q: Can I have different standards for different projects?

**A**: Yes, use project-specific configuration:

```bash
# Create project-specific standards
projects/my-api/.kiro/standards.yaml

# Project standards override workspace standards
```

### Q: How do I create custom standards?

**A**: Add custom standards to configuration:

```yaml
standards:
  - id: my-custom-standard
    name: "My Custom Standard"
    enabled: true
    severity: warning
    applies_to:
      - typescript
    rules:
      - id: custom-rule
        pattern: "^my_pattern$"
        applies_to:
          - variable
        message: "Custom violation message"
```

### Q: How do I export audit logs?

**A**: Use the export command:

```bash
# Export to JSON
wst standards audit export --format json --output audit-logs.json

# Export to CSV
wst standards audit export --format csv --output audit-logs.csv

# Export with filters
wst standards audit export --standard naming-conventions --days 30
```

### Q: How do I get compliance metrics?

**A**: Use the metrics command:

```bash
# Get metrics for last 30 days
wst standards metrics --days 30

# Get metrics for specific standard
wst standards metrics --standard naming-conventions

# Export metrics
wst standards metrics --export metrics.json
```

### Q: Can I auto-fix violations?

**A**: Yes, enable auto-fix in configuration:

```yaml
enforcement:
  auto_fix_enabled: true
  auto_fix_standards:
    - formatting
    - naming-conventions
```

### Q: How do I debug validation issues?

**A**: Enable debug logging:

```bash
# Enable debug logging
RUST_LOG=debug wst standards validate src/main.ts

# Enable verbose output
wst standards validate --verbose src/main.ts

# Test specific pattern
wst standards test-pattern "^[a-z][a-zA-Z0-9]*$" "myVariable"
```

---

## Getting Help

If you encounter issues not covered in this guide:

1. **Check the logs**:

   ```bash
   tail -f .kiro/audit-logs/*.json
   ```

2. **Enable debug logging**:

   ```bash
   RUST_LOG=debug wst standards validate --verbose
   ```

3. **Validate configuration**:

   ```bash
   wst standards validate --verbose .kiro/standards.yaml
   ```

4. **Report issue**:
   - Include error message
   - Include configuration file
   - Include sample code that triggers issue
   - Include debug logs
