# Standard: Input Validation

## Description

Input Validation ensures that all user input is checked and sanitized before processing. It's a critical defense against injection attacks and other security vulnerabilities.

## Applicability

This standard applies to:

- All projects with user input
- Web forms
- API endpoints
- File uploads
- Command-line arguments

## Requirements

1. **Validate All Input**
   - Check all user input
   - Validate data types
   - Check length constraints
   - Verify format

2. **Use Allowlists**
   - Define allowed values
   - Reject anything not on allowlist
   - Support regex patterns
   - Document allowed formats

3. **Sanitize Output**
   - Encode output appropriately
   - Escape special characters
   - Remove dangerous content
   - Support multiple encodings

4. **Handle Edge Cases**
   - Test with empty input
   - Test with null values
   - Test with special characters
   - Test with very large input

## Implementation

### Step 1: Define Validation Rules

Create validation schemas for all inputs.

### Step 2: Implement Validation

Validate input before processing.

### Step 3: Sanitize Output

Encode output appropriately.

### Step 4: Test Edge Cases

Test with various edge cases.

## Examples

### Input Validation

```typescript
import { z } from 'zod';

const userSchema = z.object({
  email: z.string().email(),
  name: z.string().min(1).max(100),
  age: z.number().int().min(0).max(150),
});

@Post('users')
async createUser(@Body() body: unknown) {
  const validated = userSchema.parse(body);
  return this.userService.create(validated);
}
```

## Related Standards

- [Output Encoding](./output-encoding-standard.md)
- [Security Testing](../testing/security-testing-standard.md)

## Sources

- **Pattern**: Input Validation
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for security
- **References**:
  - OWASP Input Validation Cheat Sheet
  - OWASP Top 10 - Injection

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
