# Standard: CSRF Protection

## Description

Cross-Site Request Forgery (CSRF) Protection prevents attackers from making unauthorized requests on behalf of authenticated users. It uses tokens and origin validation to verify request legitimacy.

## Applicability

This standard applies to:

- Web applications
- State-changing operations
- Form submissions
- API endpoints
- Cross-origin requests

## Requirements

1. **Prevent Cross-Site Requests**
   - Validate request origin
   - Use CSRF tokens
   - Support SameSite cookies
   - Verify referer header

2. **Use CSRF Tokens**
   - Generate unique tokens
   - Store tokens securely
   - Validate tokens on submission
   - Regenerate tokens after use

3. **Validate Origins**
   - Check origin header
   - Check referer header
   - Support trusted origins
   - Reject suspicious requests

4. **Support SameSite Cookies**
   - Set SameSite=Strict for sensitive operations
   - Set SameSite=Lax for general use
   - Support browser compatibility
   - Document cookie policies

## Implementation

### Step 1: Generate CSRF Tokens

Create unique tokens for each session.

### Step 2: Validate Tokens

Check tokens on state-changing requests.

### Step 3: Set SameSite Cookies

Configure cookies with SameSite attribute.

### Step 4: Validate Origins

Check origin and referer headers.

## Examples

### CSRF Protection

```typescript
import csrf from 'csurf';
import cookieParser from 'cookie-parser';

app.use(cookieParser());
app.use(csrf({ cookie: true }));

// Generate token for form
app.get('/form', (req, res) => {
  res.send(`
    <form action="/submit" method="POST">
      <input type="hidden" name="_csrf" value="${req.csrfToken()}">
      <input type="text" name="data">
      <button type="submit">Submit</button>
    </form>
  `);
});

// Validate token on submission
app.post('/submit', (req, res) => {
  // Token is automatically validated by middleware
  res.send('Form submitted successfully');
});

// Set SameSite cookie
app.use((req, res, next) => {
  res.cookie('sessionId', req.sessionID, {
    httpOnly: true,
    secure: true,
    sameSite: 'strict',
  });
  next();
});
```

## Related Standards

- [Input Validation](./input-validation-standard.md)
- [Security Testing](../testing/security-testing-standard.md)

## Sources

- **Pattern**: CSRF Protection
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for web applications
- **References**:
  - OWASP CSRF Prevention Cheat Sheet
  - OWASP Top 10 - CSRF

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
