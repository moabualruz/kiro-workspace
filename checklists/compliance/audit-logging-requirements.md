# Audit Logging Requirements Checklist

Use this checklist to ensure your application implements comprehensive audit logging for security, compliance, and forensic purposes across all domains.

## Overview

Audit logging is a critical security control required by virtually all compliance frameworks (HIPAA, GDPR, SOC 2, ISO 27001, PCI DSS, FERPA, etc.). Proper audit logging enables detection of security incidents, supports forensic investigations, demonstrates compliance, and provides accountability for user actions.

**Key Principles**:

- **Completeness**: Log all security-relevant events
- **Integrity**: Protect logs from tampering
- **Confidentiality**: Protect sensitive information in logs
- **Availability**: Ensure logs are accessible when needed
- **Retention**: Retain logs for required periods
- **Monitoring**: Review logs regularly for anomalies

**Important**: This checklist provides guidance but does not constitute legal or audit advice. Consult with compliance experts for your specific requirements.

## 1. Events to Log

### 1.1 Authentication Events

- [ ] Successful login attempts (user ID, timestamp, source IP, method)
- [ ] Failed login attempts (user ID, timestamp, source IP, reason)
- [ ] Account lockouts (user ID, timestamp, reason)
- [ ] Password changes (user ID, timestamp)
- [ ] Password resets (user ID, timestamp, method)
- [ ] Multi-factor authentication events (user ID, timestamp, method, success/failure)
- [ ] Session creation (user ID, session ID, timestamp, source IP)
- [ ] Session termination (user ID, session ID, timestamp, reason)
- [ ] Logout events (user ID, timestamp)
- [ ] Authentication method changes (user ID, old method, new method, timestamp)

### 1.2 Authorization Events

- [ ] Access granted (user ID, resource, action, timestamp)
- [ ] Access denied (user ID, resource, action, timestamp, reason)
- [ ] Permission changes (user ID, resource, old permissions, new permissions, timestamp, changed by)
- [ ] Role assignments (user ID, role, timestamp, assigned by)
- [ ] Role removals (user ID, role, timestamp, removed by)
- [ ] Privilege escalation (user ID, old privilege, new privilege, timestamp)
- [ ] Privilege de-escalation (user ID, old privilege, new privilege, timestamp)

### 1.3 Data Access Events

- [ ] Data read/view (user ID, data type, record ID, timestamp)
- [ ] Data create (user ID, data type, record ID, timestamp, data summary)
- [ ] Data update (user ID, data type, record ID, timestamp, fields changed, old values, new values)
- [ ] Data delete (user ID, data type, record ID, timestamp, data summary)
- [ ] Data export (user ID, data type, record count, format, timestamp, destination)
- [ ] Data import (user ID, data type, record count, source, timestamp)
- [ ] Bulk operations (user ID, operation type, record count, timestamp)
- [ ] Search queries (user ID, search criteria, result count, timestamp)
- [ ] Report generation (user ID, report type, parameters, timestamp)

### 1.4 Administrative Events

- [ ] User account creation (admin ID, new user ID, timestamp, initial roles)
- [ ] User account modification (admin ID, user ID, changes, timestamp)
- [ ] User account deletion (admin ID, user ID, timestamp)
- [ ] User account suspension (admin ID, user ID, timestamp, reason)
- [ ] User account reactivation (admin ID, user ID, timestamp)
- [ ] Configuration changes (admin ID, setting, old value, new value, timestamp)
- [ ] System settings changes (admin ID, setting, old value, new value, timestamp)
- [ ] Security policy changes (admin ID, policy, changes, timestamp)
- [ ] Audit log configuration changes (admin ID, changes, timestamp)
- [ ] Backup operations (admin ID, backup type, status, timestamp)
- [ ] Restore operations (admin ID, restore point, status, timestamp)

### 1.5 Security Events

- [ ] Security incidents detected (incident type, severity, timestamp, details)
- [ ] Malware detected (file, location, malware type, timestamp, action taken)
- [ ] Intrusion attempts (source IP, target, attack type, timestamp)
- [ ] Firewall rule violations (source, destination, rule, timestamp)
- [ ] Vulnerability scans (scan type, target, findings, timestamp)
- [ ] Security patches applied (patch ID, systems affected, timestamp, applied by)
- [ ] Antivirus updates (update version, timestamp)
- [ ] Certificate events (certificate, event type, timestamp)
- [ ] Encryption key operations (key ID, operation, timestamp, performed by)
- [ ] Security alert acknowledgments (alert ID, acknowledged by, timestamp)

### 1.6 System Events

- [ ] System startup (system ID, timestamp)
- [ ] System shutdown (system ID, timestamp, initiated by)
- [ ] System crashes (system ID, timestamp, error details)
- [ ] Service start (service name, timestamp, started by)
- [ ] Service stop (service name, timestamp, stopped by)
- [ ] Service failures (service name, timestamp, error details)
- [ ] Application errors (application, error type, error message, timestamp, user ID)
- [ ] Database connections (user ID, database, timestamp)
- [ ] Database disconnections (user ID, database, timestamp)
- [ ] API calls (user ID, endpoint, method, parameters, response code, timestamp)

### 1.7 Network Events

- [ ] Network connections established (source IP, destination IP, port, protocol, timestamp)
- [ ] Network connections terminated (source IP, destination IP, port, protocol, timestamp, reason)
- [ ] Firewall rule changes (admin ID, rule, action, timestamp)
- [ ] VPN connections (user ID, source IP, timestamp)
- [ ] VPN disconnections (user ID, timestamp, reason)
- [ ] Remote access sessions (user ID, source IP, protocol, timestamp)
- [ ] File transfers (user ID, file, source, destination, size, timestamp)
- [ ] DNS queries (source IP, query, response, timestamp)

### 1.8 Compliance-Specific Events

- [ ] HIPAA: All PHI access, modifications, and disclosures
- [ ] GDPR: Data subject rights requests (access, rectification, erasure, portability, objection)
- [ ] GDPR: Consent given, withdrawn, or modified
- [ ] GDPR: Data breaches detected and reported
- [ ] PCI DSS: All cardholder data access
- [ ] PCI DSS: Cryptographic key operations
- [ ] FERPA: Education record access and disclosures
- [ ] SOC 2: All events related to Trust Services Criteria

## 2. Log Entry Requirements

### 2.1 Mandatory Fields

- [ ] Timestamp (UTC, ISO 8601 format with milliseconds)
- [ ] Event type/category
- [ ] Event description
- [ ] User ID (or system ID for automated events)
- [ ] Source IP address
- [ ] Session ID (if applicable)
- [ ] Result/outcome (success, failure, error)
- [ ] Unique log entry ID

### 2.2 Recommended Fields

- [ ] User agent (for web requests)
- [ ] Request ID (for distributed tracing)
- [ ] Correlation ID (for related events)
- [ ] Tenant ID (for multi-tenant systems)
- [ ] Resource ID (affected resource)
- [ ] Action performed
- [ ] Before/after values (for modifications)
- [ ] Reason/justification (for sensitive operations)
- [ ] Geolocation (country, region)
- [ ] Device information

### 2.3 Log Format

- [ ] Structured logging format (JSON, XML, or similar)
- [ ] Consistent field naming conventions
- [ ] Standardized timestamp format
- [ ] Standardized event type taxonomy
- [ ] Human-readable descriptions
- [ ] Machine-parseable format

## 3. Log Protection and Integrity

### 3.1 Tamper Protection

- [ ] Logs stored in append-only mode
- [ ] Log modification prevented (no edit or delete capabilities)
- [ ] Log integrity verification (checksums, digital signatures)
- [ ] Separate log storage from application servers
- [ ] Restricted access to log storage
- [ ] Log forwarding to centralized logging system
- [ ] Write-once-read-many (WORM) storage for critical logs

### 3.2 Access Controls

- [ ] Role-based access control for log access
- [ ] Principle of least privilege enforced
- [ ] Log access requires authentication
- [ ] Log access requires authorization
- [ ] Log access is logged (meta-logging)
- [ ] Privileged access to logs monitored
- [ ] Separation of duties for log administration

### 3.3 Encryption

- [ ] Logs encrypted in transit (TLS 1.2+)
- [ ] Logs encrypted at rest (AES-256 or equivalent)
- [ ] Encryption keys managed securely
- [ ] Encryption key rotation implemented
- [ ] Encrypted backups of logs

## 4. Sensitive Data in Logs

### 4.1 Data to Exclude from Logs

- [ ] Passwords (never log passwords)
- [ ] Cryptographic keys
- [ ] Authentication tokens (full tokens)
- [ ] Credit card numbers (full PANs)
- [ ] Social Security Numbers
- [ ] Personal health information (PHI) - minimize
- [ ] Personally identifiable information (PII) - minimize
- [ ] Session tokens (full tokens)
- [ ] API keys and secrets

### 4.2 Data Masking and Redaction

- [ ] Credit card numbers masked (show first 6 and last 4 digits only)
- [ ] Social Security Numbers masked (show last 4 digits only)
- [ ] Email addresses partially masked (show first character and domain)
- [ ] Phone numbers partially masked
- [ ] Authentication tokens truncated (show first/last few characters)
- [ ] Sensitive fields redacted or replaced with placeholders
- [ ] Data masking applied before logging

### 4.3 Pseudonymization

- [ ] User IDs pseudonymized where appropriate
- [ ] IP addresses pseudonymized or anonymized (where permitted)
- [ ] Pseudonymization keys managed securely
- [ ] Ability to re-identify for legitimate purposes (e.g., investigations)

## 5. Log Retention

### 5.1 Retention Periods

- [ ] Retention periods defined for each log type
- [ ] Retention periods comply with regulatory requirements:
  - [ ] HIPAA: 6 years minimum
  - [ ] GDPR: As long as necessary for purpose
  - [ ] SOC 2: Audit period + reasonable time
  - [ ] PCI DSS: 1 year minimum, 3 months immediately available
  - [ ] FERPA: Varies by state
  - [ ] ISO 27001: As defined in policy
- [ ] Retention periods documented in policy
- [ ] Retention periods communicated to stakeholders

### 5.2 Log Archival

- [ ] Automated log archival process
- [ ] Archived logs stored securely
- [ ] Archived logs encrypted
- [ ] Archived logs indexed for searchability
- [ ] Archived logs accessible for investigations
- [ ] Archival process tested regularly

### 5.3 Log Deletion

- [ ] Secure log deletion procedures
- [ ] Logs deleted after retention period
- [ ] Deletion verification procedures
- [ ] Deletion logs maintained
- [ ] Legal hold procedures for litigation

## 6. Log Monitoring and Analysis

### 6.1 Real-Time Monitoring

- [ ] Real-time log monitoring implemented
- [ ] Security Information and Event Management (SIEM) system deployed
- [ ] Automated alerting for critical events
- [ ] Alert thresholds configured
- [ ] Alert escalation procedures defined
- [ ] 24/7 monitoring for critical systems

### 6.2 Log Analysis

- [ ] Regular log review conducted
- [ ] Log analysis tools implemented
- [ ] Anomaly detection algorithms applied
- [ ] Correlation of events across systems
- [ ] Trend analysis performed
- [ ] Baseline behavior established

### 6.3 Alerting

- [ ] Alerts configured for:
  - [ ] Multiple failed login attempts
  - [ ] Privilege escalation
  - [ ] Unauthorized access attempts
  - [ ] Data exfiltration indicators
  - [ ] System errors and failures
  - [ ] Security policy violations
  - [ ] Unusual activity patterns
- [ ] Alert recipients defined
- [ ] Alert response procedures documented
- [ ] Alert acknowledgment required
- [ ] Alert resolution tracked

### 6.4 Reporting

- [ ] Regular log reports generated
- [ ] Reports include:
  - [ ] Security events summary
  - [ ] Access patterns
  - [ ] Failed access attempts
  - [ ] Administrative actions
  - [ ] System errors
  - [ ] Compliance metrics
- [ ] Reports distributed to stakeholders
- [ ] Reports reviewed by management

## 7. Log Availability and Performance

### 7.1 High Availability

- [ ] Redundant log storage
- [ ] Log replication across multiple locations
- [ ] Failover mechanisms for log collection
- [ ] Backup log collectors
- [ ] Disaster recovery plan for logs

### 7.2 Performance

- [ ] Logging does not significantly impact application performance
- [ ] Asynchronous logging implemented
- [ ] Log buffering implemented
- [ ] Log rotation implemented
- [ ] Log compression implemented
- [ ] Log storage capacity monitored
- [ ] Log storage scaling plan

### 7.3 Searchability

- [ ] Logs indexed for fast searching
- [ ] Full-text search capability
- [ ] Advanced search filters
- [ ] Search by time range
- [ ] Search by user
- [ ] Search by event type
- [ ] Search by resource
- [ ] Search results exportable

## 8. Centralized Logging

### 8.1 Log Aggregation

- [ ] Centralized logging system implemented
- [ ] Logs from all systems aggregated
- [ ] Log forwarding configured
- [ ] Log collection agents deployed
- [ ] Log parsing and normalization
- [ ] Unified log format

### 8.2 Log Sources

- [ ] Application logs collected
- [ ] System logs collected
- [ ] Database logs collected
- [ ] Network device logs collected
- [ ] Security device logs collected (firewalls, IDS/IPS)
- [ ] Cloud service logs collected
- [ ] Third-party service logs collected

### 8.3 Time Synchronization

- [ ] All systems synchronized to NTP server
- [ ] Time synchronization verified regularly
- [ ] Time zone standardized (UTC recommended)
- [ ] Time drift monitored and corrected

## 9. Compliance and Audit Support

### 9.1 Audit Trail

- [ ] Complete audit trail maintained
- [ ] Audit trail covers all required events
- [ ] Audit trail integrity verified
- [ ] Audit trail available for auditors
- [ ] Audit trail searchable and filterable

### 9.2 Compliance Reporting

- [ ] Compliance reports generated from logs
- [ ] Reports demonstrate compliance with requirements
- [ ] Reports include required metrics
- [ ] Reports provided to auditors
- [ ] Reports retained as evidence

### 9.3 Forensic Readiness

- [ ] Logs suitable for forensic analysis
- [ ] Chain of custody procedures for logs
- [ ] Log export capabilities for forensic tools
- [ ] Forensic analysis tools available
- [ ] Forensic procedures documented

## 10. Logging Infrastructure

### 10.1 Logging Technology

- [ ] Logging framework/library selected
- [ ] Centralized logging platform deployed (e.g., ELK Stack, Splunk, Datadog)
- [ ] Log management tools implemented
- [ ] SIEM system deployed (if required)
- [ ] Log analysis tools deployed

### 10.2 Logging Configuration

- [ ] Logging levels configured (DEBUG, INFO, WARN, ERROR, FATAL)
- [ ] Production logging level appropriate (INFO or WARN)
- [ ] Verbose logging available for troubleshooting
- [ ] Logging configuration externalized
- [ ] Logging configuration changes logged

### 10.3 Logging Standards

- [ ] Logging standards documented
- [ ] Logging standards communicated to developers
- [ ] Code reviews include logging verification
- [ ] Logging standards enforced through automation
- [ ] Logging standards updated regularly

## 11. Testing and Validation

### 11.1 Logging Testing

- [ ] Logging functionality tested
- [ ] All required events verified to be logged
- [ ] Log entry format validated
- [ ] Log integrity mechanisms tested
- [ ] Log retention tested
- [ ] Log archival tested
- [ ] Log deletion tested

### 11.2 Monitoring Testing

- [ ] Alert mechanisms tested
- [ ] Alert thresholds validated
- [ ] Alert escalation tested
- [ ] Log analysis tools tested
- [ ] SIEM rules tested

### 11.3 Disaster Recovery Testing

- [ ] Log backup and restore tested
- [ ] Log availability during failures tested
- [ ] Failover mechanisms tested
- [ ] Recovery time objectives (RTO) validated
- [ ] Recovery point objectives (RPO) validated

## 12. Documentation

### 12.1 Policies and Procedures

- [ ] Audit logging policy documented
- [ ] Log retention policy documented
- [ ] Log access procedures documented
- [ ] Log monitoring procedures documented
- [ ] Incident response procedures include log analysis
- [ ] Forensic procedures documented

### 12.2 Technical Documentation

- [ ] Logging architecture documented
- [ ] Log sources documented
- [ ] Log formats documented
- [ ] Event taxonomy documented
- [ ] Log storage locations documented
- [ ] Log access methods documented

### 12.3 Training

- [ ] Staff trained on logging requirements
- [ ] Developers trained on logging standards
- [ ] Security team trained on log analysis
- [ ] Incident responders trained on log forensics
- [ ] Training materials maintained

## Final Verification

- [ ] All required events logged
- [ ] Log entries include mandatory fields
- [ ] Logs protected from tampering
- [ ] Sensitive data excluded or masked
- [ ] Retention periods defined and enforced
- [ ] Log monitoring implemented
- [ ] Centralized logging deployed
- [ ] Compliance requirements met
- [ ] Logging infrastructure operational
- [ ] Testing completed
- [ ] Documentation complete
- [ ] Training provided

## Notes

- Audit logging is required by virtually all compliance frameworks
- Logs must be protected from tampering and unauthorized access
- Sensitive data should be excluded or masked in logs
- Retention periods vary by regulation and jurisdiction
- Regular log review is essential for security and compliance
- Centralized logging improves security and efficiency
- Time synchronization is critical for accurate logging
- Logging should not significantly impact performance
- Logs are critical evidence for investigations and audits
- Consult with compliance experts for specific requirements

## Resources

- NIST SP 800-92: Guide to Computer Security Log Management
- OWASP Logging Cheat Sheet: <https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html>
- CIS Controls: Audit Log Management
- ISO/IEC 27001: A.12.4 Logging and Monitoring
- PCI DSS Requirement 10: Log and Monitor All Access
- HIPAA Security Rule: Audit Controls (§164.312(b))

**Disclaimer**: This checklist provides general guidance and does not constitute legal or audit advice. Consult with qualified compliance professionals for your specific situation.
