# Data Encryption Requirements Checklist

Use this checklist to ensure your application implements appropriate encryption for data at rest and in transit across all domains.

## Overview

Data encryption is a fundamental security control required by most compliance frameworks (HIPAA, GDPR, SOC 2, ISO 27001, PCI DSS, FERPA, etc.). Encryption protects sensitive data from unauthorized access, both when stored and when transmitted over networks.

**Key Concepts**:

- **Encryption at Rest**: Protecting data stored on disk, databases, backups
- **Encryption in Transit**: Protecting data transmitted over networks
- **Key Management**: Secure generation, storage, rotation, and destruction of encryption keys
- **Algorithm Selection**: Using industry-standard, proven encryption algorithms

**Important**: This checklist provides guidance but does not constitute legal or security advice. Consult with security and compliance experts for your specific requirements.

## 1. Encryption at Rest

### 1.1 Data Classification

- [ ] Sensitive data identified and classified
- [ ] Encryption requirements defined per data classification
- [ ] Data inventory maintained
- [ ] Data flows documented
- [ ] Evidence: Data classification policy, data inventory

### 1.2 Database Encryption

- [ ] Database encryption enabled (Transparent Data Encryption or equivalent)
- [ ] Encryption algorithm: AES-256 or stronger
- [ ] Encryption applied to all sensitive data columns
- [ ] Encryption keys stored separately from encrypted data
- [ ] Database backups encrypted
- [ ] Evidence: Database encryption configuration, encryption verification

### 1.3 File System Encryption

- [ ] File system encryption enabled (BitLocker, LUKS, FileVault, etc.)
- [ ] Encryption algorithm: AES-256 or stronger
- [ ] Full disk encryption for servers storing sensitive data
- [ ] Full disk encryption for workstations accessing sensitive data
- [ ] Encryption keys protected
- [ ] Evidence: File system encryption configuration

### 1.4 Application-Level Encryption

- [ ] Sensitive fields encrypted at application level
- [ ] Encryption algorithm: AES-256 or stronger
- [ ] Encryption mode: GCM (Galois/Counter Mode) or CBC with HMAC
- [ ] Initialization vectors (IVs) unique and random
- [ ] Encryption keys managed securely
- [ ] Evidence: Application encryption implementation, code reviews

### 1.5 Backup Encryption

- [ ] All backups encrypted
- [ ] Encryption algorithm: AES-256 or stronger
- [ ] Backup encryption keys managed separately
- [ ] Backup restoration tested with encryption
- [ ] Offsite backups encrypted
- [ ] Evidence: Backup encryption configuration, restoration tests

### 1.6 Cloud Storage Encryption

- [ ] Cloud storage encryption enabled (server-side encryption)
- [ ] Customer-managed encryption keys (CMEK) used where possible
- [ ] Encryption algorithm: AES-256 or stronger
- [ ] Encryption verified for all storage buckets/containers
- [ ] Evidence: Cloud storage encryption configuration

### 1.7 Mobile Device Encryption

- [ ] Mobile device encryption enforced
- [ ] Device encryption verified before access to sensitive data
- [ ] Encryption algorithm: AES-256 or stronger
- [ ] Remote wipe capability for lost/stolen devices
- [ ] Evidence: Mobile device management (MDM) policies, encryption verification

### 1.8 Removable Media Encryption

- [ ] Removable media encryption required
- [ ] Encryption enforced through policy and technical controls
- [ ] Encryption algorithm: AES-256 or stronger
- [ ] Unencrypted removable media blocked
- [ ] Evidence: Removable media policy, encryption enforcement

## 2. Encryption in Transit

### 2.1 Web Traffic Encryption

- [ ] HTTPS enforced for all web traffic
- [ ] TLS 1.2 or higher required
- [ ] TLS 1.0 and 1.1 disabled
- [ ] SSL disabled
- [ ] Strong cipher suites configured
- [ ] Weak cipher suites disabled (RC4, DES, 3DES, MD5, SHA1)
- [ ] Perfect Forward Secrecy (PFS) enabled
- [ ] HTTP Strict Transport Security (HSTS) enabled
- [ ] Certificate validation enforced
- [ ] Evidence: TLS configuration, SSL Labs test results

### 2.2 API Traffic Encryption

- [ ] All API endpoints use HTTPS
- [ ] TLS 1.2 or higher required
- [ ] API keys transmitted securely
- [ ] OAuth tokens transmitted securely
- [ ] Certificate pinning implemented (mobile apps)
- [ ] Evidence: API security configuration, penetration test results

### 2.3 Database Connection Encryption

- [ ] Database connections encrypted (TLS/SSL)
- [ ] TLS 1.2 or higher required
- [ ] Certificate validation enforced
- [ ] Unencrypted database connections blocked
- [ ] Evidence: Database connection configuration

### 2.4 Email Encryption

- [ ] Email encryption for sensitive data (S/MIME, PGP, or TLS)
- [ ] TLS enforced for email transmission (STARTTLS)
- [ ] Email encryption policy documented
- [ ] Email encryption training provided
- [ ] Evidence: Email encryption configuration, policy

### 2.5 File Transfer Encryption

- [ ] Secure file transfer protocols used (SFTP, FTPS, HTTPS)
- [ ] Insecure protocols disabled (FTP, Telnet)
- [ ] File transfer encryption verified
- [ ] Evidence: File transfer configuration

### 2.6 VPN Encryption

- [ ] VPN encryption for remote access
- [ ] Strong VPN protocols (IKEv2, OpenVPN, WireGuard)
- [ ] Weak VPN protocols disabled (PPTP)
- [ ] VPN encryption algorithm: AES-256 or stronger
- [ ] Evidence: VPN configuration

### 2.7 Internal Network Encryption

- [ ] Encryption for sensitive data on internal networks
- [ ] Network segmentation to reduce encryption requirements
- [ ] Encryption for wireless networks (WPA3 or WPA2-Enterprise)
- [ ] Evidence: Network encryption configuration

## 3. Encryption Algorithms and Standards

### 3.1 Symmetric Encryption

- [ ] Algorithm: AES-256 (Advanced Encryption Standard)
- [ ] Mode: GCM (Galois/Counter Mode) or CBC with HMAC
- [ ] Key size: 256 bits minimum
- [ ] Initialization vectors (IVs) unique and random
- [ ] No use of deprecated algorithms (DES, 3DES, RC4, Blowfish)
- [ ] Evidence: Encryption implementation documentation

### 3.2 Asymmetric Encryption

- [ ] Algorithm: RSA 2048-bit minimum (4096-bit recommended) or ECC 256-bit minimum
- [ ] No use of deprecated algorithms (RSA < 2048-bit)
- [ ] Public key infrastructure (PKI) implemented
- [ ] Evidence: PKI documentation, certificate policies

### 3.3 Hashing

- [ ] Algorithm: SHA-256 or stronger (SHA-384, SHA-512, SHA-3)
- [ ] No use of deprecated algorithms (MD5, SHA-1)
- [ ] Salted hashing for passwords (bcrypt, Argon2, PBKDF2)
- [ ] Evidence: Hashing implementation documentation

### 3.4 Digital Signatures

- [ ] Algorithm: RSA 2048-bit minimum or ECDSA 256-bit minimum
- [ ] Hash algorithm: SHA-256 or stronger
- [ ] Digital signatures for critical data integrity
- [ ] Evidence: Digital signature implementation

## 4. Key Management

### 4.1 Key Generation

- [ ] Cryptographically secure random number generator (CSRNG) used
- [ ] Key generation follows industry standards (NIST SP 800-133)
- [ ] Key strength appropriate for algorithm (AES-256, RSA-2048+)
- [ ] Key generation logged
- [ ] Evidence: Key generation procedures, implementation

### 4.2 Key Storage

- [ ] Encryption keys stored separately from encrypted data
- [ ] Keys stored in hardware security module (HSM) or key management service (KMS)
- [ ] Keys encrypted when stored (key encryption keys)
- [ ] Key storage access restricted
- [ ] Key storage access logged
- [ ] Evidence: Key storage configuration, access controls

### 4.3 Key Distribution

- [ ] Secure key distribution mechanisms
- [ ] Keys transmitted encrypted
- [ ] Key distribution logged
- [ ] Key distribution access restricted
- [ ] Evidence: Key distribution procedures

### 4.4 Key Rotation

- [ ] Key rotation policy established
- [ ] Key rotation frequency defined (annually minimum, quarterly recommended)
- [ ] Automated key rotation implemented
- [ ] Key rotation tested
- [ ] Old keys retained for decryption of historical data
- [ ] Evidence: Key rotation policy, rotation logs

### 4.5 Key Backup and Recovery

- [ ] Key backup procedures established
- [ ] Key backups encrypted
- [ ] Key backups stored securely
- [ ] Key recovery procedures documented
- [ ] Key recovery tested
- [ ] Evidence: Key backup procedures, recovery tests

### 4.6 Key Destruction

- [ ] Secure key destruction procedures
- [ ] Keys destroyed when no longer needed
- [ ] Key destruction verified
- [ ] Key destruction logged
- [ ] Evidence: Key destruction procedures, destruction logs

### 4.7 Key Access Controls

- [ ] Role-based access control for key access
- [ ] Principle of least privilege enforced
- [ ] Separation of duties for key management
- [ ] Key access requires authentication and authorization
- [ ] Key access logged and monitored
- [ ] Evidence: Key access controls, access logs

## 5. Certificate Management

### 5.1 Certificate Issuance

- [ ] Certificates issued by trusted Certificate Authority (CA)
- [ ] Internal CA for internal certificates
- [ ] Certificate signing requests (CSRs) generated securely
- [ ] Certificate issuance process documented
- [ ] Evidence: Certificate issuance procedures, CA documentation

### 5.2 Certificate Validation

- [ ] Certificate validation enforced
- [ ] Certificate expiration checked
- [ ] Certificate revocation checked (CRL or OCSP)
- [ ] Certificate chain validation
- [ ] Hostname verification
- [ ] Evidence: Certificate validation configuration

### 5.3 Certificate Renewal

- [ ] Certificate expiration monitoring
- [ ] Automated certificate renewal (Let's Encrypt, ACME protocol)
- [ ] Certificate renewal procedures documented
- [ ] Certificate renewal tested
- [ ] Evidence: Certificate renewal procedures, monitoring alerts

### 5.4 Certificate Revocation

- [ ] Certificate revocation procedures established
- [ ] Revoked certificates added to CRL or OCSP
- [ ] Certificate revocation communicated
- [ ] Evidence: Certificate revocation procedures

## 6. Compliance-Specific Requirements

### 6.1 HIPAA

- [ ] PHI encrypted at rest (addressable)
- [ ] PHI encrypted in transit (addressable)
- [ ] Encryption implementation documented
- [ ] Encryption or equivalent alternative implemented
- [ ] Evidence: HIPAA encryption documentation

### 6.2 GDPR

- [ ] Personal data encrypted where appropriate
- [ ] Encryption as part of privacy by design
- [ ] Encryption considered in data protection impact assessments (DPIAs)
- [ ] Evidence: GDPR encryption documentation, DPIAs

### 6.3 PCI DSS

- [ ] Cardholder data encrypted at rest (Requirement 3.4)
- [ ] Cardholder data encrypted in transit (Requirement 4.2)
- [ ] Strong cryptography (AES-256, RSA-2048+, TLS 1.2+)
- [ ] Encryption keys managed securely (Requirement 3.5, 3.6)
- [ ] Evidence: PCI DSS encryption documentation, QSA validation

### 6.4 SOC 2

- [ ] Encryption for confidential information
- [ ] Encryption documented in system description
- [ ] Encryption controls tested
- [ ] Evidence: SOC 2 encryption documentation, audit evidence

### 6.5 ISO 27001

- [ ] Cryptography policy established (A.10.1.1)
- [ ] Key management procedures (A.10.1.2)
- [ ] Encryption implementation documented
- [ ] Evidence: ISO 27001 cryptography policy, procedures

### 6.6 FERPA

- [ ] Education records encrypted where appropriate
- [ ] Encryption as part of data security measures
- [ ] Evidence: FERPA encryption documentation

## 7. Testing and Validation

### 7.1 Encryption Testing

- [ ] Encryption implementation tested
- [ ] Encryption algorithms verified
- [ ] Encryption key strength verified
- [ ] Encryption coverage verified (all sensitive data)
- [ ] Penetration testing includes encryption validation
- [ ] Evidence: Test results, penetration test reports

### 7.2 Vulnerability Scanning

- [ ] TLS/SSL configuration scanned (SSL Labs, testssl.sh)
- [ ] Weak cipher suites identified and disabled
- [ ] Certificate validation tested
- [ ] Evidence: Scan results, remediation records

### 7.3 Code Review

- [ ] Encryption implementation code reviewed
- [ ] Secure coding practices verified
- [ ] Hardcoded keys identified and removed
- [ ] Evidence: Code review records, static analysis results

## 8. Monitoring and Maintenance

### 8.1 Encryption Monitoring

- [ ] Encryption status monitored
- [ ] Encryption failures detected and alerted
- [ ] Unencrypted data transmission detected
- [ ] Evidence: Monitoring configuration, alerts

### 8.2 Algorithm Updates

- [ ] Encryption algorithms reviewed regularly
- [ ] Deprecated algorithms identified and replaced
- [ ] New threats and vulnerabilities monitored
- [ ] Encryption standards updated as needed
- [ ] Evidence: Algorithm review records, update logs

### 8.3 Compliance Monitoring

- [ ] Encryption compliance monitored
- [ ] Compliance gaps identified and addressed
- [ ] Compliance reports generated
- [ ] Evidence: Compliance monitoring reports

## 9. Documentation and Training

### 9.1 Policies and Procedures

- [ ] Encryption policy documented
- [ ] Key management procedures documented
- [ ] Certificate management procedures documented
- [ ] Encryption standards documented
- [ ] Evidence: Policy documents, procedures

### 9.2 Technical Documentation

- [ ] Encryption architecture documented
- [ ] Encryption implementation documented
- [ ] Key management system documented
- [ ] Certificate infrastructure documented
- [ ] Evidence: Technical documentation

### 9.3 Training

- [ ] Developers trained on secure encryption practices
- [ ] Administrators trained on key management
- [ ] Users trained on encryption tools (email encryption, file encryption)
- [ ] Training materials maintained
- [ ] Evidence: Training records, training materials

## Final Verification

- [ ] All sensitive data encrypted at rest
- [ ] All sensitive data encrypted in transit
- [ ] Strong encryption algorithms used
- [ ] Weak algorithms disabled
- [ ] Key management implemented
- [ ] Certificate management implemented
- [ ] Compliance requirements met
- [ ] Testing completed
- [ ] Monitoring implemented
- [ ] Documentation complete
- [ ] Training provided

## Notes

- Encryption is required or recommended by most compliance frameworks
- Use industry-standard, proven encryption algorithms
- Never implement custom encryption algorithms
- Key management is as important as encryption itself
- Encryption alone is not sufficient - implement defense in depth
- Regularly review and update encryption standards
- Test encryption implementation thoroughly
- Monitor for encryption failures and vulnerabilities
- Consult with security experts for complex encryption requirements

## Resources

- NIST Cryptographic Standards: <https://csrc.nist.gov/projects/cryptographic-standards-and-guidelines>
- OWASP Cryptographic Storage Cheat Sheet: <https://cheatsheetseries.owasp.org/cheatsheets/Cryptographic_Storage_Cheat_Sheet.html>
- SSL Labs: <https://www.ssllabs.com/>
- Mozilla SSL Configuration Generator: <https://ssl-config.mozilla.org/>
- NIST SP 800-175B: Guideline for Using Cryptographic Standards
- NIST SP 800-57: Recommendation for Key Management

**Disclaimer**: This checklist provides general guidance and does not constitute security or legal advice. Consult with qualified security and compliance professionals for your specific situation.
