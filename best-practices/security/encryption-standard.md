# Standard: Data Encryption

## Description

Data Encryption protects sensitive information by converting it into an unreadable format. It's essential for protecting data at rest and in transit.

## Applicability

This standard applies to:

- All projects with sensitive data
- Personal information
- Financial data
- Health information
- Credentials and secrets

## Requirements

1. **Encrypt Data at Rest**
   - Encrypt sensitive data in database
   - Use strong encryption algorithms
   - Manage encryption keys securely
   - Support key rotation

2. **Encrypt Data in Transit**
   - Use TLS/SSL for all communications
   - Verify certificates
   - Use strong cipher suites
   - Disable weak protocols

3. **Use Strong Algorithms**
   - AES-256 for symmetric encryption
   - RSA-2048+ for asymmetric encryption
   - SHA-256+ for hashing
   - Avoid deprecated algorithms

4. **Manage Encryption Keys**
   - Store keys securely
   - Rotate keys regularly
   - Support key versioning
   - Audit key access

## Implementation

### Step 1: Choose Encryption Algorithm

- AES-256 for data at rest
- TLS 1.3 for data in transit
- RSA-2048 for key exchange

### Step 2: Implement Key Management

Use a key management service or secure key storage.

### Step 3: Encrypt Sensitive Data

Encrypt sensitive fields in database.

### Step 4: Implement Key Rotation

Rotate keys regularly.

## Examples

### Data Encryption

```typescript
import crypto from 'crypto';

class EncryptionService {
  private algorithm = 'aes-256-gcm';
  private key = Buffer.from(process.env.ENCRYPTION_KEY, 'hex');

  encrypt(plaintext: string): string {
    const iv = crypto.randomBytes(16);
    const cipher = crypto.createCipheriv(this.algorithm, this.key, iv);
    
    let encrypted = cipher.update(plaintext, 'utf8', 'hex');
    encrypted += cipher.final('hex');
    
    const authTag = cipher.getAuthTag();
    return `${iv.toString('hex')}:${authTag.toString('hex')}:${encrypted}`;
  }

  decrypt(ciphertext: string): string {
    const [ivHex, authTagHex, encrypted] = ciphertext.split(':');
    const iv = Buffer.from(ivHex, 'hex');
    const authTag = Buffer.from(authTagHex, 'hex');
    
    const decipher = crypto.createDecipheriv(this.algorithm, this.key, iv);
    decipher.setAuthTag(authTag);
    
    let decrypted = decipher.update(encrypted, 'hex', 'utf8');
    decrypted += decipher.final('utf8');
    
    return decrypted;
  }
}
```

## Related Standards

- [Secrets Management](./secrets-management-standard.md)
- [Data Protection](./data-protection-standard.md)

## Sources

- **Pattern**: Data Encryption
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for data protection
- **References**:
  - OWASP Encryption Cheat Sheet
  - NIST Encryption Guidelines

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
