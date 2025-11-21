# M4: Standards Enforcement — Configuration Examples

## Overview

This document provides comprehensive examples of standards configuration for the Standards Enforcement feature. Standards are defined in YAML format and can be configured at the workspace level or per-project.

## Table of Contents

1. [Configuration File Locations](#configuration-file-locations)
2. [Basic Configuration Structure](#basic-configuration-structure)
3. [Naming Conventions Standards](#naming-conventions-standards)
4. [Formatting Standards](#formatting-standards)
5. [Documentation Standards](#documentation-standards)
6. [Architecture Standards](#architecture-standards)
7. [Language-Specific Examples](#language-specific-examples)
8. [Enforcement Policies](#enforcement-policies)
9. [Complete Workspace Example](#complete-workspace-example)

---

## Configuration File Locations

Standards configuration files are loaded in the following order (later files override earlier ones):

1. **Workspace Level**: `.kiro/standards.yaml` - Applies to all projects
2. **Project Level**: `project/.kiro/standards.yaml` - Overrides workspace standards
3. **Environment Variable**: `STANDARDS_CONFIG_PATH` - Custom configuration path

### Example Directory Structure

```
workspace/
├── .kiro/
│   └── standards.yaml              # Workspace-level standards
├── projects/
│   ├── project-a/
│   │   └── .kiro/
│   │       └── standards.yaml      # Project-specific overrides
│   └── project-b/
│       └── .kiro/
│           └── standards.yaml      # Project-specific overrides
```

---

## Basic Configuration Structure

### Minimal Configuration

```yaml
# .kiro/standards.yaml
standards:
  - id: naming-conventions
    name: "Naming Conventions"
    description: "Enforce consistent naming patterns"
    enabled: true
    severity: critical
    applies_to:
      - typescript
      - rust
    rules:
      - id: camel-case-variables
        pattern: "^[a-z][a-zA-Z0-9]*$"
        applies_to:
          - variable
          - function
        message: "Variables and functions must use camelCase"
        remediation_suggestion: "Rename to use camelCase format"
```

### Configuration with Enforcement Policy

```yaml
# .kiro/standards.yaml
enforcement:
  critical_violations: block      # block | warn | report
  warnings: warn                  # block | warn | report
  info_messages: report           # block | warn | report
  auto_fix_enabled: false         # Enable automatic corrections
  auto_fix_standards:             # Standards that can be auto-fixed
    - formatting
    - naming-conventions

standards:
  - id: naming-conventions
    name: "Naming Conventions"
    description: "Enforce consistent naming patterns"
    enabled: true
    severity: critical
    applies_to:
      - typescript
      - rust
    rules:
      - id: camel-case-variables
        pattern: "^[a-z][a-zA-Z0-9]*$"
        applies_to:
          - variable
          - function
        message: "Variables and functions must use camelCase"
```

---

## Naming Conventions Standards

### TypeScript/JavaScript Naming Conventions

```yaml
standards:
  - id: typescript-naming
    name: "TypeScript Naming Conventions"
    description: "Enforce TypeScript naming standards"
    enabled: true
    severity: critical
    applies_to:
      - typescript
      - javascript
    rules:
      - id: camel-case-variables
        pattern: "^[a-z][a-zA-Z0-9]*$"
        applies_to:
          - variable
          - function
          - method
        message: "Variables, functions, and methods must use camelCase"
        remediation_suggestion: "Rename to use camelCase format (e.g., userName instead of user_name)"

      - id: pascal-case-classes
        pattern: "^[A-Z][a-zA-Z0-9]*$"
        applies_to:
          - class
          - interface
          - type
        message: "Classes, interfaces, and types must use PascalCase"
        remediation_suggestion: "Rename to use PascalCase format (e.g., UserService instead of user_service)"

      - id: upper-case-constants
        pattern: "^[A-Z][A-Z0-9_]*$"
        applies_to:
          - constant
        message: "Constants must use UPPER_SNAKE_CASE"
        remediation_suggestion: "Rename to use UPPER_SNAKE_CASE format (e.g., MAX_RETRIES instead of maxRetries)"

      - id: private-prefix
        pattern: "^_[a-z][a-zA-Z0-9]*$"
        applies_to:
          - private_property
          - private_method
        message: "Private properties and methods must start with underscore"
        remediation_suggestion: "Add underscore prefix to private members (e.g., _internalState)"
```

### Rust Naming Conventions

```yaml
standards:
  - id: rust-naming
    name: "Rust Naming Conventions"
    description: "Enforce Rust naming standards (RFC 430)"
    enabled: true
    severity: critical
    applies_to:
      - rust
    rules:
      - id: snake-case-functions
        pattern: "^[a-z][a-z0-9_]*$"
        applies_to:
          - function
          - method
          - variable
        message: "Functions, methods, and variables must use snake_case"
        remediation_suggestion: "Rename to use snake_case format (e.g., create_user instead of createUser)"

      - id: pascal-case-types
        pattern: "^[A-Z][a-zA-Z0-9]*$"
        applies_to:
          - struct
          - enum
          - trait
          - type_alias
        message: "Types must use PascalCase"
        remediation_suggestion: "Rename to use PascalCase format (e.g., UserService instead of user_service)"

      - id: upper-case-constants
        pattern: "^[A-Z][A-Z0-9_]*$"
        applies_to:
          - constant
        message: "Constants must use UPPER_SNAKE_CASE"
        remediation_suggestion: "Rename to use UPPER_SNAKE_CASE format (e.g., MAX_RETRIES)"

      - id: module-snake-case
        pattern: "^[a-z][a-z0-9_]*$"
        applies_to:
          - module
        message: "Modules must use snake_case"
        remediation_suggestion: "Rename module to use snake_case format"
```

### Python Naming Conventions

```yaml
standards:
  - id: python-naming
    name: "Python Naming Conventions"
    description: "Enforce PEP 8 naming standards"
    enabled: true
    severity: critical
    applies_to:
      - python
    rules:
      - id: snake-case-functions
        pattern: "^[a-z][a-z0-9_]*$"
        applies_to:
          - function
          - method
          - variable
        message: "Functions, methods, and variables must use snake_case"
        remediation_suggestion: "Rename to use snake_case format (e.g., create_user instead of createUser)"

      - id: pascal-case-classes
        pattern: "^[A-Z][a-zA-Z0-9]*$"
        applies_to:
          - class
        message: "Classes must use PascalCase"
        remediation_suggestion: "Rename to use PascalCase format (e.g., UserService)"

      - id: upper-case-constants
        pattern: "^[A-Z][A-Z0-9_]*$"
        applies_to:
          - constant
        message: "Constants must use UPPER_SNAKE_CASE"
        remediation_suggestion: "Rename to use UPPER_SNAKE_CASE format (e.g., MAX_RETRIES)"

      - id: private-prefix
        pattern: "^_[a-z][a-z0-9_]*$"
        applies_to:
          - private_method
          - private_attribute
        message: "Private methods and attributes must start with underscore"
        remediation_suggestion: "Add underscore prefix to private members"
```

---

## Formatting Standards

### Line Length and Indentation

```yaml
standards:
  - id: formatting
    name: "Code Formatting"
    description: "Enforce consistent code formatting"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - rust
      - python
    rules:
      - id: max-line-length
        type: line_length
        max_length: 120
        applies_to:
          - code
        message: "Lines must not exceed 120 characters"
        remediation_suggestion: "Break long lines into multiple statements or use line continuation"

      - id: indent-size
        type: indentation
        indent_size: 2
        applies_to:
          - code
        message: "Use 2-space indentation"
        remediation_suggestion: "Replace tabs or 4-space indentation with 2-space indentation"

      - id: no-trailing-whitespace
        type: whitespace
        applies_to:
          - code
        message: "Lines must not have trailing whitespace"
        remediation_suggestion: "Remove trailing whitespace from end of lines"

      - id: blank-lines-between-functions
        type: blank_lines
        min_blank_lines: 2
        applies_to:
          - function
          - method
        message: "Functions must be separated by 2 blank lines"
        remediation_suggestion: "Add blank lines between function definitions"
```

### Brace and Bracket Formatting

```yaml
standards:
  - id: brace-formatting
    name: "Brace and Bracket Formatting"
    description: "Enforce consistent brace and bracket styles"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - javascript
      - java
    rules:
      - id: opening-brace-same-line
        type: brace_style
        style: same_line
        applies_to:
          - function
          - class
          - if_statement
          - for_loop
          - while_loop
        message: "Opening braces must be on the same line"
        remediation_suggestion: "Move opening brace to the same line as the declaration"

      - id: space-before-brace
        type: spacing
        space_before_brace: true
        applies_to:
          - function
          - class
          - if_statement
        message: "Space required before opening brace"
        remediation_suggestion: "Add space before opening brace"

      - id: space-inside-brackets
        type: spacing
        space_inside_brackets: false
        applies_to:
          - array
          - object
        message: "No space inside brackets"
        remediation_suggestion: "Remove spaces inside brackets"
```

---

## Documentation Standards

### JSDoc/TypeDoc Documentation

```yaml
standards:
  - id: typescript-documentation
    name: "TypeScript Documentation"
    description: "Require documentation for public APIs"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - javascript
    rules:
      - id: public-function-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
          - public_method
        message: "Public functions must have JSDoc documentation"
        remediation_suggestion: |
          Add JSDoc comment above function:
          /**
           * Brief description of what the function does.
           * @param paramName - Description of parameter
           * @returns Description of return value
           */

      - id: public-class-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_class
        message: "Public classes must have JSDoc documentation"
        remediation_suggestion: |
          Add JSDoc comment above class:
          /**
           * Brief description of the class.
           * @example
           * const instance = new MyClass();
           */

      - id: public-property-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_property
        message: "Public properties must have JSDoc documentation"
        remediation_suggestion: |
          Add JSDoc comment above property:
          /** Description of the property */
          public propertyName: string;

      - id: complex-function-doc
        type: documentation
        requires_doc: true
        min_complexity: 5
        applies_to:
          - function
          - method
        message: "Complex functions must have detailed documentation"
        remediation_suggestion: "Add comprehensive JSDoc with examples for complex functions"
```

### Rust Documentation

```yaml
standards:
  - id: rust-documentation
    name: "Rust Documentation"
    description: "Require documentation for public APIs"
    enabled: true
    severity: warning
    applies_to:
      - rust
    rules:
      - id: public-function-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
        message: "Public functions must have doc comments"
        remediation_suggestion: |
          Add doc comment above function:
          /// Brief description of what the function does.
          ///
          /// # Arguments
          /// * `param_name` - Description of parameter
          ///
          /// # Returns
          /// Description of return value
          ///
          /// # Examples
          /// ```
          /// let result = my_function(42);
          /// ```

      - id: public-struct-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_struct
        message: "Public structs must have doc comments"
        remediation_suggestion: "Add doc comment above struct definition"

      - id: public-trait-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_trait
        message: "Public traits must have doc comments"
        remediation_suggestion: "Add doc comment above trait definition"

      - id: example-in-doc
        type: documentation
        requires_examples: true
        applies_to:
          - public_function
          - public_trait
        message: "Public APIs should include usage examples"
        remediation_suggestion: "Add # Examples section with code examples"
```

### Python Documentation

```yaml
standards:
  - id: python-documentation
    name: "Python Documentation"
    description: "Require docstrings for public APIs"
    enabled: true
    severity: warning
    applies_to:
      - python
    rules:
      - id: public-function-docstring
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
        message: "Public functions must have docstrings"
        remediation_suggestion: |
          Add docstring to function:
          def my_function(param_name):
              """Brief description of what the function does.
              
              Args:
                  param_name: Description of parameter
                  
              Returns:
                  Description of return value
              """

      - id: public-class-docstring
        type: documentation
        requires_doc: true
        applies_to:
          - public_class
        message: "Public classes must have docstrings"
        remediation_suggestion: "Add docstring to class definition"

      - id: module-docstring
        type: documentation
        requires_doc: true
        applies_to:
          - module
        message: "Modules must have docstrings"
        remediation_suggestion: "Add module-level docstring at the top of the file"
```

---

## Architecture Standards

### Layered Architecture

```yaml
standards:
  - id: layered-architecture
    name: "Layered Architecture"
    description: "Enforce layered architecture patterns"
    enabled: true
    severity: critical
    applies_to:
      - typescript
      - rust
      - python
    rules:
      - id: domain-layer-isolation
        type: architecture
        applies_to:
          - domain_layer
        message: "Domain layer must not depend on infrastructure or presentation layers"
        remediation_suggestion: "Move infrastructure dependencies to infrastructure layer"

      - id: no-circular-dependencies
        type: architecture
        applies_to:
          - module
        message: "Circular dependencies are not allowed"
        remediation_suggestion: "Refactor to remove circular dependency"

      - id: layer-separation
        type: architecture
        applies_to:
          - layer
        message: "Layers must be properly separated"
        remediation_suggestion: "Ensure each layer has clear responsibilities"

      - id: dependency-direction
        type: architecture
        applies_to:
          - import
        message: "Dependencies must flow from outer layers to inner layers"
        remediation_suggestion: "Reverse the dependency direction"
```

### Module Organization

```yaml
standards:
  - id: module-organization
    name: "Module Organization"
    description: "Enforce consistent module structure"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - rust
    rules:
      - id: barrel-exports
        type: module_structure
        applies_to:
          - module
        message: "Modules should use barrel exports (index.ts/mod.rs)"
        remediation_suggestion: "Create index.ts or mod.rs with re-exports"

      - id: single-responsibility
        type: module_structure
        applies_to:
          - module
        message: "Each module should have a single responsibility"
        remediation_suggestion: "Split module into smaller, focused modules"

      - id: consistent-structure
        type: module_structure
        applies_to:
          - module
        message: "Modules should follow consistent structure"
        remediation_suggestion: "Organize module files consistently"
```

---

## Language-Specific Examples

### Complete TypeScript Configuration

```yaml
# .kiro/standards.yaml
enforcement:
  critical_violations: block
  warnings: warn
  info_messages: report
  auto_fix_enabled: false

standards:
  - id: typescript-naming
    name: "TypeScript Naming Conventions"
    description: "Enforce TypeScript naming standards"
    enabled: true
    severity: critical
    applies_to:
      - typescript
    rules:
      - id: camel-case-variables
        pattern: "^[a-z][a-zA-Z0-9]*$"
        applies_to:
          - variable
          - function
          - method
        message: "Variables and functions must use camelCase"
        remediation_suggestion: "Rename to use camelCase format"

      - id: pascal-case-classes
        pattern: "^[A-Z][a-zA-Z0-9]*$"
        applies_to:
          - class
          - interface
          - type
        message: "Classes, interfaces, and types must use PascalCase"
        remediation_suggestion: "Rename to use PascalCase format"

  - id: typescript-formatting
    name: "TypeScript Formatting"
    description: "Enforce TypeScript formatting standards"
    enabled: true
    severity: warning
    applies_to:
      - typescript
    rules:
      - id: max-line-length
        type: line_length
        max_length: 100
        message: "Lines must not exceed 100 characters"
        remediation_suggestion: "Break long lines into multiple statements"

      - id: indent-size
        type: indentation
        indent_size: 2
        message: "Use 2-space indentation"
        remediation_suggestion: "Replace indentation with 2 spaces"

  - id: typescript-documentation
    name: "TypeScript Documentation"
    description: "Require documentation for public APIs"
    enabled: true
    severity: warning
    applies_to:
      - typescript
    rules:
      - id: public-function-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
          - public_method
        message: "Public functions must have JSDoc documentation"
        remediation_suggestion: "Add JSDoc comment above function"
```

### Complete Rust Configuration

```yaml
# .kiro/standards.yaml
enforcement:
  critical_violations: block
  warnings: warn
  info_messages: report
  auto_fix_enabled: false

standards:
  - id: rust-naming
    name: "Rust Naming Conventions"
    description: "Enforce Rust naming standards (RFC 430)"
    enabled: true
    severity: critical
    applies_to:
      - rust
    rules:
      - id: snake-case-functions
        pattern: "^[a-z][a-z0-9_]*$"
        applies_to:
          - function
          - method
          - variable
        message: "Functions and variables must use snake_case"
        remediation_suggestion: "Rename to use snake_case format"

      - id: pascal-case-types
        pattern: "^[A-Z][a-zA-Z0-9]*$"
        applies_to:
          - struct
          - enum
          - trait
        message: "Types must use PascalCase"
        remediation_suggestion: "Rename to use PascalCase format"

  - id: rust-formatting
    name: "Rust Formatting"
    description: "Enforce Rust formatting standards"
    enabled: true
    severity: warning
    applies_to:
      - rust
    rules:
      - id: max-line-length
        type: line_length
        max_length: 100
        message: "Lines must not exceed 100 characters"
        remediation_suggestion: "Break long lines into multiple statements"

  - id: rust-documentation
    name: "Rust Documentation"
    description: "Require documentation for public APIs"
    enabled: true
    severity: warning
    applies_to:
      - rust
    rules:
      - id: public-function-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
        message: "Public functions must have doc comments"
        remediation_suggestion: "Add doc comment above function"
```

### Complete Python Configuration

```yaml
# .kiro/standards.yaml
enforcement:
  critical_violations: block
  warnings: warn
  info_messages: report
  auto_fix_enabled: false

standards:
  - id: python-naming
    name: "Python Naming Conventions"
    description: "Enforce PEP 8 naming standards"
    enabled: true
    severity: critical
    applies_to:
      - python
    rules:
      - id: snake-case-functions
        pattern: "^[a-z][a-z0-9_]*$"
        applies_to:
          - function
          - method
          - variable
        message: "Functions and variables must use snake_case"
        remediation_suggestion: "Rename to use snake_case format"

      - id: pascal-case-classes
        pattern: "^[A-Z][a-zA-Z0-9]*$"
        applies_to:
          - class
        message: "Classes must use PascalCase"
        remediation_suggestion: "Rename to use PascalCase format"

  - id: python-formatting
    name: "Python Formatting"
    description: "Enforce PEP 8 formatting standards"
    enabled: true
    severity: warning
    applies_to:
      - python
    rules:
      - id: max-line-length
        type: line_length
        max_length: 88
        message: "Lines must not exceed 88 characters (Black standard)"
        remediation_suggestion: "Break long lines into multiple statements"

  - id: python-documentation
    name: "Python Documentation"
    description: "Require docstrings for public APIs"
    enabled: true
    severity: warning
    applies_to:
      - python
    rules:
      - id: public-function-docstring
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
        message: "Public functions must have docstrings"
        remediation_suggestion: "Add docstring to function"
```

---

## Enforcement Policies

### Strict Enforcement (Block All Violations)

```yaml
enforcement:
  critical_violations: block
  warnings: block
  info_messages: report
  auto_fix_enabled: false
```

**Use Case**: Production code with strict quality requirements

### Moderate Enforcement (Block Critical, Warn Others)

```yaml
enforcement:
  critical_violations: block
  warnings: warn
  info_messages: report
  auto_fix_enabled: false
```

**Use Case**: Most projects - balance between quality and developer experience

### Lenient Enforcement (Report Only)

```yaml
enforcement:
  critical_violations: warn
  warnings: report
  info_messages: report
  auto_fix_enabled: false
```

**Use Case**: Legacy projects or during migration

### Auto-Fix Enabled

```yaml
enforcement:
  critical_violations: block
  warnings: warn
  info_messages: report
  auto_fix_enabled: true
  auto_fix_standards:
    - formatting
    - naming-conventions
```

**Use Case**: Automatic correction of formatting and naming issues

---

## Complete Workspace Example

### Multi-Project Workspace Configuration

```yaml
# .kiro/standards.yaml (Workspace level)
enforcement:
  critical_violations: block
  warnings: warn
  info_messages: report
  auto_fix_enabled: false

standards:
  # Naming conventions - applies to all projects
  - id: naming-conventions
    name: "Naming Conventions"
    description: "Enforce consistent naming patterns"
    enabled: true
    severity: critical
    applies_to:
      - typescript
      - rust
      - python
    rules:
      - id: camel-case-variables
        pattern: "^[a-z][a-zA-Z0-9]*$"
        applies_to:
          - variable
          - function
        message: "Variables and functions must use camelCase"
        remediation_suggestion: "Rename to use camelCase format"

  # Formatting - applies to all projects
  - id: formatting
    name: "Code Formatting"
    description: "Enforce consistent code formatting"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - rust
      - python
    rules:
      - id: max-line-length
        type: line_length
        max_length: 100
        message: "Lines must not exceed 100 characters"
        remediation_suggestion: "Break long lines into multiple statements"

  # Documentation - applies to all projects
  - id: documentation
    name: "Documentation Requirements"
    description: "Require documentation for public APIs"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - rust
      - python
    rules:
      - id: public-api-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
          - public_class
        message: "Public APIs must have documentation"
        remediation_suggestion: "Add documentation comment above public API"
```

### Project-Specific Override

```yaml
# projects/my-api/.kiro/standards.yaml (Project level)
# This overrides workspace standards for this project only

enforcement:
  critical_violations: block
  warnings: block  # Stricter than workspace
  info_messages: report
  auto_fix_enabled: false

standards:
  # Override formatting standard with stricter line length
  - id: formatting
    name: "Code Formatting"
    description: "Enforce consistent code formatting"
    enabled: true
    severity: warning
    applies_to:
      - typescript
    rules:
      - id: max-line-length
        type: line_length
        max_length: 80  # Stricter than workspace (100)
        message: "Lines must not exceed 80 characters"
        remediation_suggestion: "Break long lines into multiple statements"

  # Add project-specific standard
  - id: api-standards
    name: "API Standards"
    description: "Enforce API-specific standards"
    enabled: true
    severity: critical
    applies_to:
      - typescript
    rules:
      - id: endpoint-naming
        pattern: "^/api/v[0-9]+/.*$"
        applies_to:
          - api_endpoint
        message: "API endpoints must follow versioning pattern"
        remediation_suggestion: "Use /api/v1/ prefix for endpoints"
```

---

## Configuration Validation

### Validate Configuration File

```bash
# Validate workspace standards configuration
wst standards validate .kiro/standards.yaml

# Validate project-specific configuration
wst standards validate projects/my-api/.kiro/standards.yaml

# Validate and show detailed report
wst standards validate --verbose .kiro/standards.yaml
```

### Configuration Errors

Common configuration errors and how to fix them:

**Error**: `Invalid pattern in rule`

```yaml
# ❌ Wrong - invalid regex
pattern: "[a-z"

# ✅ Correct - valid regex
pattern: "^[a-z][a-zA-Z0-9]*$"
```

**Error**: `Unknown applies_to value`

```yaml
# ❌ Wrong - invalid applies_to
applies_to:
  - invalid_type

# ✅ Correct - valid applies_to
applies_to:
  - variable
  - function
  - class
```

**Error**: `Circular standard dependencies`

```yaml
# ❌ Wrong - circular dependency
standards:
  - id: standard-a
    depends_on:
      - standard-b
  - id: standard-b
    depends_on:
      - standard-a

# ✅ Correct - no circular dependencies
standards:
  - id: standard-a
  - id: standard-b
```

---

## Best Practices

1. **Start Simple**: Begin with basic naming and formatting standards
2. **Gradually Expand**: Add more standards as team adopts them
3. **Language-Specific**: Create standards tailored to each language
4. **Clear Messages**: Write clear, actionable error messages
5. **Provide Suggestions**: Always include remediation suggestions
6. **Version Standards**: Track standard changes over time
7. **Test Standards**: Validate standards against existing code
8. **Document Standards**: Explain why each standard exists

---

## Summary

Standards configuration provides:

- **Flexible Rule Definition**: Pattern-based and type-based rules
- **Language Support**: Standards for TypeScript, Rust, Python, and more
- **Enforcement Policies**: Block, warn, or report violations
- **Clear Error Messages**: Actionable feedback for developers
- **Remediation Suggestions**: Help developers fix violations
- **Hot Reload**: Update standards without restarting
- **Audit Logging**: Track all enforcement actions

Use these examples as templates for your workspace standards configuration.
