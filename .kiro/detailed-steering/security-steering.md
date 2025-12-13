# Security Steering

**Command**: Implement security by design. Validate all inputs. Use secure defaults. Audit regularly.

## Core Principles

Security-first development with input validation at boundaries. Secure defaults, not opt-in security. Regular security audits and updates.

## Security Categories

| Category | Focus | Specialized Guidance |
|----------|-------|---------------------|
| **Input Validation** | Boundary validation and sanitization | [Input Security](./security-input-steering.md) |
| **Authentication** | Identity verification and access control | [Authentication Security](./security-authentication-steering.md) |
| **Data Protection** | Encryption and privacy | [Data Security](./security-data-steering.md) |
| **Compliance** | Standards and regulatory requirements | [Compliance Security](./security-compliance-steering.md) |
| **Audit & Monitoring** | Security monitoring and incident response | [Audit Security](./security-audit-steering.md) |

## Standards

**Input Validation**: At all boundaries, strict validation, sanitize inputs
**Secrets Management**: Environment variables, never in code, rotate regularly
**Dependency Scanning**: Regular vulnerability checks, update dependencies
**Access Control**: Least privilege, principle of least authority

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "security", "vulnerability", "auth", "encryption", "compliance"

**Security Enforcement**:
- Implement input validation at boundaries
- Use secure coding practices
- Regular security audits
- Compliance with standards

## Conditional Loading

**Always Load**: When implementing security features, handling sensitive data, designing authentication

**Load When Needed** (trigger keywords in parentheses):
- **Input Validation** (input, validation, sanitize): [security-input-steering.md](./security-input-steering.md)
- **Authentication** (auth, login, access control): [security-authentication-steering.md](./security-authentication-steering.md)
- **Data Protection** (encryption, privacy, data): [security-data-steering.md](./security-data-steering.md)
- **Compliance** (regulatory, standards, audit): [security-compliance-steering.md](./security-compliance-steering.md)
- **Monitoring** (audit, monitor, incident): [security-audit-steering.md](./security-audit-steering.md)

## Resources

**Security Best Practices**: ../../learning/best-practices/security/
**Compliance Standards**: ../../learning/checklists/security-review.md