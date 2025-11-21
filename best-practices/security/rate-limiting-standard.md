# Standard: Rate Limiting

## Description

Rate Limiting controls the frequency of requests to prevent abuse and ensure fair resource usage. It protects APIs from brute force attacks and denial of service attacks.

## Applicability

This standard applies to:

- All API projects
- Public endpoints
- Authentication endpoints
- Resource-intensive operations
- Third-party integrations

## Requirements

1. **Limit Request Frequency**
   - Set request limits per user
   - Set request limits per IP
   - Support burst traffic
   - Return appropriate errors

2. **Support Per-User Limits**
   - Track requests per user
   - Reset limits periodically
   - Support different limits per tier
   - Handle anonymous users

3. **Handle Burst Traffic**
   - Allow temporary spikes
   - Use token bucket algorithm
   - Support sliding window
   - Provide grace period

4. **Return Appropriate Errors**
   - Return 429 Too Many Requests
   - Include retry-after header
   - Provide clear error messages
   - Document rate limits

## Implementation

### Step 1: Choose Rate Limiting Strategy

- Token bucket algorithm
- Sliding window
- Fixed window
- Leaky bucket

### Step 2: Implement Rate Limiting

Add rate limiting middleware.

### Step 3: Configure Limits

Set appropriate limits for different endpoints.

### Step 4: Monitor Rate Limiting

Track rate limit violations.

## Examples

### Rate Limiting Middleware

```typescript
import rateLimit from 'express-rate-limit';

const limiter = rateLimit({
  windowMs: 15 * 60 * 1000, // 15 minutes
  max: 100, // limit each IP to 100 requests per windowMs
  message: 'Too many requests from this IP, please try again later.',
  standardHeaders: true, // Return rate limit info in the `RateLimit-*` headers
  legacyHeaders: false, // Disable the `X-RateLimit-*` headers
});

app.use('/api/', limiter);

// More strict limit for login
const loginLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 5,
  skipSuccessfulRequests: true,
});

app.post('/login', loginLimiter, (req, res) => {
  // Login logic
});
```

## Related Standards

- [Security Testing](../testing/security-testing-standard.md)
- [API Design](../api-design/README.md)

## Sources

- **Pattern**: Rate Limiting
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for API security
- **References**:
  - OWASP Rate Limiting
  - API Security Best Practices

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
