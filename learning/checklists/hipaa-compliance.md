# HIPAA Compliance Checklist

Use this checklist to ensure your application meets HIPAA (Health Insurance Portability and Accountability Act) requirements when handling Protected Health Information (PHI).

## Overview

HIPAA compliance requires implementing Administrative, Physical, and Technical Safeguards to protect PHI. This checklist covers the essential requirements for software applications handling PHI.

**Important**: This checklist provides guidance but does not constitute legal advice. Consult with HIPAA compliance experts and legal counsel for your specific situation.

## 1. Administrative Safeguards (§164.308)

### 1.1 Security Management Process (Required)

- [ ] Risk analysis conducted and documented
- [ ] Risk management strategy implemented
- [ ] Sanction policy for security violations established
- [ ] Information system activity review process in place
- [ ] Security incidents tracked and reviewed regularly
- [ ] Annual risk assessment scheduled and performed
- [ ] Risk assessment documentation maintained

### 1.2 Assigned Security Responsibility (Required)

- [ ] Security Official designated
- [ ] Security Official has authority and resources
- [ ] Security responsibilities documented
- [ ] Security Official contact information available
- [ ] Backup Security Official designated

### 1.3 Workforce Security (Required)

- [ ] Authorization and supervision procedures for PHI access
- [ ] Workforce clearance procedures implemented
- [ ] Termination procedures for access removal
- [ ] Access authorization documented per user
- [ ] Background checks performed (where appropriate)
- [ ] User access reviewed periodically

### 1.4 Information Access Management (Required)

- [ ] Access authorization policies established
- [ ] Access establishment procedures documented
- [ ] Access modification procedures documented
- [ ] Minimum necessary standard enforced
- [ ] Role-based access control (RBAC) implemented
- [ ] Access reviews conducted regularly
- [ ] Privileged access monitored

### 1.5 Security Awareness and Training (Required)

- [ ] Security training program established
- [ ] Security reminders provided periodically
- [ ] Protection from malicious software training
- [ ] Log-in monitoring training
- [ ] Password management training
- [ ] Training completion documented
- [ ] Annual security training conducted
- [ ] New employee security training within 30 days

### 1.6 Security Incident Procedures (Required)

- [ ] Incident response plan documented
- [ ] Incident identification procedures established
- [ ] Incident reporting procedures established
- [ ] Incident response procedures established
- [ ] Incident mitigation procedures established
- [ ] Incident documentation procedures established
- [ ] Incident response team identified
- [ ] Incident response drills conducted

### 1.7 Contingency Plan (Required)

- [ ] Data backup plan established
- [ ] Disaster recovery plan established
- [ ] Emergency mode operation plan established
- [ ] Testing and revision procedures established
- [ ] Applications and data criticality analysis performed
- [ ] Backup frequency defined and implemented
- [ ] Backup restoration tested regularly
- [ ] Business continuity plan documented

### 1.8 Evaluation (Required)

- [ ] Periodic technical and non-technical evaluation performed
- [ ] Evaluation schedule established (at least annually)
- [ ] Evaluation results documented
- [ ] Corrective actions tracked and implemented
- [ ] Compliance gaps identified and addressed

### 1.9 Business Associate Agreements (Required)

- [ ] All Business Associates identified
- [ ] Business Associate Agreements (BAAs) executed
- [ ] BAAs include required provisions
- [ ] BAA compliance monitored
- [ ] Subcontractor BAAs required
- [ ] BAA templates maintained and updated
- [ ] BAA renewal process established

## 2. Physical Safeguards (§164.310)

### 2.1 Facility Access Controls (Required)

- [ ] Facility security plan established
- [ ] Access control and validation procedures
- [ ] Visitor access procedures and logging
- [ ] Maintenance records for physical security
- [ ] Physical access to servers restricted
- [ ] Data center security measures in place
- [ ] Badge/key card access system implemented
- [ ] Security cameras installed (where appropriate)

### 2.2 Workstation Use (Required)

- [ ] Workstation use policies established
- [ ] Workstation security policies documented
- [ ] Screen lock policies enforced
- [ ] Clean desk policies implemented
- [ ] Workstation positioning considered (privacy)
- [ ] Workstation access restricted

### 2.3 Workstation Security (Required)

- [ ] Physical safeguards for workstations implemented
- [ ] Workstation theft prevention measures
- [ ] Workstation disposal procedures established
- [ ] Encryption on workstations enforced
- [ ] Mobile device security policies established

### 2.4 Device and Media Controls (Required)

- [ ] Device and media disposal procedures
- [ ] Media re-use procedures (sanitization)
- [ ] Accountability procedures for device movement
- [ ] Data backup and storage procedures
- [ ] Secure disposal/destruction of PHI-containing media
- [ ] Media sanitization before disposal or re-use
- [ ] Hardware disposal tracked and documented

## 3. Technical Safeguards (§164.312)

### 3.1 Access Control (Required)

#### 3.1.1 Unique User Identification (Required)

- [ ] Unique user IDs assigned to each user
- [ ] No shared user accounts
- [ ] User ID format standardized
- [ ] User ID assignment process documented
- [ ] Terminated user IDs disabled immediately

#### 3.1.2 Emergency Access Procedure (Required)

- [ ] Emergency access procedures documented
- [ ] Break-glass accounts established
- [ ] Emergency access logged and monitored
- [ ] Emergency access reviewed regularly
- [ ] Emergency access justification required

#### 3.1.3 Automatic Logoff (Addressable)

- [ ] Automatic session timeout implemented
- [ ] Timeout duration appropriate (typically 15-30 minutes)
- [ ] Timeout applies to all PHI access points
- [ ] Re-authentication required after timeout
- [ ] Timeout configuration documented

#### 3.1.4 Encryption and Decryption (Addressable)

- [ ] PHI encrypted at rest (AES-256 or equivalent)
- [ ] PHI encrypted in transit (TLS 1.2+ or equivalent)
- [ ] Encryption key management implemented
- [ ] Encryption algorithms documented
- [ ] Encryption implementation tested
- [ ] Database encryption enabled
- [ ] File system encryption enabled
- [ ] Backup encryption enabled

### 3.2 Audit Controls (Required)

- [ ] Audit logging implemented for PHI access
- [ ] Audit logs capture: user ID, timestamp, action, resource
- [ ] Audit logs are tamper-proof (append-only)
- [ ] Audit log integrity verified (checksums, signatures)
- [ ] Audit logs retained for 6 years minimum
- [ ] Audit log review process established
- [ ] Audit log review conducted regularly
- [ ] Automated audit log analysis implemented
- [ ] Audit log alerts configured for suspicious activity
- [ ] Audit logs backed up securely

### 3.3 Integrity Controls (Addressable)

- [ ] Mechanisms to ensure PHI is not improperly altered
- [ ] Data integrity verification implemented
- [ ] Checksums or digital signatures used
- [ ] Version control for PHI modifications
- [ ] Unauthorized modification detection
- [ ] Data validation on input and output

### 3.4 Person or Entity Authentication (Required)

- [ ] User identity verification before PHI access
- [ ] Strong authentication mechanisms implemented
- [ ] Multi-factor authentication (MFA) implemented or planned
- [ ] Password complexity requirements enforced
- [ ] Password expiration policies established
- [ ] Account lockout after failed attempts
- [ ] Authentication logs maintained
- [ ] Biometric authentication (where appropriate)

### 3.5 Transmission Security (Required)

- [ ] PHI transmission encryption (TLS 1.2+)
- [ ] Secure protocols used (HTTPS, SFTP, etc.)
- [ ] Insecure protocols disabled (HTTP, FTP, Telnet)
- [ ] VPN for remote PHI access
- [ ] Email encryption for PHI transmission
- [ ] Transmission integrity controls implemented
- [ ] Secure file transfer mechanisms

## 4. Software-Specific Technical Requirements

### 4.1 Encryption Implementation

- [ ] AES-256 encryption for PHI at rest
- [ ] TLS 1.2 or higher for PHI in transit
- [ ] TLS 1.0 and 1.1 disabled
- [ ] Strong cipher suites configured
- [ ] Weak cipher suites disabled
- [ ] Encryption key length adequate (256-bit minimum)
- [ ] Encryption libraries up to date
- [ ] Encryption implementation tested and verified

### 4.2 Authentication and Authorization

- [ ] Strong password requirements (length, complexity)
- [ ] Password hashing with secure algorithm (bcrypt, Argon2)
- [ ] Multi-factor authentication available
- [ ] Role-based access control (RBAC) implemented
- [ ] Principle of least privilege enforced
- [ ] Authorization checks on all PHI access
- [ ] Session management secure
- [ ] Token-based authentication secure

### 4.3 Audit Trail Implementation

- [ ] Comprehensive audit logging for all PHI access
- [ ] Audit logs include: user, timestamp, action, resource, result
- [ ] Create, read, update, delete operations logged
- [ ] Authentication events logged (success and failure)
- [ ] Authorization failures logged
- [ ] Configuration changes logged
- [ ] Administrative actions logged
- [ ] Audit logs stored securely
- [ ] Audit logs tamper-proof (append-only, signed)
- [ ] Audit log retention: 6 years minimum
- [ ] Audit log backup and archival procedures

### 4.4 Data Retention and Disposal

- [ ] Data retention policy defined
- [ ] Retention periods comply with HIPAA (6 years minimum)
- [ ] Automated data retention enforcement
- [ ] Secure data disposal procedures
- [ ] Data deletion verification
- [ ] Backup retention policy defined
- [ ] Archive storage secure and encrypted

### 4.5 Secure Data Transmission

- [ ] HTTPS enforced for all web traffic
- [ ] API endpoints use TLS 1.2+
- [ ] Certificate validation implemented
- [ ] Certificate pinning (mobile apps)
- [ ] Secure WebSocket connections (WSS)
- [ ] Email encryption for PHI (S/MIME, PGP)
- [ ] File transfer encryption (SFTP, FTPS)

### 4.6 Emergency Access Procedures

- [ ] Break-glass accounts for emergency access
- [ ] Emergency access requires justification
- [ ] Emergency access logged and monitored
- [ ] Emergency access reviewed post-incident
- [ ] Emergency access procedures documented
- [ ] Emergency access tested periodically

### 4.7 Minimum Necessary Standard

- [ ] Access limited to minimum PHI needed
- [ ] Role-based access implements minimum necessary
- [ ] Query results filtered to minimum necessary
- [ ] API responses include only necessary PHI
- [ ] UI displays only necessary PHI
- [ ] Minimum necessary documented per role

## 5. PHI Handling Requirements

### 5.1 PHI Identification

- [ ] All PHI elements identified and documented
- [ ] PHI includes: names, addresses, dates, phone numbers, email, SSN, medical record numbers, health plan numbers, account numbers, biometric identifiers, photos, IP addresses (if linked to PHI)
- [ ] De-identification procedures established (if applicable)
- [ ] Limited data sets defined (if applicable)

### 5.2 PHI Protection

- [ ] PHI encrypted at rest
- [ ] PHI encrypted in transit
- [ ] PHI access logged
- [ ] PHI not exposed in URLs
- [ ] PHI not exposed in logs
- [ ] PHI not exposed in error messages
- [ ] PHI not exposed in analytics
- [ ] PHI not exposed in client-side code
- [ ] PHI sanitized before display (where appropriate)

### 5.3 PHI Access Controls

- [ ] Authentication required for PHI access
- [ ] Authorization enforced for PHI access
- [ ] Access based on role and need
- [ ] Access reviews conducted regularly
- [ ] Access revoked upon termination
- [ ] Access modification process documented

## 6. Breach Notification Requirements (§164.400-414)

### 6.1 Breach Detection

- [ ] Breach detection mechanisms implemented
- [ ] Security monitoring and alerting configured
- [ ] Incident detection procedures established
- [ ] Breach assessment criteria defined
- [ ] Breach investigation procedures documented

### 6.2 Breach Assessment

- [ ] Risk assessment process for breaches
- [ ] Breach severity classification
- [ ] Harm assessment methodology
- [ ] Breach documentation procedures
- [ ] Breach assessment timeline defined

### 6.3 Breach Notification Procedures

- [ ] Individual notification procedures (60 days)
- [ ] HHS notification procedures (60 days)
- [ ] Media notification procedures (500+ individuals)
- [ ] Notification templates prepared
- [ ] Notification content requirements documented
- [ ] Notification delivery methods defined
- [ ] Notification tracking procedures

### 6.4 Breach Response

- [ ] Breach containment procedures
- [ ] Breach mitigation procedures
- [ ] Breach remediation procedures
- [ ] Post-breach review procedures
- [ ] Lessons learned documentation
- [ ] Corrective action implementation

## 7. Business Associate Requirements

### 7.1 Business Associate Identification

- [ ] All Business Associates identified
- [ ] Business Associate list maintained
- [ ] Subcontractors identified
- [ ] Business Associate risk assessment conducted

### 7.2 Business Associate Agreements

- [ ] BAAs executed with all Business Associates
- [ ] BAAs include all required provisions:
  - [ ] Permitted uses and disclosures
  - [ ] Safeguards obligation
  - [ ] Subcontractor requirements
  - [ ] Breach notification obligation
  - [ ] Termination provisions
  - [ ] Compliance obligations
  - [ ] Audit rights
- [ ] BAA templates maintained
- [ ] BAA renewal process established
- [ ] BAA compliance monitoring

## 8. Documentation and Policies

### 8.1 Required Policies

- [ ] Privacy Policy published and accessible
- [ ] Security Policy documented
- [ ] Incident Response Policy documented
- [ ] Breach Notification Policy documented
- [ ] Access Control Policy documented
- [ ] Audit Policy documented
- [ ] Data Retention and Disposal Policy documented
- [ ] Business Continuity Policy documented
- [ ] Workforce Training Policy documented

### 8.2 Documentation Requirements

- [ ] All policies and procedures documented
- [ ] Documentation retained for 6 years minimum
- [ ] Documentation version controlled
- [ ] Documentation review process established
- [ ] Documentation accessible to workforce
- [ ] Documentation updates tracked

### 8.3 Record Retention

- [ ] Policies retained for 6 years
- [ ] Audit logs retained for 6 years
- [ ] Training records retained for 6 years
- [ ] Incident reports retained for 6 years
- [ ] Risk assessments retained for 6 years
- [ ] BAAs retained for 6 years after termination

## 9. Testing and Validation

### 9.1 Security Testing

- [ ] Penetration testing conducted
- [ ] Vulnerability scanning performed
- [ ] Security code review conducted
- [ ] Encryption implementation tested
- [ ] Authentication mechanisms tested
- [ ] Authorization controls tested
- [ ] Audit logging tested

### 9.2 Compliance Testing

- [ ] HIPAA compliance audit conducted
- [ ] Access controls tested
- [ ] Audit trail completeness verified
- [ ] Encryption verified
- [ ] Breach notification procedures tested
- [ ] Disaster recovery tested
- [ ] Business continuity tested

### 9.3 Ongoing Monitoring

- [ ] Security monitoring implemented
- [ ] Compliance monitoring implemented
- [ ] Audit log review scheduled
- [ ] Access review scheduled
- [ ] Vulnerability scanning scheduled
- [ ] Compliance assessment scheduled (annually)

## 10. Compliance Verification

### 10.1 Self-Assessment

- [ ] HIPAA Security Rule self-assessment completed
- [ ] HIPAA Privacy Rule self-assessment completed
- [ ] Breach Notification Rule self-assessment completed
- [ ] Gaps identified and documented
- [ ] Remediation plan created
- [ ] Remediation progress tracked

### 10.2 Third-Party Assessment

- [ ] Third-party HIPAA audit considered
- [ ] Compliance certification obtained (if applicable)
- [ ] Assessment findings documented
- [ ] Corrective actions implemented

### 10.3 Ongoing Compliance

- [ ] Annual risk assessment scheduled
- [ ] Annual security training scheduled
- [ ] Annual policy review scheduled
- [ ] Quarterly access reviews scheduled
- [ ] Monthly audit log reviews scheduled
- [ ] Continuous security monitoring implemented

## 11. Incident Response and Breach Management

### 11.1 Incident Response Plan

- [ ] Incident response team identified
- [ ] Incident response procedures documented
- [ ] Incident classification criteria defined
- [ ] Incident escalation procedures established
- [ ] Incident communication plan prepared
- [ ] Incident response drills conducted

### 11.2 Breach Management

- [ ] Breach response procedures documented
- [ ] Breach assessment process defined
- [ ] Breach notification templates prepared
- [ ] Breach notification timelines documented
- [ ] Breach remediation procedures established
- [ ] Post-breach review process defined

## Final Verification

- [ ] All Administrative Safeguards implemented
- [ ] All Physical Safeguards implemented
- [ ] All Technical Safeguards implemented
- [ ] All software-specific requirements met
- [ ] PHI properly protected
- [ ] Breach notification procedures in place
- [ ] Business Associate Agreements executed
- [ ] Documentation complete and retained
- [ ] Testing and validation completed
- [ ] Compliance verified
- [ ] Ongoing monitoring established
- [ ] Annual compliance review scheduled

## Notes

- HIPAA compliance is an ongoing process, not a one-time achievement
- Consult with HIPAA compliance experts and legal counsel
- Document all compliance efforts thoroughly
- Conduct regular risk assessments and audits
- Stay informed about HIPAA updates and guidance
- Train workforce regularly on HIPAA requirements
- Implement defense-in-depth security approach
- Monitor and respond to security incidents promptly
- Review and update policies and procedures regularly

## Resources

- HHS HIPAA Website: <https://www.hhs.gov/hipaa>
- HIPAA Security Rule: 45 CFR §164.308-316
- HIPAA Privacy Rule: 45 CFR §164.500-534
- Breach Notification Rule: 45 CFR §164.400-414
- HHS Security Risk Assessment Tool
- NIST Cybersecurity Framework
- HITRUST CSF (Common Security Framework)

**Disclaimer**: This checklist provides general guidance and does not constitute legal advice. Consult with qualified HIPAA compliance professionals and legal counsel for your specific situation.
