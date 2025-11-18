# HIPAA Breach Response Plan

## Overview

This Breach Response Plan provides procedures for responding to suspected or confirmed breaches of unsecured Protected Health Information (PHI) in compliance with the HIPAA Breach Notification Rule (45 CFR §§ 164.400-414). A breach is defined as the acquisition, access, use, or disclosure of PHI in a manner not permitted under the Privacy Rule that compromises the security or privacy of the PHI.

## Breach vs. Security Incident

**Security Incident**: Any attempted or successful unauthorized access, use, disclosure, modification, or destruction of information or interference with system operations.

**Breach**: A security incident that compromises the security or privacy of PHI, unless an exception applies.

**Key Difference**: Not all security incidents are breaches. A breach requires that the security or privacy of PHI was compromised.

## Breach Response Team

### Core Team Members

- **Privacy Officer**: Overall breach response coordination
- **Security Officer**: Technical investigation and remediation
- **Legal Counsel**: Legal compliance and notification review
- **IT Director**: System security and forensics
- **Compliance Officer**: Regulatory reporting
- **Communications Director**: Public relations and media response
- **Executive Leadership**: Final decision-making authority

### Contact Information Template

| Role | Name | Phone | Email | Backup Contact |
|------|------|-------|-------|----------------|
| Privacy Officer | [NAME] | [PHONE] | [EMAIL] | [BACKUP] |
| Security Officer | [NAME] | [PHONE] | [EMAIL] | [BACKUP] |
| Legal Counsel | [NAME] | [PHONE] | [EMAIL] | [BACKUP] |

## Breach Detection Procedures

### Detection Methods

**Automated Monitoring**:

- Intrusion detection systems (IDS)
- Security information and event management (SIEM)
- Audit log analysis
- Anomaly detection alerts
- Data loss prevention (DLP) alerts

**Manual Discovery**:

- Employee reports
- Patient complaints
- Business Associate notifications
- External notifications (law enforcement, media)
- Audit findings
- Penetration test results

### Reporting Channels

**Internal Reporting**:

- Email: security@[organization].com
- Phone: [SECURITY HOTLINE]
- Web form: [INCIDENT REPORT URL]
- Anonymous hotline: [ANONYMOUS HOTLINE]

**External Reporting** (for Business Associates):

- Contact: [PRIVACY OFFICER NAME]
- Email: privacy@[organization].com
- Phone: [PRIVACY OFFICER PHONE]
- Required timeframe: Within [24-48] hours of discovery

## Phase 1: Immediate Response (0-24 Hours)

### Step 1: Contain the Breach

**Immediate Actions**:

- [ ] Isolate affected systems from network
- [ ] Disable compromised user accounts
- [ ] Revoke access credentials
- [ ] Preserve evidence (do not delete logs or files)
- [ ] Document all actions taken with timestamps
- [ ] Notify Breach Response Team

**Containment Checklist**:

- [ ] Affected systems identified and isolated
- [ ] Network segments quarantined if necessary
- [ ] Malware removed or systems taken offline
- [ ] Unauthorized access blocked
- [ ] Evidence preserved for forensic analysis
- [ ] Incident response team assembled

### Step 2: Assess the Situation

**Initial Assessment Questions**:

- What type of PHI was involved?
- How many individuals are affected?
- How did the breach occur?
- When did the breach occur?
- When was the breach discovered?
- Has the PHI been recovered?
- Is the breach ongoing?
- Who has been notified?

**Document Initial Findings**:

```markdown
## Incident Report

**Incident ID**: [UNIQUE ID]
**Date/Time Discovered**: [TIMESTAMP]
**Discovered By**: [NAME]
**Incident Type**: [Unauthorized Access / Theft / Loss / Hacking / Other]

**Initial Assessment**:
- PHI Involved: [Description]
- Number of Individuals: [Estimate]
- Systems Affected: [List]
- Suspected Cause: [Description]

**Immediate Actions Taken**:
1. [Action with timestamp]
2. [Action with timestamp]
```

### Step 3: Notify Key Personnel

**Immediate Notifications** (within 1 hour):

- Privacy Officer
- Security Officer
- IT Director
- Executive Leadership

**Secondary Notifications** (within 4 hours):

- Legal Counsel
- Compliance Officer
- Communications Director
- Business Associates (if their systems involved)

## Phase 2: Investigation (24-72 Hours)

### Step 1: Conduct Forensic Investigation

**Investigation Tasks**:

- [ ] Analyze system logs and audit trails
- [ ] Review access logs for affected systems
- [ ] Identify root cause of breach
- [ ] Determine scope of PHI exposure
- [ ] Identify all affected individuals
- [ ] Assess whether PHI was actually acquired or viewed
- [ ] Determine if PHI was further disclosed
- [ ] Document chain of custody for evidence

**Forensic Analysis Checklist**:

- [ ] Preserve disk images of affected systems
- [ ] Collect and analyze network traffic logs
- [ ] Review authentication and access logs
- [ ] Analyze malware (if applicable)
- [ ] Interview relevant personnel
- [ ] Review physical security logs (if applicable)
- [ ] Document all findings with timestamps

### Step 2: Determine if Breach Notification is Required

Use the **4-Factor Risk Assessment** to determine if notification is required:

#### Factor 1: Nature and Extent of PHI Involved

**Low Risk**:

- Limited data elements (name only, no sensitive info)
- No financial or clinical information
- No Social Security numbers

**High Risk**:

- Full medical records
- Social Security numbers
- Financial information
- Diagnosis, treatment, or medication information

#### Factor 2: Unauthorized Person Who Used or Received PHI

**Low Risk**:

- Another covered entity or business associate
- Person with confidentiality obligations
- Person unlikely to retain or further disclose

**High Risk**:

- Unknown third party
- Person with malicious intent
- Public disclosure (internet, media)

#### Factor 3: Whether PHI Was Actually Acquired or Viewed

**Low Risk**:

- PHI was not actually viewed
- Brief inadvertent exposure
- Recipient confirms deletion without viewing

**High Risk**:

- PHI was definitely viewed or acquired
- PHI was downloaded or copied
- Evidence of malicious intent

#### Factor 4: Extent to Which Risk Has Been Mitigated

**Low Risk**:

- PHI was recovered before viewing
- Recipient signed confidentiality agreement
- PHI was encrypted or otherwise unreadable
- Recipient confirmed deletion

**High Risk**:

- PHI cannot be recovered
- No mitigation possible
- PHI was unencrypted
- Ongoing risk of harm

#### Risk Assessment Decision Tree

```
Is this a security incident involving PHI?
├─ No → Document as security incident, no breach notification required
└─ Yes → Was PHI acquired, accessed, used, or disclosed?
    ├─ No → Document as security incident, no breach notification required
    └─ Yes → Does an exception apply?
        ├─ Yes (unintentional, inadvertent, good faith, limited) → Document, no notification required
        └─ No → Conduct 4-factor risk assessment
            ├─ Low risk of compromise → Document decision, no notification required
            └─ Risk of compromise → BREACH - Notification required
```

### Step 3: Document Risk Assessment

**Risk Assessment Template**:

```markdown
## Breach Risk Assessment

**Incident ID**: [ID]
**Assessment Date**: [DATE]
**Assessed By**: [NAME, TITLE]

### Factor 1: Nature and Extent of PHI
- Data elements involved: [LIST]
- Sensitivity level: [LOW / MEDIUM / HIGH]
- Number of individuals: [NUMBER]

### Factor 2: Unauthorized Person
- Identity: [KNOWN / UNKNOWN]
- Relationship: [DESCRIPTION]
- Likelihood of retention/disclosure: [LOW / MEDIUM / HIGH]

### Factor 3: Actual Acquisition or Viewing
- PHI actually viewed: [YES / NO / UNKNOWN]
- Evidence: [DESCRIPTION]
- Duration of exposure: [TIMEFRAME]

### Factor 4: Risk Mitigation
- Mitigation actions taken: [LIST]
- PHI recovered: [YES / NO]
- Effectiveness of mitigation: [LOW / MEDIUM / HIGH]

### Conclusion
- Is this a breach requiring notification? [YES / NO]
- Rationale: [EXPLANATION]
- Approved by: [NAME, TITLE, DATE]
```

## Phase 3: Notification (Within 60 Days)

### Notification Requirements

#### Individual Notification

**Timeline**: Within 60 days of discovery

**Method**:

- First-class mail to last known address
- Email if individual agreed to electronic notice
- Substitute notice if contact information insufficient

**Required Content**:

1. Brief description of what happened
2. Date of breach and date of discovery
3. Types of PHI involved
4. Steps individuals should take to protect themselves
5. What the organization is doing to investigate, mitigate harm, and prevent future breaches
6. Contact information for questions

**Individual Notification Letter Template**:

```
[DATE]

[INDIVIDUAL NAME]
[ADDRESS]

Re: Notice of Data Breach

Dear [NAME]:

We are writing to inform you of a data breach that may have affected your protected health information.

**What Happened**
On [DATE], we discovered that [DESCRIPTION OF BREACH]. We immediately took steps to [CONTAINMENT ACTIONS].

**What Information Was Involved**
The information that may have been accessed includes: [LIST OF PHI ELEMENTS].

**What We Are Doing**
We have [DESCRIPTION OF INVESTIGATION AND REMEDIATION]. We have also [ADDITIONAL SECURITY MEASURES].

**What You Can Do**
We recommend that you [SPECIFIC RECOMMENDATIONS, e.g., monitor credit reports, change passwords, watch for suspicious activity].

**For More Information**
If you have questions, please contact our Privacy Officer at [PHONE] or [EMAIL]. You may also file a complaint with the U.S. Department of Health and Human Services Office for Civil Rights.

We sincerely apologize for this incident and any inconvenience it may cause.

Sincerely,

[NAME]
[TITLE]
[ORGANIZATION]
```

#### Media Notification

**Required if**: Breach affects more than 500 residents of a state or jurisdiction

**Timeline**: Within 60 days of discovery

**Method**: Prominent media outlets serving the affected area

**Media Statement Template**:

```
FOR IMMEDIATE RELEASE

[ORGANIZATION NAME] Announces Data Breach Affecting [NUMBER] Individuals

[CITY, STATE] - [DATE] - [Organization Name] is notifying [number] individuals that their protected health information may have been compromised in a data breach discovered on [date].

[Brief description of what happened, what information was involved, and what the organization is doing]

Affected individuals are being notified by mail and are encouraged to [recommended actions].

For more information, individuals may contact [contact information] or visit [website].

###

Contact:
[NAME]
[TITLE]
[PHONE]
[EMAIL]
```

#### HHS Notification

**Timeline**:

- **500+ individuals**: Within 60 days of discovery via HHS Breach Portal
- **< 500 individuals**: Annual notification (within 60 days of end of calendar year)

**Method**: HHS Breach Notification Portal at <https://ocrportal.hhs.gov/ocr/breach/wizard_breach.jsf>

**Required Information**:

- Name and contact information of covered entity
- Business Associate involved (if applicable)
- Date of breach and date of discovery
- Number of individuals affected
- Brief description of breach
- Types of PHI involved
- Steps taken to mitigate harm

## Phase 4: Remediation and Prevention

### Immediate Remediation

**Technical Remediation**:

- [ ] Patch vulnerabilities that led to breach
- [ ] Implement additional security controls
- [ ] Enhance monitoring and alerting
- [ ] Update access controls
- [ ] Strengthen authentication (implement MFA)
- [ ] Encrypt PHI at rest and in transit
- [ ] Improve backup and recovery procedures

**Administrative Remediation**:

- [ ] Update policies and procedures
- [ ] Conduct additional staff training
- [ ] Review and update Business Associate Agreements
- [ ] Implement sanctions for responsible parties
- [ ] Enhance incident response procedures
- [ ] Conduct additional risk assessments

**Physical Remediation**:

- [ ] Improve facility access controls
- [ ] Enhance device security
- [ ] Implement secure disposal procedures
- [ ] Add security cameras or monitoring
- [ ] Secure workstations and devices

### Post-Incident Review

**Review Meeting** (within 30 days of incident closure):

- [ ] Review timeline of events
- [ ] Assess effectiveness of response
- [ ] Identify lessons learned
- [ ] Update incident response plan
- [ ] Implement preventive measures
- [ ] Document improvements

**Post-Incident Report Template**:

```markdown
## Post-Incident Review Report

**Incident ID**: [ID]
**Review Date**: [DATE]
**Attendees**: [LIST]

### Incident Summary
[Brief description of what happened]

### Response Timeline
| Date/Time | Action Taken | Responsible Party |
|-----------|--------------|-------------------|
| [TIMESTAMP] | [ACTION] | [NAME] |

### What Went Well
- [Item 1]
- [Item 2]

### What Could Be Improved
- [Item 1]
- [Item 2]

### Root Cause Analysis
[Description of underlying causes]

### Preventive Measures
| Measure | Responsible Party | Target Date | Status |
|---------|------------------|-------------|--------|
| [MEASURE] | [NAME] | [DATE] | [STATUS] |

### Lessons Learned
[Key takeaways]

### Updated Procedures
[List of updated policies/procedures]
```

## Breach Notification Exceptions

Notification is **NOT required** if:

### Exception 1: Unintentional Acquisition, Access, or Use

- Workforce member or person acting under authority of covered entity
- Made in good faith and within scope of authority
- Does not result in further use or disclosure

**Example**: Nurse accidentally opens wrong patient's chart, immediately closes it, does not share information.

### Exception 2: Inadvertent Disclosure

- From person authorized to access PHI
- To another person authorized to access PHI at same organization
- Information cannot reasonably be retained

**Example**: Doctor discusses patient with another doctor in hallway, overheard by third doctor who is also authorized to access PHI.

### Exception 3: Good Faith Belief PHI Not Retained

- Unauthorized person to whom disclosure was made
- Would not reasonably have been able to retain the information

**Example**: Fax sent to wrong number, recipient confirms they did not read it and destroyed it immediately.

## Breach Notification Timelines Summary

| Notification Type | Timeline | Method |
|------------------|----------|--------|
| Individuals (500+) | Within 60 days | First-class mail or email |
| Individuals (< 500) | Within 60 days | First-class mail or email |
| Media (500+ in state) | Within 60 days | Prominent media outlets |
| HHS (500+) | Within 60 days | HHS Breach Portal |
| HHS (< 500) | Within 60 days of year end | HHS Breach Portal |
| Business Associate to Covered Entity | Without unreasonable delay, no more than 60 days | As specified in BAA |

## Penalties for Non-Compliance

### Civil Monetary Penalties

| Violation Category | Minimum Penalty | Maximum Penalty (per violation) | Annual Maximum |
|-------------------|-----------------|--------------------------------|----------------|
| Unknowing | $100 | $50,000 | $1,500,000 |
| Reasonable Cause | $1,000 | $50,000 | $1,500,000 |
| Willful Neglect (corrected) | $10,000 | $50,000 | $1,500,000 |
| Willful Neglect (not corrected) | $50,000 | $50,000 | $1,500,000 |

### Criminal Penalties

- **Knowingly obtaining or disclosing PHI**: Up to $50,000 fine and 1 year in prison
- **Under false pretenses**: Up to $100,000 fine and 5 years in prison
- **With intent to sell, transfer, or use for commercial advantage, personal gain, or malicious harm**: Up to $250,000 fine and 10 years in prison

## Breach Response Checklist

### Immediate Response (0-24 hours)

- [ ] Contain the breach
- [ ] Preserve evidence
- [ ] Notify Breach Response Team
- [ ] Document initial findings
- [ ] Begin investigation

### Investigation (24-72 hours)

- [ ] Conduct forensic analysis
- [ ] Identify affected individuals
- [ ] Determine scope of PHI exposure
- [ ] Conduct 4-factor risk assessment
- [ ] Document decision on notification requirement

### Notification (Within 60 days)

- [ ] Notify affected individuals
- [ ] Notify media (if 500+ in state)
- [ ] Notify HHS via Breach Portal
- [ ] Notify Business Associates (if applicable)
- [ ] Document all notifications

### Remediation

- [ ] Implement technical fixes
- [ ] Update policies and procedures
- [ ] Conduct additional training
- [ ] Enhance security controls
- [ ] Conduct post-incident review
- [ ] Update incident response plan

## References

- HIPAA Breach Notification Rule: 45 CFR §§ 164.400-414
- HHS Breach Notification Guidance: <https://www.hhs.gov/hipaa/for-professionals/breach-notification/index.html>
- HHS Breach Portal: <https://ocrportal.hhs.gov/ocr/breach/wizard_breach.jsf>
- OCR Breach Notification FAQs: <https://www.hhs.gov/hipaa/for-professionals/breach-notification/breach-notification-faqs/index.html>
