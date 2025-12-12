# Standard: Formatting

## Description

Code Formatting ensures consistent code style across projects. Automated formatting tools eliminate style debates and improve readability.

## Applicability

This standard applies to:

- All projects
- Code style consistency
- Team collaboration
- CI/CD pipelines
- Editor integration

## Requirements

1. **Enforce Consistent Formatting**
   - Define formatting rules
   - Support auto-formatting
   - Integrate with editors
   - Support multiple languages

2. **Support Auto-Formatting**
   - Format on save
   - Format on commit
   - Format in CI/CD
   - Support partial formatting

3. **Integrate with Editors**
   - VS Code integration
   - IDE integration
   - Git hooks
   - Pre-commit hooks

4. **Support Multiple Languages**
   - JavaScript/TypeScript
   - Python
   - Rust
   - Go

## Implementation

### Step 1: Choose Formatting Tool

- Prettier (JavaScript/TypeScript)
- Black (Python)
- rustfmt (Rust)
- gofmt (Go)

### Step 2: Configure Rules

Define formatting rules.

### Step 3: Set Up Editor Integration

Configure editor formatting.

### Step 4: Set Up Git Hooks

Add pre-commit hooks.

## Examples

### Prettier Configuration

```json
{
  "semi": true,
  "trailingComma": "es5",
  "singleQuote": true,
  "printWidth": 80,
  "tabWidth": 2
}
```

## Related Standards

- [Linting](./linting-standard.md)
- [Code Review](./code-review-standard.md)

## Sources

- **Pattern**: Formatting
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for consistency
- **References**:
  - Prettier Documentation
  - Black Documentation

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
