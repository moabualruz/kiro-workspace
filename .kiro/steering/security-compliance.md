---
inclusion: always
---

# Security and Compliance Steering

**Purpose**: High-level guidance for security practices and compliance requirements. For comprehensive details, see [Security and Compliance Guide](../../best-practices/security/).

---

## Core Principles

1. **Defense in Depth**: Implement multiple layers of security controls. Never rely on a single security mechanism.
2. **Least Privilege**: Grant minimum necessary permissions for each role. Default to deny; explicitly allow only what's needed.
3. **Explicit Security**: Make security decisions explicit and documented. No implicit trust or magic behavior.
4. **Compliance First**: Build compliance into architecture from the start. Don't add it as an afterthought.
5. **Continuous Monitoring**: Implement logging, monitoring, and alerting for security events. Audit trails are non-negotiable.
6. **Never Log Secrets**: Passwords, API keys, tokens, and PII must never appear in logs, error messages, or debug output.
7. **Fail Securely**: When security checks fail, deny access by default. Never fail open.

---

## Quick Reference

| Aspect | Standard | Implementation | Link |
|--------|----------|-----------------|------|
| **Authentication** | MFA, OAuth 2.0, JWT tokens | Require MFA for all user accounts; use JWT with short expiration (15-60 min) | [Authentication Guide](../../best-practices/security/authentication-authorization.md) |
| **Data Protection** | Encryption at rest and in transit | TLS 1.2+ for all network traffic; AES-256 for data at rest | [Data Protection Guide](../../best-practices/security/data-protection.md) |
| **HIPAA Compliance** | PHI protection, access controls, audit logging | Encrypt PHI; log all access; implement role-based access control | [HIPAA Checklist](../../checklists/hipaa-compliance.md) |
| **API Security** | Rate limiting, input validation, output encoding | Validate all inputs (allowlist); rate limit by IP/user; encode output | [API Design Guide](../../best-practices/api-design/README.md) |
| **Input Validation** | Allowlists, sanitization, type checking | Never trust user input; validate type, length, format; use language type system | [Validation Templates](../../templates/application/validation/) |
| **Secrets Management** | Environment variables, secrets tools, rotation | Never commit secrets; use secrets manager; rotate regularly (90 days) | [Secrets Management](../../best-practices/security/secrets-management.md) |
| **Error Handling** | No sensitive data in errors | Never expose stack traces, file paths, or internal details to users | [Error Handling](../../best-practices/security/error-handling.md) |
| **CORS & CSRF** | Strict origin validation, CSRF tokens | Whitelist allowed origins; require CSRF tokens for state-changing operations | [API Security](../../best-practices/api-design/README.md) |

---

## Language-Specific Security Patterns

| Language | Authentication | Input Validation | Secrets | Error Handling |
|----------|---|---|---|---|
| **Rust** | `jsonwebtoken` crate; use `Result<T, E>` for auth failures | `regex` with strict patterns; leverage type system | `dotenv` or `config` crate; never hardcode | Return `Err` with generic message; log details separately |
| **TypeScript** | `jsonwebtoken`, `passport.js`, or `next-auth` | `zod` or `joi` for schema validation | `dotenv` package; environment variables only | Catch errors; return generic 500 to client; log details server-side |
| **Python** | `PyJWT`, `python-jose`, or `authlib` | `pydantic` for validation; `re` for patterns | `python-dotenv`; environment variables | Catch exceptions; return generic error; log with context |
| **Go** | `golang-jwt/jwt` or `ory/hydra` | Manual validation or `go-playground/validator` | Environment variables; `viper` for config | Return error; log with context; never expose internals |
| **Java/Kotlin** | Spring Security; `io.jsonwebtoken:jjwt` | Spring Validation; `javax.validation` annotations | Spring Cloud Config; environment variables | Exception handlers; return generic error; log details |
| **PHP** | `firebase/php-jwt` or Laravel Passport | `respect/validation` or Laravel validation | Environment variables; `.env` files | Exception handlers; return generic error; log details |

---

## Decision Guide for AI Assistants

### When to Implement Authentication

**Always implement** when:

- API accepts user requests
- Data is user-specific or sensitive
- System has multiple users or roles
- Compliance requirements exist (HIPAA, SOC 2, etc.)

**Never skip** authentication for:

- Production systems
- Systems handling PII or sensitive data
- Multi-tenant systems
- Systems with audit requirements

### When to Validate Input

**Always validate**:

- All user-provided data (query params, request body, headers)
- File uploads (type, size, content)
- Configuration values
- External API responses

**Validation approach**:

1. **Type check**: Verify data type matches expected (use language type system)
2. **Format check**: Verify format matches pattern (regex, schema validation)
3. **Length check**: Verify length is within acceptable range
4. **Allowlist check**: Only allow known-good values (never blacklist)
5. **Sanitize**: Remove or escape dangerous characters

**Never**:

- ❌ Trust user input without validation
- ❌ Use blacklists (always use allowlists)
- ❌ Validate only on client side (always validate server-side)
- ❌ Skip validation for "internal" APIs

### When to Encrypt Data

**Always encrypt**:

- Data in transit (TLS 1.2+)
- Passwords (use bcrypt, scrypt, or Argon2; never plain text)
- API keys and tokens
- PII (names, emails, phone numbers, SSNs)
- Payment card data
- Health information (HIPAA)

**Consider encrypting**:

- Sensitive business data
- User preferences
- Audit logs

**Don't encrypt**:

- Public data (doesn't need encryption)
- Frequently-accessed non-sensitive data (performance trade-off)

### When to Log Security Events

**Always log**:

- Authentication attempts (success and failure)
- Authorization failures (access denied)
- Data access (especially PII or sensitive data)
- Configuration changes
- Security policy violations
- Errors and exceptions (without sensitive data)

**Never log**:

- Passwords or password hashes
- API keys or tokens
- Credit card numbers
- Social security numbers
- Personal health information
- Session IDs or cookies

**Log format**:

```json
{
  "timestamp": "2025-01-15T10:30:45Z",
  "event": "authentication_failure",
  "user_id": "[redacted]",
  "ip_address": "192.168.1.1",
  "reason": "invalid_credentials",
  "trace_id": "abc123def456"
}
```

### When to Use Secrets Manager

**Use secrets manager** for:

- Database passwords
- API keys
- OAuth tokens
- Encryption keys
- SSL certificates
- Any credential that shouldn't be in code

**Never**:

- ❌ Commit secrets to version control
- ❌ Hardcode secrets in code
- ❌ Pass secrets as command-line arguments
- ❌ Store secrets in plain text files

**Implementation**:

- Development: Use `.env` files (never commit)
- Staging/Production: Use secrets manager (AWS Secrets Manager, HashiCorp Vault, etc.)

### When to Implement Rate Limiting

**Always implement** for:

- Public APIs
- Authentication endpoints
- File upload endpoints
- Search/query endpoints
- Any endpoint that could be abused

**Rate limiting strategy**:

- By IP address: 100 requests/minute (default)
- By user: 1000 requests/minute (authenticated)
- By API key: 10000 requests/minute (service-to-service)
- Adjust based on actual usage patterns

**Response**:

```
HTTP 429 Too Many Requests
Retry-After: 60
```

### When to Implement CORS

**Configure CORS** when:

- Frontend and backend are on different domains
- API is accessed from browsers
- Multiple frontend applications exist

**CORS configuration**:

```
Allowed Origins: Whitelist specific domains (never use *)
Allowed Methods: GET, POST, PUT, DELETE (only what's needed)
Allowed Headers: Content-Type, Authorization (only what's needed)
Credentials: true (only if needed)
Max Age: 3600 (1 hour)
```

**Never**:

- ❌ Use `Access-Control-Allow-Origin: *` with credentials
- ❌ Allow all methods or headers
- ❌ Trust Origin header without validation

### When to Implement CSRF Protection

**Always implement** for:

- State-changing operations (POST, PUT, DELETE)
- Forms that modify data
- APIs accessed from browsers

**CSRF protection**:

1. Generate unique token per session
2. Include token in form or request header
3. Validate token on server before processing
4. Use SameSite cookie attribute (Strict or Lax)

**Never**:

- ❌ Skip CSRF protection for "internal" APIs
- ❌ Use GET requests for state-changing operations
- ❌ Trust Origin header alone

---

## Common Security Pitfalls to Avoid

| Pitfall | Problem | Solution |
|---------|---------|----------|
| Logging secrets | Secrets exposed in logs | Never log passwords, tokens, keys; use redaction filters |
| Trusting user input | SQL injection, XSS, command injection | Always validate and sanitize input; use parameterized queries |
| Hardcoded secrets | Secrets in version control | Use environment variables or secrets manager |
| Weak passwords | Brute force attacks | Enforce strong password policy; use bcrypt/scrypt/Argon2 |
| No rate limiting | Brute force, DoS attacks | Implement rate limiting by IP/user/API key |
| Overly permissive CORS | Cross-origin attacks | Whitelist specific origins; never use `*` with credentials |
| Storing plain text passwords | Password compromise | Always hash with bcrypt/scrypt/Argon2; never store plain text |
| No HTTPS | Man-in-the-middle attacks | Always use TLS 1.2+; never use HTTP for sensitive data |
| Exposing stack traces | Information disclosure | Return generic error to user; log details server-side |
| No audit logging | Compliance violations | Log all security-relevant events with timestamps and context |

---

## Compliance Checklist

### Before Deploying to Production

- [ ] All secrets are in environment variables or secrets manager (not in code)
- [ ] All user input is validated (type, format, length)
- [ ] All sensitive data is encrypted in transit (TLS 1.2+)
- [ ] Authentication is implemented and tested
- [ ] Authorization is implemented (least privilege)
- [ ] Rate limiting is implemented
- [ ] CORS is configured (whitelist origins)
- [ ] CSRF protection is implemented (if applicable)
- [ ] Error messages don't expose sensitive data
- [ ] Security events are logged (authentication, authorization, data access)
- [ ] Secrets are rotated regularly (90 days)
- [ ] Dependencies are up-to-date (no known vulnerabilities)
- [ ] Security headers are configured (CSP, X-Frame-Options, etc.)
- [ ] HIPAA compliance is verified (if handling PHI)

### For HIPAA-Regulated Systems

- [ ] All PHI is encrypted at rest (AES-256)
- [ ] All PHI is encrypted in transit (TLS 1.2+)
- [ ] Access to PHI is logged and auditable
- [ ] Role-based access control is implemented
- [ ] Audit logs are retained for 6+ years
- [ ] Breach notification procedures are documented
- [ ] Business associate agreements are in place
- [ ] Data retention and deletion policies are documented

---

## See Also

- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Observability**: [.kiro/steering/observability.md](./observability.md)
- **White-Labeling Standards**: [.kiro/steering/white-labeling-standards.md](./white-labeling-standards.md)
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the [Security and Compliance Guide](../../best-practices/security/).**
