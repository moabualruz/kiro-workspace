# Security Comprehensive Guide

**Purpose**: Unified reference for security best practices, compliance, and threat mitigation across the workspace.

**Last Updated**: November 24, 2025

---

## Quick Navigation

- [Core Principles](#core-principles)
- [Authentication](#authentication)
- [Authorization](#authorization)
- [Data Protection](#data-protection)
- [Input Validation](#input-validation)
- [Common Vulnerabilities](#common-vulnerabilities)
- [HIPAA Compliance](#hipaa-compliance)
- [Resources](#resources)

---

## Core Principles

### 1. Defense in Depth

Multiple layers of security:
- Network security
- Application security
- Data security
- Access control

### 2. Least Privilege

Grant minimum necessary permissions:
- Users get only required roles
- Services get only required permissions
- Temporary access when possible

### 3. Secure by Default

- Deny by default, allow explicitly
- Secure configurations out of the box
- Security updates automatic

### 4. Fail Securely

- Errors don't leak information
- Failures default to secure state
- Logging without exposing secrets

### 5. Security Through Obscurity is Not Enough

- Security depends on strong algorithms
- Not on hiding implementation
- Open source security is better

---

## Authentication

### Multi-Factor Authentication (MFA)

**Factors**:
- Something you know (password)
- Something you have (phone, key)
- Something you are (biometric)

**Implementation**:
```typescript
async function authenticateUser(email: string, password: string, mfaCode: string): Promise<User> {
    // Verify password
    const user = await verifyPassword(email, password);
    if (!user) throw new UnauthorizedError();
    
    // Verify MFA
    if (!verifyMFACode(user.id, mfaCode)) {
        throw new UnauthorizedError();
    }
    
    return user;
}
```

### OAuth 2.0 / OpenID Connect

**Flow**:
```
User → App → OAuth Provider → App → User
```

**Benefits**:
- No password sharing
- Delegated access
- Revocable tokens
- Audit trail

### JWT Token Management

**Best Practices**:
- Short expiration (15-60 minutes)
- Refresh tokens for renewal
- Secure storage (httpOnly cookies)
- Signature verification

```typescript
const token = jwt.sign(
    { userId: user.id, role: user.role },
    process.env.JWT_SECRET,
    { expiresIn: '15m', algorithm: 'HS256' }
);
```

---

## Authorization

### Role-Based Access Control (RBAC)

```typescript
enum Role {
    Admin = 'admin',
    User = 'user',
    Guest = 'guest'
}

function requireRole(role: Role) {
    return (req: Request, res: Response, next: NextFunction) => {
        if (!req.user.roles.includes(role)) {
            return res.status(403).json({ error: 'Forbidden' });
        }
        next();
    };
}

app.delete('/users/:id', requireRole(Role.Admin), deleteUser);
```

### Attribute-Based Access Control (ABAC)

```rust
fn can_access(user: &User, resource: &Resource) -> bool {
    // Check multiple attributes
    user.organization_id == resource.organization_id &&
    user.role.can_access(resource.access_level) &&
    !user.is_suspended
}
```

---

## Data Protection

### Encryption at Rest

**Best Practices**:
- Use AES-256 for encryption
- Separate encryption keys from data
- Rotate keys regularly
- Use authenticated encryption (AES-GCM)

```rust
use aes_gcm::{Aes256Gcm, Key, Nonce};

fn encrypt_data(plaintext: &[u8], key: &[u8]) -> Vec<u8> {
    let key = Key::<Aes256Gcm>::from_slice(key);
    let cipher = Aes256Gcm::new(key);
    let nonce = Nonce::from_slice(b"unique nonce");
    
    cipher.encrypt(nonce, plaintext).unwrap()
}
```

### Encryption in Transit

**Best Practices**:
- Use TLS 1.3 minimum
- Certificate pinning for critical connections
- HSTS headers
- Secure WebSocket (WSS)

```typescript
// HSTS header
app.use((req, res, next) => {
    res.setHeader('Strict-Transport-Security', 'max-age=31536000; includeSubDomains');
    next();
});
```

### Password Hashing

**Best Practices**:
- Use bcrypt, scrypt, or Argon2
- Never store plain text passwords
- Use salt (automatic with bcrypt)
- Slow hashing (intentional)

```rust
use bcrypt::{hash, verify, DEFAULT_COST};

fn hash_password(password: &str) -> Result<String> {
    hash(password, DEFAULT_COST)
}

fn verify_password(password: &str, hash: &str) -> Result<bool> {
    verify(password, hash)
}
```

---

## Input Validation

### Validation Strategy

**Allowlist Approach**:
```typescript
// ❌ Weak: Blacklist
if (input.includes('<script>')) {
    reject();
}

// ✅ Strong: Allowlist
const allowedChars = /^[a-zA-Z0-9@._-]+$/;
if (!allowedChars.test(input)) {
    reject();
}
```

### Type Validation

```rust
pub struct Email(String);

impl Email {
    pub fn new(email: &str) -> Result<Self, ValidationError> {
        if email.contains('@') && email.len() <= 255 {
            Ok(Email(email.to_string()))
        } else {
            Err(ValidationError::InvalidEmail)
        }
    }
}
```

### Sanitization

```typescript
import DOMPurify from 'dompurify';

function sanitizeHTML(html: string): string {
    return DOMPurify.sanitize(html);
}
```

---

## Common Vulnerabilities

### SQL Injection Prevention

```typescript
// ❌ Vulnerable
const query = `SELECT * FROM users WHERE email = '${email}'`;

// ✅ Safe: Parameterized query
const query = 'SELECT * FROM users WHERE email = $1';
const result = await db.query(query, [email]);

// ✅ Safe: ORM
const user = await User.findOne({ where: { email } });
```

### Cross-Site Scripting (XSS) Prevention

```typescript
// ❌ Vulnerable
res.send(`<div>${userInput}</div>`);

// ✅ Safe: Escape output
import escape from 'escape-html';
res.send(`<div>${escape(userInput)}</div>`);

// ✅ Safe: Framework protection
// React automatically escapes by default
<div>{userInput}</div>
```

### Cross-Site Request Forgery (CSRF) Prevention

```typescript
// Add CSRF token to forms
app.use(csrf());

app.post('/users', (req, res) => {
    // Token automatically verified
    // Create user
});
```

### Rate Limiting

```typescript
import rateLimit from 'express-rate-limit';

const limiter = rateLimit({
    windowMs: 15 * 60 * 1000, // 15 minutes
    max: 100 // limit each IP to 100 requests per windowMs
});

app.post('/login', limiter, loginHandler);
```

---

## HIPAA Compliance

### Protected Health Information (PHI)

**Requirements**:
- Access controls
- Audit logging
- Encryption
- Business Associate Agreements (BAA)

### Access Control

```rust
struct HIPAAAccessControl {
    user_id: UserId,
    patient_id: PatientId,
    permissions: Vec<Permission>,
}

impl HIPAAAccessControl {
    async fn check_access(&self, resource: &PHIResource) -> Result<bool> {
        // Verify user authentication
        // Check authorization
        // Log access
        // Return result
    }
}
```

### Audit Logging

```json
{
    "timestamp": "2024-11-24T10:30:00Z",
    "event_type": "phi_access",
    "user_id": "user-123",
    "patient_id": "patient-456",
    "action": "read",
    "resource": "medical_record",
    "ip_address": "192.168.1.1",
    "result": "success"
}
```

### Database Schema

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

---

## Security Headers

### Required Headers

```typescript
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

---

## Dependency Security

### Vulnerability Scanning

```bash
# Node.js
npm audit

# Rust
cargo audit

# Python
pip-audit

# Go
go list -json -m all | nancy sleuth
```

### Update Strategy

- Review security advisories regularly
- Update dependencies monthly
- Test updates in staging first
- Pin major versions
- Use lock files

---

## Resources

### Steering Guidance
- [Security and Compliance](.ai/control-sack/security-compliance.md)

### Best Practices
- [Authentication/Authorization](./authentication-authorization.md)
- [Data Protection](./data-protection.md)
- [Input Validation](./input-validation.md)

### Checklists
- [Security Review Checklist](../../checklists/security-review.md)
- [HIPAA Compliance Checklist](../../checklists/hipaa-compliance.md)

### Templates
- [HIPAA Access Control](../../templates/application/hipaa-access-control/)
- [HIPAA Audit Logger](../../templates/infrastructure/hipaa-audit-logger/)
- [Security Headers](../../templates/infrastructure/security/)

---

## Quick Reference

| Vulnerability | Prevention | Example |
|---------------|-----------|---------|
| SQL Injection | Parameterized queries | `db.query(sql, [params])` |
| XSS | Output escaping | `escape(userInput)` |
| CSRF | CSRF tokens | `csrf()` middleware |
| Weak Auth | MFA + strong hashing | `bcrypt` + `2FA` |
| Data Breach | Encryption | `AES-256-GCM` |
| Rate Limiting | Rate limit | `rateLimit()` |

---

## Getting Help

- **OWASP**: [OWASP Top 10](https://owasp.org/www-project-top-ten/)
- **CWE**: [Common Weakness Enumeration](https://cwe.mitre.org/)
- **Security Headers**: [securityheaders.com](https://securityheaders.com/)
