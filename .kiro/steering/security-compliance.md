---
inclusion: always
---

# Security and Compliance Steering

**Purpose**: High-level guidance for security practices and compliance requirements. Ensures all code implements defense-in-depth controls, validates input, protects secrets, and respects least-privilege principles. For comprehensive details, see [Security and Compliance Guide](../../best-practices/security/).

---

## Core Principles

1. **Defense in Depth**: Implement multiple layers of security controls. Never rely on a single security mechanism. Each layer should be independent and fail-safe.
2. **Least Privilege**: Grant minimum necessary permissions for each role. Default to deny; explicitly allow only what's needed.
3. **Explicit Security**: Make security decisions explicit and documented. No implicit trust or magic behavior. Security assumptions must be visible in code and comments.
4. **Never Log Secrets**: Passwords, API keys, tokens, and PII must never appear in logs, error messages, or debug output. Sanitize all output before logging.
5. **Compliance First**: Build compliance into architecture from the start. Compliance requirements drive design decisions.

---

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Input Validation** | Allowlists, sanitization, type checking at all system boundaries | CLI args, file paths, API data, user input, environment variables |
| **Secrets Management** | Environment variables, secrets tools, 90-day rotation, never in code | API keys, passwords, tokens, database credentials, private keys |
| **Authentication** | MFA, OAuth 2.0, JWT tokens with short expiration | User login, API access, service-to-service communication |
| **Data Protection** | Encryption at rest (AES-256) and in transit (TLS 1.2+) | Sensitive data storage, network communication, backups |

---

## Decision Criteria

### When to Validate Input

✅ **Always validate**:
- CLI arguments and flags
- File paths and names
- API request data
- User input from any source
- Environment variables
- Configuration values

❌ **Don't validate**:
- Internal function parameters (use types instead)
- Data from trusted internal sources
- Compiler-verified data

### When to Encrypt Data

✅ **Always encrypt**:
- Sensitive data at rest (passwords, API keys, PII)
- Data in transit over networks
- Backups and archives
- Data in logs or error messages

❌ **Don't encrypt**:
- Public data
- Metadata needed for routing/indexing
- Data already protected by other means

---

## See Also

- **Security and Compliance Guide**: [best-practices/security/](../../best-practices/security/) - Comprehensive patterns and examples
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture patterns
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Quality enforcement
- **Code Review Standards**: [.kiro/steering/code-review-standards.md](./code-review-standards.md) - Security review criteria

---

**For detailed guidance, examples, implementation details, and best practices, see the [Security and Compliance Guide](../../best-practices/security/).**
