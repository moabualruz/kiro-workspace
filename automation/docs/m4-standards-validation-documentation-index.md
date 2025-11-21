# M4-1: Standards Validation — Documentation Index

## Overview

This index provides a comprehensive guide to all Standards Validation documentation. The Standards Validation feature ensures that all generated code conforms to configured coding standards, providing immediate feedback on violations and suggesting corrections to maintain consistency across the workspace.

## Documentation Files

### 1. Configuration Examples and Schema

**File**: `m4-standards-validation-configuration-examples.md`

Comprehensive examples of standards validation configuration for different languages and use cases.

**Contents**:

- Configuration file locations and structure
- Standards configuration schema (JSON and YAML)
- Language-specific standards (TypeScript, Rust, Python, Go, Kotlin)
- Severity level definitions and mappings
- Critical rules configuration
- Rule parameters and customization
- Complete workspace configuration examples
- Multi-language workspace setup

**Use When**:

- Setting up standards validation for your workspace
- Creating language-specific validation rules
- Configuring severity levels and critical rules
- Customizing standards for specific projects
- Understanding the configuration schema

**Key Sections**:

- Configuration File Structure
- Standards Configuration Schema
- Language-Specific Examples
- Severity Levels and Critical Rules
- Rule Parameters and Customization
- Complete Workspace Examples

---

### 2. API Documentation and Usage

**File**: `m4-standards-validation-api.md`

Complete API reference for the Standards Validation system.

**Contents**:

- Core interfaces (StandardsValidationService, CodeValidator, ViolationReport)
- Configuration Manager API for loading and validating standards
- Validator Engine API for code validation
- Violation Aggregator API for collecting and organizing violations
- Correction Suggester API for generating fix suggestions
- Report Generator API for formatting violation reports
- Data models (StandardsConfig, StandardRule, Violation, CorrectionSuggestion)
- Error handling and error types
- Integration patterns with code generation pipeline
- Usage examples and code samples

**Use When**:

- Integrating standards validation into your code
- Understanding the API interfaces
- Implementing custom validators
- Querying validation results programmatically
- Generating custom reports

**Key Sections**:

- Core Interfaces
- Configuration Manager API
- Validator Engine API
- Violation Aggregator API
- Correction Suggester API
- Report Generator API
- Data Models
- Error Handling
- Integration Patterns
- Usage Examples

---

### 3. CLI Commands Reference

**File**: `m4-standards-validation-cli-commands.md`

Complete reference for Standards Validation CLI commands.

**Contents**:

- `standards validate` command for validating code
- `standards list` command for listing available standards
- `standards config` command for managing configuration
- `standards show` command for viewing standard details
- `standards check` command for checking configuration validity
- Command options and flags
- Exit codes and error handling
- Interactive mode and prompts
- Examples for each command
- Integration with code generation workflow

**Use When**:

- Running validation from the command line
- Automating validation in CI/CD pipelines
- Checking configuration validity
- Listing available standards
- Viewing standard details and rules

**Key Sections**:

- Validate Command
- List Command
- Config Command
- Show Command
- Check Command
- Options and Flags
- Exit Codes
- Examples

---

### 4. Troubleshooting Guide

**File**: `m4-standards-validation-troubleshooting.md`

Solutions for common issues and problems.

**Contents**:

- Configuration issues (file not found, invalid YAML, unknown standards)
- Validation issues (slow validation, false positives, missed violations)
- Correction suggestion issues (incorrect suggestions, missing suggestions)
- Report generation issues (formatting problems, missing information)
- Performance issues (high memory usage, slow validation)
- Error messages reference with solutions
- FAQ with common questions
- Debug mode and logging
- Performance optimization tips

**Use When**:

- Encountering errors or unexpected behavior
- Debugging validation issues
- Optimizing performance
- Resolving configuration problems
- Understanding error messages

**Key Sections**:

- Configuration Issues
- Validation Issues
- Correction Suggestion Issues
- Report Generation Issues
- Performance Issues
- Error Messages Reference
- FAQ
- Debug Mode and Logging
- Performance Optimization

---

### 5. Best Practices and Guidelines

**File**: `m4-standards-validation-best-practices.md`

Best practices for implementing and using Standards Validation.

**Contents**:

- Configuration best practices (organization, naming, versioning)
- Rule design best practices (clarity, specificity, maintainability)
- Severity level guidelines (when to use error vs warning vs info)
- Correction suggestion best practices (accuracy, clarity, completeness)
- Performance optimization strategies
- Integration patterns with code generation
- Team collaboration and standards governance
- Monitoring and metrics
- Continuous improvement process
- Common pitfalls and how to avoid them

**Use When**:

- Designing standards for your team
- Setting up validation in a new project
- Improving existing validation configuration
- Training team members on standards validation
- Establishing standards governance

**Key Sections**:

- Configuration Best Practices
- Rule Design Best Practices
- Severity Level Guidelines
- Correction Suggestion Best Practices
- Performance Optimization
- Integration Patterns
- Team Collaboration
- Monitoring and Metrics
- Continuous Improvement
- Common Pitfalls

---

## Quick Start Guide

### For New Users

1. **Start with Configuration Examples** (`m4-standards-validation-configuration-examples.md`)
   - Choose a language-specific example
   - Customize for your workspace
   - Create `.kiro/standards.yaml`

2. **Review API Documentation** (`m4-standards-validation-api.md`)
   - Understand the core interfaces
   - Learn how to integrate with code generation
   - Review usage examples

3. **Learn CLI Commands** (`m4-standards-validation-cli-commands.md`)
   - Validate code: `wst standards validate src/main.ts`
   - List standards: `wst standards list`
   - Check configuration: `wst standards check .kiro/standards.yaml`

4. **Review Best Practices** (`m4-standards-validation-best-practices.md`)
   - Understand configuration best practices
   - Learn rule design guidelines
   - Review integration patterns

### For Troubleshooting

1. **Check Troubleshooting Guide** (`m4-standards-validation-troubleshooting.md`)
   - Find your error in the Error Messages Reference
   - Follow the resolution steps
   - Check FAQ for common questions

2. **Review Configuration Examples** (`m4-standards-validation-configuration-examples.md`)
   - Verify your configuration matches examples
   - Check for common mistakes
   - Validate YAML syntax

3. **Check API Documentation** (`m4-standards-validation-api.md`)
   - Verify correct API usage
   - Review error handling
   - Check configuration options

---

## Feature Overview

### Core Components

**Standards Configuration Manager**

- Loads standards from workspace configuration files
- Validates configuration syntax and references
- Provides standards lookup by language and category
- Supports standards inheritance and overrides
- Caches validated configurations for performance

**Validator Engine**

- Parses code into AST or token stream
- Applies language-specific validators
- Collects violations with precise location information
- Supports multiple validation strategies
- Handles language-specific syntax and semantics

**Violation Aggregator**

- Aggregates violations from multiple validators
- Deduplicates violations
- Sorts violations by severity and location
- Groups violations by file and category
- Calculates violation statistics

**Correction Suggester**

- Analyzes violation patterns
- Generates deterministic fixes (formatting, naming)
- Provides guidance for non-deterministic fixes
- Includes code snippets showing corrections
- Prioritizes suggestions by impact and ease

**Report Generator**

- Formats violation reports in multiple formats
- Supports human-readable and machine-readable output
- Includes violation details, suggestions, and statistics
- Provides clear categorization and sorting
- Supports filtering and searching

### Key Features

- **Automatic Validation**: All generated code is validated against standards
- **Language Support**: TypeScript, Rust, Python, Go, Kotlin, and more
- **Precise Location Information**: Line and column numbers for all violations
- **Correction Suggestions**: Automated fixes for deterministic violations
- **Flexible Configuration**: Pattern-based and type-based rules
- **Severity Levels**: Error, warning, and info classifications
- **Critical Violations**: Block generation on critical violations
- **Hot Reload**: Update standards without restarting
- **Multiple Report Formats**: Text, JSON, HTML, Markdown
- **Clear Messages**: Actionable error messages with guidance

---

## Common Tasks

### Configure Standards

1. Open `m4-standards-validation-configuration-examples.md`
2. Choose appropriate example for your language
3. Customize rules and severity levels
4. Create `.kiro/standards.yaml`
5. Validate configuration: `wst standards check .kiro/standards.yaml`

### Validate Code

1. Open `m4-standards-validation-cli-commands.md`
2. Run validation: `wst standards validate src/main.ts`
3. Review violation report
4. Apply correction suggestions or fix manually
5. Re-validate to confirm fixes

### List Available Standards

1. Open `m4-standards-validation-cli-commands.md`
2. Run list command: `wst standards list`
3. View available standards by language
4. Use `wst standards show <standard-id>` for details

### Integrate with Code Generation

1. Open `m4-standards-validation-api.md`
2. Review StandardsValidationService usage example
3. Implement integration in your code generator
4. Test with sample code
5. Monitor validation results

### Troubleshoot Issues

1. Note the error message
2. Open `m4-standards-validation-troubleshooting.md`
3. Find error in Error Messages Reference
4. Follow resolution steps
5. Verify fix with validation command

---

## File Organization

```
automation/docs/
├── m4-standards-validation-documentation-index.md      # This file
├── m4-standards-validation-configuration-examples.md   # Configuration examples
├── m4-standards-validation-api.md                      # API reference
├── m4-standards-validation-cli-commands.md             # CLI commands
├── m4-standards-validation-troubleshooting.md          # Troubleshooting guide
└── m4-standards-validation-best-practices.md           # Best practices
```

---

## Related Documentation

### Requirements

- `.kiro/specs/automation-completion/milestones/m4-standards-system/features/standards-validation/requirements.md`

### Design

- `.kiro/specs/automation-completion/milestones/m4-standards-system/features/standards-validation/design.md`

### Implementation Tasks

- `.kiro/specs/automation-completion/milestones/m4-standards-system/features/standards-validation/tasks.md`

### Related Features

- Standards Enforcement: `m4-standards-enforcement-documentation-index.md`
- Standards Exception Management: `standards-exception-admin-guide.md`

---

## Key Concepts

### Standard

A coding rule or guideline that generated code must follow (e.g., naming conventions, formatting rules).

### Violation

A generated code element that does not comply with a configured standard.

### Severity Level

The classification of a violation (error, warning, info) that determines how it's handled.

### Critical Violation

A violation that prevents code generation from completing (e.g., security issues, compilation errors).

### Correction Suggestion

An automated recommendation for fixing a detected violation.

### Deterministic Fix

A fix that can be automatically applied without ambiguity (e.g., formatting, naming conventions).

### Non-Deterministic Fix

A fix that requires manual intervention or decision-making (e.g., complexity reduction).

### Violation Report

A formatted output containing all detected violations with details and suggestions.

---

## Best Practices

1. **Start Simple**: Begin with basic naming and formatting standards
2. **Gradually Expand**: Add more standards as team adopts them
3. **Language-Specific**: Create standards tailored to each language
4. **Clear Messages**: Write clear, actionable error messages
5. **Provide Suggestions**: Always include remediation suggestions
6. **Test Standards**: Validate standards with sample code
7. **Document Rules**: Document why each rule exists
8. **Regular Reviews**: Review and update standards regularly
9. **Team Communication**: Share validation results with team
10. **Monitor Trends**: Track compliance improvements over time

---

## Support and Resources

### Documentation Files

- Configuration Examples: `m4-standards-validation-configuration-examples.md`
- API Reference: `m4-standards-validation-api.md`
- CLI Commands: `m4-standards-validation-cli-commands.md`
- Troubleshooting: `m4-standards-validation-troubleshooting.md`
- Best Practices: `m4-standards-validation-best-practices.md`

### CLI Commands

```bash
# Validate code
wst standards validate src/main.ts

# List available standards
wst standards list

# Show standard details
wst standards show naming-conventions

# Check configuration
wst standards check .kiro/standards.yaml

# Validate with custom config
wst standards validate src/main.ts --config .kiro/standards.yaml
```

### API Usage

```rust
// Create validation service
let service = StandardsValidationService::new(config).await?;

// Validate code
let report = service.validate_code(code, "typescript", "src/main.ts").await?;

// Get standards config
let config = service.get_standards_config("workspace-id").await?;

// Update standards config
service.update_standards_config("workspace-id", new_config).await?;
```

---

## Version History

- **v1.0.0** (2024-11-20): Initial documentation for Standards Validation feature
  - Configuration examples for multiple languages
  - Complete API reference
  - CLI commands reference
  - Comprehensive troubleshooting guide
  - Best practices and guidelines

---

## Summary

The Standards Validation documentation provides:

1. **Configuration Examples**: Ready-to-use standards configurations
2. **API Reference**: Complete interface documentation
3. **CLI Commands**: Command-line interface reference
4. **Troubleshooting Guide**: Solutions for common issues
5. **Best Practices**: Guidelines for effective standards validation

Use these documents to configure, implement, troubleshoot, and optimize standards validation in your workspace.
