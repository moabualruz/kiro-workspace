# SOC 2 Type II Compliance Checklist

Use this checklist to ensure your organization meets SOC 2 Type II requirements for security, availability, processing integrity, confidentiality, and privacy of customer data.

## Overview

SOC 2 (Service Organization Control 2) is an auditing standard developed by the American Institute of Certified Public Accountants (AICPA) for service providers storing customer data in the cloud. Type II reports evaluate the operational effectiveness of controls over a period of time (typically 6-12 months), not just their design.

**SOC 2 Type I vs Type II**:

- **Type I**: Evaluates the design of controls at a specific point in time
- **Type II**: Evaluates the operational effectiveness of controls over a period (6-12 months)

**Trust Services Criteria (TSC)**:

- **Security** (Common Criteria - Required for all SOC 2 reports)
- **Availability** (Optional)
- **Processing Integrity** (Optional)
- **Confidentiality** (Optional)
- **Privacy** (Optional)

**Important**: This checklist provides guidance but does not constitute legal or audit advice. Consult with SOC 2 auditors and compliance experts for your specific situation.

## Pre-Audit Preparation

### Scope Definition

- [ ] Audit scope defined (systems, services, locations)
- [ ] Trust Services Criteria selected (Security + optional criteria)
- [ ] Audit period determined (6-12 months for Type II)
- [ ] System description documented
- [ ] Service commitments and system requirements identified
- [ ] Boundaries of the system defined
- [ ] Subservice organizations identified
- [ ] Complementary user entity controls (CUECs) identified

### Readiness Assessment

- [ ] Gap analysis conducted
- [ ] Control deficiencies identified
- [ ] Remediation plan created
- [ ] Remediation timeline established
- [ ] Resources allocated for remediation
- [ ] Pre-audit readiness assessment completed
- [ ] Mock audit conducted (recommended)

### Auditor Selection

- [ ] SOC 2 auditor selected (CPA firm)
- [ ] Auditor independence verified
- [ ] Audit engagement letter signed
- [ ] Audit timeline agreed upon
- [ ] Audit deliverables defined
- [ ] Audit fees agreed upon

## 1. Security (Common Criteria - Required)

### CC1: Control Environment

#### CC1.1 - Integrity and Ethical Values

- [ ] Code of conduct established and communicated
- [ ] Ethical standards documented
- [ ] Conflicts of interest policy established
- [ ] Whistleblower policy established
- [ ] Disciplinary actions for violations defined
- [ ] Management demonstrates commitment to integrity
- [ ] Evidence: Code of conduct, ethics training records, acknowledgment forms

#### CC1.2 - Board Independence and Oversight

- [ ] Board of directors or equivalent oversight body established
- [ ] Board independence maintained
- [ ] Board oversight of risk management
- [ ] Board oversight of compliance
- [ ] Board meetings documented
- [ ] Evidence: Board meeting minutes, board charter, independence documentation

#### CC1.3 - Organizational Structure and Authority

- [ ] Organizational structure defined
- [ ] Reporting lines established
- [ ] Authority and responsibility assigned
- [ ] Organizational chart maintained
- [ ] Job descriptions documented
- [ ] Evidence: Org chart, job descriptions, delegation of authority documentation

#### CC1.4 - Commitment to Competence

- [ ] Competency requirements defined for roles
- [ ] Hiring process includes competency assessment
- [ ] Training programs established
- [ ] Performance evaluations conducted
- [ ] Succession planning in place
- [ ] Evidence: Job descriptions, training records, performance reviews

#### CC1.5 - Accountability

- [ ] Performance measures established
- [ ] Accountability mechanisms in place
- [ ] Incentives and rewards aligned with objectives
- [ ] Consequences for non-performance defined
- [ ] Evidence: Performance metrics, incentive plans, disciplinary records

### CC2: Communication and Information

#### CC2.1 - Internal Communication

- [ ] Internal communication channels established
- [ ] Security policies communicated to workforce
- [ ] Changes communicated timely
- [ ] Incident communication procedures established
- [ ] Evidence: Communication logs, policy acknowledgments, meeting minutes

#### CC2.2 - External Communication

- [ ] External communication channels established
- [ ] Customer communication procedures defined
- [ ] Vendor communication procedures defined
- [ ] Regulatory communication procedures defined
- [ ] Evidence: Customer communications, vendor agreements, regulatory filings

#### CC2.3 - Quality Information

- [ ] Information quality standards defined
- [ ] Data accuracy verified
- [ ] Information timeliness ensured
- [ ] Information completeness verified
- [ ] Evidence: Data quality reports, validation procedures

### CC3: Risk Assessment

#### CC3.1 - Risk Identification

- [ ] Risk assessment process established
- [ ] Risks identified and documented
- [ ] Risk assessment conducted regularly (at least annually)
- [ ] Changes in environment trigger risk reassessment
- [ ] Evidence: Risk register, risk assessment reports

#### CC3.2 - Risk Analysis

- [ ] Risk likelihood assessed
- [ ] Risk impact assessed
- [ ] Risk prioritization methodology defined
- [ ] Inherent risk vs residual risk analyzed
- [ ] Evidence: Risk analysis documentation, risk matrices

#### CC3.3 - Fraud Risk Assessment

- [ ] Fraud risk assessment conducted
- [ ] Fraud scenarios identified
- [ ] Fraud prevention controls implemented
- [ ] Fraud detection controls implemented
- [ ] Evidence: Fraud risk assessment, anti-fraud controls documentation

#### CC3.4 - Change Management Risk

- [ ] Change management process includes risk assessment
- [ ] Impact of changes assessed
- [ ] Changes to system boundaries assessed
- [ ] Changes to service commitments assessed
- [ ] Evidence: Change management records, impact assessments

### CC4: Monitoring Activities

#### CC4.1 - Ongoing and Periodic Evaluations

- [ ] Continuous monitoring implemented
- [ ] Periodic evaluations scheduled
- [ ] Control effectiveness assessed
- [ ] Deficiencies identified and tracked
- [ ] Evidence: Monitoring reports, evaluation results, deficiency logs

#### CC4.2 - Remediation of Deficiencies

- [ ] Deficiency remediation process established
- [ ] Deficiencies prioritized
- [ ] Remediation actions tracked
- [ ] Remediation completion verified
- [ ] Root cause analysis conducted
- [ ] Evidence: Remediation plans, completion documentation, root cause analyses

### CC5: Control Activities

#### CC5.1 - Selection and Development of Control Activities

- [ ] Control activities selected to mitigate risks
- [ ] Control activities documented
- [ ] Control activities appropriate for risk level
- [ ] Control activities cover all TSC categories
- [ ] Evidence: Control documentation, risk-control matrices

#### CC5.2 - Technology Controls

- [ ] Technology controls implemented
- [ ] Access controls implemented
- [ ] Change management controls implemented
- [ ] Backup and recovery controls implemented
- [ ] Evidence: Technology control documentation, test results

#### CC5.3 - Policies and Procedures

- [ ] Policies established for control activities
- [ ] Procedures documented
- [ ] Policies and procedures communicated
- [ ] Policies and procedures reviewed regularly
- [ ] Evidence: Policy documents, procedure manuals, review records

### CC6: Logical and Physical Access Controls

#### CC6.1 - Logical Access - User Identification and Authentication

- [ ] Unique user IDs assigned
- [ ] Strong authentication implemented
- [ ] Multi-factor authentication (MFA) implemented for privileged access
- [ ] MFA implemented for remote access
- [ ] Password complexity requirements enforced
- [ ] Password expiration policies enforced
- [ ] Account lockout after failed attempts
- [ ] Evidence: User access reports, authentication logs, MFA enrollment records

#### CC6.2 - Logical Access - Authorization

- [ ] Role-based access control (RBAC) implemented
- [ ] Principle of least privilege enforced
- [ ] Access authorization process documented
- [ ] Access requests approved by management
- [ ] Access reviews conducted regularly (quarterly recommended)
- [ ] Segregation of duties enforced
- [ ] Evidence: Access request forms, approval records, access review reports

#### CC6.3 - Logical Access - Removal and Modification

- [ ] Access removal process for terminated employees
- [ ] Access removal within 24 hours of termination
- [ ] Access modification process for role changes
- [ ] Access removal for inactive accounts
- [ ] Evidence: Termination checklists, access removal logs, HR termination records

#### CC6.4 - Physical Access

- [ ] Physical access controls implemented
- [ ] Badge/key card access system
- [ ] Visitor access procedures
- [ ] Visitor logs maintained
- [ ] Physical access reviews conducted
- [ ] Data center access restricted
- [ ] Evidence: Badge access logs, visitor logs, physical security reports

#### CC6.5 - Logical Access - Privileged Access

- [ ] Privileged access restricted
- [ ] Privileged access monitored
- [ ] Privileged access logged
- [ ] Privileged access reviews conducted
- [ ] Break-glass procedures documented
- [ ] Evidence: Privileged access logs, monitoring reports, review records

#### CC6.6 - System Operations

- [ ] System operations procedures documented
- [ ] Job scheduling automated where possible
- [ ] Job failures monitored and resolved
- [ ] System performance monitored
- [ ] Evidence: Operations procedures, job logs, performance reports

#### CC6.7 - Change Management

- [ ] Change management process documented
- [ ] Change requests documented and approved
- [ ] Changes tested before production
- [ ] Emergency change procedures established
- [ ] Change success/failure tracked
- [ ] Evidence: Change tickets, approval records, test results

#### CC6.8 - Data Backup and Recovery

- [ ] Backup procedures documented
- [ ] Backups performed regularly (daily recommended)
- [ ] Backup success/failure monitored
- [ ] Backup restoration tested regularly (quarterly recommended)
- [ ] Offsite backup storage
- [ ] Backup encryption implemented
- [ ] Evidence: Backup logs, restoration test results, backup policies

### CC7: System Operations

#### CC7.1 - System Monitoring

- [ ] System availability monitored
- [ ] System performance monitored
- [ ] Capacity planning conducted
- [ ] Alerts configured for critical events
- [ ] Monitoring tools implemented
- [ ] Evidence: Monitoring dashboards, alert logs, capacity reports

#### CC7.2 - Incident Management

- [ ] Incident response plan documented
- [ ] Incident detection mechanisms implemented
- [ ] Incident classification criteria defined
- [ ] Incident response procedures established
- [ ] Incident escalation procedures defined
- [ ] Incidents tracked and documented
- [ ] Post-incident reviews conducted
- [ ] Evidence: Incident response plan, incident tickets, post-incident reports

#### CC7.3 - Change Management

- [ ] Change management policy established
- [ ] Change approval process defined
- [ ] Change testing requirements defined
- [ ] Change rollback procedures established
- [ ] Change communication procedures defined
- [ ] Evidence: Change management policy, change tickets, approval records

#### CC7.4 - Data Backup

- [ ] Backup policy established
- [ ] Backup frequency defined
- [ ] Backup retention periods defined
- [ ] Backup monitoring implemented
- [ ] Backup restoration procedures documented
- [ ] Evidence: Backup policy, backup logs, restoration procedures

#### CC7.5 - Disaster Recovery and Business Continuity

- [ ] Disaster recovery plan documented
- [ ] Business continuity plan documented
- [ ] Recovery time objectives (RTO) defined
- [ ] Recovery point objectives (RPO) defined
- [ ] DR/BC testing conducted annually
- [ ] DR/BC plan reviewed and updated annually
- [ ] Evidence: DR/BC plans, test results, review records

### CC8: Change Management

#### CC8.1 - Change Management Process

- [ ] Change management process documented
- [ ] Change types defined (standard, normal, emergency)
- [ ] Change approval authority defined
- [ ] Change advisory board established (if applicable)
- [ ] Evidence: Change management policy, CAB meeting minutes

### CC9: Risk Mitigation

#### CC9.1 - Vendor Management

- [ ] Vendor risk assessment process established
- [ ] Vendor security assessments conducted
- [ ] Vendor contracts include security requirements
- [ ] Vendor performance monitored
- [ ] Vendor access controlled and monitored
- [ ] Evidence: Vendor assessments, contracts, monitoring reports

#### CC9.2 - Subservice Organizations

- [ ] Subservice organizations identified
- [ ] Subservice organization SOC 2 reports obtained
- [ ] Subservice organization controls reviewed
- [ ] Complementary controls implemented
- [ ] Evidence: Subservice SOC 2 reports, control reviews

## 2. Availability (Optional Criteria)

### A1.1 - Availability Commitments

- [ ] Availability commitments defined (SLAs)
- [ ] Availability targets documented (e.g., 99.9% uptime)
- [ ] Availability measured and reported
- [ ] Availability incidents tracked
- [ ] Evidence: SLAs, availability reports, incident logs

### A1.2 - System Monitoring

- [ ] System availability monitored continuously
- [ ] Performance metrics tracked
- [ ] Capacity planning conducted
- [ ] Alerts configured for availability issues
- [ ] Evidence: Monitoring dashboards, capacity reports

### A1.3 - Incident Response

- [ ] Availability incident response procedures
- [ ] Incident detection and alerting
- [ ] Incident resolution procedures
- [ ] Incident communication to customers
- [ ] Evidence: Incident response procedures, incident tickets

### A1.4 - Disaster Recovery

- [ ] Disaster recovery plan includes availability requirements
- [ ] Failover procedures documented
- [ ] Redundancy implemented
- [ ] DR testing includes availability validation
- [ ] Evidence: DR plan, failover procedures, test results

## 3. Processing Integrity (Optional Criteria)

### PI1.1 - Processing Integrity Commitments

- [ ] Processing integrity commitments defined
- [ ] Data accuracy requirements documented
- [ ] Data completeness requirements documented
- [ ] Data timeliness requirements documented
- [ ] Evidence: Processing integrity policies, SLAs

### PI1.2 - Input Controls

- [ ] Input validation implemented
- [ ] Data format validation
- [ ] Data range validation
- [ ] Duplicate detection
- [ ] Evidence: Input validation rules, validation logs

### PI1.3 - Processing Controls

- [ ] Processing logic documented
- [ ] Processing errors detected and handled
- [ ] Processing completeness verified
- [ ] Processing accuracy verified
- [ ] Evidence: Processing documentation, error logs, reconciliation reports

### PI1.4 - Output Controls

- [ ] Output validation implemented
- [ ] Output completeness verified
- [ ] Output accuracy verified
- [ ] Output distribution controlled
- [ ] Evidence: Output validation procedures, distribution logs

### PI1.5 - Error Handling

- [ ] Error detection mechanisms implemented
- [ ] Error correction procedures established
- [ ] Error logging implemented
- [ ] Error reporting to management
- [ ] Evidence: Error logs, correction procedures, management reports

## 4. Confidentiality (Optional Criteria)

### C1.1 - Confidentiality Commitments

- [ ] Confidentiality commitments defined
- [ ] Confidential information identified
- [ ] Confidentiality requirements documented
- [ ] Evidence: Confidentiality policies, data classification

### C1.2 - Access Controls

- [ ] Access to confidential information restricted
- [ ] Need-to-know basis enforced
- [ ] Confidential data access logged
- [ ] Access reviews for confidential data
- [ ] Evidence: Access control lists, access logs, review reports

### C1.3 - Encryption

- [ ] Confidential data encrypted at rest
- [ ] Confidential data encrypted in transit
- [ ] Encryption key management implemented
- [ ] Encryption algorithms documented
- [ ] Evidence: Encryption policies, key management procedures

### C1.4 - Data Disposal

- [ ] Secure data disposal procedures
- [ ] Data sanitization methods documented
- [ ] Disposal verification procedures
- [ ] Disposal logs maintained
- [ ] Evidence: Disposal procedures, disposal logs

### C1.5 - Non-Disclosure Agreements

- [ ] NDAs executed with employees
- [ ] NDAs executed with contractors
- [ ] NDAs executed with vendors
- [ ] NDA compliance monitored
- [ ] Evidence: Signed NDAs, NDA tracking

## 5. Privacy (Optional Criteria)

### P1.1 - Privacy Notice

- [ ] Privacy notice published and accessible
- [ ] Privacy notice includes required elements
- [ ] Privacy notice updated when practices change
- [ ] Evidence: Privacy notice, update logs

### P1.2 - Choice and Consent

- [ ] Consent obtained for data collection
- [ ] Opt-in/opt-out mechanisms provided
- [ ] Consent preferences managed
- [ ] Consent withdrawal mechanism provided
- [ ] Evidence: Consent records, preference management logs

### P1.3 - Collection

- [ ] Data collection limited to necessary information
- [ ] Collection methods documented
- [ ] Collection purpose documented
- [ ] Evidence: Data collection policies, data inventory

### P1.4 - Use and Retention

- [ ] Data use limited to stated purposes
- [ ] Data retention periods defined
- [ ] Data deletion procedures implemented
- [ ] Evidence: Data retention policy, deletion logs

### P1.5 - Access

- [ ] Data subject access procedures
- [ ] Access requests processed timely
- [ ] Data provided in accessible format
- [ ] Evidence: Access request procedures, request logs

### P1.6 - Disclosure to Third Parties

- [ ] Third-party disclosures documented
- [ ] Third-party agreements include privacy requirements
- [ ] Third-party compliance monitored
- [ ] Evidence: Third-party agreements, disclosure logs

### P1.7 - Security for Privacy

- [ ] Security controls protect personal information
- [ ] Encryption for personal information
- [ ] Access controls for personal information
- [ ] Evidence: Security controls documentation, encryption policies

### P1.8 - Data Quality

- [ ] Data accuracy procedures
- [ ] Data correction procedures
- [ ] Data quality monitoring
- [ ] Evidence: Data quality procedures, correction logs

### P1.9 - Monitoring and Enforcement

- [ ] Privacy compliance monitoring
- [ ] Privacy violations tracked
- [ ] Corrective actions implemented
- [ ] Evidence: Monitoring reports, violation logs, corrective action plans

## Evidence Collection and Management

### Documentation Requirements

- [ ] System description document prepared
- [ ] Control documentation complete
- [ ] Policies and procedures documented
- [ ] Evidence organized by control
- [ ] Evidence retention policy established
- [ ] Evidence stored securely

### Evidence Types

- [ ] Screenshots of system configurations
- [ ] Log files and reports
- [ ] Approval records and tickets
- [ ] Meeting minutes
- [ ] Training records
- [ ] Test results
- [ ] Audit reports
- [ ] Contracts and agreements
- [ ] Policies and procedures
- [ ] Organizational charts
- [ ] Job descriptions

### Evidence Collection Period

- [ ] Evidence collected throughout audit period (6-12 months)
- [ ] Evidence collection automated where possible
- [ ] Evidence gaps identified and addressed
- [ ] Evidence reviewed for completeness
- [ ] Evidence provided to auditor timely

## Audit Process

### Stage 1: Planning and Scoping

- [ ] Kickoff meeting with auditor
- [ ] Audit scope confirmed
- [ ] System description reviewed
- [ ] Control documentation reviewed
- [ ] Evidence request list received
- [ ] Audit timeline confirmed

### Stage 2: Fieldwork

- [ ] Evidence provided to auditor
- [ ] Interviews conducted
- [ ] Walkthroughs performed
- [ ] Control testing performed
- [ ] Deficiencies identified
- [ ] Management responses prepared

### Stage 3: Reporting

- [ ] Draft report reviewed
- [ ] Management responses finalized
- [ ] Final report issued
- [ ] Report distribution managed
- [ ] Report retention procedures followed

## Post-Audit Activities

### Remediation

- [ ] Control deficiencies addressed
- [ ] Remediation plan created
- [ ] Remediation timeline established
- [ ] Remediation completion verified
- [ ] Continuous improvement process established

### Ongoing Compliance

- [ ] Continuous monitoring implemented
- [ ] Control effectiveness monitored
- [ ] Evidence collection ongoing
- [ ] Annual re-audit scheduled
- [ ] SOC 2 report maintained current

## Final Verification

- [ ] All Common Criteria (Security) controls implemented
- [ ] Selected optional criteria controls implemented
- [ ] Control documentation complete
- [ ] Evidence collected for audit period
- [ ] Policies and procedures documented
- [ ] Training completed
- [ ] Vendor management implemented
- [ ] Incident response tested
- [ ] Disaster recovery tested
- [ ] Access reviews conducted
- [ ] Change management followed
- [ ] Monitoring and alerting operational
- [ ] Audit readiness confirmed

## Notes

- SOC 2 Type II requires demonstrating operational effectiveness over time (6-12 months)
- Evidence must be collected throughout the audit period, not just at the end
- Controls must be operating effectively for the entire audit period
- Any control failures or exceptions must be documented and explained
- Management responses to deficiencies are included in the report
- SOC 2 reports are typically valid for 12 months
- Continuous compliance monitoring is essential
- Work closely with your auditor throughout the process
- Start evidence collection early in the audit period
- Automate evidence collection where possible

## Resources

- AICPA Trust Services Criteria: <https://www.aicpa.org/>
- SOC 2 Compliance Guide: <https://www.aicpa.org/interestareas/frc/assuranceadvisoryservices/sorhome.html>
- SOC 2 Auditor Directory: <https://www.aicpa.org/>
- Compliance Automation Tools: Vanta, Drata, Secureframe, Tugboat Logic

**Disclaimer**: This checklist provides general guidance and does not constitute audit or legal advice. Consult with qualified SOC 2 auditors and compliance professionals for your specific situation.
