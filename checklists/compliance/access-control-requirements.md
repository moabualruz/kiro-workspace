# Access Control Requirements Checklist

Use this checklist to ensure your application implements comprehensive access controls for security and compliance across all domains.

## Overview

Access control is a fundamental security principle required by all compliance frameworks. It ensures that only authorized users can access systems and data, and only perform actions they are permitted to perform.

**Key Principles**:

- **Authentication**: Verify user identity
- **Authorization**: Grant appropriate permissions
- **Least Privilege**: Minimum access necessary
- **Separation of Duties**: Prevent conflicts of interest
- **Need-to-Know**: Access based on business need

## 1. User Authentication

### 1.1 User Identification

- [ ] Unique user IDs for each user
- [ ] No shared or generic accounts
- [ ] User ID format standardized
- [ ] User ID assignment process documented

### 1.2 Password Requirements

- [ ] Minimum password length: 12 characters (14+ recommended)
- [ ] Password complexity requirements (uppercase, lowercase, numbers, special characters)
- [ ] Password history: prevent reuse of last 10+ passwords
- [ ] Password expiration: 90 days maximum (or risk-based)
- [ ] Password hashing: Argon2, bcrypt, or PBKDF2
- [ ] No default passwords
- [ ] Password change on first login

### 1.3 Multi-Factor Authentication (MFA)

- [ ] MFA required for all remote access
- [ ] MFA required for privileged accounts
- [ ] MFA required for access to sensitive data
- [ ] MFA methods: authenticator app, hardware token, biometric
- [ ] SMS-based MFA avoided (phishing risk)
- [ ] MFA bypass procedures documented (emergency access)

### 1.4 Account Lockout

- [ ] Account lockout after failed login attempts (5-10 attempts)
- [ ] Lockout duration: 30 minutes minimum
- [ ] Lockout reset procedures documented
- [ ] Lockout events logged

### 1.5 Session Management

- [ ] Session timeout: 15-30 minutes of inactivity
- [ ] Absolute session timeout: 8-12 hours
- [ ] Re-authentication required after timeout
- [ ] Secure session token generation
- [ ] Session tokens transmitted securely (HTTPS only)
- [ ] Session tokens not exposed in URLs

## 2. Authorization and Access Control

### 2.1 Role-Based Access Control (RBAC)

- [ ] Roles defined based on job functions
- [ ] Permissions assigned to roles, not individual users
- [ ] Users assigned to appropriate roles
- [ ] Role hierarchy implemented (if applicable)
- [ ] Role assignments documented

### 2.2 Least Privilege

- [ ] Users granted minimum access necessary
- [ ] Default deny policy (deny all, allow by exception)
- [ ] Privilege escalation requires approval
- [ ] Temporary elevated access time-limited
- [ ] Privileged access logged and monitored

### 2.3 Separation of Duties

- [ ] Conflicting duties identified
- [ ] Conflicting duties separated
- [ ] Compensating controls for exceptions
- [ ] Separation of duties enforced technically

### 2.4 Need-to-Know

- [ ] Access based on business need
- [ ] Access justification required
- [ ] Access approval process documented
- [ ] Access requests logged

## 3. Access Provisioning and Deprovisioning

### 3.1 User Onboarding

- [ ] Access request process documented
- [ ] Manager approval required
- [ ] Access granted based on role
- [ ] Access provisioning within 24 hours
- [ ] Access provisioning logged

### 3.2 Access Modification

- [ ] Access change request process
- [ ] Manager approval for access changes
- [ ] Access modifications logged
- [ ] Access modifications reviewed

### 3.3 User Offboarding

- [ ] Access revocation upon termination
- [ ] Access revoked within 24 hours (immediately for high-risk)
- [ ] All accounts disabled/deleted
- [ ] All access credentials revoked
- [ ] Company assets returned
- [ ] Offboarding checklist completed

### 3.4 Inactive Accounts

- [ ] Inactive account policy (90 days recommended)
- [ ] Inactive accounts automatically disabled
- [ ] Inactive account review process
- [ ] Inactive accounts logged

## 4. Access Reviews

### 4.1 Regular Access Reviews

- [ ] Access reviews conducted quarterly (minimum annually)
- [ ] All user access reviewed
- [ ] Privileged access reviewed more frequently (monthly/quarterly)
- [ ] Inappropriate access identified and removed
- [ ] Access review results documented
- [ ] Access review findings remediated

### 4.2 Privileged Access Reviews

- [ ] Privileged accounts identified
- [ ] Privileged access reviewed monthly or quarterly
- [ ] Privileged access justification verified
- [ ] Unnecessary privileged access removed

### 4.3 Third-Party Access Reviews

- [ ] Third-party access identified
- [ ] Third-party access reviewed regularly
- [ ] Third-party access time-limited
- [ ] Third-party access revoked when no longer needed

## 5. Privileged Access Management

### 5.1 Privileged Accounts

- [ ] Privileged accounts identified (admin, root, superuser)
- [ ] Privileged accounts limited to necessary personnel
- [ ] Privileged accounts require MFA
- [ ] Privileged account activity logged and monitored
- [ ] Privileged accounts not used for routine tasks

### 5.2 Administrative Access

- [ ] Separate admin accounts from regular user accounts
- [ ] Admin access requires justification
- [ ] Admin access time-limited where possible
- [ ] Admin access logged and monitored
- [ ] Admin access reviewed regularly

### 5.3 Emergency Access (Break-Glass)

- [ ] Emergency access procedures documented
- [ ] Emergency accounts secured (sealed envelope, password vault)
- [ ] Emergency access requires justification
- [ ] Emergency access logged and monitored
- [ ] Emergency access reviewed post-incident
- [ ] Emergency access credentials changed after use

## 6. Remote Access

### 6.1 Remote Access Controls

- [ ] VPN required for remote access
- [ ] MFA required for remote access
- [ ] Remote access limited to authorized users
- [ ] Remote access logged and monitored
- [ ] Remote access policy documented

### 6.2 Third-Party Remote Access

- [ ] Third-party remote access requires approval
- [ ] Third-party remote access time-limited
- [ ] Third-party remote access monitored
- [ ] Third-party remote access revoked when complete

## 7. Physical Access Controls

### 7.1 Facility Access

- [ ] Physical access controls (badge readers, locks)
- [ ] Visitor access procedures
- [ ] Visitor logs maintained
- [ ] Physical access reviews conducted

### 7.2 Data Center Access

- [ ] Data center access restricted
- [ ] Data center access logged
- [ ] Data center access monitored (cameras)
- [ ] Data center access reviewed regularly

## 8. Application Access Controls

### 8.1 Application-Level Authorization

- [ ] Authorization checks on all sensitive operations
- [ ] Authorization enforced server-side (not client-side only)
- [ ] Direct object reference protection
- [ ] Insecure direct object references prevented

### 8.2 API Access Controls

- [ ] API authentication required
- [ ] API authorization enforced
- [ ] API rate limiting implemented
- [ ] API access logged

### 8.3 Database Access Controls

- [ ] Database access restricted to authorized users/applications
- [ ] Database access uses least privilege
- [ ] Database access logged
- [ ] Direct database access limited

## 9. Monitoring and Logging

### 9.1 Access Logging

- [ ] All access attempts logged (success and failure)
- [ ] Authentication events logged
- [ ] Authorization failures logged
- [ ] Privileged access logged
- [ ] Access logs protected from tampering
- [ ] Access logs retained per compliance requirements

### 9.2 Access Monitoring

- [ ] Real-time monitoring of access events
- [ ] Alerts for suspicious access patterns
- [ ] Alerts for failed login attempts
- [ ] Alerts for privilege escalation
- [ ] Alerts for after-hours access

### 9.3 Access Reporting

- [ ] Regular access reports generated
- [ ] Reports include access patterns, failures, privileged access
- [ ] Reports reviewed by management
- [ ] Reports used for access reviews

## 10. Compliance-Specific Requirements

### 10.1 HIPAA

- [ ] Unique user identification (§164.312(a)(2)(i))
- [ ] Emergency access procedures (§164.312(a)(2)(ii))
- [ ] Automatic logoff (§164.312(a)(2)(iii))
- [ ] Encryption and decryption (§164.312(a)(2)(iv))

### 10.2 GDPR

- [ ] Access controls for personal data
- [ ] Access based on need-to-know
- [ ] Access logging for accountability

### 10.3 PCI DSS

- [ ] Unique IDs (Requirement 8.2.1)
- [ ] MFA for remote access (Requirement 8.3)
- [ ] Access based on need-to-know (Requirement 7)

### 10.4 SOC 2

- [ ] Logical access controls (CC6)
- [ ] User identification and authentication
- [ ] Authorization and access reviews

### 10.5 ISO 27001

- [ ] Access control policy (A.9.1.1)
- [ ] User access management (A.9.2)
- [ ] User responsibilities (A.9.3)
- [ ] System and application access control (A.9.4)

## Final Verification

- [ ] Authentication implemented
- [ ] Authorization implemented
- [ ] Least privilege enforced
- [ ] Separation of duties enforced
- [ ] Access provisioning/deprovisioning procedures
- [ ] Access reviews conducted
- [ ] Privileged access managed
- [ ] Remote access secured
- [ ] Physical access controlled
- [ ] Application access controls implemented
- [ ] Monitoring and logging implemented
- [ ] Compliance requirements met

## Resources

- NIST SP 800-53: Security and Privacy Controls
- NIST SP 800-63B: Digital Identity Guidelines (Authentication)
- OWASP Authentication Cheat Sheet
- OWASP Authorization Cheat Sheet
- CIS Controls: Access Control Management

**Disclaimer**: This checklist provides general guidance. Consult with security and compliance professionals for your specific situation.
