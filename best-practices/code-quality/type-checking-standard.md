# Standard: Type Checking

## Description

Type Checking verifies that code uses types correctly. Static type checking catches errors at compile-time rather than runtime.

## Applicability

This standard applies to:

- Typed languages (TypeScript, Python, Rust, Go)
- Large codebases
- Team projects
- CI/CD pipelines
- Long-term maintenance

## Requirements

1. **Enable Static Type Checking**
   - Use strict mode
   - Enable all checks
   - Minimize any types
   - Support gradual typing

2. **Achieve Strict Mode**
   - No implicit any
   - Strict null checks
   - Strict function types
   - Strict property initialization

3. **Support Gradual Typing**
   - Migrate incrementally
   - Support mixed typed/untyped
   - Provide migration tools
   - Document migration path

4. **Integrate with CI/CD**
   - Run type checking in CI
   - Fail on type errors
   - Report violations
   - Support gradual enforcement

## Implementation

### Step 1: Enable Type Checking

Configure type checker.

### Step 2: Enable Strict Mode

Enable all type checks.

### Step 3: Fix Type Errors

Resolve type violations.

### Step 4: Integrate with CI/CD

Add type checking to pipeline.

## Examples

### TypeScript Configuration

```json
{
  "compilerOptions": {
    "strict": true,
    "noImplicitAny": true,
    "strictNullChecks": true,
    "strictFunctionTypes": true,
    "strictPropertyInitialization": true,
    "noImplicitThis": true,
    "alwaysStrict": true
  }
}
```

## Related Standards

- [Linting](./linting-standard.md)
- [Code Review](./code-review-standard.md)

## Sources

- **Pattern**: Type Checking
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for large projects
- **References**:
  - TypeScript Strict Mode
  - mypy Documentation

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
