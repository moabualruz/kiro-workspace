# M4-1: Standards Validation — Configuration Examples

## Overview

This document provides comprehensive examples of standards validation configuration for different languages and use cases. Use these examples as templates for your workspace configuration.

## Table of Contents

1. [Configuration File Structure](#configuration-file-structure)
2. [Standards Configuration Schema](#standards-configuration-schema)
3. [Language-Specific Examples](#language-specific-examples)
4. [Severity Levels](#severity-levels)
5. [Critical Rules](#critical-rules)
6. [Complete Workspace Examples](#complete-workspace-examples)
7. [Configuration Best Practices](#configuration-best-practices)

---

## Configuration File Structure

Standards validation configuration is stored in `.kiro/standards.yaml` or `.kiro/standards.json` at the workspace root.

### File Locations

```
workspace/
├── .kiro/
│   ├── standards.yaml              # Main standards configuration
│   ├── standards/
│   │   ├── typescript.yaml         # TypeScript-specific standards
│   │   ├── rust.yaml               # Rust-specific standards
│   │   ├── python.yaml             # Python-specific standards
│   │   └── go.yaml                 # Go-specific standards
│   └── specs/
└── projects/
```

### Configuration Format

Standards configuration can be in YAML or JSON format:

**YAML Format** (recommended):

```yaml
standards:
  typescript:
    enabled: true
    rules:
      - id: "ts-naming-convention"
        name: "Naming Convention"
        category: "style"
        severity: "warning"
```

**JSON Format**:

```json
{
  "standards": {
    "typescript": {
      "enabled": true,
      "rules": [
        {
          "id": "ts-naming-convention",
          "name": "Naming Convention",
          "category": "style",
          "severity": "warning"
        }
      ]
    }
  }
}
```

---

## Standards Configuration Schema

### Root Schema

```yaml
version: "1.0"                    # Configuration version
standards:                        # Standards by language
  <language>:
    enabled: true                 # Enable/disable language
    rules:                        # List of rules
      - id: string
        name: string
        description: string
        category: string
        severity: string
        enabled: true
        parameters: {}

severity_levels:                  # Severity level definitions
  error:
    blocks_generation: true
    color: "red"
  warning:
    blocks_generation: false
    color: "yellow"
  info:
    blocks_generation: false
    color: "blue"

critical_rules:                   # Rules that block generation
  - "security-*"
  - "compilation-error"
  - "type-error"
```

### Standard Rule Schema

```yaml
id: string                        # Unique rule identifier
name: string                      # Human-readable rule name
description: string               # Detailed description
category: string                  # Rule category (style, complexity, security, etc.)
severity: string                  # Severity level (error, warning, info)
enabled: true                     # Enable/disable rule
parameters:                       # Rule-specific parameters
  key: value
```

### Severity Level Schema

```yaml
<severity_name>:
  blocks_generation: boolean      # Whether this severity blocks generation
  color: string                   # Color for terminal output
  description: string             # Description of severity level
```

---

## Language-Specific Examples

### TypeScript Standards

```yaml
standards:
  typescript:
    enabled: true
    rules:
      # Naming Conventions
      - id: "ts-naming-convention"
        name: "Naming Convention"
        description: "Variables and functions must use camelCase"
        category: "style"
        severity: "warning"
        enabled: true
        parameters:
          pattern: "camelCase"
          exclude: ["_", "CONSTANT"]

      # Formatting
      - id: "ts-line-length"
        name: "Line Length"
        description: "Lines should not exceed 100 characters"
        category: "style"
        severity: "warning"
        enabled: true
        parameters:
          max_length: 100
          ignore_urls: true
          ignore_comments: false

      # Documentation
      - id: "ts-jsdoc-required"
        name: "JSDoc Required"
        description: "Public functions must have JSDoc comments"
        category: "documentation"
        severity: "warning"
        enabled: true
        parameters:
          require_for: ["export", "public"]
          require_params: true
          require_returns: true

      # Complexity
      - id: "ts-max-complexity"
        name: "Maximum Cyclomatic Complexity"
        description: "Functions should not exceed complexity of 10"
        category: "complexity"
        severity: "warning"
        enabled: true
        parameters:
          max_complexity: 10

      # Security
      - id: "ts-no-eval"
        name: "No Eval"
        description: "eval() is not allowed"
        category: "security"
        severity: "error"
        enabled: true

      - id: "ts-no-any"
        name: "No Any Type"
        description: "Avoid using 'any' type"
        category: "type-safety"
        severity: "warning"
        enabled: true
```

### Rust Standards

```yaml
standards:
  rust:
    enabled: true
    rules:
      # Naming Conventions
      - id: "rust-naming-convention"
        name: "Naming Convention"
        description: "Functions and variables must use snake_case"
        category: "style"
        severity: "warning"
        enabled: true
        parameters:
          function_pattern: "snake_case"
          variable_pattern: "snake_case"
          constant_pattern: "SCREAMING_SNAKE_CASE"

      # Documentation
      - id: "rust-doc-comments"
        name: "Documentation Comments"
        description: "Public items must have documentation comments"
        category: "documentation"
        severity: "warning"
        enabled: true
        parameters:
          require_for: ["pub", "pub(crate)"]
          require_examples: true

      # Complexity
      - id: "rust-max-complexity"
        name: "Maximum Cyclomatic Complexity"
        description: "Functions should not exceed complexity of 15"
        category: "complexity"
        severity: "warning"
        enabled: true
        parameters:
          max_complexity: 15

      # Safety
      - id: "rust-unsafe-blocks"
        name: "Unsafe Blocks"
        description: "Unsafe blocks must have documentation"
        category: "safety"
        severity: "warning"
        enabled: true

      - id: "rust-unwrap-usage"
        name: "Unwrap Usage"
        description: "Avoid unwrap() in library code"
        category: "safety"
        severity: "warning"
        enabled: true
        parameters:
          allow_in_tests: true
          allow_in_main: true
```

### Python Standards

```yaml
standards:
  python:
    enabled: true
    rules:
      # Naming Conventions
      - id: "py-naming-convention"
        name: "Naming Convention"
        description: "Follow PEP 8 naming conventions"
        category: "style"
        severity: "warning"
        enabled: true
        parameters:
          function_pattern: "snake_case"
          class_pattern: "PascalCase"
          constant_pattern: "SCREAMING_SNAKE_CASE"

      # Formatting
      - id: "py-line-length"
        name: "Line Length"
        description: "Lines should not exceed 88 characters (Black style)"
        category: "style"
        severity: "warning"
        enabled: true
        parameters:
          max_length: 88

      # Documentation
      - id: "py-docstring-required"
        name: "Docstring Required"
        description: "Public functions must have docstrings"
        category: "documentation"
        severity: "warning"
        enabled: true
        parameters:
          require_for: ["public", "class"]
          style: "google"

      # Type Hints
      - id: "py-type-hints"
        name: "Type Hints"
        description: "Public functions should have type hints"
        category: "type-safety"
        severity: "info"
        enabled: true

      # Complexity
      - id: "py-max-complexity"
        name: "Maximum Cyclomatic Complexity"
        description: "Functions should not exceed complexity of 10"
        category: "complexity"
        severity: "warning"
        enabled: true
        parameters:
          max_complexity: 10
```

### Go Standards

```yaml
standards:
  go:
    enabled: true
    rules:
      # Naming Conventions
      - id: "go-naming-convention"
        name: "Naming Convention"
        description: "Follow Go naming conventions"
        category: "style"
        severity: "warning"
        enabled: true
        parameters:
          exported_pattern: "PascalCase"
          unexported_pattern: "camelCase"

      # Documentation
      - id: "go-doc-comments"
        name: "Documentation Comments"
        description: "Exported items must have documentation"
        category: "documentation"
        severity: "warning"
        enabled: true
        parameters:
          require_for: ["exported"]

      # Error Handling
      - id: "go-error-handling"
        name: "Error Handling"
        description: "All errors must be handled"
        category: "safety"
        severity: "error"
        enabled: true

      # Complexity
      - id: "go-max-complexity"
        name: "Maximum Cyclomatic Complexity"
        description: "Functions should not exceed complexity of 15"
        category: "complexity"
        severity: "warning"
        enabled: true
        parameters:
          max_complexity: 15
```

### Kotlin Standards

```yaml
standards:
  kotlin:
    enabled: true
    rules:
      # Naming Conventions
      - id: "kt-naming-convention"
        name: "Naming Convention"
        description: "Follow Kotlin naming conventions"
        category: "style"
        severity: "warning"
        enabled: true
        parameters:
          class_pattern: "PascalCase"
          function_pattern: "camelCase"
          constant_pattern: "SCREAMING_SNAKE_CASE"

      # Documentation
      - id: "kt-kdoc-required"
        name: "KDoc Required"
        description: "Public declarations must have KDoc"
        category: "documentation"
        severity: "warning"
        enabled: true
        parameters:
          require_for: ["public"]

      # Null Safety
      - id: "kt-null-safety"
        name: "Null Safety"
        description: "Avoid nullable types where possible"
        category: "type-safety"
        severity: "warning"
        enabled: true

      # Complexity
      - id: "kt-max-complexity"
        name: "Maximum Cyclomatic Complexity"
        description: "Functions should not exceed complexity of 12"
        category: "complexity"
        severity: "warning"
        enabled: true
        parameters:
          max_complexity: 12
```

---

## Severity Levels

### Standard Severity Levels

```yaml
severity_levels:
  error:
    blocks_generation: true
    color: "red"
    description: "Critical issues that must be fixed before generation"
    
  warning:
    blocks_generation: false
    color: "yellow"
    description: "Important issues that should be addressed"
    
  info:
    blocks_generation: false
    color: "blue"
    description: "Informational issues for awareness"
```

### Custom Severity Levels

You can define custom severity levels:

```yaml
severity_levels:
  critical:
    blocks_generation: true
    color: "red"
    description: "Security or compilation issues"
    
  major:
    blocks_generation: false
    color: "orange"
    description: "Significant code quality issues"
    
  minor:
    blocks_generation: false
    color: "yellow"
    description: "Minor style or formatting issues"
    
  suggestion:
    blocks_generation: false
    color: "blue"
    description: "Suggestions for improvement"
```

---

## Critical Rules

Critical rules are those that block code generation when violated. Define them in the `critical_rules` section:

```yaml
critical_rules:
  # Security rules
  - "security-*"
  - "ts-no-eval"
  - "ts-no-any"
  
  # Compilation errors
  - "compilation-error"
  - "type-error"
  - "syntax-error"
  
  # Safety rules
  - "go-error-handling"
  - "rust-unsafe-blocks"
  
  # Specific rules
  - "ts-naming-convention"
  - "py-docstring-required"
```

### Wildcard Patterns

Use wildcards to match multiple rules:

```yaml
critical_rules:
  - "security-*"           # All security rules
  - "*-error"              # All error-level rules
  - "compilation-*"        # All compilation rules
```

---

## Complete Workspace Examples

### Example 1: Strict TypeScript Project

```yaml
version: "1.0"

standards:
  typescript:
    enabled: true
    rules:
      # Naming
      - id: "ts-naming-convention"
        name: "Naming Convention"
        category: "style"
        severity: "error"
        enabled: true
        parameters:
          pattern: "camelCase"

      # Formatting
      - id: "ts-line-length"
        name: "Line Length"
        category: "style"
        severity: "warning"
        enabled: true
        parameters:
          max_length: 80

      # Documentation
      - id: "ts-jsdoc-required"
        name: "JSDoc Required"
        category: "documentation"
        severity: "warning"
        enabled: true
        parameters:
          require_for: ["export"]

      # Type Safety
      - id: "ts-no-any"
        name: "No Any Type"
        category: "type-safety"
        severity: "error"
        enabled: true

      # Security
      - id: "ts-no-eval"
        name: "No Eval"
        category: "security"
        severity: "error"
        enabled: true

severity_levels:
  error:
    blocks_generation: true
    color: "red"
  warning:
    blocks_generation: false
    color: "yellow"

critical_rules:
  - "ts-no-any"
  - "ts-no-eval"
  - "type-error"
```

### Example 2: Multi-Language Workspace

```yaml
version: "1.0"

standards:
  typescript:
    enabled: true
    rules:
      - id: "ts-naming-convention"
        name: "Naming Convention"
        category: "style"
        severity: "warning"
        enabled: true
        parameters:
          pattern: "camelCase"

      - id: "ts-no-any"
        name: "No Any Type"
        category: "type-safety"
        severity: "error"
        enabled: true

  rust:
    enabled: true
    rules:
      - id: "rust-naming-convention"
        name: "Naming Convention"
        category: "style"
        severity: "warning"
        enabled: true
        parameters:
          function_pattern: "snake_case"

      - id: "rust-doc-comments"
        name: "Documentation Comments"
        category: "documentation"
        severity: "warning"
        enabled: true
        parameters:
          require_for: ["pub"]

  python:
    enabled: true
    rules:
      - id: "py-naming-convention"
        name: "Naming Convention"
        category: "style"
        severity: "warning"
        enabled: true
        parameters:
          function_pattern: "snake_case"

      - id: "py-docstring-required"
        name: "Docstring Required"
        category: "documentation"
        severity: "warning"
        enabled: true
        parameters:
          require_for: ["public"]

severity_levels:
  error:
    blocks_generation: true
    color: "red"
  warning:
    blocks_generation: false
    color: "yellow"

critical_rules:
  - "ts-no-any"
  - "type-error"
  - "compilation-error"
```

### Example 3: Lenient Configuration (Warnings Only)

```yaml
version: "1.0"

standards:
  typescript:
    enabled: true
    rules:
      - id: "ts-naming-convention"
        name: "Naming Convention"
        category: "style"
        severity: "info"
        enabled: true
        parameters:
          pattern: "camelCase"

      - id: "ts-line-length"
        name: "Line Length"
        category: "style"
        severity: "info"
        enabled: true
        parameters:
          max_length: 120

      - id: "ts-jsdoc-required"
        name: "JSDoc Required"
        category: "documentation"
        severity: "info"
        enabled: true

severity_levels:
  error:
    blocks_generation: true
    color: "red"
  warning:
    blocks_generation: false
    color: "yellow"
  info:
    blocks_generation: false
    color: "blue"

critical_rules:
  - "security-*"
  - "compilation-error"
```

---

## Configuration Best Practices

### 1. Start Simple

Begin with a minimal configuration and gradually add rules:

```yaml
# Start with this
standards:
  typescript:
    enabled: true
    rules:
      - id: "ts-naming-convention"
        name: "Naming Convention"
        category: "style"
        severity: "warning"
        enabled: true
```

### 2. Use Meaningful Rule IDs

Use descriptive, hierarchical rule IDs:

```yaml
# Good
- id: "ts-naming-convention"
- id: "ts-line-length"
- id: "ts-no-any"

# Avoid
- id: "rule1"
- id: "rule2"
```

### 3. Document Rules

Always include clear descriptions:

```yaml
- id: "ts-naming-convention"
  name: "Naming Convention"
  description: "Variables and functions must use camelCase to maintain consistency"
  category: "style"
  severity: "warning"
```

### 4. Use Categories

Organize rules by category:

```yaml
categories:
  - style          # Formatting and style
  - complexity     # Code complexity
  - security       # Security issues
  - documentation  # Documentation requirements
  - type-safety    # Type safety
  - performance    # Performance issues
```

### 5. Set Appropriate Severity

Use severity levels appropriately:

```yaml
# Critical issues
- id: "ts-no-eval"
  severity: "error"

# Important but not blocking
- id: "ts-jsdoc-required"
  severity: "warning"

# Nice to have
- id: "ts-line-length"
  severity: "info"
```

### 6. Version Your Configuration

Track configuration changes:

```yaml
version: "1.0"  # Increment when making breaking changes
```

### 7. Use Comments

Add comments to explain configuration:

```yaml
# Security rules - these block generation
critical_rules:
  - "security-*"
  - "ts-no-eval"

# Naming conventions - enforce consistency
standards:
  typescript:
    rules:
      - id: "ts-naming-convention"
        # All variables must use camelCase
        parameters:
          pattern: "camelCase"
```

---

## Validation

### Validate Configuration

```bash
# Check configuration validity
wst standards check .kiro/standards.yaml

# Output
✓ Configuration is valid
✓ All referenced standards are available
✓ All severity levels are defined
✓ All critical rules exist
```

### Common Configuration Errors

```yaml
# Error: Unknown severity level
severity: "critical"  # Should be "error", "warning", or "info"

# Error: Missing required field
- id: "ts-naming-convention"
  # Missing 'name' field

# Error: Invalid rule ID
- id: "ts naming convention"  # Should use hyphens, not spaces
```

---

## See Also

- [Standards Validation API](m4-standards-validation-api.md)
- [CLI Commands](m4-standards-validation-cli-commands.md)
- [Best Practices](m4-standards-validation-best-practices.md)
- [Troubleshooting](m4-standards-validation-troubleshooting.md)
