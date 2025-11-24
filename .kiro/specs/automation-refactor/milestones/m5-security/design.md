# Design: Milestone 5 - Security Hardening

## Overview

Milestone 5 audits and improves security practices, validates input handling, and ensures compliance with security standards. This design addresses four critical security areas: input validation, file and environment security, logging security, and dependency management.

## Architecture

### Input Validation System (M5-1)

**Purpose**: Protect against malicious input by validating all user-supplied data before processing.

**Components**:

1. **Input Validator Module** (`src/infrastructure/security/input_validator.rs`)
   - Type validation (string, integer, boolean, etc.)
   - Length constraints enforcement
   - Format validation (regex patterns, email, URL, etc.)
   - Range validation for numeric inputs

2. **Path Sanitizer** (`src/infrastructure/security/path_sanitizer.rs`)
   - Directory traversal prevention using canonical paths
   - Whitelist-based path validation
   - Symlink resolution and validation
   - Relative path normalization

3. **CLI Argument Parser** (via `clap` v4)
   - Type-safe argument parsing with `value_parser`
   - Range validation for numeric arguments
   - Enum-based choices for restricted values
   - Automatic validation error messages

**Design Rationale**:
- Validation happens at system boundaries (CLI, API, file operations)
- Sanitization removes dangerous characters before processing
- Path validation uses canonical paths to prevent directory traversal attacks
- CLI argument parsing leverages `clap`'s built-in validation capabilities

**Key Patterns**:
- Fail-fast validation: reject invalid input immediately
- Whitelist approach: only allow known-good patterns
- Type-driven validation: use Rust's type system for constraints

### File and Environment Security (M5-2)

**Purpose**: Ensure secure file operations and environment variable handling.

**Components**:

1. **File Security Manager** (`src/infrastructure/security/file_security.rs`)
   - Permission verification before file access
   - Secure temporary file creation with `tempfile` crate
   - Automatic cleanup of temporary files
   - Restrictive permissions (0600) on sensitive files

2. **Environment Variable Handler** (`src/infrastructure/security/env_handler.rs`)
   - Presence validation before use
   - Type conversion with error handling
   - Never log environment variable values
   - Secure defaults for missing variables

3. **Error Handler** (enhanced in `src/infrastructure/error_handling.rs`)
   - Generic error messages for end users
   - Detailed logging for audit trails
   - No file paths or system details in user-facing errors
   - Structured error logging with context

**Design Rationale**:
- Principle of least privilege: files created with minimal permissions
- Temporary files use secure creation methods that prevent race conditions
- Environment variables treated as sensitive data
- Error messages distinguish between user-facing and internal logging

**Key Patterns**:
- Secure temporary file creation using `tempfile::NamedTempFile`
- Permission checks using `std::fs::metadata()` and `Permissions`
- Environment variable validation with `std::env::var()` error handling

### Logging Security (M5-3)

**Purpose**: Prevent sensitive information leaks through logs and error messages.

**Components**:

1. **Sensitive Data Redactor** (`src/infrastructure/security/redactor.rs`)
   - Pattern-based detection of sensitive data (passwords, API keys, tokens)
   - Automatic redaction in log output
   - Configurable redaction patterns
   - Support for PII/PHI detection

2. **Secure String Handler** (using `zeroize` crate)
   - Automatic memory zeroing for sensitive strings
   - `SecretString` wrapper type for sensitive data
   - Prevents accidental logging of secrets
   - Zeroization on drop

3. **Debug Output Controller**
   - Conditional debug logging based on build profile
   - Redaction of sensitive values in debug output
   - Feature flag for development-only logging
   - Production builds disable debug output

4. **Error Message Formatter**
   - Generic messages for user-facing errors
   - Detailed context in audit logs
   - Structured logging with correlation IDs
   - No sensitive data in any error message

**Design Rationale**:
- Defense in depth: multiple layers of redaction
- Secure strings prevent accidental exposure
- Debug output disabled in production
- Error messages provide context without exposing details

**Key Patterns**:
- `zeroize` crate for automatic memory clearing
- Regex-based pattern matching for sensitive data detection
- Structured logging with separate user and audit channels
- Feature flags for debug-only code

### Dependency Security (M5-4)

**Purpose**: Identify and remediate known vulnerabilities in dependencies.

**Components**:

1. **Cargo Audit Integration**
   - Run `cargo audit` in CI/CD pipeline
   - Exit code 0 verification
   - Vulnerability database updates
   - Automated reporting

2. **Vulnerability Documentation**
   - CVE identifier tracking
   - Severity level classification
   - Remediation steps for each vulnerability
   - Update timeline planning

3. **Crate Review Process**
   - Maintenance status verification
   - Security history review
   - License compliance check
   - Community reputation assessment

4. **Security Compliance Checklist**
   - Formal verification document
   - All security measures documented
   - Sign-off from security review
   - Audit trail for compliance

**Design Rationale**:
- Automated vulnerability detection prevents human oversight
- Documentation ensures traceability and accountability
- Crate review prevents adding vulnerable dependencies
- Compliance checklist provides formal verification

**Key Patterns**:
- CI/CD integration for continuous monitoring
- Structured vulnerability documentation
- Dependency review before addition
- Regular audit schedule

## Data Models

### Input Validation Result

```rust
pub enum ValidationResult<T> {
    Valid(T),
    Invalid(ValidationError),
}

pub struct ValidationError {
    pub field: String,
    pub reason: String,
    pub constraint: String,
}
```

### Secure String Type

```rust
pub struct SecretString(String);

impl SecretString {
    pub fn new(value: String) -> Self {
        SecretString(value)
    }
    
    pub fn expose_secret(&self) -> &str {
        &self.0
    }
}

impl Drop for SecretString {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}
```

### File Security Metadata

```rust
pub struct FileSecurityMetadata {
    pub path: PathBuf,
    pub permissions: Permissions,
    pub is_readable: bool,
    pub is_writable: bool,
    pub is_executable: bool,
}
```

## Error Handling

### User-Facing Errors

Generic messages that don't expose system details:

```
"Invalid input provided"
"Operation failed"
"Access denied"
"File not found"
```

### Audit Log Errors

Detailed messages with full context:

```
"Invalid input: field 'user_id' failed regex validation"
"File access denied: /etc/passwd (permission denied)"
"Directory traversal attempt detected: ../../../etc/passwd"
```

### Error Propagation

- Validation errors caught at system boundaries
- File operation errors logged with context
- Environment variable errors use secure defaults
- All errors include correlation ID for tracing

## Testing Strategy

### Unit Tests

- Input validation with valid/invalid inputs
- Path sanitization with traversal attempts
- File permission verification
- Environment variable handling
- Secure string zeroing
- Error message formatting

### Integration Tests

- End-to-end input validation flow
- File operations with permission checks
- Temporary file creation and cleanup
- Logging redaction verification
- Dependency audit integration

### Security Tests

- Directory traversal attack prevention
- Sensitive data redaction verification
- Secure string memory clearing
- Permission enforcement
- Error message content validation

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Input Validation Completeness

*For any* user input, if validation passes, the input must conform to all defined constraints (type, length, format, range).

**Validates: Requirements M5-1.1, M5-1.2**

### Property 2: Directory Traversal Prevention

*For any* file path input, the validated path must remain within the allowed directory boundaries and cannot access parent directories through `../` sequences.

**Validates: Requirements M5-1.3**

### Property 3: CLI Argument Type Safety

*For any* CLI argument, the parsed value must match the declared type and satisfy all range/choice constraints, or parsing must fail with a clear error message.

**Validates: Requirements M5-1.4**

### Property 4: File Permission Enforcement

*For any* file operation, the system must verify that the current process has the required permissions before attempting the operation.

**Validates: Requirements M5-2.1**

### Property 5: Environment Variable Validation

*For any* environment variable access, the system must validate presence and type before use, and must never log the variable value.

**Validates: Requirements M5-2.2**

### Property 6: Temporary File Security

*For any* temporary file created, the file must have restrictive permissions (0600 or equivalent) and must be deleted after use, even if an error occurs.

**Validates: Requirements M5-2.3**

### Property 7: Error Message Sanitization

*For any* error message returned to a user, the message must not contain file paths, system details, or sensitive information.

**Validates: Requirements M5-2.4**

### Property 8: Sensitive Data Redaction

*For any* log output, sensitive information (passwords, API keys, tokens, PII, PHI) must be redacted or excluded from the output.

**Validates: Requirements M5-3.1**

### Property 9: Secure String Memory Clearing

*For any* `SecretString` instance, the underlying memory must be zeroed when the instance is dropped.

**Validates: Requirements M5-3.2**

### Property 10: Debug Output Control

*For any* debug output in production builds, debug logging must be disabled and sensitive values must be redacted in development logs.

**Validates: Requirements M5-3.4**

### Property 11: Dependency Vulnerability Absence

*For any* build, `cargo audit` must complete with exit code 0, indicating no known vulnerabilities in dependencies.

**Validates: Requirements M5-4.1**

## Security Considerations

### Input Validation

- Use allowlist approach (only allow known-good patterns)
- Validate at system boundaries
- Fail fast on invalid input
- Provide clear error messages for debugging

### File Operations

- Always verify permissions before access
- Use secure temporary file creation
- Clean up temporary files in all code paths
- Log file operations for audit trail

### Logging

- Never log sensitive data
- Use structured logging for audit trails
- Separate user-facing and audit logs
- Include correlation IDs for tracing

### Dependency Management

- Run `cargo audit` regularly
- Review new dependencies before adding
- Keep dependencies up to date
- Document security decisions

## Exit Criteria

- [ ] `cargo audit` returns exit code 0
- [ ] Identified vulnerabilities and fixes documented
- [ ] Security compliance checklist completed
- [ ] `cargo test --all` returns exit code 0
- [ ] No functionality lost
- [ ] Security review complete
