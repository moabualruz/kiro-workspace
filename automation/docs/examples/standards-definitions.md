# M4: Standards System — Example Standards Definitions

## Overview

This document provides practical examples of standards definitions that can be used as templates for your own standards. These examples cover common use cases across different programming languages and project types.

## Table of Contents

1. [TypeScript/JavaScript Standards](#typescriptjavascript-standards)
2. [Rust Standards](#rust-standards)
3. [Python Standards](#python-standards)
4. [Multi-Language Standards](#multi-language-standards)
5. [Domain-Specific Standards](#domain-specific-standards)
6. [How to Use These Examples](#how-to-use-these-examples)

---

## TypeScript/JavaScript Standards

### Example 1: Basic TypeScript Standards

This example shows a minimal but effective standards configuration for a TypeScript project.

**File**: `.kiro/standards.yaml`

```yaml
enforcement:
  critical_violations: block
  warnings: warn
  info_messages: report
  auto_fix_enabled: false

standards:
  - id: ts-naming-conventions
    name: "TypeScript Naming Conventions"
    description: "Enforce consistent naming patterns for TypeScript code"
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
        message: "Variables and functions must use camelCase"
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

  - id: ts-formatting
    name: "TypeScript Formatting"
    description: "Enforce consistent code formatting"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - javascript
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

  - id: ts-documentation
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
```

**Usage**:
```bash
# Place this file in your project root as .kiro/standards.yaml
# Then validate your code:
wst validate

# Or validate a specific file:
wst validate src/services/user.service.ts
```

### Example 2: Strict TypeScript Standards for Enterprise

This example shows stricter standards suitable for enterprise projects with high quality requirements.

```yaml
enforcement:
  critical_violations: block
  warnings: block
  info_messages: report
  auto_fix_enabled: false

standards:
  - id: ts-strict-naming
    name: "Strict TypeScript Naming"
    description: "Enforce strict naming conventions"
    enabled: true
    severity: critical
    applies_to:
      - typescript
    rules:
      - id: no-single-letter-vars
        pattern: "^[a-z][a-zA-Z0-9]{2,}$"
        applies_to:
          - variable
        message: "Variables must be at least 3 characters long"
        remediation_suggestion: "Use descriptive variable names (e.g., 'count' instead of 'c')"

      - id: private-prefix
        pattern: "^_[a-z][a-zA-Z0-9]*$"
        applies_to:
          - private_property
          - private_method
        message: "Private members must start with underscore"
        remediation_suggestion: "Add underscore prefix to private members"

  - id: ts-strict-formatting
    name: "Strict TypeScript Formatting"
    description: "Enforce strict formatting rules"
    enabled: true
    severity: critical
    applies_to:
      - typescript
    rules:
      - id: max-line-length-strict
        type: line_length
        max_length: 80
        message: "Lines must not exceed 80 characters"
        remediation_suggestion: "Break long lines into multiple statements"

      - id: no-trailing-whitespace
        type: whitespace
        message: "Lines must not have trailing whitespace"
        remediation_suggestion: "Remove trailing whitespace"

  - id: ts-strict-documentation
    name: "Strict TypeScript Documentation"
    description: "Require comprehensive documentation"
    enabled: true
    severity: critical
    applies_to:
      - typescript
    rules:
      - id: all-public-api-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
          - public_class
          - public_property
        message: "All public APIs must have documentation"
        remediation_suggestion: "Add JSDoc comment with description, parameters, and return type"

      - id: complex-function-doc
        type: documentation
        requires_doc: true
        min_complexity: 3
        applies_to:
          - function
        message: "Complex functions must have detailed documentation"
        remediation_suggestion: "Add comprehensive JSDoc with examples"
```

---

## Rust Standards

### Example 1: Basic Rust Standards

This example shows a minimal but effective standards configuration for a Rust project.

```yaml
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
        remediation_suggestion: |
          Add doc comment above function:
          /// Brief description of what the function does.
          ///
          /// # Arguments
          /// * `param_name` - Description of parameter
          ///
          /// # Returns
          /// Description of return value
```

### Example 2: Strict Rust Standards for Libraries

This example shows stricter standards suitable for Rust libraries with high quality requirements.

```yaml
enforcement:
  critical_violations: block
  warnings: block
  info_messages: report
  auto_fix_enabled: false

standards:
  - id: rust-strict-naming
    name: "Strict Rust Naming"
    description: "Enforce strict naming conventions"
    enabled: true
    severity: critical
    applies_to:
      - rust
    rules:
      - id: no-single-letter-vars
        pattern: "^[a-z][a-z0-9_]{2,}$"
        applies_to:
          - variable
        message: "Variables must be at least 3 characters long"
        remediation_suggestion: "Use descriptive variable names"

  - id: rust-strict-documentation
    name: "Strict Rust Documentation"
    description: "Require comprehensive documentation"
    enabled: true
    severity: critical
    applies_to:
      - rust
    rules:
      - id: all-public-api-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
          - public_struct
          - public_trait
        message: "All public APIs must have doc comments"
        remediation_suggestion: "Add doc comment with description and examples"

      - id: example-in-doc
        type: documentation
        requires_examples: true
        applies_to:
          - public_function
          - public_trait
        message: "Public APIs should include usage examples"
        remediation_suggestion: "Add # Examples section with code examples"
```

---

## Python Standards

### Example 1: Basic Python Standards

This example shows a minimal but effective standards configuration for a Python project.

```yaml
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
        remediation_suggestion: |
          Add docstring to function:
          def my_function(param_name):
              """Brief description of what the function does.
              
              Args:
                  param_name: Description of parameter
                  
              Returns:
                  Description of return value
              """
```

---

## Multi-Language Standards

### Example: Workspace-Wide Standards

This example shows standards that apply across multiple languages in a workspace.

```yaml
enforcement:
  critical_violations: block
  warnings: warn
  info_messages: report
  auto_fix_enabled: false

standards:
  # Naming conventions - applies to all languages
  - id: naming-conventions
    name: "Naming Conventions"
    description: "Enforce consistent naming patterns across all languages"
    enabled: true
    severity: critical
    applies_to:
      - typescript
      - rust
      - python
      - java
    rules:
      - id: no-single-letter-names
        pattern: "^[a-zA-Z_][a-zA-Z0-9_]{2,}$"
        applies_to:
          - variable
          - function
          - method
        message: "Names must be at least 3 characters long"
        remediation_suggestion: "Use descriptive names instead of single letters"

  # Documentation - applies to all languages
  - id: documentation
    name: "Documentation Requirements"
    description: "Require documentation for public APIs"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - rust
      - python
      - java
    rules:
      - id: public-api-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
          - public_class
        message: "Public APIs must have documentation"
        remediation_suggestion: "Add documentation comment above public API"

  # Formatting - applies to all languages
  - id: formatting
    name: "Code Formatting"
    description: "Enforce consistent code formatting"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - rust
      - python
      - java
    rules:
      - id: max-line-length
        type: line_length
        max_length: 100
        message: "Lines must not exceed 100 characters"
        remediation_suggestion: "Break long lines into multiple statements"

      - id: no-trailing-whitespace
        type: whitespace
        message: "Lines must not have trailing whitespace"
        remediation_suggestion: "Remove trailing whitespace"
```

---

## Domain-Specific Standards

### Example 1: API Standards

This example shows standards specific to API development.

```yaml
standards:
  - id: api-standards
    name: "API Standards"
    description: "Enforce API-specific standards"
    enabled: true
    severity: critical
    applies_to:
      - typescript
      - rust
      - python
    rules:
      - id: endpoint-versioning
        pattern: "^/api/v[0-9]+/.*$"
        applies_to:
          - api_endpoint
        message: "API endpoints must follow versioning pattern"
        remediation_suggestion: "Use /api/v1/ prefix for endpoints"

      - id: endpoint-naming
        pattern: "^/api/v[0-9]+/[a-z][a-z0-9-]*(/[a-z][a-z0-9-]*)*$"
        applies_to:
          - api_endpoint
        message: "API endpoints must use kebab-case"
        remediation_suggestion: "Use kebab-case for endpoint paths (e.g., /api/v1/user-profiles)"

      - id: http-method-naming
        pattern: "^(GET|POST|PUT|DELETE|PATCH|HEAD|OPTIONS)$"
        applies_to:
          - http_method
        message: "Use standard HTTP methods"
        remediation_suggestion: "Use standard HTTP methods (GET, POST, PUT, DELETE, PATCH)"

  - id: api-documentation
    name: "API Documentation"
    description: "Require comprehensive API documentation"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - rust
      - python
    rules:
      - id: endpoint-doc
        type: documentation
        requires_doc: true
        applies_to:
          - api_endpoint
        message: "API endpoints must have documentation"
        remediation_suggestion: "Add OpenAPI/Swagger documentation for endpoint"

      - id: request-response-doc
        type: documentation
        requires_doc: true
        applies_to:
          - request_model
          - response_model
        message: "Request and response models must be documented"
        remediation_suggestion: "Add documentation for request/response schemas"
```

### Example 2: Security Standards

This example shows standards focused on security.

```yaml
standards:
  - id: security-standards
    name: "Security Standards"
    description: "Enforce security best practices"
    enabled: true
    severity: critical
    applies_to:
      - typescript
      - rust
      - python
      - java
    rules:
      - id: no-hardcoded-secrets
        pattern: "^(password|secret|api_key|token)\\s*=\\s*['\"].*['\"]"
        applies_to:
          - code
        message: "Hardcoded secrets are not allowed"
        remediation_suggestion: "Use environment variables or secrets management system"

      - id: input-validation
        type: security
        applies_to:
          - function
          - method
        message: "Functions accepting user input must validate it"
        remediation_suggestion: "Add input validation before processing user data"

      - id: error-handling
        type: security
        applies_to:
          - function
          - method
        message: "Functions must handle errors appropriately"
        remediation_suggestion: "Add try-catch blocks and proper error handling"
```

---

## How to Use These Examples

### Step 1: Choose an Example

Select an example that matches your project type and requirements:

- **TypeScript/JavaScript projects**: Use "Basic TypeScript Standards" or "Strict TypeScript Standards"
- **Rust projects**: Use "Basic Rust Standards" or "Strict Rust Standards"
- **Python projects**: Use "Basic Python Standards"
- **Multi-language workspaces**: Use "Workspace-Wide Standards"
- **API projects**: Add "API Standards" to your configuration
- **Security-focused projects**: Add "Security Standards" to your configuration

### Step 2: Copy the Configuration

Copy the YAML configuration from the example to your `.kiro/standards.yaml` file:

```bash
# Create the standards configuration file
cat > .kiro/standards.yaml << 'EOF'
# Paste the example configuration here
EOF
```

### Step 3: Customize for Your Project

Modify the configuration to match your project's needs:

- Adjust severity levels (critical, warning, info)
- Modify line length limits
- Add or remove rules
- Adjust patterns to match your naming conventions

### Step 4: Validate Your Configuration

Validate that your configuration is correct:

```bash
wst standards validate .kiro/standards.yaml
```

### Step 5: Test Against Existing Code

Test your standards against existing code to see how many violations you have:

```bash
wst validate
```

### Step 6: Adjust as Needed

If you have too many violations, consider:

- Lowering severity levels (from critical to warning)
- Adjusting patterns to be less strict
- Creating exceptions for existing code
- Gradually enforcing standards over time

---

## Best Practices

1. **Start Simple**: Begin with basic naming and formatting standards
2. **Gradually Expand**: Add more standards as your team adopts them
3. **Language-Specific**: Create standards tailored to each language
4. **Clear Messages**: Write clear, actionable error messages
5. **Provide Suggestions**: Always include remediation suggestions
6. **Test Standards**: Validate standards against existing code before enforcing
7. **Document Standards**: Explain why each standard exists
8. **Review Regularly**: Review and update standards as your project evolves

---

## Related Documentation

- [Configuration Examples](./m4-standards-configuration-examples.md) — More detailed configuration examples
- [Best Practices](./m4-standards-validation-best-practices.md) — Best practices for standards
- [API Reference](./m4-standards-system-api-reference.md) — Complete API documentation
- [CLI Commands](./m4-standards-validation-cli-commands.md) — CLI command reference

---

**Last Updated**: November 20, 2025

