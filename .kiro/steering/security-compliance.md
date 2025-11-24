---
inclusion: always
title: Security and Compliance Guidelines
description: Comprehensive security practices and compliance requirements
version: 1.0.0
---

# Security and Compliance Guidelines

## Overview

This workspace provides comprehensive security practices and compliance guidelines. Follow these resources to build secure, compliant applications.

## Security Best Practices

### Authentication and Authorization

**Best Practices Guide**: [best-practices/security/authentication-authorization.md](../../best-practices/security/authentication-authorization.md)

**Key Concepts**:

- Multi-factor authentication (MFA)
- OAuth 2.0 / OpenID Connect
- JWT token management
- Role-based access control (RBAC)
- Attribute-based access control (ABAC)

**Implementation**:

```typescript
// JWT token validation
async function validateToken(token: string): Promise<User> {
  const decoded = jwt.verify(token, process.env.JWT_SECRET);
  return await userRepository.findById(decoded.userId);
}

// RBAC authorization
function requireRole(role: string) {
  return (req, res, next) => {
    if (!req.user.roles.includes(role)) {
      return res.status(403).json({ error: 'Forbidden' });
    }
    next();
  };
}
```

**Security Templates**: [templates/infrastructure/security/](../../templates/infrastructure/security/)

### Data Protection

**Data Protection Guide**: [best-practices/security/data-protection.md](../../best-practices/security/data-protection.md)

**Key Concepts**:

- Encryption at rest
- Encryption in transit
- Data masking
- Tokenization
- Key management

**Best Practices**:

- Use TLS 1.3 for all communications
- Encrypt sensitive data in database
- Use strong encryption algorithms (AES-256)
- Rotate encryption keys regularly
- Never store passwords in plain text

**Implementation**:

```typescript
// Encrypt sensitive data
import { createCipheriv, randomBytes } from 'crypto';

function encrypt(text: string, key: Buffer): string {
  const iv = randomBytes(16);
  const cipher = createCipheriv('aes-256-gcm', key, iv);
  const encrypted = Buffer.concat([
    cipher.update(text, 'utf8'),
    cipher.final()
  ]);
  const authTag = cipher.getAuthTag();
  return Buffer.concat([iv, authTag, encrypted]).toString('base64');
}

// Hash passwords
import bcrypt from 'bcrypt';

async function hashPassword(password: string): Promise<string> {
  return await bcrypt.hash(password, 12);
}
```

## HIPAA Compliance

### Overview

**HIPAA Checklist**: [checklists/hipaa-compliance.md](../../checklists/hipaa-compliance.md)

**Key Requirements**:

- Protected Health Information (PHI) protection
- Access controls
- Audit logging
- Encryption
- Business Associate Agreements (BAA)

### Access Control

**HIPAA Access Control Template**: [templates/application/hipaa-access-control/](../../templates/application/hipaa-access-control/)

**Requirements**:

- Unique user identification
- Emergency access procedures
- Automatic logoff
- Encryption and decryption

**Implementation**:

```typescript
// HIPAA-compliant access control
class HIPAAAccessControl {
  async checkAccess(user: User, resource: PHIResource): Promise<boolean> {
    // Verify user authentication
    if (!user.isAuthenticated) {
      await this.auditLog('access_denied', { reason: 'not_authenticated' });
      return false;
    }
    
    // Check authorization
    if (!user.hasPermission(resource.requiredPermission)) {
      await this.auditLog('access_denied', { 
        user: user.id, 
        resource: resource.id,
        reason: 'insufficient_permissions'
      });
      return false;
    }
    
    // Log successful access
    await this.auditLog('access_granted', {
      user: user.id,
      resource: resource.id
    });
    
    return true;
  }
}
```

### Audit Logging

**HIPAA Audit Logger Template**: [templates/infrastructure/hipaa-audit-logger/](../../templates/infrastructure/hipaa-audit-logger/)

**Required Audit Events**:

- PHI access (read, write, delete)
- Authentication attempts
- Authorization failures
- Configuration changes
- Security incidents

**Audit Log Format**:

```json
{
  "timestamp": "2024-11-18T10:30:00Z",
  "event_type": "phi_access",
  "user_id": "user-123",
  "patient_id": "patient-456",
  "action": "read",
  "resource": "medical_record",
  "ip_address": "192.168.1.1",
  "user_agent": "Mozilla/5.0...",
  "result": "success"
}
```

### Database Schema

**HIPAA Database Schema Template**: [templates/infrastructure/hipaa-database-schema/](../../templates/infrastructure/hipaa-database-schema/)

**Key Features**:

- Encrypted PHI columns
- Audit trail tables
- Access control tables
- Consent management

**Example Schema**:

```sql
CREATE TABLE patients (
  id UUID PRIMARY KEY,
  encrypted_name BYTEA NOT NULL,
  encrypted_ssn BYTEA NOT NULL,
  encrypted_dob BYTEA NOT NULL,
  created_at TIMESTAMP NOT NULL,
  updated_at TIMESTAMP NOT NULL
);

CREATE TABLE audit_log (
  id UUID PRIMARY KEY,
  timestamp TIMESTAMP NOT NULL,
  user_id UUID NOT NULL,
  patient_id UUID,
  action VARCHAR(50) NOT NULL,
  resource VARCHAR(100) NOT NULL,
  result VARCHAR(20) NOT NULL,
  ip_address INET,
  details JSONB
);
```

### Business Associate Agreement

**BAA Template**: [templates/legal/business-associate-agreement.md](../../templates/legal/business-associate-agreement.md)

**Key Clauses**:

- Permitted uses and disclosures
- Safeguards
- Reporting requirements
- Termination
- Liability

## API Security

### API Design Best Practices

**API Design Guide**: [best-practices/api-design/README.md](../../best-practices/api-design/README.md)

**Security Considerations**:

- Rate limiting
- Input validation
- Output encoding
- CORS configuration
- API versioning

### API Versioning

**Versioning Strategies**:

- [URL-Based Versioning](../../best-practices/api-design/url-based-versioning.md)
- [Header-Based Versioning](../../best-practices/api-design/header-based-versioning.md)
- [Semantic Versioning](../../best-practices/api-design/semantic-versioning.md)

**Deprecation Process**: [best-practices/api-design/deprecation-sunset.md](../../best-practices/api-design/deprecation-sunset.md)

**Deprecation Templates**: [best-practices/api-design/deprecation-templates/](../../best-practices/api-design/deprecation-templates/)

### GraphQL Security

**GraphQL Best Practices**: [best-practices/api-design/graphql/](../../best-practices/api-design/graphql/)

**Security Concerns**:

- Query depth limiting
- Query complexity analysis
- Rate limiting per resolver
- Field-level authorization
- Introspection in production

**Implementation**:

```typescript
// Query depth limiting
import depthLimit from 'graphql-depth-limit';

const server = new ApolloServer({
  typeDefs,
  resolvers,
  validationRules: [depthLimit(5)]
});

// Field-level authorization
const resolvers = {
  User: {
    email: (user, args, context) => {
      if (context.user.id !== user.id && !context.user.isAdmin) {
        throw new ForbiddenError('Cannot access email');
      }
      return user.email;
    }
  }
};
```

## Input Validation

### Validation Best Practices

**Validation Template**: [templates/application/validation/](../../templates/application/validation/)

**Key Principles**:

- Validate all input
- Use allowlists, not denylists
- Sanitize output
- Validate data types
- Check length constraints

**Implementation**:

```typescript
// Input validation with Zod
import { z } from 'zod';

const userSchema = z.object({
  name: z.string().min(1).max(100),
  email: z.string().email(),
  age: z.number().int().min(0).max(150),
  role: z.enum(['user', 'admin', 'moderator'])
});

function validateUser(data: unknown) {
  return userSchema.parse(data);
}
```

### SQL Injection Prevention

**Best Practices**:

- Use parameterized queries
- Use ORM/query builders
- Never concatenate SQL strings
- Validate input types

**Example**:

```typescript
// ❌ Vulnerable to SQL injection
const query = `SELECT * FROM users WHERE email = '${email}'`;

// ✅ Safe with parameterized query
const query = 'SELECT * FROM users WHERE email = $1';
const result = await db.query(query, [email]);

// ✅ Safe with ORM
const user = await userRepository.findOne({ where: { email } });
```

### XSS Prevention

**Best Practices**:

- Escape output
- Use Content Security Policy (CSP)
- Sanitize HTML input
- Use framework protections

**Example**:

```typescript
// Escape HTML output
import escape from 'escape-html';

function renderComment(comment: string): string {
  return `<div>${escape(comment)}</div>`;
}

// Content Security Policy header
app.use((req, res, next) => {
  res.setHeader(
    'Content-Security-Policy',
    "default-src 'self'; script-src 'self' 'unsafe-inline'"
  );
  next();
});
```

## Security Checklists

### Security Review Checklist

**Checklist**: [checklists/security-review.md](../../checklists/security-review.md)

**Key Areas**:

- [ ] Authentication implemented
- [ ] Authorization enforced
- [ ] Input validation present
- [ ] Output encoding applied
- [ ] SQL injection prevented
- [ ] XSS prevented
- [ ] CSRF protection enabled
- [ ] Sensitive data encrypted
- [ ] Audit logging implemented
- [ ] Rate limiting configured

### Deployment Preparation

**Checklist**: [checklists/deployment-preparation.md](../../checklists/deployment-preparation.md)

**Security Items**:

- [ ] Secrets not in code
- [ ] Environment variables configured
- [ ] TLS certificates valid
- [ ] Firewall rules configured
- [ ] Security headers set
- [ ] Monitoring enabled
- [ ] Backup strategy in place

### Code Review Checklist

**Checklist**: [checklists/code-review.md](../../checklists/code-review.md)

**Security Focus**:

- [ ] No hardcoded secrets
- [ ] Input validation present
- [ ] Error messages don't leak info
- [ ] Logging doesn't include sensitive data
- [ ] Dependencies up to date
- [ ] Security best practices followed

## Secure Communication

### Real-Time Communication Security

**Security Patterns**: [knowledge-base/real-time-communication/security-patterns.md](../../knowledge-base/real-time-communication/security-patterns.md)

**Key Concerns**:

- WebSocket authentication
- Message encryption
- Channel authorization
- Rate limiting
- DDoS protection

**Implementation**:

```typescript
// WebSocket authentication
io.use((socket, next) => {
  const token = socket.handshake.auth.token;
  try {
    const user = jwt.verify(token, process.env.JWT_SECRET);
    socket.data.user = user;
    next();
  } catch (err) {
    next(new Error('Authentication failed'));
  }
});

// Channel authorization
socket.on('join', (channel) => {
  if (!canAccessChannel(socket.data.user, channel)) {
    socket.emit('error', { message: 'Unauthorized' });
    return;
  }
  socket.join(channel);
});
```

### Multi-Tenant Security

**Multi-Tenant Real-Time Guide**: [knowledge-base/real-time-communication/multi-tenant-real-time.md](../../knowledge-base/real-time-communication/multi-tenant-real-time.md)

**Key Concerns**:

- Tenant isolation
- Cross-tenant data leakage
- Tenant-specific rate limits
- Tenant authentication

## Secrets Management

### Best Practices

**Never**:

- ❌ Commit secrets to git
- ❌ Hardcode API keys
- ❌ Store passwords in plain text
- ❌ Share secrets via email/chat

**Always**:

- ✅ Use environment variables
- ✅ Use secrets management tools
- ✅ Rotate secrets regularly
- ✅ Use different secrets per environment

### Tools

**Secrets Management**:

- HashiCorp Vault
- AWS Secrets Manager
- Azure Key Vault
- Google Secret Manager
- Doppler
- 1Password for Teams

**Example**:

```typescript
// Load secrets from environment
const config = {
  database: {
    host: process.env.DB_HOST,
    password: process.env.DB_PASSWORD
  },
  jwt: {
    secret: process.env.JWT_SECRET
  }
};

// Validate required secrets
const requiredSecrets = ['DB_PASSWORD', 'JWT_SECRET'];
for (const secret of requiredSecrets) {
  if (!process.env[secret]) {
    throw new Error(`Missing required secret: ${secret}`);
  }
}
```

## Dependency Security

### Vulnerability Scanning

**Tools**:

- npm audit (Node.js)
- cargo audit (Rust)
- pip-audit (Python)
- OWASP Dependency-Check
- Snyk
- Dependabot

**Commands**:

```bash
# Node.js
npm audit
npm audit fix

# Rust
cargo audit

# Python
pip-audit

# Go
go list -json -m all | nancy sleuth
```

### Update Strategy

**Best Practices**:

- Review security advisories regularly
- Update dependencies monthly
- Test updates in staging first
- Pin major versions
- Use lock files

## Security Headers

### Required Headers

```typescript
// Security headers middleware
app.use((req, res, next) => {
  // Prevent clickjacking
  res.setHeader('X-Frame-Options', 'DENY');
  
  // Prevent MIME sniffing
  res.setHeader('X-Content-Type-Options', 'nosniff');
  
  // Enable XSS protection
  res.setHeader('X-XSS-Protection', '1; mode=block');
  
  // Content Security Policy
  res.setHeader(
    'Content-Security-Policy',
    "default-src 'self'; script-src 'self' 'unsafe-inline'"
  );
  
  // Strict Transport Security
  res.setHeader(
    'Strict-Transport-Security',
    'max-age=31536000; includeSubDomains'
  );
  
  // Referrer Policy
  res.setHeader('Referrer-Policy', 'strict-origin-when-cross-origin');
  
  next();
});
```

## Incident Response

### Incident Response Plan

**Steps**:

1. **Detect**: Monitor for security incidents
2. **Contain**: Isolate affected systems
3. **Investigate**: Determine scope and impact
4. **Remediate**: Fix vulnerabilities
5. **Recover**: Restore normal operations
6. **Learn**: Document lessons learned

### Security Incident Logging

```typescript
// Log security incidents
logger.error('Security incident detected', {
  type: 'unauthorized_access',
  user: req.user?.id,
  ip: req.ip,
  resource: req.path,
  timestamp: new Date().toISOString(),
  severity: 'high'
});

// Alert security team
await alertSecurityTeam({
  incident: 'unauthorized_access',
  details: { user, resource, ip }
});
```

## Rust Security Patterns

### Secure String Handling

**Guide**: [best-practices/rust/security.md](../../best-practices/rust/security.md)

**Key Patterns**:

- Use `zeroize` crate for sensitive data
- Clear memory after use
- Avoid string allocations for secrets
- Use `secrecy` crate for type-level secrets

**Example**:

```rust
use zeroize::Zeroize;

fn handle_password(password: &str) {
    let mut secret = password.to_string();
    // Use secret...
    secret.zeroize(); // Clear from memory
}

// Or use secrecy crate
use secrecy::{Secret, ExposeSecret};

let password = Secret::new("my_password".to_string());
let exposed = password.expose_secret();
// Secret is automatically zeroized when dropped
```

### Input Validation in Rust

**Key Patterns**:

- Use type system for validation
- Leverage Rust's strong typing
- Validate at boundaries
- Use `Result` for error handling

**Example**:

```rust
pub fn create_user(email: &str, name: &str) -> Result<User, UserError> {
    if email.is_empty() || !email.contains('@') {
        return Err(UserError::InvalidEmail(email.to_string()));
    }
    
    if name.is_empty() || name.len() > 100 {
        return Err(UserError::InvalidName(name.to_string()));
    }
    
    Ok(User { email: email.to_string(), name: name.to_string() })
}
```

### Cryptography in Rust

**Recommended Crates**:

- `ring` - Cryptographic operations
- `rustls` - TLS implementation
- `argon2` - Password hashing
- `sha2` - Hashing algorithms

**Example**:

```rust
use ring::pbkdf2;
use std::num::NonZeroU32;

const CREDENTIAL_LEN: usize = 32;
const N_ITERATIONS: u32 = 100_000;

fn hash_password(password: &str, salt: &[u8]) -> Vec<u8> {
    let mut hash = vec![0; CREDENTIAL_LEN];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(N_ITERATIONS).unwrap(),
        salt,
        password.as_bytes(),
        &mut hash,
    );
    hash
}
```

### Dependency Security in Rust

**Tools**:

- `cargo audit` - Check for known vulnerabilities
- `cargo-deny` - Enforce dependency policies
- `cargo-outdated` - Check for outdated dependencies

**Example**:

```bash
# Check for vulnerabilities
cargo audit

# Deny specific crates or licenses
cargo deny check

# Check for outdated dependencies
cargo outdated
```

### Memory Safety

**Key Principles**:

- Leverage Rust's ownership system
- Avoid `unsafe` code when possible
- Document safety invariants when using `unsafe`
- Use `#[forbid(unsafe_code)]` when possible

**Example**:

```rust
// Prefer safe abstractions
let data = vec![1, 2, 3];
for item in &data {
    println!("{}", item);
}

// Only use unsafe when necessary
// SAFETY: The pointer is guaranteed to be valid by the caller
#[allow(unsafe_code)]
unsafe {
    ffi_function(ptr)
}
```

## Related Documentation

- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Observability**: [.kiro/steering/observability.md](./observability.md)
- **API Design**: [best-practices/api-design/README.md](../../best-practices/api-design/README.md)
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)

## Quick Reference

| Security Area | Key Practices | Resources |
|---------------|---------------|-----------|
| Authentication | MFA, OAuth, JWT | [Link](../../best-practices/security/authentication-authorization.md) |
| Data Protection | Encryption, Masking | [Link](../../best-practices/security/data-protection.md) |
| HIPAA | PHI Protection, Audit Logs | [Link](../../checklists/hipaa-compliance.md) |
| API Security | Rate Limiting, Validation | [Link](../../best-practices/api-design/README.md) |
| Input Validation | Sanitization, Type Checking | [Link](../../templates/application/validation/) |
| Real-Time Security | WebSocket Auth, Encryption | [Link](../../knowledge-base/real-time-communication/security-patterns.md) |
