# Security & Compliance

**Command**: Defense in depth. Least privilege. Validate all inputs. Never log secrets. Compliance drives design.

## Standards

| Aspect | Requirement | Application |
|--------|-------------|-------------|
| **Input Validation** | Allowlists, sanitization, type checking | All system boundaries: CLI, API, files, env vars |
| **Secrets** | Env vars, rotation (90d), never in code | API keys, passwords, tokens, credentials |
| **Auth** | MFA, OAuth 2.0, short-lived JWT | User login, API access, service communication |
| **Encryption** | AES-256 at rest, TLS 1.2+ in transit | Sensitive data, network, backups |

## Validation Rules

**Always Validate**: CLI args, file paths, API data, user input, env vars, config values
**Don't Validate**: Internal function params (use types), trusted internal sources, compiler-verified data

## Encryption Rules

**Always Encrypt**: Sensitive data at rest, data in transit, backups, logged data
**Don't Encrypt**: Public data, routing metadata, already-protected data

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "security", "auth", "authentication", "authorization", "vulnerability", "encryption", "secrets", "compliance", "validation", "permissions"

**Security Enforcement**:

- Validate all input at system boundaries
- Never log or store secrets in code
- Recommend appropriate encryption methods
- Enforce least privilege principles

## Conditional Loading

**Always Load**: When implementing security, handling sensitive data, compliance work

**Load When Needed** (trigger keywords in parentheses):

- **Architecture** (secure design, security patterns): [architecture-standards.md](./architecture-standards.md) for secure design patterns
- **Quality** (security testing, vulnerability testing): [quality-standards.md](./quality-standards.md) for security testing
- **Code Review** (security review, audit): [code-review-standards.md](./code-review-standards.md) for security review criteria
- **Operations** (secure deployment, production security): [operations.md](./operations.md) for secure deployment

## Resources

**Best Practices**: learning/best-practices/security/ (comprehensive patterns)

**Checklists**: learning/checklists/{security-review,rust-security-checklist}.md
