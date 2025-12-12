# Security Review Checklist

Use this checklist to conduct comprehensive security audits of your application to identify and mitigate vulnerabilities.

## 1. Authentication

- [ ] Strong password requirements enforced (length, complexity)
- [ ] Password hashing uses secure algorithm (bcrypt, Argon2, PBKDF2)
- [ ] Password hashing uses appropriate cost factor
- [ ] No passwords stored in plain text
- [ ] No passwords logged or exposed in errors
- [ ] Multi-factor authentication (MFA) available or enforced
- [ ] Account lockout after failed login attempts
- [ ] Login attempts are rate-limited
- [ ] Session tokens are cryptographically secure
- [ ] Session tokens are regenerated after login
- [ ] Session timeout is configured appropriately
- [ ] Logout functionality properly terminates sessions
- [ ] "Remember me" functionality is secure (if implemented)
- [ ] Password reset flow is secure (token-based, time-limited)
- [ ] Password reset tokens are single-use
- [ ] No user enumeration vulnerabilities (login, registration, password reset)

## 2. Authorization

- [ ] Authorization checks on all protected endpoints
- [ ] Authorization checks on all protected resources
- [ ] Principle of least privilege enforced
- [ ] Role-based access control (RBAC) implemented correctly
- [ ] Attribute-based access control (ABAC) implemented correctly (if used)
- [ ] No horizontal privilege escalation vulnerabilities
- [ ] No vertical privilege escalation vulnerabilities
- [ ] Direct object references are protected (no IDOR vulnerabilities)
- [ ] Authorization checks cannot be bypassed
- [ ] API endpoints require proper authentication
- [ ] File access is properly authorized
- [ ] Admin functions require admin privileges
- [ ] Authorization is checked on server-side (not just client-side)

## 3. Input Validation

- [ ] All user input is validated
- [ ] Validation is performed on server-side (not just client-side)
- [ ] Whitelist validation used where possible
- [ ] Input length limits enforced
- [ ] Input type validation enforced
- [ ] Input format validation enforced (email, phone, etc.)
- [ ] File upload validation (type, size, content)
- [ ] File upload scanning for malware (if applicable)
- [ ] No code injection vulnerabilities
- [ ] No command injection vulnerabilities
- [ ] No LDAP injection vulnerabilities
- [ ] No XML injection vulnerabilities
- [ ] No template injection vulnerabilities
- [ ] Validation errors don't expose system information

## 4. SQL Injection Prevention

- [ ] Parameterized queries used for all database operations
- [ ] No string concatenation for SQL queries
- [ ] ORM used correctly (no raw SQL with user input)
- [ ] Stored procedures use parameterized inputs
- [ ] Database user has minimal privileges
- [ ] No dynamic SQL with user input
- [ ] Input validation before database operations
- [ ] SQL injection testing performed
- [ ] Database errors don't expose schema information

## 5. Cross-Site Scripting (XSS) Prevention

- [ ] All user input is escaped/encoded for output
- [ ] Context-appropriate encoding used (HTML, JavaScript, URL, CSS)
- [ ] Content Security Policy (CSP) header configured
- [ ] No inline JavaScript in HTML
- [ ] No eval() or similar dangerous functions
- [ ] DOM manipulation is safe
- [ ] User-generated content is sanitized
- [ ] Rich text editor output is sanitized
- [ ] XSS testing performed (reflected, stored, DOM-based)
- [ ] HTTPOnly flag set on cookies
- [ ] Secure flag set on cookies (HTTPS only)

## 6. Cross-Site Request Forgery (CSRF) Protection

- [ ] CSRF tokens implemented for state-changing operations
- [ ] CSRF tokens are unique per session
- [ ] CSRF tokens are validated on server-side
- [ ] SameSite cookie attribute set appropriately
- [ ] Double-submit cookie pattern used (if applicable)
- [ ] GET requests don't modify state
- [ ] CSRF protection tested

## 7. Secure Token Storage

- [ ] Authentication tokens stored securely (HTTPOnly cookies or secure storage)
- [ ] No tokens in localStorage (XSS vulnerable)
- [ ] No tokens in URL parameters
- [ ] Tokens are encrypted in transit (HTTPS)
- [ ] Refresh tokens stored securely
- [ ] Token expiration implemented
- [ ] Token revocation mechanism exists
- [ ] Tokens are invalidated on logout
- [ ] JWT secrets are strong and rotated
- [ ] JWT algorithms are secure (no "none" algorithm)

## 8. Encryption at Rest

- [ ] Sensitive data encrypted in database
- [ ] Encryption algorithm is strong (AES-256)
- [ ] Encryption keys stored securely (not in code)
- [ ] Key management system in place
- [ ] Key rotation policy defined and implemented
- [ ] Backups are encrypted
- [ ] File storage is encrypted (if applicable)
- [ ] Full disk encryption enabled (if applicable)
- [ ] Database encryption enabled (if supported)

## 9. Encryption in Transit

- [ ] HTTPS enforced on all endpoints
- [ ] HTTP redirects to HTTPS
- [ ] TLS 1.2 or higher required
- [ ] TLS 1.0 and 1.1 disabled
- [ ] Strong cipher suites configured
- [ ] Weak cipher suites disabled
- [ ] SSL/TLS certificates valid and not expired
- [ ] Certificate chain properly configured
- [ ] HSTS header configured
- [ ] Certificate pinning implemented (mobile apps)
- [ ] No mixed content (HTTP resources on HTTPS pages)

## 10. PII Handling

- [ ] PII identified and documented
- [ ] PII access is logged
- [ ] PII is encrypted at rest
- [ ] PII is encrypted in transit
- [ ] PII is not logged
- [ ] PII is not exposed in error messages
- [ ] PII is not exposed in URLs
- [ ] PII access is authorized
- [ ] PII retention policy defined
- [ ] PII deletion mechanism exists
- [ ] Data minimization practiced (collect only necessary PII)
- [ ] User consent obtained for PII collection

## 11. GDPR Compliance (If Applicable)

- [ ] Privacy policy published and accessible
- [ ] User consent mechanism implemented
- [ ] Right to access implemented (data export)
- [ ] Right to erasure implemented (data deletion)
- [ ] Right to rectification implemented (data correction)
- [ ] Right to data portability implemented
- [ ] Data processing records maintained
- [ ] Data breach notification procedures in place
- [ ] Data Protection Impact Assessment (DPIA) conducted
- [ ] Data Processing Agreements (DPA) with processors
- [ ] Cookie consent banner implemented (if applicable)
- [ ] Legitimate interest documented (if applicable)

## 12. Dependency Vulnerabilities

- [ ] All dependencies are up to date
- [ ] Dependency vulnerability scanning enabled
- [ ] No known high/critical vulnerabilities in dependencies
- [ ] Dependency updates tested before deployment
- [ ] Unused dependencies removed
- [ ] Dependency sources are trusted
- [ ] Lock files committed (package-lock.json, Gemfile.lock, etc.)
- [ ] Automated dependency updates configured (Dependabot, Renovate)
- [ ] Security advisories monitored

## 13. Security Headers

- [ ] Content-Security-Policy (CSP) header configured
- [ ] X-Content-Type-Options: nosniff header set
- [ ] X-Frame-Options: DENY or SAMEORIGIN header set
- [ ] X-XSS-Protection: 1; mode=block header set (legacy browsers)
- [ ] Strict-Transport-Security (HSTS) header set
- [ ] Referrer-Policy header configured
- [ ] Permissions-Policy header configured
- [ ] No sensitive information in response headers
- [ ] Server header removed or obscured
- [ ] X-Powered-By header removed

## 14. Rate Limiting

- [ ] Rate limiting implemented on authentication endpoints
- [ ] Rate limiting implemented on API endpoints
- [ ] Rate limiting implemented on resource-intensive operations
- [ ] Rate limits are appropriate for use case
- [ ] Rate limit exceeded responses are appropriate (429 status)
- [ ] Rate limiting is per-user or per-IP
- [ ] Rate limiting cannot be easily bypassed
- [ ] DDoS protection in place (if applicable)

## 15. Session Management

- [ ] Session IDs are cryptographically random
- [ ] Session IDs are sufficiently long
- [ ] Session IDs regenerated after login
- [ ] Session timeout configured appropriately
- [ ] Absolute session timeout enforced
- [ ] Idle session timeout enforced
- [ ] Concurrent session handling defined
- [ ] Session fixation attacks prevented
- [ ] Session hijacking attacks prevented
- [ ] Logout invalidates session on server-side
- [ ] Session data stored securely

## 16. API Security

- [ ] API authentication required
- [ ] API authorization enforced
- [ ] API rate limiting implemented
- [ ] API versioning implemented
- [ ] API input validation performed
- [ ] API error messages don't expose sensitive information
- [ ] API documentation doesn't expose sensitive endpoints
- [ ] CORS configured properly (not wildcard in production)
- [ ] API keys are rotatable
- [ ] API keys are not exposed in client-side code
- [ ] GraphQL query depth limiting (if applicable)
- [ ] GraphQL query complexity limiting (if applicable)

## 17. File Upload Security

- [ ] File type validation (whitelist, not blacklist)
- [ ] File size limits enforced
- [ ] File content validation (not just extension)
- [ ] Uploaded files scanned for malware
- [ ] Uploaded files stored outside web root
- [ ] Uploaded files served with correct Content-Type
- [ ] Uploaded files served with Content-Disposition: attachment
- [ ] No code execution from upload directory
- [ ] File names sanitized
- [ ] No path traversal vulnerabilities

## 18. Error Handling and Logging

- [ ] Error messages don't expose sensitive information
- [ ] Error messages don't expose stack traces in production
- [ ] Error messages don't expose database schema
- [ ] Error messages don't expose file paths
- [ ] Errors are logged with sufficient detail for debugging
- [ ] Sensitive data is not logged (passwords, tokens, PII)
- [ ] Logs are stored securely
- [ ] Log access is restricted
- [ ] Logs are monitored for security events
- [ ] Log injection attacks prevented

## 19. Third-Party Integrations

- [ ] Third-party services use secure communication (HTTPS)
- [ ] Third-party API keys stored securely
- [ ] Third-party services are trusted and vetted
- [ ] Data shared with third parties is minimized
- [ ] Data Processing Agreements in place
- [ ] Third-party service failures handled gracefully
- [ ] Third-party service timeouts configured
- [ ] Third-party webhooks validated (signature verification)

## 20. Infrastructure Security

- [ ] Servers are patched and up to date
- [ ] Unnecessary services disabled
- [ ] Firewall configured properly
- [ ] SSH access secured (key-based, no root login)
- [ ] Database not exposed to internet
- [ ] Admin interfaces not exposed to internet
- [ ] Network segmentation implemented
- [ ] Intrusion detection system (IDS) in place
- [ ] Security groups/firewall rules follow least privilege
- [ ] Backup security verified

## 21. Code Security

- [ ] No hardcoded secrets in code
- [ ] No commented-out sensitive code
- [ ] No debug code in production
- [ ] No console.log with sensitive data
- [ ] Code review process includes security review
- [ ] Static application security testing (SAST) performed
- [ ] Dynamic application security testing (DAST) performed
- [ ] Secrets scanning in CI/CD pipeline
- [ ] Code signing implemented (if applicable)

## 22. Mobile App Security (If Applicable)

- [ ] Certificate pinning implemented
- [ ] Root/jailbreak detection implemented
- [ ] Secure local storage used
- [ ] No sensitive data in app logs
- [ ] No sensitive data in screenshots/app switcher
- [ ] Biometric authentication implemented (if applicable)
- [ ] App transport security configured
- [ ] Code obfuscation applied
- [ ] Reverse engineering protections in place

## 23. Incident Response

- [ ] Incident response plan documented
- [ ] Security incident contacts identified
- [ ] Incident detection mechanisms in place
- [ ] Incident logging and monitoring configured
- [ ] Incident escalation procedures defined
- [ ] Incident communication plan prepared
- [ ] Post-incident review process defined
- [ ] Security breach notification procedures in place

## 24. Security Testing

- [ ] Automated security scanning in CI/CD
- [ ] Manual penetration testing performed
- [ ] Vulnerability assessment conducted
- [ ] Security code review performed
- [ ] OWASP Top 10 vulnerabilities tested
- [ ] Security testing results documented
- [ ] Vulnerabilities prioritized and tracked
- [ ] Remediation plan for identified vulnerabilities

## 25. Compliance and Policies

- [ ] Security policy documented
- [ ] Acceptable use policy defined
- [ ] Data classification policy defined
- [ ] Access control policy defined
- [ ] Incident response policy defined
- [ ] Vulnerability management policy defined
- [ ] Security awareness training provided
- [ ] Compliance requirements identified (GDPR, HIPAA, PCI DSS, etc.)
- [ ] Compliance audits scheduled

## Review Process

### Preparation

- [ ] Gather all relevant documentation
- [ ] Set up testing environment
- [ ] Prepare security testing tools
- [ ] Identify scope of review

### Execution

- [ ] Review code for security issues
- [ ] Test authentication and authorization
- [ ] Test input validation
- [ ] Test for injection vulnerabilities
- [ ] Test for XSS vulnerabilities
- [ ] Test for CSRF vulnerabilities
- [ ] Review security configurations
- [ ] Test API security
- [ ] Review third-party integrations
- [ ] Test error handling

### Reporting

- [ ] Document all findings
- [ ] Prioritize vulnerabilities (critical, high, medium, low)
- [ ] Provide remediation recommendations
- [ ] Create action plan with timelines
- [ ] Assign remediation responsibilities

### Follow-up

- [ ] Verify vulnerabilities are fixed
- [ ] Re-test after remediation
- [ ] Update security documentation
- [ ] Schedule next security review

## Notes

- Security is an ongoing process, not a one-time check
- Prioritize critical and high-severity issues
- Automate security testing where possible
- Stay informed about new vulnerabilities and threats
- Regular security reviews are essential
- Security training for development team is crucial
- Defense in depth - multiple layers of security
