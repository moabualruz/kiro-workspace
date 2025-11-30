# Design: F19 - Logging Security

## Overview

Feature F19 implements comprehensive logging security to prevent sensitive information leaks through logs and error messages. This design addresses four critical areas:

1. **Logging Review and Analysis** - Scan codebase for sensitive data exposure in logging statements
2. **Secure String Handling** - Protect sensitive data in memory using the `zeroize` crate
3. **Error Message Security** - Sanitize error messages and stack traces to prevent information disclosure
4. **Debug Output Control** - Disable debug output in production builds and control debug logging

The feature ensures that sensitive information (passwords, API keys, tokens, credentials, file paths, PII) never appears in logs, error messages, or debug output, while maintaining sufficient logging for troubleshooting and compliance auditing.

## Architecture

### Logging Security System

The logging security system consists of four integrated components:

1. **Logging Review and Analysis** - Scan codebase for sensitive data exposure
2. **Secure String Handling** - Protect sensitive data in memory using zeroize
3. **Error Message Security** - Sanitize error messages and stack traces
4. **Debug Output Control** - Disable debug output in production builds

### Component Relationships

```
┌─────────────────────────────────────────────────────────┐
│         Logging Security System                         │
├─────────────────────────────────────────────────────────┤
│                                                         │
│  ┌──────────────────┐  ┌──────────────────┐            │
│  │ Logging Review   │  │ Secure Strings   │            │
│  │ & Analysis       │  │ (zeroize)        │            │
│  └────────┬─────────┘  └────────┬─────────┘            │
│           │                     │                      │
│           └─────────┬───────────┘                      │
│                     │                                  │
│           ┌─────────▼──────────┐                       │
│           │ Error Message      │                       │
│           │ Sanitization       │                       │
│           └─────────┬──────────┘                       │
│                     │                                  │
│           ┌─────────▼──────────┐                       │
│           │ Debug Output       │                       │
│           │ Control            │                       │
│           └────────────────────┘                       │
│                                                         │
└─────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Logging Review Module

**Purpose**: Scan codebase for sensitive data exposure in logging statements and provide remediation guidance.

**Location**: `src/infrastructure/security/logging_review.rs`

**Scanning Process**:

1. **File Discovery**: Recursively scan all Rust source files (`.rs`) in the codebase
2. **Pattern Matching**: Identify logging statements (println!, eprintln!, log!, tracing!, etc.)
3. **Sensitive Data Detection**: Check log content against known sensitive patterns
4. **Context Extraction**: Capture surrounding code for remediation guidance
5. **Risk Assessment**: Classify findings by severity (HIGH/MEDIUM/LOW)
6. **Report Generation**: Create actionable remediation report with code examples

**Key Types**:

```rust
pub struct LoggingReview {
    findings: Vec<LoggingFinding>,
    scan_timestamp: SystemTime,
    codebase_path: PathBuf,
}

pub struct LoggingFinding {
    pub file_path: PathBuf,
    pub line_number: usize,
    pub column: usize,
    pub pattern: SensitivePattern,
    pub risk_level: RiskLevel,
    pub context: String,
    pub remediation: String,
    pub code_example: String,
}

pub enum SensitivePattern {
    Password,
    ApiKey,
    Token,
    Credential,
    FilePath,
    InternalPath,
    Custom(String),
}

pub enum RiskLevel {
    High,      // Direct exposure of sensitive data
    Medium,    // Potential exposure or indirect reference
    Low,       // Suspicious pattern that may be false positive
}
```

**Key Functions**:

- `scan_codebase(path: &Path) -> Result<LoggingReview>` - Scan all source files for sensitive patterns
- `analyze_log_statements(content: &str) -> Vec<LoggingFinding>` - Identify problematic logging statements in file
- `generate_report(&self) -> String` - Generate detailed remediation report with code examples
- `export_findings(&self, format: ReportFormat) -> Result<String>` - Export findings in JSON or markdown format

**Design Rationale**:
- Pattern-based detection identifies common sensitive data types without false positives
- Risk level classification (HIGH/MEDIUM/LOW) prioritizes remediation efforts
- Detailed context and remediation guidance enable quick fixes
- Report generation provides actionable recommendations with before/after examples
- Exportable findings enable integration with CI/CD pipelines and compliance tools

### 2. Secure String Handler

**Purpose**: Protect sensitive strings from memory exposure using the `zeroize` crate.

**Location**: `src/infrastructure/security/secure_string.rs`

**Memory Protection Strategy**:

1. **Zeroization on Drop**: Automatically clear memory when `SecretString` is dropped
2. **Debug Redaction**: Prevent accidental exposure through `Debug` trait
3. **Explicit Access**: Require explicit `expose_secret()` call to access underlying value
4. **Type Safety**: Use type system to prevent mixing secrets with regular strings

**Key Types**:

```rust
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(ZeroizeOnDrop)]
pub struct SecretString {
    #[zeroize(skip)]
    inner: String,
}

impl SecretString {
    /// Create a new secret string that will be zeroed on drop
    pub fn new(value: String) -> Self {
        SecretString { inner: value }
    }
    
    /// Explicitly expose the secret value
    /// Use only when necessary; prefer working with references
    pub fn expose_secret(&self) -> &str {
        &self.inner
    }
    
    /// Consume and return the inner string (memory will be zeroed after use)
    pub fn into_inner(self) -> String {
        self.inner
    }
}

impl Drop for SecretString {
    fn drop(&mut self) {
        self.inner.zeroize();
    }
}

impl Debug for SecretString {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str("SecretString(***)")
    }
}

impl Clone for SecretString {
    fn clone(&self) -> Self {
        SecretString::new(self.inner.clone())
    }
}
```

**Key Features**:
- Automatic memory zeroing on drop via `zeroize` crate with `#[derive(ZeroizeOnDrop)]`
- Prevents accidental logging through `Debug` implementation returning `"SecretString(***)"`
- Explicit `expose_secret()` method makes sensitive operations visible in code
- Type-safe wrapper prevents mixing with regular strings
- Clone support for passing secrets between functions (each copy is independently zeroed)

**Design Rationale**:
- Zeroization prevents sensitive data from lingering in memory after use
- Debug implementation prevents accidental exposure through logging or debugging
- Explicit method names make sensitive operations visible and auditable
- Type system enforces secure handling at compile time
- `ZeroizeOnDrop` derive macro ensures memory is cleared even in panic scenarios

### 3. Error Message Sanitizer

**Purpose**: Ensure error messages don't expose sensitive information or implementation details.

**Location**: `src/infrastructure/security/error_sanitizer.rs`

**Sanitization Strategy**:

1. **Dual Messages**: Generate separate user-facing and audit messages
2. **Pattern-Based Redaction**: Identify and redact sensitive patterns
3. **Correlation Tracking**: Include correlation IDs for tracing without exposing details
4. **Stack Trace Filtering**: Remove sensitive context from stack traces

**Key Types**:

```rust
pub struct ErrorSanitizer;

pub struct SanitizedError {
    pub user_message: String,      // Generic message for end users
    pub audit_message: String,     // Detailed message for logs/audit
    pub correlation_id: String,    // Trace ID for request tracking
    pub error_code: String,        // Machine-readable error code
}

pub enum SensitivePattern {
    FilePath,
    ApiKey,
    Token,
    Credentials,
    InternalPath,
    EnvironmentVariable,
    Custom(String),
}

impl ErrorSanitizer {
    /// Sanitize an error for user consumption
    pub fn sanitize(error: &Error, correlation_id: &str) -> SanitizedError {
        let audit_message = error.to_string();
        let user_message = Self::create_user_message(&error);
        let redacted_audit = Self::redact_sensitive_data(&audit_message);
        
        SanitizedError {
            user_message,
            audit_message: redacted_audit,
            correlation_id: correlation_id.to_string(),
            error_code: Self::extract_error_code(&error),
        }
    }
    
    /// Redact sensitive data from text
    pub fn redact_sensitive_data(text: &str) -> String {
        // Apply all redaction patterns
    }
    
    /// Create generic user-facing message
    fn create_user_message(error: &Error) -> String {
        // Return generic message without implementation details
    }
    
    /// Extract machine-readable error code
    fn extract_error_code(error: &Error) -> String {
        // Extract error type/code for programmatic handling
    }
}
```

**Redaction Patterns**:

| Pattern | Example | Redacted |
|---------|---------|----------|
| File paths | `/path/to/file.rs` | `[FILE_PATH]` |
| API keys | `sk_live_abc123xyz...` | `[API_KEY]` |
| Tokens | `eyJhbGciOiJIUzI1NiIs...` | `[TOKEN]` |
| Credentials | `user:password` | `[CREDENTIALS]` |
| Internal paths | `/home/user/project/...` | `[INTERNAL_PATH]` |
| Environment vars | `DATABASE_URL=postgres://...` | `[ENV_VAR]` |
| Email addresses | `user@example.com` | `[EMAIL]` |
| IP addresses | `192.168.1.1` | `[IP_ADDRESS]` |

**User Message Examples**:

```
Error: Invalid credentials provided
Error: Operation failed (correlation ID: abc123def456)
Error: Access denied
Error: Configuration error
```

**Audit Message Examples**:

```
Error: Invalid credentials: password field failed validation
Error: File access denied: [FILE_PATH] (permission denied)
Error: Configuration error: [ENV_VAR] environment variable not set
```

**Design Rationale**:
- Separate user-facing and audit messages enable appropriate information disclosure
- Pattern-based redaction handles common sensitive data without false positives
- Correlation IDs enable tracing and debugging without exposing sensitive details
- Structured approach enables consistent sanitization across all error paths
- Machine-readable error codes support programmatic error handling

### 4. Debug Output Controller

**Purpose**: Disable debug output in production builds and control debug logging.

**Location**: `src/infrastructure/security/debug_controller.rs`

**Debug Control Strategy**:

1. **Conditional Compilation**: Guard debug code with `#[cfg(debug_assertions)]`
2. **Build Profile Optimization**: Strip debug symbols and enable optimizations in release builds
3. **Feature Flags**: Support optional debug features that can be disabled at compile time
4. **Runtime Checks**: Verify debug output is inactive in release mode

**Key Macros**:

```rust
/// Log debug information only in debug builds
#[macro_export]
macro_rules! debug_log {
    ($($arg:tt)*) => {
        #[cfg(debug_assertions)]
        {
            eprintln!($($arg)*);
        }
    };
}

/// Assert equality only in debug builds
#[macro_export]
macro_rules! debug_assert_eq {
    ($left:expr, $right:expr) => {
        #[cfg(debug_assertions)]
        {
            assert_eq!($left, $right);
        }
    };
}

/// Assert condition only in debug builds
#[macro_export]
macro_rules! debug_assert {
    ($cond:expr) => {
        #[cfg(debug_assertions)]
        {
            assert!($cond);
        }
    };
}

/// Print debug information with context
#[macro_export]
macro_rules! debug_print {
    ($fmt:expr) => {
        #[cfg(debug_assertions)]
        {
            eprintln!("[DEBUG] {}", $fmt);
        }
    };
    ($fmt:expr, $($arg:tt)*) => {
        #[cfg(debug_assertions)]
        {
            eprintln!("[DEBUG] {}", format!($fmt, $($arg)*));
        }
    };
}
```

**Build Profile Configuration**:

```toml
[profile.dev]
# Development profile - includes debug info
debug = true
opt-level = 0

[profile.release]
# Release profile - optimized and stripped
debug = false
strip = true
lto = true
opt-level = 3
codegen-units = 1

[profile.release-with-debug]
# Release with debug symbols for profiling
inherits = "release"
debug = true
strip = false
```

**Feature Flags**:

```toml
[features]
debug-logging = []
debug-assertions = []
```

**Usage in Code**:

```rust
// Only compiled in debug builds
#[cfg(debug_assertions)]
fn debug_print_state(state: &State) {
    eprintln!("State: {:?}", state);
}

// Only compiled when feature is enabled
#[cfg(feature = "debug-logging")]
fn log_internal_details(details: &str) {
    eprintln!("[DEBUG] {}", details);
}

// Conditional at runtime
fn process_with_debug(input: &str) {
    if cfg!(debug_assertions) {
        eprintln!("Processing: {}", input);
    }
    // Process input
}
```

**Design Rationale**:
- Conditional compilation removes debug code entirely from release builds (zero overhead)
- Macros provide consistent debug output control across codebase
- Build profile settings strip debug symbols and enable optimizations
- Feature flags enable optional debug features without code duplication
- Runtime checks (`cfg!()`) allow conditional behavior when needed

## Data Models

### Logging Finding

```rust
pub struct LoggingFinding {
    pub file_path: PathBuf,
    pub line_number: usize,
    pub column: usize,
    pub pattern: SensitivePattern,
    pub risk_level: RiskLevel,
    pub context: String,
    pub remediation: String,
    pub code_example: String,
}
```

### Secure String

```rust
pub struct SecretString {
    inner: String,
}

impl SecretString {
    pub fn new(value: String) -> Self { ... }
    pub fn expose_secret(&self) -> &str { ... }
}

impl Drop for SecretString {
    fn drop(&mut self) {
        self.inner.zeroize();
    }
}
```

### Sanitized Error

```rust
pub struct SanitizedError {
    pub user_message: String,
    pub audit_message: String,
    pub correlation_id: String,
    pub error_code: String,
}
```

## Error Handling

### User-Facing Errors

Generic messages that don't expose system details:

```
"Invalid credentials provided"
"Operation failed"
"Access denied"
"Configuration error"
```

### Audit Log Errors

Detailed messages with full context:

```
"Invalid credentials: password field failed validation"
"File access denied: /etc/config.toml (permission denied)"
"Configuration error: API_KEY environment variable not set"
```

### Error Propagation

- Validation errors caught at system boundaries
- Sensitive data redacted before logging
- Correlation IDs included for tracing
- Stack traces sanitized before output

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Logging Review Pattern Detection

*For any* source file containing logging statements, the logging review scanner must identify all statements that contain or could contain sensitive information patterns (passwords, API keys, tokens, credentials, file paths).

**Validates: Requirements F19-1.1**

**Rationale**: The scanner must have complete coverage of sensitive patterns. We test this by generating code with various logging patterns and verifying the scanner detects all of them.

### Property 2: Logging Finding Completeness

*For any* identified sensitive data pattern in logging statements, the finding must include all required fields: file location, line number, column number, risk level (HIGH/MEDIUM/LOW), and the specific sensitive data pattern detected.

**Validates: Requirements F19-1.2**

**Rationale**: Every finding must be complete and actionable. We verify this by checking that every finding has all required fields populated with non-empty values.

### Property 3: Remediation Guidance Completeness

*For any* logging finding, the system must provide specific remediation steps with code examples showing both the problematic pattern and the secure alternative.

**Validates: Requirements F19-1.3, F19-1.4**

**Rationale**: Remediation guidance must be actionable and include concrete examples. We verify that every finding has non-empty remediation and code_example fields.

### Property 4: Secure String Memory Clearing

*For any* `SecretString` instance that is dropped, the underlying memory must be zeroed, preventing recovery of the original value through memory inspection.

**Validates: Requirements F19-2.1, F19-2.2**

**Rationale**: Sensitive data must not persist in memory after use. We verify this by creating SecretString instances, dropping them, and checking that memory is zeroed.

### Property 5: Error Message Sanitization

*For any* error message generated by the system, the message must not contain sensitive information including passwords, API keys, tokens, internal file paths, or system configuration details.

**Validates: Requirements F19-3.1**

**Rationale**: Error messages must be safe to expose to users. We test this by generating various errors with sensitive data and verifying that the sanitized message doesn't contain any sensitive patterns.

### Property 6: Stack Trace Redaction

*For any* stack trace logged, sensitive context including variable values, file paths, and internal implementation details must be redacted or excluded from the output.

**Validates: Requirements F19-3.2**

**Rationale**: Stack traces must not expose implementation details. We verify this by generating stack traces with sensitive data and checking that all sensitive patterns are redacted.

### Property 7: User Message Actionability

*For any* error returned to a user, the user-facing message must provide actionable information for troubleshooting without exposing implementation details or system internals.

**Validates: Requirements F19-3.3**

**Rationale**: User messages must be helpful but safe. We verify that messages don't contain file paths, stack traces, or internal configuration details.

### Property 8: Debug Output Disabled in Release

*For any* debug output in the codebase, it must be completely disabled in release builds (cfg!(not(debug_assertions))), and debug symbols must be stripped from the compiled binary.

**Validates: Requirements F19-4.1, F19-4.3**

**Rationale**: Debug output must not appear in production. We verify this by checking that debug macros are not compiled in release mode and that the release binary has no debug symbols.

### Property 9: Debug Feature Isolation

*For any* development-only feature in the codebase, it must be guarded by `#[cfg(debug_assertions)]` or equivalent conditional compilation and must be completely inactive in release builds.

**Validates: Requirements F19-4.2**

**Rationale**: Development features must not leak into production. We verify this by checking that all development-only code is properly guarded by conditional compilation.

### Property 10: Debug Mode Verification

*For any* debug feature, it must be active in debug builds and completely inactive in release builds, with no debug output present in release binaries.

**Validates: Requirements F19-4.4**

**Rationale**: Debug features must work in development but be completely absent in production. We verify this by testing the same code in both debug and release modes.

## Testing Strategy

### Unit Tests

- Logging review pattern detection with various sensitive data types
- Secure string memory zeroing verification
- Error message sanitization with multiple sensitive patterns
- Debug output conditional compilation
- Redaction pattern matching accuracy
- Finding report generation and formatting
- Error code extraction and classification
- Correlation ID generation and propagation

### Integration Tests

- End-to-end logging review workflow on real codebase
- Secure string handling in error propagation paths
- Error message formatting and sanitization across error types
- Debug output disabled in release builds
- Compilation verification with and without debug assertions
- Full error handling pipeline from error creation to user message

### Property-Based Tests

Each property-based test must be tagged with the feature name and property number, and must run a minimum of 100 iterations:

**Property 1: Logging Review Pattern Detection**
- **Feature: f19-logging-security, Property 1: Logging Review Pattern Detection**
- Generate random Rust code with logging statements containing various sensitive patterns
- Verify scanner identifies all sensitive patterns
- Verify no false negatives (all patterns detected)

**Property 2: Logging Finding Completeness**
- **Feature: f19-logging-security, Property 2: Logging Finding Completeness**
- For any identified finding, verify all required fields are populated
- Verify file_path, line_number, column, pattern, risk_level, context, remediation, code_example are all present

**Property 3: Remediation Guidance Completeness**
- **Feature: f19-logging-security, Property 3: Remediation Guidance Completeness**
- For any finding, verify remediation includes both problematic and secure code examples
- Verify remediation text is non-empty and actionable

**Property 4: Secure String Memory Clearing**
- **Feature: f19-logging-security, Property 4: Secure String Memory Clearing**
- Create SecretString instances with random data
- Drop instances and verify memory is zeroed
- Verify zeroization works across multiple iterations

**Property 5: Error Message Sanitization**
- **Feature: f19-logging-security, Property 5: Error Message Sanitization**
- Generate errors with various sensitive data patterns
- Verify sanitized messages don't contain any sensitive patterns
- Verify user message is generic but audit message is detailed

**Property 6: Stack Trace Redaction**
- **Feature: f19-logging-security, Property 6: Stack Trace Redaction**
- Generate stack traces with sensitive context
- Verify all sensitive patterns are redacted
- Verify redacted traces are still readable

**Property 7: User Message Actionability**
- **Feature: f19-logging-security, Property 7: User Message Actionability**
- For any error, verify user message doesn't contain file paths, stack traces, or internal details
- Verify message provides actionable guidance

**Property 8: Debug Output Disabled in Release**
- **Feature: f19-logging-security, Property 8: Debug Output Disabled in Release**
- Verify debug macros are not compiled in release builds
- Verify release binary has no debug symbols
- Verify debug output is completely absent from release builds

**Property 9: Debug Feature Isolation**
- **Feature: f19-logging-security, Property 9: Debug Feature Isolation**
- Verify all development-only code is guarded by #[cfg(debug_assertions)]
- Verify no development features leak into release builds

**Property 10: Debug Mode Verification**
- **Feature: f19-logging-security, Property 10: Debug Mode Verification**
- Test same code in debug and release modes
- Verify debug features work in debug mode
- Verify debug features are completely absent in release mode

## Security Considerations

### Sensitive Data Patterns

- Passwords: `password`, `passwd`, `pwd`, `secret`
- API Keys: `api_key`, `apikey`, `api-key`, `sk_live_`, `sk_test_`
- Tokens: `token`, `auth_token`, `access_token`, `jwt`, `bearer`
- Credentials: `username:password`, `user:pass`
- File Paths: `/home/`, `/etc/`, `/var/`, `C:\Users\`

### Memory Safety

- Use `zeroize` crate for automatic memory clearing
- Never store sensitive data in regular `String` types
- Implement `Drop` for all sensitive types
- Verify zeroing through code review

### Error Message Guidelines

- User messages: Generic, actionable, no implementation details
- Audit messages: Detailed, contextual, for troubleshooting
- Never include: File paths, API keys, tokens, credentials, PII
- Always include: Correlation ID, error code, timestamp

### Debug Output

- Disable in release builds via `cfg!(not(debug_assertions))`
- Use feature flags for development-only logging
- Strip debug symbols in release profile
- Test debug output is inactive in release mode

## Exit Criteria

- [ ] Logging review completed and findings documented
- [ ] Secure string handling implemented with zeroize
- [ ] Error messages sanitized across all error paths
- [ ] Debug output disabled in release builds
- [ ] `cargo build --release` succeeds
- [ ] `cargo test --all` passes
- [ ] Logging security report generated
- [ ] Code review completed
- [ ] Security audit passed

