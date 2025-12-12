# HIPAA Audit Logger Templates

## Overview

These templates provide HIPAA-compliant audit logging implementations for all supported backend languages. They satisfy the HIPAA Security Rule §164.312(b) Audit Controls requirement, which mandates implementing hardware, software, and/or procedural mechanisms that record and examine activity in information systems that contain or use electronic protected health information (ePHI).

## HIPAA Audit Log Requirements

### Required Elements (§164.312(b))

Every audit log entry for PHI access must include:

1. **Who**: User ID, role, and authentication method
2. **What**: Specific PHI accessed (patient ID, record type, fields viewed)
3. **When**: Timestamp (with timezone)
4. **Where**: Source IP address, device identifier, location
5. **Action**: Operation performed (view, create, update, delete, export)
6. **Result**: Success or failure, error codes if applicable

### Additional Security Events to Log

- **Authentication Events**: Login, logout, failed login attempts, password changes, MFA events
- **Authorization Events**: Permission changes, role assignments, access denials
- **System Events**: Configuration changes, security setting modifications, backup operations
- **Data Events**: Bulk exports, data deletions, encryption key operations

### Retention Requirements

- **Minimum**: 6 years from date of creation or last use (§164.316(b)(2)(i))
- **Recommended**: 7 years to account for discovery period in legal proceedings
- Implement automated archival and deletion after retention period

### Tamper-Proof Requirements

Audit logs must be protected against unauthorized modification or deletion:

- **Append-Only Storage**: Logs can only be added, never modified or deleted
- **Cryptographic Checksums**: Each log entry includes a hash chain linking to previous entries
- **Immutable Storage**: Use write-once-read-many (WORM) storage or blockchain-like structures
- **Access Controls**: Strict permissions limiting who can read audit logs
- **Integrity Verification**: Regular checks to detect tampering

## Template Structure

Each language template includes:

### Core Components

1. **AuditLogger Interface/Trait**: Defines the contract for audit logging
2. **AuditLogEntry Model**: Structured data for each log entry
3. **AuditLogRepository**: Persistence layer for audit logs
4. **Tamper-Proof Implementation**: Hash chain or cryptographic verification
5. **Query API**: Methods for searching and reporting on audit logs

### Audit Log Entry Fields

```
- id: Unique identifier (UUID)
- timestamp: ISO 8601 timestamp with timezone
- userId: User who performed the action
- userRole: Role of the user at time of action
- patientId: Patient whose PHI was accessed (if applicable)
- action: Type of operation (VIEW, CREATE, UPDATE, DELETE, EXPORT)
- resourceType: Type of PHI (MedicalRecord, Prescription, LabResult, etc.)
- resourceId: Specific resource identifier
- ipAddress: Source IP address
- userAgent: Browser/client information
- location: Geographic location (if available)
- result: SUCCESS or FAILURE
- errorCode: Error code if action failed
- phiFields: Specific PHI fields accessed (array)
- previousHash: Hash of previous log entry (for tamper detection)
- entryHash: Hash of current entry
```

## Usage Examples

### Logging PHI Access

```
// When a provider views a patient's medical record
auditLogger.logPhiAccess({
  userId: "provider-123",
  userRole: "PHYSICIAN",
  patientId: "patient-456",
  action: "VIEW",
  resourceType: "MedicalRecord",
  resourceId: "record-789",
  phiFields: ["diagnosis", "medications", "allergies"],
  ipAddress: "192.168.1.100",
  result: "SUCCESS"
});
```

### Logging Authentication Events

```
// When a user logs in
auditLogger.logAuthentication({
  userId: "user-123",
  action: "LOGIN",
  authMethod: "PASSWORD_MFA",
  ipAddress: "192.168.1.100",
  result: "SUCCESS"
});

// When login fails
auditLogger.logAuthentication({
  userId: "user-123",
  action: "LOGIN_FAILED",
  authMethod: "PASSWORD",
  ipAddress: "192.168.1.100",
  result: "FAILURE",
  errorCode: "INVALID_PASSWORD"
});
```

### Logging System Events

```
// When security configuration changes
auditLogger.logSystemEvent({
  userId: "admin-123",
  action: "CONFIG_CHANGE",
  resourceType: "SecuritySettings",
  description: "Updated password policy: minimum length 12 characters",
  ipAddress: "192.168.1.100",
  result: "SUCCESS"
});
```

## Common Audit Log Queries

### Access by User

Find all PHI access by a specific user within a date range:

```sql
SELECT * FROM audit_logs
WHERE user_id = 'provider-123'
  AND action IN ('VIEW', 'CREATE', 'UPDATE', 'DELETE', 'EXPORT')
  AND timestamp BETWEEN '2024-01-01' AND '2024-12-31'
ORDER BY timestamp DESC;
```

### Access by Patient

Find all access to a specific patient's PHI:

```sql
SELECT * FROM audit_logs
WHERE patient_id = 'patient-456'
  AND timestamp BETWEEN '2024-01-01' AND '2024-12-31'
ORDER BY timestamp DESC;
```

### Failed Access Attempts

Detect suspicious activity (multiple failed access attempts):

```sql
SELECT user_id, COUNT(*) as failed_attempts
FROM audit_logs
WHERE result = 'FAILURE'
  AND action LIKE '%ACCESS%'
  AND timestamp > NOW() - INTERVAL '1 hour'
GROUP BY user_id
HAVING COUNT(*) > 5;
```

### Bulk Exports

Track large data exports that may indicate a breach:

```sql
SELECT * FROM audit_logs
WHERE action = 'EXPORT'
  AND timestamp > NOW() - INTERVAL '24 hours'
ORDER BY timestamp DESC;
```

### After-Hours Access

Detect access outside normal business hours:

```sql
SELECT * FROM audit_logs
WHERE action IN ('VIEW', 'EXPORT')
  AND (EXTRACT(HOUR FROM timestamp) < 6 OR EXTRACT(HOUR FROM timestamp) > 20)
  AND timestamp > NOW() - INTERVAL '7 days'
ORDER BY timestamp DESC;
```

## Implementation Guidelines

### 1. Separate Audit Database

Store audit logs in a separate database from application data:

- Prevents accidental deletion during application data operations
- Allows different backup and retention policies
- Enables stricter access controls
- Facilitates compliance audits

### 2. Asynchronous Logging

Use message queues or background workers to avoid performance impact:

- Log entries are queued and processed asynchronously
- Application performance is not affected by audit logging
- Ensures logs are written even if application crashes

### 3. Encryption at Rest

Encrypt audit logs at rest:

- Use AES-256 encryption for stored logs
- Protect against unauthorized access to log files
- Encrypt backups and archives

### 4. Access Controls

Limit who can read audit logs:

- Only security officers and compliance staff should have access
- Implement role-based access control (RBAC)
- Log all access to audit logs (meta-auditing)

### 5. Regular Integrity Checks

Verify audit log integrity regularly:

- Check hash chains for tampering
- Verify cryptographic checksums
- Alert on any integrity violations

### 6. Automated Reporting

Generate regular audit reports:

- Daily summary of PHI access
- Weekly suspicious activity report
- Monthly compliance report
- Quarterly access review by patient

## Language-Specific Templates

- **Kotlin**: `audit-logger.kt` - Uses coroutines for async logging, sealed classes for events
- **PHP**: `AuditLogger.php` - PSR-3 compatible, Doctrine ORM integration
- **Rust**: `audit_logger.rs` - Tokio async, SQLx for database, strong type safety
- **Go**: `audit_logger.go` - Goroutines for async, GORM integration
- **TypeScript**: `audit-logger.ts` - Promise-based async, TypeORM integration
- **Python**: `audit_logger.py` - AsyncIO support, SQLAlchemy integration
- **Java**: `AuditLogger.java` - CompletableFuture for async, JPA integration
- **Dart**: `audit_logger.dart` - Future-based async, Drift integration

## Placeholder Replacement

When using these templates, replace the following placeholders:

- `{{ProjectName}}`: Your project name in PascalCase
- `{{project_name}}`: Your project name in snake_case
- `{{project-name}}`: Your project name in kebab-case
- `{{DATABASE_URL}}`: Your audit database connection string
- `{{ENCRYPTION_KEY}}`: Your encryption key for sensitive fields

## Testing Audit Logging

### Unit Tests

- Test log entry creation with all required fields
- Test hash chain generation and verification
- Test query methods return correct results
- Test tamper detection identifies modified logs

### Integration Tests

- Test async logging completes successfully
- Test database persistence and retrieval
- Test encryption and decryption of sensitive fields
- Test retention policy enforcement

### Compliance Tests

- Verify all PHI access is logged
- Verify all required fields are present
- Verify logs are immutable
- Verify retention period is enforced

## Compliance Checklist

- [ ] All PHI access is logged with required fields (who, what, when, where, action)
- [ ] Authentication events are logged (login, logout, failures)
- [ ] System security events are logged (config changes, permission changes)
- [ ] Logs are stored in append-only, tamper-proof format
- [ ] Logs are encrypted at rest
- [ ] Logs are retained for at least 6 years
- [ ] Access to audit logs is restricted and logged
- [ ] Regular integrity checks are performed
- [ ] Audit reports are generated regularly
- [ ] Suspicious activity alerts are configured

## References

- HIPAA Security Rule §164.312(b) - Audit Controls
- HIPAA Security Rule §164.316(b)(2)(i) - Retention Requirements
- HHS Audit Protocol: <https://www.hhs.gov/hipaa/for-professionals/compliance-enforcement/audit/protocol/index.html>
- NIST SP 800-92: Guide to Computer Security Log Management
