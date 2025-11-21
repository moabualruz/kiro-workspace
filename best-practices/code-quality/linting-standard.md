# Standard: Linting

## Description

Linting automatically checks code for style violations, potential bugs, and best practice violations. It helps maintain consistent code quality across projects.

## Applicability

This standard applies to:

- All projects
- Code style enforcement
- Bug detection
- Best practice enforcement
- CI/CD pipelines

## Requirements

1. **Enforce Code Style**
   - Define style rules
   - Support auto-fix
   - Integrate with editors
   - Support multiple languages

2. **Catch Common Errors**
   - Detect unused variables
   - Detect unreachable code
   - Detect type errors
   - Detect security issues

3. **Support Auto-Fix**
   - Automatically fix violations
   - Support partial fixes
   - Preserve code semantics
   - Support manual review

4. **Integrate with CI/CD**
   - Run in CI pipeline
   - Fail on violations
   - Report violations
   - Support gradual enforcement

## Implementation

### Step 1: Choose Linting Tool

- ESLint (JavaScript/TypeScript)
- Pylint (Python)
- Clippy (Rust)
- golangci-lint (Go)

### Step 2: Configure Rules

Define linting rules.

### Step 3: Set Up Auto-Fix

Enable automatic fixing.

### Step 4: Integrate with CI/CD

Add linting to pipeline.

## Examples

### ESLint Configuration

```json
{
  "extends": ["eslint:recommended"],
  "rules": {
    "no-unused-vars": "error",
    "no-console": "warn",
    "semi": ["error", "always"],
    "quotes": ["error", "single"]
  }
}
```

## Related Standards

- [Formatting](./formatting-standard.md)
- [Type Checking](./type-checking-standard.md)

## Sources

- **Pattern**: Linting
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for code quality
- **References**:
  - ESLint Documentation
  - Pylint Documentation

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
