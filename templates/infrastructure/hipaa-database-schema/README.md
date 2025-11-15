# HIPAA-Compliant Database Schema Templates

## Overview

These templates provide HIPAA-compliant database schemas for PostgreSQL, MySQL, SQL Server, and MongoDB. They implement encryption at rest, audit trails, access logging, and breach detection mechanisms required by HIPAA Security Rule.

## HIPAA Database Requirements

### Data Protection (§164.312(a)(2)(iv))

- **Encryption at Rest**: All PHI must be encrypted using AES-256
- **Encrypted Columns**: Sensitive PHI fields must be encrypted
- **Key Management**: Encryption keys must be securely stored and rotated
- **Data Minimization**: Store only necessary PHI

### Audit Controls (§164.312(b))

- **Audit Trail Tables**: Track all PHI access and modifications
- **Access Log Tables**: Record who accessed what data and when
- **Immutable Logs**: Audit logs cannot be modified or deleted
- **6-Year Retention**: Audit logs must be retained for at least 6 years

### Integrity Controls (§164.312(c)(1))

- **Data Integrity**: Prevent unauthorized alteration or destruction
- **Checksums**: Verify data has not been tampered with
- **Version Control**: Track changes to PHI over time

### Breach Detection

- **Unusual Access Patterns**: Detect bulk exports, after-hours access
- **Failed Access Attempts**: Track and alert on suspicious activity
- **Automated Alerts**: Notify security team of potential breaches

## Schema Components

### 1. Encrypted PHI Tables

Tables storing PHI with encrypted columns:

```sql
-- Patient table with encrypted PHI
CREATE TABLE patients (
  id UUID PRIMARY KEY,
  -- Non-PHI fields (not encrypted)
  patient_number VARCHAR(50) UNIQUE NOT NULL,
  created_at TIMESTAMP NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
  
  -- Encrypted PHI fields (stored as bytea/varbinary)
  first_name_encrypted BYTEA NOT NULL,
  last_name_encrypted BYTEA NOT NULL,
  date_of_birth_encrypted BYTEA NOT NULL,
  ssn_encrypted BYTEA,
  email_encrypted BYTEA,
  phone_encrypted BYTEA,
  address_encrypted BYTEA,
  
  -- Encryption metadata
  encryption_key_version INT NOT NULL DEFAULT 1,
  encrypted_at TIMESTAMP NOT NULL DEFAULT NOW()
);
```

### 2. Audit Trail Tables

Track all changes to PHI:

```sql
CREATE TABLE audit_logs (
  id UUID PRIMARY KEY,
  timestamp TIMESTAMP NOT NULL DEFAULT NOW(),
  user_id VARCHAR(255) NOT NULL,
  user_role VARCHAR(50) NOT NULL,
  patient_id UUID,
  action VARCHAR(50) NOT NULL, -- VIEW, CREATE, UPDATE, DELETE, EXPORT
  resource_type VARCHAR(100),
  resource_id VARCHAR(255),
  ip_address VARCHAR(45) NOT NULL,
  user_agent TEXT,
  result VARCHAR(20) NOT NULL, -- SUCCESS, FAILURE
  error_code VARCHAR(50),
  phi_fields JSONB, -- Array of accessed fields
  description TEXT,
  previous_hash VARCHAR(64),
  entry_hash VARCHAR(64) NOT NULL,
  
  -- Indexes for common queries
  INDEX idx_audit_user (user_id, timestamp),
  INDEX idx_audit_patient (patient_id, timestamp),
  INDEX idx_audit_action (action, timestamp),
  INDEX idx_audit_result (result, timestamp)
);
```

### 3. Access Log Tables

Detailed access logging:

```sql
CREATE TABLE access_logs (
  id UUID PRIMARY KEY,
  timestamp TIMESTAMP NOT NULL DEFAULT NOW(),
  user_id VARCHAR(255) NOT NULL,
  session_id VARCHAR(255),
  patient_id UUID,
  access_type VARCHAR(50) NOT NULL, -- READ, WRITE, EXPORT
  fields_accessed JSONB,
  purpose VARCHAR(255), -- TREATMENT, PAYMENT, OPERATIONS
  ip_address VARCHAR(45) NOT NULL,
  location VARCHAR(255),
  duration_ms INT,
  
  INDEX idx_access_user (user_id, timestamp),
  INDEX idx_access_patient (patient_id, timestamp),
  INDEX idx_access_type (access_type, timestamp)
);
```

### 4. User Authentication Tables

Secure user credentials:

```sql
CREATE TABLE users (
  id UUID PRIMARY KEY,
  username VARCHAR(255) UNIQUE NOT NULL,
  password_hash VARCHAR(255) NOT NULL,
  salt VARCHAR(255) NOT NULL,
  mfa_enabled BOOLEAN NOT NULL DEFAULT FALSE,
  mfa_secret VARCHAR(255),
  account_locked BOOLEAN NOT NULL DEFAULT FALSE,
  failed_login_attempts INT NOT NULL DEFAULT 0,
  last_login TIMESTAMP,
  password_expiry TIMESTAMP NOT NULL,
  created_at TIMESTAMP NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
  
  INDEX idx_username (username)
);

CREATE TABLE user_roles (
  user_id UUID NOT NULL REFERENCES users(id),
  role VARCHAR(50) NOT NULL,
  assigned_by UUID NOT NULL REFERENCES users(id),
  assigned_at TIMESTAMP NOT NULL DEFAULT NOW(),
  expires_at TIMESTAMP,
  
  PRIMARY KEY (user_id, role)
);
```

### 5. Data Retention Tables

Automated retention policy enforcement:

```sql
CREATE TABLE retention_policies (
  id UUID PRIMARY KEY,
  table_name VARCHAR(255) NOT NULL,
  retention_years INT NOT NULL DEFAULT 6,
  last_cleanup TIMESTAMP,
  created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE TABLE deleted_records (
  id UUID PRIMARY KEY,
  original_table VARCHAR(255) NOT NULL,
  original_id UUID NOT NULL,
  deleted_at TIMESTAMP NOT NULL DEFAULT NOW(),
  deleted_by UUID NOT NULL REFERENCES users(id),
  reason VARCHAR(255),
  encrypted_data BYTEA, -- Encrypted backup of deleted record
  
  INDEX idx_deleted_table (original_table, deleted_at)
);
```

### 6. Breach Detection Tables

Track suspicious activity:

```sql
CREATE TABLE security_alerts (
  id UUID PRIMARY KEY,
  alert_type VARCHAR(100) NOT NULL, -- BULK_EXPORT, AFTER_HOURS, FAILED_ACCESS
  severity VARCHAR(20) NOT NULL, -- LOW, MEDIUM, HIGH, CRITICAL
  user_id VARCHAR(255),
  patient_id UUID,
  description TEXT NOT NULL,
  detected_at TIMESTAMP NOT NULL DEFAULT NOW(),
  acknowledged BOOLEAN NOT NULL DEFAULT FALSE,
  acknowledged_by UUID REFERENCES users(id),
  acknowledged_at TIMESTAMP,
  
  INDEX idx_alerts_type (alert_type, detected_at),
  INDEX idx_alerts_severity (severity, acknowledged)
);
```

## Database-Specific Implementations

### PostgreSQL

- Use `pgcrypto` extension for encryption functions
- Use `BYTEA` type for encrypted columns
- Use `JSONB` for flexible field storage
- Use triggers for automatic audit logging

### MySQL

- Use `AES_ENCRYPT()` and `AES_DECRYPT()` functions
- Use `VARBINARY` type for encrypted columns
- Use `JSON` type for flexible field storage
- Use triggers for automatic audit logging

### SQL Server

- Use `EncryptByKey()` and `DecryptByKey()` functions
- Use `VARBINARY(MAX)` for encrypted columns
- Use `NVARCHAR(MAX)` with JSON for flexible storage
- Use triggers for automatic audit logging

### MongoDB

- Use field-level encryption with MongoDB 4.2+
- Use encrypted collections
- Use change streams for audit logging
- Use TTL indexes for retention policies

## Migration Scripts

### Adding HIPAA Compliance to Existing Schema

```sql
-- 1. Add encryption columns
ALTER TABLE patients 
  ADD COLUMN first_name_encrypted BYTEA,
  ADD COLUMN encryption_key_version INT DEFAULT 1;

-- 2. Migrate existing data (encrypt in application)
-- Run application script to encrypt existing data

-- 3. Drop unencrypted columns
ALTER TABLE patients DROP COLUMN first_name;

-- 4. Create audit tables
-- Run audit table creation scripts

-- 5. Add triggers for automatic auditing
CREATE TRIGGER audit_patient_changes
  AFTER INSERT OR UPDATE OR DELETE ON patients
  FOR EACH ROW EXECUTE FUNCTION log_patient_change();
```

## Encryption Implementation Examples

### PostgreSQL with pgcrypto

```sql
-- Enable pgcrypto extension
CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- Encrypt data
INSERT INTO patients (id, first_name_encrypted)
VALUES (
  gen_random_uuid(),
  pgp_sym_encrypt('John', '{{ENCRYPTION_KEY}}')
);

-- Decrypt data
SELECT 
  id,
  pgp_sym_decrypt(first_name_encrypted, '{{ENCRYPTION_KEY}}') AS first_name
FROM patients;
```

### Application-Level Encryption (Recommended)

```typescript
// Encrypt before storing
const encrypted = await encryptPhi(patientData.firstName);
await db.query(
  'INSERT INTO patients (id, first_name_encrypted) VALUES ($1, $2)',
  [patientId, encrypted]
);

// Decrypt after retrieving
const result = await db.query(
  'SELECT first_name_encrypted FROM patients WHERE id = $1',
  [patientId]
);
const decrypted = await decryptPhi(result.rows[0].first_name_encrypted);
```

## Automated Breach Detection Queries

### Detect Bulk Exports

```sql
-- Alert on users exporting more than 100 records in 1 hour
INSERT INTO security_alerts (id, alert_type, severity, user_id, description)
SELECT 
  gen_random_uuid(),
  'BULK_EXPORT',
  'HIGH',
  user_id,
  'User exported ' || COUNT(*) || ' records in 1 hour'
FROM access_logs
WHERE access_type = 'EXPORT'
  AND timestamp > NOW() - INTERVAL '1 hour'
GROUP BY user_id
HAVING COUNT(*) > 100;
```

### Detect After-Hours Access

```sql
-- Alert on PHI access outside business hours (6 AM - 8 PM)
INSERT INTO security_alerts (id, alert_type, severity, user_id, description)
SELECT 
  gen_random_uuid(),
  'AFTER_HOURS',
  'MEDIUM',
  user_id,
  'PHI accessed at ' || timestamp
FROM access_logs
WHERE (EXTRACT(HOUR FROM timestamp) < 6 OR EXTRACT(HOUR FROM timestamp) > 20)
  AND timestamp > NOW() - INTERVAL '24 hours';
```

### Detect Failed Access Attempts

```sql
-- Alert on multiple failed access attempts
INSERT INTO security_alerts (id, alert_type, severity, user_id, description)
SELECT 
  gen_random_uuid(),
  'FAILED_ACCESS',
  'HIGH',
  user_id,
  'User had ' || COUNT(*) || ' failed access attempts'
FROM audit_logs
WHERE result = 'FAILURE'
  AND timestamp > NOW() - INTERVAL '1 hour'
GROUP BY user_id
HAVING COUNT(*) > 5;
```

## Compliance Checklist

- [ ] All PHI columns are encrypted at rest (AES-256)
- [ ] Encryption keys are stored securely (not in database)
- [ ] Audit trail table captures all PHI access
- [ ] Access log table records detailed access information
- [ ] User authentication uses strong password hashing
- [ ] MFA support is available
- [ ] Retention policies are defined and enforced
- [ ] Deleted records are backed up before deletion
- [ ] Breach detection queries are scheduled
- [ ] Security alerts are monitored and acknowledged
- [ ] Database backups are encrypted
- [ ] Database access is restricted and logged
- [ ] Triggers automatically log changes
- [ ] Indexes optimize audit queries

## References

- HIPAA Security Rule §164.312(a)(2)(iv) - Encryption and Decryption
- HIPAA Security Rule §164.312(b) - Audit Controls
- HIPAA Security Rule §164.312(c)(1) - Integrity Controls
- HIPAA Security Rule §164.316(b)(2)(i) - Retention Requirements
- NIST SP 800-111: Guide to Storage Encryption Technologies
