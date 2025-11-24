# Design: M5.F18 - File and Environment Security

## Overview

Feature F18 implements comprehensive security controls for file and environment access to prevent exploitation through insecure file handling, environment variable leakage, and information disclosure. The design focuses on four key security areas: file access auditing, environment variable protection, secure temporary file handling, and secure error handling.

## Architecture

The feature is organized into four independent but complementary security modules that work together to provide defense-in-depth:

```
┌─────────────────────────────────────────────────────────────┐
│                    Security Facade                          │
│              (Unified Security Interface)                   │
└────────────────┬────────────────┬────────────────┬──────────┘
                 │                │                │
        ┌────────▼────────┐  ┌────▼────────┐  ┌──▼──────────┐
        │ File Access     │  │ Environment │  │ Temporary   │
        │ Auditor         │  │ Securer     │  │ File        │
        │                 │  │             │  │ Manager     │
        └────────┬────────┘  └────┬────────┘  └──┬──────────┘
                 │                │              │
        ┌────────▼────────────────▼──────────────▼────────┐
        │         Error Handler & Logger                  │
        │    (Redaction & Information Disclosure)         │
        └─────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. File Access Auditor

**Purpose**: Verify file access operations comply with security policies.

**Responsibilities**:
- Verify file readability before read operations
- Verify file writability before write operations
- Enforce restrictive permissions on file creation
- Log file access failures with context

**Interface**:

```rust
pub trait FileAccessAuditor {
    /// Verify file is readable by current user
    fn verify_readable(&self, path: &Path) -> Result<(), FileAccessError>;
    
    /// Verify file is writable by current user
    fn verify_writable(&self, path: &Path) -> Result<(), FileAccessError>;
    
    /// Create file with restrictive permissions (0600)
    fn create_file_secure(&self, path: &Path) -> Result<File, FileAccessError>;
    
    /// Create directory with restrictive permissions (0700)
    fn create_dir_secure(&self, path: &Path) -> Result<(), FileAccessError>;
}
```

**Implementation Details**:
- Use `std::fs::metadata()` to check file permissions
- Verify current user owns the file or has explicit permissions
- Use `std::fs::File::create()` with `OpenOptions` to set permissions
- Log failures with file path and required permission
- Platform-specific: Use `libc` on Unix, `winapi` on Windows for permission checks

**Design Rationale**: Separating file access verification into a dedicated component allows centralized auditing and consistent permission enforcement across the codebase.

### 2. Environment Variable Securer

**Purpose**: Protect sensitive environment variables from exposure.

**Responsibilities**:
- Identify sensitive environment variables by pattern matching
- Store sensitive values in secure strings (zeroed memory)
- Redact sensitive values in logs and error messages
- Whitelist environment variables passed to child processes
- Clear sensitive data from memory on exit

**Interface**:

```rust
pub trait EnvironmentSecurer {
    /// Load environment variable securely
    fn load_secret(&self, key: &str) -> Result<SecureString, EnvError>;
    
    /// Check if variable name matches secret pattern
    fn is_secret_pattern(&self, key: &str) -> bool;
    
    /// Get whitelisted environment variables for child process
    fn get_whitelisted_env(&self) -> HashMap<String, String>;
    
    /// Redact sensitive values in text
    fn redact_sensitive(&self, text: &str) -> String;
}
```

**Implementation Details**:
- Use `zeroize` crate for secure string handling (automatic memory zeroing)
- Secret patterns: `API_KEY`, `PASSWORD`, `TOKEN`, `SECRET`, `CREDENTIAL`, `AUTH`, `KEY`
- Whitelist: `PATH`, `HOME`, `USER`, `LANG`, `LC_*`, `RUST_*` (configurable)
- Redaction: Replace matched secret values with `[REDACTED]`
- Use `Drop` trait to ensure memory is zeroed when `SecureString` is dropped

**Design Rationale**: Using the `zeroize` crate ensures sensitive data is automatically cleared from memory, preventing accidental exposure through memory dumps or forensic analysis.

### 3. Temporary File Manager

**Purpose**: Create and manage temporary files securely.

**Responsibilities**:
- Create temporary files using secure methods (race-condition free)
- Set restrictive permissions (0600) on temporary files
- Securely delete temporary files (overwrite before deletion)
- Ensure cleanup on abnormal exit via RAII pattern
- Track temporary files for cleanup

**Interface**:

```rust
pub trait TemporaryFileManager {
    /// Create secure temporary file
    fn create_temp_file(&self) -> Result<SecureTempFile, TempFileError>;
    
    /// Create secure temporary directory
    fn create_temp_dir(&self) -> Result<SecureTempDir, TempFileError>;
    
    /// Securely delete file (overwrite then delete)
    fn secure_delete(&self, path: &Path) -> Result<(), TempFileError>;
}

/// RAII wrapper for temporary files - auto-cleanup on drop
pub struct SecureTempFile {
    path: PathBuf,
    file: File,
}

impl Drop for SecureTempFile {
    fn drop(&mut self) {
        let _ = self.secure_delete();
    }
}
```

**Implementation Details**:
- Use `tempfile` crate for secure temporary file creation (`NamedTempFile`)
- Set permissions to 0600 immediately after creation
- Secure deletion: Overwrite file with random data (3 passes) before deletion
- Use RAII pattern (`Drop` trait) for automatic cleanup
- Track all temporary files in a registry for emergency cleanup
- Handle cleanup on panic via `catch_unwind` or signal handlers

**Design Rationale**: RAII pattern ensures temporary files are cleaned up even if the program panics or exits abnormally. Overwriting before deletion prevents recovery of sensitive data.

### 4. Error Handler and Logger

**Purpose**: Prevent information disclosure through error messages and logs.

**Responsibilities**:
- Redact sensitive information from error messages
- Provide generic user-facing error messages
- Log detailed errors internally for debugging
- Prevent stack traces in user-facing output
- Redact file paths and environment variables in logs

**Interface**:

```rust
pub trait SecureErrorHandler {
    /// Get user-facing error message (generic, no details)
    fn user_message(&self, error: &SecurityError) -> String;
    
    /// Get internal debug message (detailed, for logging)
    fn debug_message(&self, error: &SecurityError) -> String;
    
    /// Redact sensitive information from text
    fn redact_message(&self, text: &str) -> String;
}

pub enum SecurityError {
    FileAccessDenied { path: PathBuf, required: String },
    EnvironmentVariableNotFound { key: String },
    TemporaryFileCreationFailed { reason: String },
    InvalidPermissions { path: PathBuf, actual: u32, expected: u32 },
}
```

**Implementation Details**:
- User-facing messages: Generic ("Access denied", "Operation failed")
- Internal messages: Full context (file path, permissions, reason)
- Redaction patterns: File paths, environment variable values, API keys
- Log levels: ERROR for security issues, DEBUG for detailed context
- Never include stack traces in user output
- Use structured logging with redaction applied

**Design Rationale**: Separating user-facing and internal error messages prevents information disclosure while maintaining debuggability for developers.

## Data Models

### File Access Audit Log

```rust
pub struct FileAccessLog {
    pub timestamp: DateTime<Utc>,
    pub operation: FileOperation,
    pub path: PathBuf,
    pub user: String,
    pub result: AccessResult,
    pub required_permission: Option<String>,
}

pub enum FileOperation {
    Read,
    Write,
    Create,
    Delete,
}

pub enum AccessResult {
    Success,
    Denied { reason: String },
    Error { message: String },
}
```

### Secure String

```rust
pub struct SecureString {
    inner: Vec<u8>,
}

impl SecureString {
    pub fn new(value: &str) -> Self {
        // Allocate and copy
    }
    
    pub fn expose_secret(&self) -> &str {
        // Temporary access to secret
    }
}

impl Drop for SecureString {
    fn drop(&mut self) {
        // Zeroize memory
    }
}
```

### Temporary File Registry

```rust
pub struct TempFileRegistry {
    files: Arc<Mutex<Vec<PathBuf>>>,
}

impl TempFileRegistry {
    pub fn register(&self, path: PathBuf) -> Result<(), TempFileError>;
    pub fn unregister(&self, path: &Path) -> Result<(), TempFileError>;
    pub fn cleanup_all(&self) -> Result<(), TempFileError>;
}
```

## Error Handling

### Error Types

```rust
pub enum SecurityError {
    // File access errors
    FileAccessDenied { path: PathBuf, required: String },
    FileNotFound { path: PathBuf },
    InvalidPermissions { path: PathBuf, actual: u32, expected: u32 },
    
    // Environment errors
    EnvironmentVariableNotFound { key: String },
    EnvironmentVariableInvalid { key: String, reason: String },
    
    // Temporary file errors
    TemporaryFileCreationFailed { reason: String },
    TemporaryFileDeletionFailed { path: PathBuf, reason: String },
    
    // General errors
    IoError { message: String },
    PermissionError { message: String },
}
```

### Error Handling Strategy

1. **File Access Errors**: Log full details internally, return generic message to user
2. **Environment Errors**: Log which variable failed, redact value, return generic message
3. **Temporary File Errors**: Log path and reason, attempt cleanup, return generic message
4. **Unexpected Errors**: Log full stack trace internally, return generic message to user

## Testing Strategy

### Unit Tests

- **File Access Auditor**: Test permission verification, file creation with correct permissions
- **Environment Securer**: Test secret pattern matching, redaction, whitelisting
- **Temporary File Manager**: Test secure creation, secure deletion, RAII cleanup
- **Error Handler**: Test message redaction, generic user messages, detailed debug messages

### Integration Tests

- **End-to-end file operations**: Create, read, write, delete with security checks
- **Environment variable handling**: Load secrets, pass to child processes, cleanup
- **Temporary file lifecycle**: Create, use, cleanup on normal and abnormal exit
- **Error scenarios**: Permission denied, missing files, invalid environment variables

### Property-Based Tests

- **File permissions**: All created files have 0600 or 0700 permissions
- **Temporary file cleanup**: All temporary files are deleted after use
- **Secret redaction**: All secret patterns are redacted in logs
- **Memory safety**: No sensitive data remains in memory after cleanup

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: File Access Verification

*For any* file operation (read, write, create), the system SHALL verify the current user has the required permissions before proceeding.

**Validates: Requirements F18-1 (Acceptance Criteria 1-3)**

### Property 2: Restrictive Permissions on Creation

*For any* file or directory created by the system, the permissions SHALL be set to 0600 (files) or 0700 (directories) immediately after creation.

**Validates: Requirements F18-1 (Acceptance Criteria 3), F18-3 (Acceptance Criteria 2)**

### Property 3: Secret Pattern Redaction

*For any* environment variable matching secret patterns (API_KEY, PASSWORD, TOKEN, SECRET, etc.), the value SHALL be redacted in all logs and error messages.

**Validates: Requirements F18-2 (Acceptance Criteria 2), F18-4 (Acceptance Criteria 2)**

### Property 4: Secure Temporary File Deletion

*For any* temporary file created by the system, the file SHALL be securely deleted (overwritten with random data) before removal from the filesystem.

**Validates: Requirements F18-3 (Acceptance Criteria 3)**

### Property 5: Temporary File Cleanup on Exit

*For any* temporary files created during execution, all files SHALL be cleaned up when the program exits, whether normally or abnormally.

**Validates: Requirements F18-3 (Acceptance Criteria 4)**

### Property 6: Generic User Error Messages

*For any* security-related error, the user-facing error message SHALL be generic and not contain sensitive information (file paths, environment variable values, system details).

**Validates: Requirements F18-4 (Acceptance Criteria 1, 4)**

### Property 7: Sensitive Data Memory Zeroing

*For any* sensitive environment variable loaded into memory, the memory SHALL be zeroed (overwritten with zeros) when the `SecureString` is dropped.

**Validates: Requirements F18-2 (Acceptance Criteria 1, 4)**

### Property 8: Environment Variable Whitelisting

*For any* child process spawned by the system, only explicitly whitelisted environment variables SHALL be passed to the child process.

**Validates: Requirements F18-2 (Acceptance Criteria 3)**

## Security Considerations

### Threat Model

1. **File Permission Exploitation**: Attacker gains access to files with overly permissive permissions
2. **Environment Variable Leakage**: Sensitive credentials exposed in process listings or logs
3. **Temporary File Exploitation**: Sensitive data left on disk in temporary files
4. **Information Disclosure**: Error messages reveal sensitive system details

### Mitigations

1. **File Access Auditing**: Verify permissions before all file operations
2. **Secure String Handling**: Use `zeroize` crate to clear sensitive data from memory
3. **Secure Temporary Files**: Use secure creation, restrictive permissions, and secure deletion
4. **Error Message Redaction**: Generic user messages, detailed internal logging

### Assumptions

- Operating system supports Unix-style file permissions (or Windows equivalents)
- `zeroize` crate correctly clears memory
- Temporary file creation is atomic and race-condition free
- Logging system is trusted and secure

## Exit Criteria

- [ ] File access audited with permission verification
- [ ] Environment variables secured with secret pattern detection
- [ ] Temporary files secured with restrictive permissions and secure deletion
- [ ] Error handling secured with message redaction
- [ ] `cargo build` succeeds with no warnings
- [ ] `cargo test --all` passes with 100% of security tests passing
- [ ] File security report provided documenting all security controls
