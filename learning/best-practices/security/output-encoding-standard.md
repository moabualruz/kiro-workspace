# Standard: Output Encoding

## Description

Output Encoding converts data into a safe format for the target context. It prevents injection attacks by ensuring special characters are properly escaped.

## Applicability

This standard applies to:

- All output rendering
- HTML output
- JavaScript output
- URL output
- CSS output
- XML output

## Requirements

1. **Encode Output Appropriately**
   - Use context-specific encoding
   - HTML encode for HTML context
   - JavaScript encode for JavaScript context
   - URL encode for URL context

2. **Prevent Injection Attacks**
   - Escape special characters
   - Remove dangerous content
   - Support multiple encodings
   - Validate encoded output

3. **Support Multiple Encodings**
   - HTML entity encoding
   - JavaScript string encoding
   - URL encoding
   - CSS encoding

4. **Handle Special Characters**
   - Encode quotes
   - Encode angle brackets
   - Encode ampersands
   - Encode slashes

## Implementation

### Step 1: Choose Encoding Library

- DOMPurify for HTML
- js-string-escape for JavaScript
- URLSearchParams for URLs
- CSS.escape for CSS

### Step 2: Encode Output

Encode all user-controlled output.

### Step 3: Validate Encoded Output

Verify encoding is correct.

### Step 4: Test Edge Cases

Test with various special characters.

## Examples

### Output Encoding

```typescript
import DOMPurify from 'dompurify';

// HTML encoding
function encodeHTML(text: string): string {
  const div = document.createElement('div');
  div.textContent = text;
  return div.innerHTML;
}

// JavaScript encoding
function encodeJavaScript(text: string): string {
  return text
    .replace(/\\/g, '\\\\')
    .replace(/"/g, '\\"')
    .replace(/'/g, "\\'")
    .replace(/\n/g, '\\n')
    .replace(/\r/g, '\\r');
}

// URL encoding
function encodeURL(text: string): string {
  return encodeURIComponent(text);
}

// Sanitize HTML
function sanitizeHTML(html: string): string {
  return DOMPurify.sanitize(html);
}

// Usage
@Get('user/:id')
async getUser(@Param('id') id: string) {
  const user = await this.userService.findById(id);
  return {
    name: encodeHTML(user.name),
    email: encodeHTML(user.email),
  };
}
```

## Related Standards

- [Input Validation](./input-validation-standard.md)
- [Security Testing](../testing/security-testing-standard.md)

## Sources

- **Pattern**: Output Encoding
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for XSS prevention
- **References**:
  - OWASP Output Encoding Cheat Sheet
  - OWASP Top 10 - XSS

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
