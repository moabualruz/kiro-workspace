# HIPAA Access Control Templates

## Overview

These templates provide HIPAA-compliant access control implementations for all supported backend languages. They satisfy the HIPAA Security Rule §164.312(a) Access Control requirement, which mandates implementing technical policies and procedures for electronic information systems that maintain electronic protected health information to allow access only to those persons or software programs that have been granted access rights.

## HIPAA Access Control Requirements

### Required Implementation Specifications (§164.312(a))

1. **Unique User Identification (Required)**: Assign a unique name and/or number for identifying and tracking user identity
   - No shared accounts
   - Each user must have unique credentials
   - User identity must be traceable in all PHI access

2. **Emergency Access Procedure (Required)**: Establish procedures for obtaining necessary electronic protected health information during an emergency
   - Break-glass access for emergencies
   - Emergency access must be logged
   - Temporary elevated privileges
   - Post-emergency review required

3. **Automatic Logoff (Addressable)**: Implement electronic procedures that terminate an electronic session after a predetermined time of inactivity
   - Session timeout after inactivity
   - Configurable timeout periods
   - Force re-authentication after timeout

4. **Encryption and Decryption (Addressable)**: Implement a mechanism to encrypt and decrypt electronic protected health information
   - Encrypt PHI at rest
   - Encrypt PHI in transit
   - Secure key management
   - Key rotation procedures

### Role-Based Access Control (RBAC)

Implement role-based access control to enforce the minimum necessary standard:

**Common Roles**:

- **Admin**: Full system access, user management, configuration
- **Provider**: Access to patient PHI for treatment purposes
- **Staff**: Limited access to specific PHI fields for administrative tasks
- **Patient**: Access to own PHI only
- **Auditor**: Read-only access to audit logs

**Permission Matrix Example**:

| Role | View PHI | Create PHI | Update PHI | Delete PHI | Export PHI | Manage Users |
|------|----------|------------|------------|------------|------------|--------------|
| Admin | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Provider | ✓ | ✓ | ✓ | ✗ | ✓ | ✗ |
| Staff | Limited | Limited | Limited | ✗ | ✗ | ✗ |
| Patient | Own only | ✗ | Own only | ✗ | Own only | ✗ |
| Auditor | Logs only | ✗ | ✗ | ✗ | ✗ | ✗ |

### Minimum Necessary Standard

Access must be limited to the minimum necessary PHI to accomplish the intended purpose:

- **Field-Level Access**: Control access to specific PHI fields
- **Purpose-Based Access**: Grant access based on legitimate purpose
- **Time-Limited Access**: Temporary access that expires
- **Context-Aware Access**: Consider user role, location, time of day

## Template Structure

Each language template includes:

### Core Components

1. **AccessControl Interface**: Defines the contract for access control
2. **User Model**: Represents users with unique identifiers
3. **Role Model**: Defines roles and permissions
4. **Permission Model**: Granular permissions for PHI access
5. **Session Manager**: Handles session timeout and automatic logoff
6. **Emergency Access**: Break-glass access with audit trail
7. **Encryption Service**: PHI encryption/decryption with key management

### Access Control Entry Fields

```
- userId: Unique user identifier (UUID)
- username: Unique username
- roles: List of assigned roles
- permissions: Granular permissions
- sessionId: Current session identifier
- sessionExpiry: Session expiration timestamp
- lastActivity: Last activity timestamp
- mfaEnabled: Multi-factor authentication status
- emergencyAccess: Emergency access flag
```

## Usage Examples

### Checking Access Permission

```
// Check if user can view patient PHI
if (accessControl.hasPermission(userId, "VIEW_PHI", patientId)) {
  // Allow access
  auditLogger.logPhiAccess(...);
  return patientData;
} else {
  // Deny access
  auditLogger.logAccessDenied(...);
  throw new UnauthorizedException();
}
```

### Emergency Access (Break-Glass)

```
// Grant emergency access
accessControl.grantEmergencyAccess(
  userId: "provider-123",
  reason: "Patient in critical condition, regular provider unavailable",
  duration: Duration(hours: 2),
  approver: "supervisor-456"
);

// Emergency access is automatically logged
// Post-emergency review is required
```

### Session Management

```
// Create session with timeout
session = accessControl.createSession(
  userId: "user-123",
  timeout: Duration(minutes: 30)
);

// Extend session on activity
accessControl.extendSession(sessionId);

// Session automatically expires after inactivity
// User must re-authenticate
```

### Role Assignment

```
// Assign role to user
accessControl.assignRole(
  userId: "user-123",
  role: Role.PROVIDER,
  assignedBy: "admin-456",
  effectiveDate: DateTime.now(),
  expiryDate: DateTime.now().add(Duration(days: 365))
);

// Role assignment is logged in audit trail
```

## Implementation Guidelines

### 1. Unique User Identification

Every user must have a unique identifier:

```
- Use UUIDs for user IDs
- Enforce unique usernames
- No shared accounts
- Link all actions to specific user ID
```

### 2. Password Requirements

Implement strong password policies:

```
- Minimum 12 characters
- Mix of uppercase, lowercase, numbers, symbols
- Password history (prevent reuse of last 10 passwords)
- Password expiration (90 days)
- Account lockout after failed attempts
```

### 3. Multi-Factor Authentication (MFA)

Require MFA for PHI access:

```
- Time-based one-time passwords (TOTP)
- SMS verification codes
- Hardware tokens
- Biometric authentication
```

### 4. Session Timeout

Implement automatic logoff:

```
- Default timeout: 15-30 minutes of inactivity
- Configurable per role
- Warning before timeout
- Secure session storage
- Session invalidation on logout
```

### 5. Emergency Access

Implement break-glass procedures:

```
- Require justification/reason
- Temporary elevated privileges
- Automatic audit logging
- Supervisor notification
- Post-emergency review
- Time-limited access
```

### 6. Encryption

Encrypt PHI at rest and in transit:

```
- AES-256 encryption for data at rest
- TLS 1.2+ for data in transit
- Secure key storage (HSM or key vault)
- Key rotation every 90 days
- Separate keys per tenant/organization
```

## Common Access Control Patterns

### Pattern 1: Attribute-Based Access Control (ABAC)

Grant access based on attributes:

```
if (user.role == "PROVIDER" && 
    user.department == patient.department &&
    user.location == patient.location &&
    currentTime.isBusinessHours()) {
  // Grant access
}
```

### Pattern 2: Relationship-Based Access

Grant access based on relationships:

```
if (user.role == "PROVIDER" && 
    patient.assignedProviders.contains(user.id)) {
  // Grant access to assigned patients only
}
```

### Pattern 3: Purpose-Based Access

Grant access based on stated purpose:

```
accessRequest = {
  userId: "provider-123",
  patientId: "patient-456",
  purpose: "TREATMENT",
  requestedFields: ["diagnosis", "medications"]
};

if (accessControl.validatePurpose(accessRequest)) {
  // Grant access for stated purpose
}
```

## Testing Access Control

### Unit Tests

- Test permission checks for each role
- Test session timeout logic
- Test emergency access procedures
- Test encryption/decryption
- Test password validation

### Integration Tests

- Test end-to-end access control flow
- Test session management across requests
- Test role assignment and revocation
- Test emergency access with audit logging

### Security Tests

- Test for privilege escalation vulnerabilities
- Test for session fixation attacks
- Test for brute force protection
- Test for SQL injection in access control queries
- Test encryption key security

## Compliance Checklist

- [ ] Unique user identification implemented (no shared accounts)
- [ ] Strong password policy enforced
- [ ] Multi-factor authentication available
- [ ] Role-based access control (RBAC) implemented
- [ ] Minimum necessary access enforced
- [ ] Session timeout configured (15-30 minutes)
- [ ] Automatic logoff on inactivity
- [ ] Emergency access (break-glass) procedures implemented
- [ ] Emergency access is logged and reviewed
- [ ] PHI encrypted at rest (AES-256)
- [ ] PHI encrypted in transit (TLS 1.2+)
- [ ] Encryption key management implemented
- [ ] Key rotation procedures in place
- [ ] All access attempts logged (success and failure)
- [ ] Access control changes logged
- [ ] Regular access reviews conducted

## Language-Specific Templates

- **Kotlin**: `access-control.kt` - Coroutines, sealed classes, Spring Security integration
- **PHP**: `AccessControl.php` - Symfony Security integration, session management
- **Rust**: `access_control.rs` - Strong type safety, async/await, JWT tokens
- **Go**: `access_control.go` - Goroutines, middleware patterns, JWT tokens
- **TypeScript**: `access-control.ts` - NestJS Guards, JWT strategy, decorators
- **Python**: `access_control.py` - FastAPI dependencies, JWT tokens, async
- **Java**: `AccessControl.java` - Spring Security, JWT tokens, annotations
- **Dart**: `access_control.dart` - Flutter integration, secure storage, JWT tokens

## Placeholder Replacement

When using these templates, replace:

- `{{ProjectName}}`: Your project name in PascalCase
- `{{project_name}}`: Your project name in snake_case
- `{{project-name}}`: Your project name in kebab-case
- `{{JWT_SECRET}}`: Your JWT signing secret
- `{{ENCRYPTION_KEY}}`: Your PHI encryption key
- `{{SESSION_TIMEOUT}}`: Session timeout in minutes

## References

- HIPAA Security Rule §164.312(a) - Access Control
- HIPAA Security Rule §164.312(a)(1) - Unique User Identification
- HIPAA Security Rule §164.312(a)(2)(i) - Emergency Access Procedure
- HIPAA Security Rule §164.312(a)(2)(iii) - Automatic Logoff
- HIPAA Security Rule §164.312(a)(2)(iv) - Encryption and Decryption
- NIST SP 800-53: Security and Privacy Controls
- OWASP Authentication Cheat Sheet
