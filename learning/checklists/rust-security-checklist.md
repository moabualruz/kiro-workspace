# Rust Security Checklist

## Overview

This checklist ensures comprehensive security review of Rust projects. Use this checklist to identify and address common security vulnerabilities and best practices.

## Dependency Security

- [ ] **Audit Dependencies for Vulnerabilities**
  - Run: `cargo audit`
  - Verify: No known vulnerabilities reported
  - Success Criteria: Exit code 0, no vulnerabilities found

- [ ] **Review Dependency Licenses**
  - Run: `cargo deny check licenses`
  - Verify: All licenses are acceptable
  - Check: No GPL or incompatible licenses
  - Success Criteria: All licenses approved

- [ ] **Check for Unmaintained Dependencies**
  - Run: `cargo outdated`
  - Verify: No unmaintained dependencies
  - Check: Dependencies are actively maintained
  - Success Criteria: All dependencies are maintained

- [ ] **Minimize Dependency Count**
  - Run: `cargo tree`
  - Verify: No unnecessary dependencies
  - Check: Each dependency is justified
  - Success Criteria: Dependency tree is minimal

- [ ] **Pin Dependency Versions**
  - Verify: No wildcard versions in Cargo.toml
  - Check: All versions are specific
  - Success Criteria: All versions are pinned

## Input Validation

- [ ] **Validate All User Input**
  - Verify: All CLI arguments are validated
  - Check: All file inputs are validated
  - Check: All network inputs are validated
  - Success Criteria: All inputs are validated

- [ ] **Prevent Injection Attacks**
  - Verify: No string concatenation in SQL/commands
  - Check: Use parameterized queries
  - Check: Use proper escaping
  - Success Criteria: No injection vulnerabilities

- [ ] **Validate File Paths**
  - Verify: Path traversal is prevented
  - Check: Paths are canonicalized
  - Check: Paths are within expected directories
  - Success Criteria: Path validation is in place

- [ ] **Validate Data Types**
  - Verify: Type validation is enforced
  - Check: Ranges are validated
  - Check: Formats are validated
  - Success Criteria: Type validation is complete

- [ ] **Sanitize Output**
  - Verify: Output is properly escaped
  - Check: No unescaped user data in output
  - Check: HTML/XML is properly encoded
  - Success Criteria: Output is sanitized

## Sensitive Data Handling

- [ ] **No Hardcoded Secrets**
  - Run: `git log -p | grep -i "password\|secret\|key\|token"`
  - Verify: No secrets in git history
  - Check: No secrets in code
  - Success Criteria: No hardcoded secrets found

- [ ] **Secure String Handling**
  - Verify: Sensitive strings use `zeroize` crate
  - Check: Passwords are cleared from memory
  - Check: API keys are cleared from memory
  - Success Criteria: Sensitive data is zeroized

- [ ] **Environment Variables for Secrets**
  - Verify: Secrets loaded from environment
  - Check: Not logged or printed
  - Check: Not stored in config files
  - Success Criteria: Secrets use environment variables

- [ ] **Secure Logging**
  - Verify: No sensitive data in logs
  - Check: Passwords are not logged
  - Check: API keys are not logged
  - Check: PII is not logged
  - Success Criteria: Logging is secure

- [ ] **Secure Error Messages**
  - Verify: Error messages don't leak information
  - Check: No stack traces in user-facing errors
  - Check: No sensitive data in error messages
  - Success Criteria: Error messages are safe

## Cryptography

- [ ] **Use Established Crypto Libraries**
  - Verify: Using `ring`, `rustls`, or similar
  - Check: Not implementing custom crypto
  - Success Criteria: Established libraries are used

- [ ] **Proper Random Number Generation**
  - Verify: Using `rand` or `getrandom` crate
  - Check: Not using weak RNG
  - Check: Seeding is proper
  - Success Criteria: RNG is cryptographically secure

- [ ] **Secure Hash Functions**
  - Verify: Using SHA-256 or better
  - Check: Not using MD5 or SHA-1
  - Check: Salts are used for passwords
  - Success Criteria: Hash functions are secure

- [ ] **Proper Key Management**
  - Verify: Keys are not hardcoded
  - Check: Keys are rotated regularly
  - Check: Key storage is secure
  - Success Criteria: Key management is proper

- [ ] **TLS Configuration**
  - Verify: TLS 1.2 or higher
  - Check: Certificate validation is enabled
  - Check: Hostname verification is enabled
  - Success Criteria: TLS is properly configured

## Authentication & Authorization

- [ ] **Authentication Implemented**
  - Verify: User authentication is required
  - Check: Credentials are validated
  - Check: Sessions are managed securely
  - Success Criteria: Authentication is in place

- [ ] **Authorization Enforced**
  - Verify: Access control is enforced
  - Check: Users can only access their data
  - Check: Admin functions are protected
  - Success Criteria: Authorization is enforced

- [ ] **Password Security**
  - Verify: Passwords are hashed (not encrypted)
  - Check: Using `argon2` or `bcrypt`
  - Check: Salts are used
  - Success Criteria: Password security is proper

- [ ] **Session Management**
  - Verify: Sessions have expiration
  - Check: Sessions are invalidated on logout
  - Check: Session tokens are secure
  - Success Criteria: Session management is secure

- [ ] **Multi-Factor Authentication** (if applicable)
  - Verify: MFA is supported
  - Check: MFA is enforced for sensitive operations
  - Success Criteria: MFA is implemented

## Code Review

- [ ] **Unsafe Code Reviewed**
  - Verify: All `unsafe` blocks are documented
  - Check: Safety invariants are documented
  - Check: Unsafe code is minimal
  - Success Criteria: Unsafe code is justified

- [ ] **No Panics in Production Code**
  - Verify: No `unwrap()` in library code
  - Check: No `expect()` in critical paths
  - Check: Errors are handled properly
  - Success Criteria: No panics in production

- [ ] **Race Conditions Prevented**
  - Verify: Shared state is protected
  - Check: Using `Arc<Mutex<T>>` or `Arc<RwLock<T>>`
  - Check: No data races
  - Success Criteria: Race conditions are prevented

- [ ] **Buffer Overflows Prevented**
  - Verify: No manual memory management
  - Check: Bounds checking is in place
  - Check: No buffer overflows possible
  - Success Criteria: Buffer overflows are prevented

- [ ] **Integer Overflows Prevented**
  - Verify: Checked arithmetic where needed
  - Check: Using `checked_add`, `checked_mul`, etc.
  - Check: No integer overflows possible
  - Success Criteria: Integer overflows are prevented

## API Security

- [ ] **CORS Configured** (if web-based)
  - Verify: CORS headers are set correctly
  - Check: Only allowed origins
  - Check: Credentials are handled properly
  - Success Criteria: CORS is properly configured

- [ ] **Rate Limiting Implemented** (if applicable)
  - Verify: Rate limiting is in place
  - Check: Limits are reasonable
  - Check: Clients are throttled
  - Success Criteria: Rate limiting is implemented

- [ ] **API Versioning**
  - Verify: API versions are managed
  - Check: Deprecated endpoints are handled
  - Check: Breaking changes are documented
  - Success Criteria: API versioning is in place

- [ ] **Input Size Limits**
  - Verify: Request size limits are enforced
  - Check: Payload size is limited
  - Check: No DoS via large payloads
  - Success Criteria: Size limits are enforced

## Compliance

- [ ] **GDPR Compliance** (if applicable)
  - Verify: User data is protected
  - Check: Data deletion is supported
  - Check: Data export is supported
  - Success Criteria: GDPR requirements met

- [ ] **HIPAA Compliance** (if applicable)
  - Verify: PHI is encrypted
  - Check: Access is logged
  - Check: Audit trails are maintained
  - Success Criteria: HIPAA requirements met

- [ ] **PCI DSS Compliance** (if handling payments)
  - Verify: Payment data is encrypted
  - Check: PCI standards are followed
  - Check: Compliance is verified
  - Success Criteria: PCI DSS requirements met

## Testing

- [ ] **Security Tests Written**
  - Verify: Tests for input validation
  - Check: Tests for authentication
  - Check: Tests for authorization
  - Success Criteria: Security tests are comprehensive

- [ ] **Fuzzing Performed** (if applicable)
  - Run: `cargo fuzz`
  - Verify: No crashes or panics
  - Check: Edge cases are handled
  - Success Criteria: Fuzzing passes

- [ ] **Penetration Testing** (if applicable)
  - Verify: External security review completed
  - Check: Vulnerabilities are addressed
  - Success Criteria: Penetration testing passed

## Documentation

- [ ] **Security Policy Documented**
  - Verify: SECURITY.md exists
  - Check: Vulnerability reporting process is clear
  - Check: Response timeline is documented
  - Success Criteria: Security policy is documented

- [ ] **Security Considerations Documented**
  - Verify: Known limitations are documented
  - Check: Security assumptions are clear
  - Check: Threat model is documented
  - Success Criteria: Security considerations are clear

- [ ] **Dependencies Documented**
  - Verify: Why each dependency is needed
  - Check: Security implications are noted
  - Success Criteria: Dependencies are justified

## Related Documentation

- **Best Practices**: [best-practices/rust/security.md](../../best-practices/rust/security.md)
- **Security Compliance**: [.ai/control-sack/security-compliance.md](../../.ai/control-sack/security-compliance.md)
- **OWASP Top 10**: https://owasp.org/www-project-top-ten/
- **Rust Security Guidelines**: https://anssi-fr.github.io/rust-guide/

## Notes

- Security is an ongoing process, not a one-time checklist
- Review this checklist regularly as threats evolve
- Consider hiring external security auditors for critical systems
- Keep dependencies updated to patch security vulnerabilities
- Monitor security advisories for your dependencies
