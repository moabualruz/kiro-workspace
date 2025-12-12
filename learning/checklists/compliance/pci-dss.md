# PCI DSS v4.0 Compliance Checklist

Use this checklist to ensure your organization meets PCI DSS (Payment Card Industry Data Security Standard) v4.0 requirements when storing, processing, or transmitting cardholder data.

## Overview

PCI DSS v4.0 is the latest version of the Payment Card Industry Data Security Standard, effective March 31, 2024. All requirements became mandatory on March 31, 2025. PCI DSS applies to all entities that store, process, or transmit cardholder data (CHD) or sensitive authentication data (SAD).

**PCI DSS v4.0 Key Changes**:

- Customized approach introduced alongside defined approach
- Enhanced authentication requirements
- Expanded multi-factor authentication (MFA) requirements
- New e-commerce and phishing requirements
- Enhanced logging and monitoring requirements
- Targeted risk analysis requirements

**Validation Levels**:

- **Level 1**: 6M+ transactions/year - Annual onsite assessment by QSA
- **Level 2**: 1M-6M transactions/year - Annual Self-Assessment Questionnaire (SAQ)
- **Level 3**: 20K-1M e-commerce transactions/year - Annual SAQ
- **Level 4**: <20K e-commerce or <1M transactions/year - Annual SAQ

**Important**: This checklist provides guidance but does not constitute legal or audit advice. Consult with PCI DSS QSAs (Qualified Security Assessors) and compliance experts for your specific situation.

## Cardholder Data Environment (CDE)

### CDE Scope Definition

- [ ] Cardholder Data Environment (CDE) defined
- [ ] Systems that store, process, or transmit CHD identified
- [ ] Systems connected to CDE identified
- [ ] Network segmentation implemented to reduce scope
- [ ] CDE boundaries documented
- [ ] CDE scope reviewed at least annually
- [ ] Evidence: Network diagrams, data flow diagrams, scope documentation

### Cardholder Data (CHD)

- [ ] Primary Account Number (PAN) identified
- [ ] Cardholder Name identified (if stored with PAN)
- [ ] Expiration Date identified (if stored with PAN)
- [ ] Service Code identified (if stored with PAN)

### Sensitive Authentication Data (SAD)

- [ ] Full track data (magnetic stripe or chip) NOT stored after authorization
- [ ] CAV2/CVC2/CVV2/CID NOT stored after authorization
- [ ] PIN/PIN Block NOT stored after authorization
- [ ] Evidence: Data retention policy, data storage inventory

## Requirement 1: Install and Maintain Network Security Controls

### 1.1 Processes and Mechanisms for Installing and Maintaining Network Security Controls

- [ ] Network security controls documented
- [ ] Roles and responsibilities assigned
- [ ] Network security controls reviewed at least once every 12 months
- [ ] Evidence: Network security policy, review records

### 1.2 Network Security Controls (NSCs) Configured and Maintained

#### 1.2.1 Configuration Standards

- [ ] Configuration standards for NSCs defined
- [ ] Configuration standards documented
- [ ] Configuration standards implemented
- [ ] Evidence: Configuration standards, configuration files

#### 1.2.2 Restrict Inbound Traffic

- [ ] Inbound traffic to CDE restricted
- [ ] Only necessary traffic allowed
- [ ] Deny-all, allow-by-exception rule set
- [ ] Evidence: Firewall rules, NSC configurations

#### 1.2.3 Restrict Outbound Traffic

- [ ] Outbound traffic from CDE restricted
- [ ] Only necessary traffic allowed
- [ ] Deny-all, allow-by-exception rule set
- [ ] Evidence: Firewall rules, NSC configurations

#### 1.2.4 Restrict Connections Between Untrusted Networks and CDE

- [ ] Connections between untrusted networks and CDE restricted
- [ ] DMZ implemented for internet-facing systems
- [ ] Evidence: Network diagrams, firewall rules

#### 1.2.5 Restrict Inbound Traffic to Trusted Networks

- [ ] Inbound traffic to trusted networks restricted
- [ ] Source/destination addresses restricted
- [ ] Protocols restricted
- [ ] Ports restricted
- [ ] Evidence: Firewall rules, NSC configurations

#### 1.2.6 Restrict Outbound Traffic from CDE

- [ ] Outbound traffic from CDE to internet restricted
- [ ] Explicit authorization required
- [ ] Evidence: Firewall rules, authorization records

#### 1.2.7 NSC Configurations Reviewed

- [ ] NSC configurations reviewed at least once every 6 months
- [ ] Unnecessary rules removed
- [ ] Evidence: Review records, change logs

#### 1.2.8 Configuration Files Secured

- [ ] Configuration files secured from unauthorized access
- [ ] Configuration file changes logged
- [ ] Evidence: Access controls, change logs

### 1.3 Network Access to and from CDE Restricted

#### 1.3.1 Inbound Traffic Restricted

- [ ] Inbound traffic to CDE limited to necessary traffic
- [ ] All other traffic denied
- [ ] Evidence: Firewall rules, traffic analysis

#### 1.3.2 Outbound Traffic Restricted

- [ ] Outbound traffic from CDE limited to necessary traffic
- [ ] All other traffic denied
- [ ] Evidence: Firewall rules, traffic analysis

#### 1.3.3 NSCs Installed Between Wireless and CDE

- [ ] NSCs installed between wireless networks and CDE
- [ ] Wireless traffic to CDE restricted
- [ ] Evidence: Network diagrams, firewall rules

### 1.4 Network Connections Between Trusted and Untrusted Networks Controlled

#### 1.4.1 NSCs Implemented

- [ ] NSCs implemented at each internet connection
- [ ] NSCs implemented between DMZ and internal network
- [ ] Evidence: Network diagrams, NSC configurations

#### 1.4.2 Inbound Traffic from Untrusted Networks Restricted

- [ ] Inbound traffic from untrusted networks to CDE restricted
- [ ] Stateful inspection implemented
- [ ] Evidence: Firewall rules, stateful inspection configuration

#### 1.4.3 Anti-Spoofing Measures

- [ ] Anti-spoofing measures implemented
- [ ] Forged source addresses detected and blocked
- [ ] Evidence: Anti-spoofing configuration

#### 1.4.4 System Components Cannot Directly Access Untrusted Networks

- [ ] System components in CDE cannot directly access untrusted networks
- [ ] Proxy or DMZ used for internet access
- [ ] Evidence: Network diagrams, routing tables

#### 1.4.5 Restrict Disclosure of Internal IP Addresses

- [ ] Internal IP addresses and routing information restricted
- [ ] NAT implemented
- [ ] Evidence: NAT configuration, firewall rules

### 1.5 Risks to CDE from Computing Devices Managed

#### 1.5.1 Security Controls on Portable Computing Devices

- [ ] Security controls implemented on portable devices accessing CDE
- [ ] Portable device security policy established
- [ ] Evidence: Portable device policy, security controls

## Requirement 2: Apply Secure Configurations to All System Components

- [ ] 2.1: Configuration standards defined and implemented
- [ ] 2.2: System components configured securely
- [ ] 2.2.1: Vendor defaults changed before production
- [ ] 2.2.2: Primary functions requiring different security levels separated
- [ ] 2.2.3: Insecure services and protocols disabled
- [ ] 2.2.4: Security parameters configured to prevent misuse
- [ ] 2.2.5: Inventory of system components maintained
- [ ] 2.2.6: Security features enabled for system components
- [ ] 2.2.7: Encrypted administrative access for all system components
- [ ] 2.3: Wireless environments configured securely
- [ ] 2.3.1: Wireless encryption keys changed from defaults
- [ ] 2.3.2: Wireless access points secured

## Requirement 3: Protect Stored Account Data

- [ ] 3.1: Processes defined for protecting stored account data
- [ ] 3.2: Storage of sensitive authentication data prohibited after authorization
- [ ] 3.3: PAN masked when displayed
- [ ] 3.3.1: PAN masked when displayed (minimum first 6 and last 4 digits)
- [ ] 3.3.2: PAN unmasking limited to authorized personnel
- [ ] 3.3.3: PAN unmasking logged and monitored
- [ ] 3.4: PAN rendered unreadable anywhere it is stored
- [ ] 3.4.1: PAN encrypted using strong cryptography
- [ ] 3.4.2: PAN rendered unreadable using any of: one-way hashes, truncation, index tokens, strong cryptography
- [ ] 3.5: Cryptographic keys protected
- [ ] 3.5.1: Cryptographic key management procedures documented
- [ ] 3.5.1.1: Key generation procedures defined
- [ ] 3.5.1.2: Key distribution procedures defined
- [ ] 3.5.1.3: Key storage procedures defined
- [ ] 3.5.1.4: Key rotation procedures defined
- [ ] 3.5.1.5: Key retirement/replacement procedures defined
- [ ] 3.5.1.6: Split knowledge and dual control for manual key operations
- [ ] 3.5.1.7: Unauthorized key substitution prevented
- [ ] 3.6: Cryptographic key management processes fully documented
- [ ] 3.7: Cryptography used to protect PAN during transmission

## Requirement 4: Protect Cardholder Data with Strong Cryptography During Transmission

- [ ] 4.1: Processes defined for protecting cardholder data during transmission
- [ ] 4.2: PAN protected with strong cryptography during transmission
- [ ] 4.2.1: Strong cryptography and security protocols used (TLS 1.2+)
- [ ] 4.2.1.1: Industry-accepted protocols used
- [ ] 4.2.1.2: Only secure versions/configurations used
- [ ] 4.2.2: PAN never sent via end-user messaging technologies
- [ ] 4.2.2.1: PAN not sent via unprotected email, SMS, chat, etc.

## Requirement 5: Protect All Systems and Networks from Malicious Software

- [ ] 5.1: Processes defined for protecting systems from malware
- [ ] 5.2: Malicious software prevented, detected, and addressed
- [ ] 5.2.1: Anti-malware deployed on all systems (except those not commonly affected)
- [ ] 5.2.2: Anti-malware mechanisms kept current
- [ ] 5.2.3: Anti-malware mechanisms active and cannot be disabled
- [ ] 5.2.3.1: Anti-malware mechanisms generate audit logs
- [ ] 5.3: Anti-malware mechanisms and processes kept current
- [ ] 5.3.1: Anti-malware mechanisms updated regularly
- [ ] 5.3.2: Periodic evaluations identify and address evolving malware threats
- [ ] 5.3.3: Anti-malware mechanisms detect all known types of malware
- [ ] 5.3.4: Phishing attacks addressed
- [ ] 5.3.4.1: Personnel trained to detect and report phishing attacks
- [ ] 5.3.5: Suspected or confirmed security incidents responded to immediately
- [ ] 5.4: Anti-malware mechanisms and processes address removable electronic media

## Requirement 6: Develop and Maintain Secure Systems and Software

- [ ] 6.1: Processes defined for identifying and addressing security vulnerabilities
- [ ] 6.2: Bespoke and custom software developed securely
- [ ] 6.2.1: Bespoke and custom software developed securely
- [ ] 6.2.2: Software development personnel trained in secure coding
- [ ] 6.2.3: Bespoke and custom software reviewed prior to release
- [ ] 6.2.4: Software engineering techniques prevent common coding vulnerabilities
- [ ] 6.3: Security vulnerabilities identified and addressed
- [ ] 6.3.1: Security vulnerabilities identified using industry-recognized sources
- [ ] 6.3.2: Security vulnerabilities assigned risk ranking
- [ ] 6.3.3: System components protected from known vulnerabilities
- [ ] 6.4: Public-facing web applications protected
- [ ] 6.4.1: Public-facing web applications protected from attacks
- [ ] 6.4.2: Automated technical solution deployed (WAF)
- [ ] 6.4.3: Payment page scripts managed
- [ ] 6.5: Changes to system components managed securely
- [ ] 6.5.1: Change control procedures implemented
- [ ] 6.5.2: Changes documented and approved
- [ ] 6.5.3: Changes tested before production
- [ ] 6.5.4: Change control procedures include security impact analysis
- [ ] 6.5.5: Live PANs not used for testing
- [ ] 6.5.6: Test data and accounts removed before production

## Requirement 7: Restrict Access to System Components and Cardholder Data by Business Need to Know

- [ ] 7.1: Processes defined for restricting access
- [ ] 7.2: Access to system components and data restricted to authorized users
- [ ] 7.2.1: Access control system configured
- [ ] 7.2.2: Access assigned based on job classification and function
- [ ] 7.2.3: Default "deny-all" setting applied
- [ ] 7.2.4: Access rights assigned based on least privilege
- [ ] 7.2.5: Access rights reviewed and reconfirmed at least once every 6 months
- [ ] 7.2.6: Access revoked immediately upon termination
- [ ] 7.3: Access to system components and data restricted to authorized applications

## Requirement 8: Identify Users and Authenticate Access to System Components

- [ ] 8.1: Processes defined for identifying and authenticating users
- [ ] 8.2: User identification and authentication managed
- [ ] 8.2.1: Unique ID assigned to each user
- [ ] 8.2.2: Group, shared, or generic accounts prohibited
- [ ] 8.2.3: Additional authentication for access to CDE
- [ ] 8.2.4: MFA implemented for all access to CDE
- [ ] 8.2.5: MFA systems configured to prevent misuse
- [ ] 8.2.6: Authentication factors changed if compromised
- [ ] 8.2.7: Authentication policies and procedures documented
- [ ] 8.2.8: Authentication credentials protected during transmission and storage
- [ ] 8.3: Strong authentication for users and administrators
- [ ] 8.3.1: MFA for all non-console administrative access
- [ ] 8.3.2: MFA for all access to CDE
- [ ] 8.3.3: MFA incorporated into electronic access to CDE
- [ ] 8.3.4: MFA for all remote network access
- [ ] 8.3.5: MFA for all access to CDE from within trusted network
- [ ] 8.3.6: MFA for all access to CDE from untrusted networks
- [ ] 8.3.7: MFA for all personnel with administrative access
- [ ] 8.3.8: MFA for all remote access by personnel and third parties
- [ ] 8.3.9: MFA for all access to cardholder data
- [ ] 8.3.10: MFA for all access to system components
- [ ] 8.3.11: MFA for all access to authentication systems
- [ ] 8.4: MFA implemented for all access into CDE
- [ ] 8.5: MFA systems configured securely
- [ ] 8.6: Use of application and system accounts and associated authentication factors strictly controlled

## Requirement 9: Restrict Physical Access to Cardholder Data

- [ ] 9.1: Processes defined for restricting physical access
- [ ] 9.2: Physical access controls manage entry to facilities and systems
- [ ] 9.3: Physical access for personnel and visitors authorized and managed
- [ ] 9.4: Media with cardholder data physically secured
- [ ] 9.5: Point-of-interaction (POI) devices protected

## Requirement 10: Log and Monitor All Access to System Components and Cardholder Data

- [ ] 10.1: Processes defined for logging and monitoring
- [ ] 10.2: Audit logs implemented to support anomaly detection
- [ ] 10.3: Audit logs protected from destruction and unauthorized modifications
- [ ] 10.4: Audit logs reviewed to identify anomalies or suspicious activity
- [ ] 10.5: Audit log history retained and available for analysis
- [ ] 10.6: Time-synchronization mechanisms support consistent time settings
- [ ] 10.7: Failures of critical security control systems detected, alerted, and addressed

## Requirement 11: Test Security of Systems and Networks Regularly

- [ ] 11.1: Processes defined for testing security
- [ ] 11.2: Wireless access points identified and monitored
- [ ] 11.3: External and internal vulnerabilities regularly identified, prioritized, and addressed
- [ ] 11.4: External and internal penetration testing regularly performed
- [ ] 11.5: Network intrusions and unexpected file changes detected and responded to
- [ ] 11.6: Unauthorized changes on payment pages detected and responded to

## Requirement 12: Support Information Security with Organizational Policies and Programs

- [ ] 12.1: Information security policy established and maintained
- [ ] 12.2: Acceptable use policies for end-user technologies established
- [ ] 12.3: Risks to cardholder data formally identified, evaluated, and managed
- [ ] 12.4: PCI DSS compliance ensured by personnel
- [ ] 12.5: PCI DSS scope documented and validated
- [ ] 12.6: Security awareness program implemented
- [ ] 12.7: Personnel screened to reduce risks from insider threats
- [ ] 12.8: Risk to information assets associated with third-party service providers managed
- [ ] 12.9: Third-party service providers support customers' PCI DSS compliance
- [ ] 12.10: Suspected and confirmed security incidents responded to immediately

## Validation and Reporting

### Self-Assessment Questionnaire (SAQ)

- [ ] Appropriate SAQ type selected (A, A-EP, B, B-IP, C, C-VT, D-Merchant, D-Service Provider)
- [ ] SAQ completed accurately
- [ ] Attestation of Compliance (AOC) completed
- [ ] SAQ and AOC submitted to acquirer

### Report on Compliance (ROC)

- [ ] QSA engaged for onsite assessment (Level 1 merchants)
- [ ] ROC completed by QSA
- [ ] Attestation of Compliance completed
- [ ] ROC and AOC submitted to acquirer

### Quarterly Network Scans

- [ ] Approved Scanning Vendor (ASV) engaged
- [ ] Quarterly external vulnerability scans conducted
- [ ] Scan results show passing grade
- [ ] Vulnerabilities remediated
- [ ] Scan reports submitted to acquirer

## Final Verification

- [ ] All 12 PCI DSS requirements met
- [ ] Cardholder data environment (CDE) defined and documented
- [ ] Network security controls implemented
- [ ] Secure configurations applied
- [ ] Cardholder data protected in storage and transmission
- [ ] Malware protection implemented
- [ ] Secure development practices followed
- [ ] Access controls implemented
- [ ] Strong authentication implemented
- [ ] Physical access controls implemented
- [ ] Logging and monitoring implemented
- [ ] Security testing conducted
- [ ] Information security policies established
- [ ] Validation completed (SAQ or ROC)
- [ ] Quarterly scans passed
- [ ] Compliance maintained continuously

## Notes

- PCI DSS v4.0 became mandatory on March 31, 2025
- Compliance is required for all entities that store, process, or transmit cardholder data
- Compliance must be validated annually
- Quarterly network scans required
- Compliance is continuous, not a one-time event
- Scope reduction through network segmentation is highly recommended
- Work with a QSA for Level 1 merchants or complex environments
- Maintain evidence of compliance throughout the year
- Report security incidents to payment brands immediately

## Resources

- PCI Security Standards Council: <https://www.pcisecuritystandards.org/>
- PCI DSS v4.0 Documentation: <https://www.pcisecuritystandards.org/document_library/>
- Approved Scanning Vendors (ASVs): <https://www.pcisecuritystandards.org/assessors_and_solutions/approved_scanning_vendors>
- Qualified Security Assessors (QSAs): <https://www.pcisecuritystandards.org/assessors_and_solutions/qualified_security_assessors>
- PCI DSS Quick Reference Guide: <https://www.pcisecuritystandards.org/>

**Disclaimer**: This checklist provides general guidance and does not constitute audit or legal advice. Consult with qualified PCI DSS QSAs and compliance professionals for your specific situation.
