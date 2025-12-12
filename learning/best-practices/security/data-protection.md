# Data Protection Best Practices

## Introduction

This document provides comprehensive best practices for protecting sensitive data through encryption, secure storage, and compliance with regulations including GDPR and HIPAA. These guidelines are based on current industry standards (2024-2025), NIST recommendations, and regulatory requirements.

## Core Principles

### Defense in Depth

Implement multiple layers of security controls. Data should be protected at rest, in transit, and during processing.

### Data Minimization

Collect and retain only the minimum data necessary for your business purpose. Less data means less risk.

### Encryption by Default

Encrypt all sensitive data by default. Don't wait for a security incident to implement encryption.

### Zero Trust

Never trust, always verify. Assume breach and verify every access request.

## Encryption Standards

### Recommended Algorithms

**Symmetric Encryption**

- AES-256-GCM (Galois/Counter Mode) - Preferred for most use cases
- AES-256-CBC (Cipher Block Chaining) - Legacy systems
- ChaCha20-Poly1305 - Alternative for mobile/embedded systems

**Asymmetric Encryption**

- RSA-4096 or RSA-2048 (minimum)
- ECDSA with P-256, P-384, or P-521 curves
- Ed25519 for digital signatures

**Hashing**

- SHA-256 or SHA-512 for general hashing
- Argon2id for password hashing (preferred)
- bcrypt or scrypt as alternatives for passwords
- PBKDF2 with 600,000+ iterations (minimum)

### Deprecated/Insecure Algorithms

**Never Use**

- DES, 3DES
- MD5, SHA-1 for security purposes
- RSA-1024 or smaller
- RC4
- ECB mode for block ciphers

## Encryption at Rest

### Database Encryption

**Full Database Encryption**

- Use Transparent Data Encryption (TDE) when available
- Encrypt entire database files
- Protect encryption keys separately from data

**Column-Level Encryption**

- Encrypt sensitive columns (PII, PHI, financial data)
- Use deterministic encryption for searchable fields
- Use probabilistic encryption for non-searchable fields

```typescript
// Example: Column-level encryption with AES-256-GCM
import crypto from 'crypto';

const ALGORITHM = 'aes-256-gcm';
const KEY = Buffer.from(process.env.ENCRYPTION_KEY, 'hex'); // 32 bytes

function encrypt(plaintext: string): string {
  const iv = crypto.randomBytes(16);
  const cipher = crypto.createCipheriv(ALGORITHM, KEY, iv);
  
  let encrypted = cipher.update(plaintext, 'utf8', 'hex');
  encrypted += cipher.final('hex');
  
  const authTag = cipher.getAuthTag();
  
  // Return: iv + authTag + encrypted data
  return iv.toString('hex') + authTag.toString('hex') + encrypted;
}

function decrypt(ciphertext: string): string {
  const iv = Buffer.from(ciphertext.slice(0, 32), 'hex');
  const authTag = Buffer.from(ciphertext.slice(32, 64), 'hex');
  const encrypted = ciphertext.slice(64);
  
  const decipher = crypto.createDecipheriv(ALGORITHM, KEY, iv);
  decipher.setAuthTag(authTag);
  
  let decrypted = decipher.update(encrypted, 'hex', 'utf8');
  decrypted += decipher.final('utf8');
  
  return decrypted;
}
```

### File System Encryption

**Operating System Level**

- Linux: LUKS (dm-crypt)
- Windows: BitLocker
- macOS: FileVault

**Application Level**

- Encrypt files before writing to disk
- Use authenticated encryption (AES-GCM)
- Store encryption keys separately
- Implement key rotation

### Cloud Storage Encryption

**Server-Side Encryption (SSE)**

- AWS S3: SSE-KMS (preferred) or SSE-S3
- Azure: Storage Service Encryption with customer-managed keys
- GCP: Customer-managed encryption keys (CMEK)

**Client-Side Encryption**

- Encrypt data before uploading
- Manage keys independently from cloud provider
- Use envelope encryption for large files

## Encryption in Transit

### TLS/SSL Configuration

**Minimum Requirements**

- TLS 1.2 or higher (TLS 1.3 preferred)
- Strong cipher suites only
- Perfect Forward Secrecy (PFS)
- Valid certificates from trusted CA

**Recommended Cipher Suites** (in order of preference)

```
TLS_AES_256_GCM_SHA384
TLS_CHACHA20_POLY1305_SHA256
TLS_AES_128_GCM_SHA256
ECDHE-RSA-AES256-GCM-SHA384
ECDHE-RSA-AES128-GCM-SHA256
```

**Disable Insecure Protocols**

- SSL v2, SSL v3
- TLS 1.0, TLS 1.1
- Weak cipher suites (RC4, DES, 3DES, MD5)

```nginx
# Nginx TLS configuration
ssl_protocols TLSv1.2 TLSv1.3;
ssl_ciphers 'TLS_AES_256_GCM_SHA384:TLS_CHACHA20_POLY1305_SHA256:ECDHE-RSA-AES256-GCM-SHA384';
ssl_prefer_server_ciphers on;
ssl_session_cache shared:SSL:10m;
ssl_session_timeout 10m;
ssl_stapling on;
ssl_stapling_verify on;
```

### API Communication

**HTTPS Everywhere**

- Use HTTPS for all API endpoints
- Redirect HTTP to HTTPS
- Use HSTS (HTTP Strict Transport Security)
- Implement certificate pinning for mobile apps

```typescript
// Express.js HTTPS enforcement
app.use((req, res, next) => {
  if (req.secure || req.headers['x-forwarded-proto'] === 'https') {
    next();
  } else {
    res.redirect(301, `https://${req.headers.host}${req.url}`);
  }
});

// HSTS header
app.use((req, res, next) => {
  res.setHeader('Strict-Transport-Security', 'max-age=31536000; includeSubDomains; preload');
  next();
});
```

### Internal Communication

**Service-to-Service**

- Use mutual TLS (mTLS) for service mesh
- Implement service identity verification
- Encrypt all internal traffic
- Use VPN or private networks

## Key Management

### Key Generation

**Cryptographically Secure Random Numbers**

- Use OS-provided CSPRNG (crypto.randomBytes in Node.js)
- Never use Math.random() for security purposes
- Generate keys with sufficient entropy (256 bits for AES-256)

```typescript
// Secure key generation
import crypto from 'crypto';

// Generate AES-256 key (32 bytes)
const encryptionKey = crypto.randomBytes(32);

// Generate RSA key pair
const { publicKey, privateKey } = crypto.generateKeyPairSync('rsa', {
  modulusLength: 4096,
  publicKeyEncoding: { type: 'spki', format: 'pem' },
  privateKeyEncoding: { type: 'pkcs8', format: 'pem' }
});
```

### Key Storage

**Never Hardcode Keys**

- Use environment variables for development
- Use key management services for production
- Separate keys from application code
- Use different keys for different environments

**Key Management Services**

- AWS KMS (Key Management Service)
- Azure Key Vault
- Google Cloud KMS
- HashiCorp Vault

```typescript
// Using AWS KMS
import { KMSClient, EncryptCommand, DecryptCommand } from '@aws-sdk/client-kms';

const kmsClient = new KMSClient({ region: 'us-east-1' });

async function encryptWithKMS(plaintext: string, keyId: string): Promise<string> {
  const command = new EncryptCommand({
    KeyId: keyId,
    Plaintext: Buffer.from(plaintext)
  });
  
  const response = await kmsClient.send(command);
  return Buffer.from(response.CiphertextBlob).toString('base64');
}
```

### Key Rotation

**Regular Rotation Schedule**

- Encryption keys: Every 90 days
- API keys: Every 90 days
- Certificates: Before expiration (typically 1 year)
- Master keys: Annually

**Rotation Process**

1. Generate new key
2. Re-encrypt data with new key
3. Update key references
4. Deprecate old key (don't delete immediately)
5. Monitor for usage of old key
6. Delete old key after grace period

### Key Hierarchy

**Envelope Encryption**

- Use master key to encrypt data encryption keys (DEKs)
- Store encrypted DEKs with data
- Rotate DEKs frequently
- Rotate master key less frequently

```typescript
// Envelope encryption pattern
async function envelopeEncrypt(data: string, masterKeyId: string) {
  // Generate data encryption key
  const dek = crypto.randomBytes(32);
  
  // Encrypt data with DEK
  const encryptedData = encryptWithDEK(data, dek);
  
  // Encrypt DEK with master key
  const encryptedDEK = await encryptWithKMS(dek.toString('base64'), masterKeyId);
  
  return {
    encryptedData,
    encryptedDEK
  };
}
```

## Secure Local Storage (Offline-First)

### Mobile Applications

**iOS - Keychain Services**

```swift
// Store sensitive data in Keychain
import Security

func saveToKeychain(key: String, data: Data) -> Bool {
    let query: [String: Any] = [
        kSecClass as String: kSecClassGenericPassword,
        kSecAttrAccount as String: key,
        kSecValueData as String: data,
        kSecAttrAccessible as String: kSecAttrAccessibleWhenUnlockedThisDeviceOnly
    ]
    
    SecItemDelete(query as CFDictionary)
    return SecItemAdd(query as CFDictionary, nil) == errSecSuccess
}
```

**Android - Keystore System**

```kotlin
// Store encryption keys in Android Keystore
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import javax.crypto.KeyGenerator

fun generateKey(keyAlias: String) {
    val keyGenerator = KeyGenerator.getInstance(
        KeyProperties.KEY_ALGORITHM_AES,
        "AndroidKeyStore"
    )
    
    val keyGenParameterSpec = KeyGenParameterSpec.Builder(
        keyAlias,
        KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
    )
        .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
        .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
        .setUserAuthenticationRequired(true)
        .setUserAuthenticationValidityDurationSeconds(300)
        .build()
    
    keyGenerator.init(keyGenParameterSpec)
    keyGenerator.generateKey()
}
```

### Web Applications

**IndexedDB with Encryption**

```typescript
// Encrypt data before storing in IndexedDB
import Dexie from 'dexie';

class EncryptedDatabase extends Dexie {
  constructor() {
    super('MyDatabase');
    this.version(1).stores({
      secrets: '++id, encryptedData'
    });
  }
  
  async storeSecret(data: any) {
    const encrypted = await this.encryptData(JSON.stringify(data));
    return this.secrets.add({ encryptedData: encrypted });
  }
  
  async getSecret(id: number) {
    const record = await this.secrets.get(id);
    if (!record) return null;
    const decrypted = await this.decryptData(record.encryptedData);
    return JSON.parse(decrypted);
  }
  
  private async encryptData(plaintext: string): Promise<string> {
    const key = await this.getEncryptionKey();
    const iv = crypto.getRandomValues(new Uint8Array(12));
    const encoded = new TextEncoder().encode(plaintext);
    
    const ciphertext = await crypto.subtle.encrypt(
      { name: 'AES-GCM', iv },
      key,
      encoded
    );
    
    return JSON.stringify({
      iv: Array.from(iv),
      data: Array.from(new Uint8Array(ciphertext))
    });
  }
}
```

### Desktop Applications

**Secure Storage Libraries**

- Electron: electron-store with encryption
- .NET: Data Protection API (DPAPI)
- Java: Java Cryptography Extension (JCE)

## PII (Personally Identifiable Information) Handling

### PII Classification

**Direct Identifiers**

- Full name
- Social Security Number (SSN)
- Driver's license number
- Passport number
- Email address
- Phone number
- Physical address
- Biometric data

**Indirect Identifiers**

- Date of birth
- ZIP code
- Gender
- Race/ethnicity
- IP address
- Device identifiers

### PII Protection Strategies

**Data Minimization**

- Collect only necessary PII
- Delete PII when no longer needed
- Anonymize or pseudonymize when possible

**Encryption**

- Encrypt all PII at rest
- Encrypt PII in transit
- Use field-level encryption for databases

**Access Control**

- Implement role-based access to PII
- Log all PII access
- Require justification for PII access
- Implement data access audits

**Masking and Redaction**

```typescript
// PII masking functions
function maskEmail(email: string): string {
  const [local, domain] = email.split('@');
  const maskedLocal = local.slice(0, 2) + '***';
  return `${maskedLocal}@${domain}`;
}

function maskSSN(ssn: string): string {
  return `***-**-${ssn.slice(-4)}`;
}

function maskCreditCard(cardNumber: string): string {
  return `****-****-****-${cardNumber.slice(-4)}`;
}

function maskPhoneNumber(phone: string): string {
  return `***-***-${phone.slice(-4)}`;
}
```

### Data Retention

**Retention Policies**

- Define retention periods for each data type
- Automatically delete data after retention period
- Implement secure deletion (overwrite, not just mark as deleted)
- Document retention policies

```typescript
// Automated data retention
async function enforceRetentionPolicy() {
  const retentionPeriods = {
    'user_activity_logs': 90, // days
    'session_data': 30,
    'temporary_files': 7
  };
  
  for (const [dataType, days] of Object.entries(retentionPeriods)) {
    const cutoffDate = new Date();
    cutoffDate.setDate(cutoffDate.getDate() - days);
    
    await deleteDataOlderThan(dataType, cutoffDate);
  }
}
```

## GDPR Compliance

### Core GDPR Principles

**Lawfulness, Fairness, and Transparency**

- Obtain explicit consent for data processing
- Provide clear privacy notices
- Explain how data will be used

**Purpose Limitation**

- Collect data for specified, explicit purposes
- Don't use data for incompatible purposes
- Document purpose for each data collection

**Data Minimization**

- Collect only necessary data
- Don't collect "just in case" data
- Regularly review data collection practices

**Accuracy**

- Keep personal data accurate and up-to-date
- Provide mechanisms for users to correct data
- Implement data validation

**Storage Limitation**

- Don't keep data longer than necessary
- Implement automated deletion
- Document retention periods

**Integrity and Confidentiality**

- Implement appropriate security measures
- Encrypt personal data
- Protect against unauthorized access

**Accountability**

- Document compliance measures
- Conduct Data Protection Impact Assessments (DPIAs)
- Maintain records of processing activities

### GDPR Rights Implementation

**Right to Access**

```typescript
// Implement data export
async function exportUserData(userId: string): Promise<any> {
  const userData = {
    profile: await getUserProfile(userId),
    orders: await getUserOrders(userId),
    preferences: await getUserPreferences(userId),
    activityLog: await getUserActivity(userId)
  };
  
  return userData;
}
```

**Right to Erasure (Right to be Forgotten)**

```typescript
// Implement data deletion
async function deleteUserData(userId: string): Promise<void> {
  await Promise.all([
    deleteUserProfile(userId),
    deleteUserOrders(userId),
    deleteUserPreferences(userId),
    anonymizeUserActivity(userId), // Keep for analytics but anonymize
    revokeUserTokens(userId)
  ]);
  
  await logDataDeletion(userId, new Date());
}
```

**Right to Data Portability**

```typescript
// Export data in machine-readable format
async function exportUserDataPortable(userId: string): Promise<string> {
  const data = await exportUserData(userId);
  return JSON.stringify(data, null, 2); // JSON format
}
```

**Right to Rectification**

```typescript
// Allow users to update their data
async function updateUserData(userId: string, updates: Partial<UserData>): Promise<void> {
  await validateUpdates(updates);
  await updateUser(userId, updates);
  await logDataModification(userId, updates, new Date());
}
```

### Consent Management

**Explicit Consent**

- Use clear, plain language
- Separate consent for different purposes
- Make consent as easy to withdraw as to give
- Keep records of consent

```typescript
// Consent management
interface Consent {
  userId: string;
  purpose: string;
  granted: boolean;
  timestamp: Date;
  ipAddress: string;
}

async function recordConsent(consent: Consent): Promise<void> {
  await db.consents.insert(consent);
}

async function withdrawConsent(userId: string, purpose: string): Promise<void> {
  await db.consents.update(
    { userId, purpose },
    { granted: false, withdrawnAt: new Date() }
  );
  
  // Stop processing data for this purpose
  await stopDataProcessing(userId, purpose);
}
```

### Data Breach Notification

**72-Hour Notification Rule**

- Detect breaches quickly
- Assess severity
- Notify supervisory authority within 72 hours
- Notify affected individuals if high risk

```typescript
// Breach notification workflow
async function handleDataBreach(breach: DataBreach): Promise<void> {
  // Log the breach
  await logBreach(breach);
  
  // Assess severity
  const severity = assessBreachSeverity(breach);
  
  // Notify supervisory authority if required
  if (severity >= BreachSeverity.MEDIUM) {
    await notifySupervisoryAuthority(breach);
  }
  
  // Notify affected individuals if high risk
  if (severity >= BreachSeverity.HIGH) {
    const affectedUsers = await getAffectedUsers(breach);
    await notifyAffectedUsers(affectedUsers, breach);
  }
  
  // Implement remediation
  await implementBreachRemediation(breach);
}
```

## HIPAA Compliance

### HIPAA Overview

HIPAA (Health Insurance Portability and Accountability Act) protects Protected Health Information (PHI). Compliance is mandatory for covered entities and business associates handling PHI.

### Protected Health Information (PHI)

**PHI Includes**

- Names
- Dates (birth, admission, discharge, death)
- Telephone/fax numbers
- Email addresses
- Social Security numbers
- Medical record numbers
- Health plan beneficiary numbers
- Account numbers
- Certificate/license numbers
- Vehicle identifiers
- Device identifiers/serial numbers
- URLs
- IP addresses
- Biometric identifiers
- Full-face photos
- Any other unique identifying number or code

**PHI Categories**

- Demographic information
- Medical history
- Test results
- Insurance information
- Treatment information
- Billing information

### HIPAA Technical Safeguards

**Access Controls (§164.312(a)(1))**

*Unique User Identification (Required)*

```typescript
// Implement unique user IDs for PHI access
interface HIPAAUser {
  userId: string; // Unique identifier
  username: string;
  role: string;
  department: string;
  accessLevel: 'full' | 'limited' | 'emergency';
}

// Track all PHI access
async function accessPHI(userId: string, patientId: string, reason: string): Promise<PHIData> {
  await logPHIAccess({
    userId,
    patientId,
    timestamp: new Date(),
    reason,
    ipAddress: getCurrentIP(),
    action: 'read'
  });
  
  return await getPHIData(patientId);
}
```

*Emergency Access Procedure (Required)*

```typescript
// Break-glass emergency access
async function emergencyPHIAccess(
  userId: string,
  patientId: string,
  emergency: EmergencyDetails
): Promise<PHIData> {
  // Log emergency access
  await logEmergencyAccess({
    userId,
    patientId,
    timestamp: new Date(),
    emergencyType: emergency.type,
    justification: emergency.justification
  });
  
  // Notify security team
  await notifySecurityTeam({
    type: 'emergency_access',
    userId,
    patientId,
    timestamp: new Date()
  });
  
  // Grant temporary elevated access
  return await getPHIData(patientId);
}
```

*Automatic Logoff (Addressable)*

```typescript
// Implement automatic session timeout
const SESSION_TIMEOUT = 15 * 60 * 1000; // 15 minutes

function setupAutoLogoff() {
  let lastActivity = Date.now();
  
  // Track user activity
  document.addEventListener('mousemove', () => {
    lastActivity = Date.now();
  });
  
  // Check for inactivity
  setInterval(() => {
    if (Date.now() - lastActivity > SESSION_TIMEOUT) {
      logoutUser();
      showTimeoutMessage();
    }
  }, 60000); // Check every minute
}
```

*Encryption and Decryption (Addressable)*

```typescript
// PHI encryption at rest
async function encryptPHI(phi: string, patientId: string): Promise<string> {
  // Use AES-256-GCM for PHI encryption
  const key = await getPatientEncryptionKey(patientId);
  const iv = crypto.randomBytes(16);
  const cipher = crypto.createCipheriv('aes-256-gcm', key, iv);
  
  let encrypted = cipher.update(phi, 'utf8', 'hex');
  encrypted += cipher.final('hex');
  
  const authTag = cipher.getAuthTag();
  
  // Log encryption event
  await logPHIEncryption(patientId, new Date());
  
  return iv.toString('hex') + authTag.toString('hex') + encrypted;
}
```

**Audit Controls (§164.312(b))**

*Audit Logging (Required)*

```typescript
// Comprehensive PHI audit logging
interface PHIAuditLog {
  logId: string;
  timestamp: Date;
  userId: string;
  userName: string;
  action: 'create' | 'read' | 'update' | 'delete' | 'export' | 'print';
  resourceType: 'patient_record' | 'lab_result' | 'prescription' | 'billing';
  resourceId: string;
  patientId: string;
  ipAddress: string;
  userAgent: string;
  success: boolean;
  failureReason?: string;
  dataAccessed?: string[]; // Fields accessed
  changesMade?: any; // For updates
}

async function logPHIAccess(log: PHIAuditLog): Promise<void> {
  // Store in tamper-proof audit log
  await auditLogDatabase.insert(log);
  
  // Also send to SIEM for real-time monitoring
  await sendToSIEM(log);
  
  // Check for suspicious patterns
  await checkForAnomalies(log);
}

// 6-year retention for audit logs
async function enforceAuditLogRetention(): Promise<void> {
  const sixYearsAgo = new Date();
  sixYearsAgo.setFullYear(sixYearsAgo.getFullYear() - 6);
  
  // Archive old logs (don't delete, archive)
  await archiveAuditLogs(sixYearsAgo);
}
```

**Integrity (§164.312(c)(1))**

*Data Integrity (Addressable)*

```typescript
// Ensure PHI is not improperly altered or destroyed
async function updatePHI(
  userId: string,
  patientId: string,
  updates: Partial<PHIData>
): Promise<void> {
  // Get current data
  const currentData = await getPHIData(patientId);
  
  // Create audit trail
  await createAuditTrail({
    userId,
    patientId,
    action: 'update',
    before: currentData,
    after: { ...currentData, ...updates },
    timestamp: new Date()
  });
  
  // Update with integrity check
  await updateWithIntegrityCheck(patientId, updates);
  
  // Verify integrity after update
  await verifyDataIntegrity(patientId);
}
```

**Transmission Security (§164.312(e)(1))**

*Integrity Controls (Addressable)*

- Use TLS 1.2 or higher for all PHI transmission
- Implement message authentication codes (MAC)
- Use digital signatures for critical data

*Encryption (Addressable)*

```typescript
// PHI transmission encryption
async function transmitPHI(phi: PHIData, destination: string): Promise<void> {
  // Ensure TLS 1.2+ is used
  const httpsAgent = new https.Agent({
    minVersion: 'TLSv1.2',
    ciphers: 'TLS_AES_256_GCM_SHA384:TLS_CHACHA20_POLY1305_SHA256'
  });
  
  // Add digital signature
  const signature = await signData(JSON.stringify(phi));
  
  await axios.post(destination, {
    data: phi,
    signature
  }, {
    httpsAgent,
    headers: {
      'Content-Type': 'application/json',
      'X-PHI-Transmission': 'true'
    }
  });
  
  // Log transmission
  await logPHITransmission({
    destination,
    timestamp: new Date(),
    dataType: phi.type,
    patientId: phi.patientId
  });
}
```

### HIPAA Administrative Safeguards

**Security Management Process (§164.308(a)(1))**

*Risk Analysis (Required)*

- Conduct annual risk assessments
- Identify threats and vulnerabilities
- Assess current security measures
- Determine likelihood and impact of threats
- Document findings and remediation plans

*Risk Management (Required)*

- Implement security measures to reduce risks
- Document risk management decisions
- Regular security updates and patches
- Incident response procedures

*Sanction Policy (Required)*

```typescript
// Enforce sanctions for HIPAA violations
interface HIPAAViolation {
  violationId: string;
  userId: string;
  violationType: 'unauthorized_access' | 'improper_disclosure' | 'lack_of_safeguards';
  severity: 'low' | 'medium' | 'high' | 'critical';
  description: string;
  timestamp: Date;
  evidenceIds: string[];
}

async function handleHIPAAViolation(violation: HIPAAViolation): Promise<void> {
  // Log violation
  await logViolation(violation);
  
  // Notify compliance officer
  await notifyComplianceOfficer(violation);
  
  // Apply sanctions based on severity
  const sanctions = determineSanctions(violation.severity);
  await applySanctions(violation.userId, sanctions);
  
  // Require retraining
  await requireSecurityRetraining(violation.userId);
  
  // Document in personnel file
  await documentViolation(violation);
}
```

*Information System Activity Review (Required)*

```typescript
// Regular review of audit logs
async function reviewSystemActivity(): Promise<void> {
  const reviewPeriod = {
    start: getLastReviewDate(),
    end: new Date()
  };
  
  // Analyze audit logs
  const suspiciousActivities = await analyzeLogs(reviewPeriod);
  
  // Generate review report
  const report = await generateActivityReport({
    period: reviewPeriod,
    totalAccesses: await countPHIAccesses(reviewPeriod),
    suspiciousActivities,
    violations: await getViolations(reviewPeriod),
    emergencyAccesses: await getEmergencyAccesses(reviewPeriod)
  });
  
  // Send to security officer
  await sendReportToSecurityOfficer(report);
  
  // Update last review date
  await updateLastReviewDate(new Date());
}
```

**Workforce Security (§164.308(a)(3))**

*Authorization and Supervision (Addressable)*

```typescript
// Implement role-based access for PHI
interface HIPAARole {
  roleId: string;
  roleName: string;
  permissions: PHIPermission[];
  minimumNecessary: string[]; // Fields accessible under minimum necessary rule
}

interface PHIPermission {
  resourceType: string;
  actions: ('read' | 'write' | 'delete')[];
  conditions?: AccessCondition[];
}

// Enforce minimum necessary rule
async function accessPHIWithMinimumNecessary(
  userId: string,
  patientId: string,
  purpose: string
): Promise<Partial<PHIData>> {
  const userRole = await getUserRole(userId);
  const necessaryFields = determineNecessaryFields(userRole, purpose);
  
  // Return only necessary fields
  const fullData = await getPHIData(patientId);
  const minimumData = filterToNecessaryFields(fullData, necessaryFields);
  
  await logMinimumNecessaryAccess({
    userId,
    patientId,
    purpose,
    fieldsAccessed: necessaryFields,
    timestamp: new Date()
  });
  
  return minimumData;
}
```

*Workforce Clearance Procedure (Addressable)*

- Background checks before PHI access
- Security clearance levels
- Regular access reviews
- Termination procedures

*Termination Procedures (Addressable)*

```typescript
// Revoke access upon termination
async function terminateEmployeeAccess(userId: string): Promise<void> {
  // Immediately revoke all access
  await revokeAllAccess(userId);
  
  // Invalidate all sessions
  await invalidateUserSessions(userId);
  
  // Disable user account
  await disableUserAccount(userId);
  
  // Log termination
  await logAccessTermination({
    userId,
    timestamp: new Date(),
    reason: 'employment_termination'
  });
  
  // Notify security team
  await notifySecurityTeam({
    type: 'access_termination',
    userId,
    timestamp: new Date()
  });
  
  // Archive user's audit logs
  await archiveUserAuditLogs(userId);
}
```

### HIPAA Breach Notification Rule

**Breach Assessment**

```typescript
// Assess if incident constitutes a breach
interface BreachAssessment {
  incidentId: string;
  phiInvolved: boolean;
  numberOfIndividuals: number;
  typeOfPHI: string[];
  unauthorized: boolean;
  acquiredAccessedUsedDisclosed: boolean;
  riskOfHarm: 'low' | 'medium' | 'high';
  mitigatingFactors: string[];
}

async function assessBreach(incident: SecurityIncident): Promise<BreachAssessment> {
  const assessment: BreachAssessment = {
    incidentId: incident.id,
    phiInvolved: await containsPHI(incident),
    numberOfIndividuals: await countAffectedIndividuals(incident),
    typeOfPHI: await identifyPHITypes(incident),
    unauthorized: await isUnauthorized(incident),
    acquiredAccessedUsedDisclosed: await wasDataCompromised(incident),
    riskOfHarm: await assessRiskOfHarm(incident),
    mitigatingFactors: await identifyMitigatingFactors(incident)
  };
  
  return assessment;
}
```

**Notification Requirements**

```typescript
// HIPAA breach notification workflow
async function handleHIPAABreach(breach: BreachAssessment): Promise<void> {
  if (!breach.phiInvolved || breach.riskOfHarm === 'low') {
    // Not a reportable breach
    await documentBreachAssessment(breach);
    return;
  }
  
  // Notify affected individuals (within 60 days)
  if (breach.numberOfIndividuals > 0) {
    await notifyAffectedIndividuals(breach);
  }
  
  // Notify HHS (within 60 days for <500 individuals, immediately for 500+)
  if (breach.numberOfIndividuals >= 500) {
    await notifyHHSImmediately(breach);
    // Also notify media
    await notifyMedia(breach);
  } else {
    await scheduleHHSNotification(breach); // Annual notification
  }
  
  // Notify business associates if applicable
  await notifyBusinessAssociates(breach);
  
  // Document breach and response
  await documentBreachResponse(breach);
}
```

### Business Associate Agreements (BAA)

**BAA Requirements**

- Implement appropriate safeguards
- Report breaches to covered entity
- Ensure subcontractors have BAAs
- Return or destroy PHI at termination
- Make internal practices available for compliance review

```typescript
// Track BAA compliance
interface BusinessAssociate {
  id: string;
  name: string;
  baaSignedDate: Date;
  baaExpirationDate: Date;
  servicesProvided: string[];
  phiAccessLevel: 'full' | 'limited' | 'none';
  lastAuditDate: Date;
  complianceStatus: 'compliant' | 'non-compliant' | 'under-review';
}

async function monitorBAACompliance(): Promise<void> {
  const businessAssociates = await getAllBusinessAssociates();
  
  for (const ba of businessAssociates) {
    // Check BAA expiration
    if (isExpiringSoon(ba.baaExpirationDate, 90)) {
      await notifyBAAExpiration(ba);
    }
    
    // Schedule regular audits
    if (needsAudit(ba.lastAuditDate)) {
      await scheduleBAAudit(ba);
    }
    
    // Verify PHI access is still necessary
    await verifyPHIAccessNecessity(ba);
  }
}
```

## Data Backup and Recovery

### Backup Strategy

**3-2-1 Backup Rule**

- 3 copies of data
- 2 different storage media
- 1 offsite backup

**Backup Types**

- Full backups: Weekly
- Incremental backups: Daily
- Continuous backups: For critical systems

**Backup Encryption**

```typescript
// Encrypt backups before storage
async function createEncryptedBackup(data: any): Promise<void> {
  // Generate backup encryption key
  const backupKey = await generateBackupKey();
  
  // Encrypt data
  const encryptedData = await encryptData(JSON.stringify(data), backupKey);
  
  // Store encrypted backup
  await storeBackup({
    data: encryptedData,
    timestamp: new Date(),
    checksum: calculateChecksum(encryptedData)
  });
  
  // Store key separately (encrypted with master key)
  await storeBackupKey(backupKey);
  
  // Verify backup integrity
  await verifyBackupIntegrity();
}
```

### Disaster Recovery

**Recovery Time Objective (RTO)**

- Critical systems: < 1 hour
- Important systems: < 4 hours
- Standard systems: < 24 hours

**Recovery Point Objective (RPO)**

- Critical data: < 15 minutes
- Important data: < 1 hour
- Standard data: < 24 hours

**Recovery Testing**

- Test recovery procedures quarterly
- Document recovery steps
- Train staff on recovery procedures
- Maintain recovery runbooks

## Secure Data Deletion

### Data Sanitization Methods

**Overwriting**

- Use DoD 5220.22-M standard (3 passes minimum)
- Use cryptographic erasure for encrypted data
- Verify deletion completion

```typescript
// Secure file deletion
async function secureDelete(filePath: string): Promise<void> {
  const fileSize = await getFileSize(filePath);
  
  // Overwrite with random data (3 passes)
  for (let pass = 0; pass < 3; pass++) {
    const randomData = crypto.randomBytes(fileSize);
    await fs.writeFile(filePath, randomData);
    await fs.fsync(filePath);
  }
  
  // Final overwrite with zeros
  await fs.writeFile(filePath, Buffer.alloc(fileSize, 0));
  await fs.fsync(filePath);
  
  // Delete file
  await fs.unlink(filePath);
  
  // Log deletion
  await logSecureDeletion(filePath, new Date());
}
```

**Cryptographic Erasure**

- Delete encryption keys instead of data
- Faster for large datasets
- Renders data unrecoverable

```typescript
// Cryptographic erasure
async function cryptographicErasure(dataId: string): Promise<void> {
  // Delete encryption key
  await deleteEncryptionKey(dataId);
  
  // Mark data as deleted
  await markAsDeleted(dataId);
  
  // Schedule physical deletion
  await schedulePhysicalDeletion(dataId, 30); // 30 days
  
  // Log erasure
  await logCryptographicErasure(dataId, new Date());
}
```

### Physical Media Destruction

**Methods**

- Hard drives: Degaussing or physical destruction
- SSDs: Cryptographic erasure + physical destruction
- Optical media: Shredding or incineration
- Paper records: Cross-cut shredding

**Certificate of Destruction**

- Document all media destruction
- Maintain destruction logs
- Use certified destruction services
- Retain certificates for audit

## Monitoring and Alerting

### Security Monitoring

**Real-Time Monitoring**

```typescript
// Security event monitoring
interface SecurityEvent {
  eventId: string;
  type: 'authentication' | 'authorization' | 'data_access' | 'configuration_change';
  severity: 'info' | 'warning' | 'critical';
  userId?: string;
  ipAddress: string;
  timestamp: Date;
  details: any;
}

async function monitorSecurityEvents(): Promise<void> {
  // Set up event listeners
  eventBus.on('security_event', async (event: SecurityEvent) => {
    // Log event
    await logSecurityEvent(event);
    
    // Check for anomalies
    if (await isAnomalous(event)) {
      await triggerAlert(event);
    }
    
    // Update security metrics
    await updateSecurityMetrics(event);
  });
}
```

**Anomaly Detection**

- Multiple failed login attempts
- Access from unusual locations
- Large data exports
- Access to unusual resources
- Off-hours access
- Privilege escalation attempts

### Alerting

**Alert Priorities**

- Critical: Immediate response required (page on-call)
- High: Response within 1 hour
- Medium: Response within 4 hours
- Low: Review during business hours

```typescript
// Alert configuration
const alertRules = [
  {
    name: 'Multiple Failed Logins',
    condition: (events) => events.filter(e => e.type === 'failed_login').length >= 5,
    severity: 'high',
    action: 'lock_account'
  },
  {
    name: 'PHI Mass Export',
    condition: (events) => events.some(e => e.type === 'phi_export' && e.recordCount > 100),
    severity: 'critical',
    action: 'immediate_investigation'
  },
  {
    name: 'Unusual Access Time',
    condition: (event) => isOutsideBusinessHours(event.timestamp),
    severity: 'medium',
    action: 'log_and_review'
  }
];
```

## Compliance Auditing

### Audit Preparation

**Documentation Required**

- Security policies and procedures
- Risk assessments
- Audit logs
- Incident reports
- Training records
- Business associate agreements
- Data processing agreements
- Breach notification records

### Continuous Compliance

```typescript
// Automated compliance checks
async function runComplianceChecks(): Promise<ComplianceReport> {
  const checks = {
    encryption: await verifyEncryptionCompliance(),
    accessControls: await verifyAccessControls(),
    auditLogs: await verifyAuditLogRetention(),
    backups: await verifyBackupCompliance(),
    training: await verifyTrainingCompliance(),
    baa: await verifyBAACompliance()
  };
  
  const report = generateComplianceReport(checks);
  
  if (report.hasIssues) {
    await notifyComplianceTeam(report);
  }
  
  return report;
}
```

## References

- NIST SP 800-175B: Guideline for Using Cryptographic Standards
- NIST SP 800-53: Security and Privacy Controls
- OWASP Cryptographic Storage Cheat Sheet
- HHS HIPAA Security Rule
- GDPR Articles 32-34 (Security and Breach Notification)
- ISO/IEC 27001: Information Security Management
- PCI DSS: Payment Card Industry Data Security Standard

## Last Updated

November 2024
