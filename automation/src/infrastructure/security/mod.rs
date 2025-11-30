//! # Security Module
//!
//! This module provides comprehensive security controls for file access, environment variables,
//! temporary files, and error handling to protect against exploitation through insecure file
//! handling, environment variable leakage, and information disclosure.
//!
//! ## Overview
//!
//! The security module implements a defense-in-depth approach with four key security areas:
//!
//! 1. **File Access Auditing**: Verifies file permissions before access and enforces restrictive permissions on creation
//! 2. **Environment Variable Protection**: Secures sensitive environment variables and prevents credential leakage
//! 3. **Temporary File Security**: Creates and manages temporary files securely with automatic cleanup
//! 4. **Error Handling & Information Disclosure Prevention**: Prevents sensitive information exposure in error messages
//!
//! Additionally, the module provides:
//!
//! 5. **Input Auditing**: Identifies and catalogs all user input entry points
//! 6. **Input Sanitization**: Applies context-appropriate sanitization
//! 7. **Path Validation**: Prevents directory traversal attacks
//! 8. **CLI Security**: Secures command-line argument parsing
//!
//! ## Components
//!
//! ### File Access Auditor (F18-1)
//!
//! Verifies file access operations comply with security policies:
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::{FileAccessAuditor, DefaultFileAccessAuditor};
//! use std::path::Path;
//!
//! let auditor = DefaultFileAccessAuditor::new();
//!
//! // Verify file is readable
//! auditor.verify_readable(Path::new("config.toml"))?;
//!
//! // Verify file is writable
//! auditor.verify_writable(Path::new("output.txt"))?;
//!
//! // Create file with secure permissions (0600)
//! let file = auditor.create_file_secure(Path::new("secret.key"))?;
//!
//! // Create directory with secure permissions (0700)
//! auditor.create_dir_secure(Path::new("secure_dir"))?;
//! ```
//!
//! ### Environment Variable Securer (F18-2)
//!
//! Protects sensitive environment variables from exposure:
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::{EnvironmentSecurer, DefaultEnvironmentSecurer};
//!
//! let securer = DefaultEnvironmentSecurer::new()?;
//!
//! // Load secret securely (memory is zeroed on drop)
//! let api_key = securer.load_secret("API_KEY")?;
//!
//! // Check if variable matches secret pattern
//! assert!(securer.is_secret_pattern("DATABASE_PASSWORD"));
//!
//! // Get whitelisted environment variables for child processes
//! let whitelist = securer.get_whitelisted_env();
//!
//! // Redact sensitive values in logs
//! let redacted = securer.redact_sensitive("API_KEY=secret123");
//! assert!(redacted.contains("[REDACTED]"));
//! ```
//!
//! ### Temporary File Manager (F18-3)
//!
//! Creates and manages temporary files securely with automatic cleanup:
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::{TemporaryFileManager, DefaultTemporaryFileManager};
//!
//! let manager = DefaultTemporaryFileManager::new();
//!
//! // Create secure temporary file (0600 permissions)
//! let temp_file = manager.create_temp_file()?;
//! // File is automatically cleaned up when temp_file is dropped
//!
//! // Create secure temporary directory (0700 permissions)
//! let temp_dir = manager.create_temp_dir()?;
//! // Directory is automatically cleaned up when temp_dir is dropped
//!
//! // Securely delete file (overwrite with random data before deletion)
//! manager.secure_delete(std::path::Path::new("sensitive.tmp"))?;
//! ```
//!
//! ### Secure Error Handler (F18-4)
//!
//! Prevents information disclosure through error messages:
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::{SecureErrorHandler, DefaultSecureErrorHandler, SecurityError};
//! use std::path::PathBuf;
//!
//! let handler = DefaultSecureErrorHandler::new()?;
//!
//! let error = SecurityError::FileAccessDenied {
//!     path: PathBuf::from("/etc/passwd"),
//!     required: "read".to_string(),
//! };
//!
//! // User-facing message (generic, no sensitive details)
//! let user_msg = handler.user_message(&error);
//! assert_eq!(user_msg, "Access denied");
//!
//! // Internal debug message (detailed, for logging)
//! let debug_msg = handler.debug_message(&error);
//! assert!(debug_msg.contains("/etc/passwd"));
//!
//! // Redact sensitive information from text
//! let redacted = handler.redact_message("Error: /home/user/.ssh/id_rsa not found");
//! assert!(redacted.contains("[REDACTED]"));
//! ```
//!
//! ### Input Auditor
//!
//! Scans the codebase to identify all user input entry points and validation gaps:
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::InputAuditor;
//!
//! let auditor = InputAuditor::new();
//! let entry_points = auditor.scan_entry_points()?;
//! let gaps = auditor.identify_gaps(&entry_points)?;
//! let report = auditor.generate_report(&gaps)?;
//! ```
//!
//! ### Input Sanitizer
//!
//! Applies context-appropriate sanitization to user inputs:
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::InputSanitizer;
//!
//! let sanitizer = InputSanitizer::new();
//! let sanitized = sanitizer.sanitize_html("<script>alert('xss')</script>")?;
//! ```
//!
//! ### Path Validator
//!
//! Validates file paths and prevents directory traversal attacks:
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::PathValidator;
//! use std::path::PathBuf;
//!
//! let validator = PathValidator::new(PathBuf::from("/allowed/base"))?;
//! let validated_path = validator.validate_path("subdir/file.txt")?;
//! ```
//!
//! ### CLI Argument Securer
//!
//! Secures CLI argument parsing and prevents command injection:
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::CliArgumentSecurer;
//!
//! // Detect shell metacharacters
//! assert!(CliArgumentSecurer::has_shell_metacharacters("test; rm -rf /"));
//!
//! // Execute command safely (no string concatenation)
//! let output = CliArgumentSecurer::execute_command_safe("ls", &["-la", "/tmp"])?;
//! ```
//!
//! ## Core Types
//!
//! - `FileAccessAuditor`: Trait for auditing file access operations
//! - `EnvironmentSecurer`: Trait for securing environment variables
//! - `TemporaryFileManager`: Trait for managing temporary files securely
//! - `SecureErrorHandler`: Trait for secure error handling
//! - `SecureString`: Secure string type with automatic memory zeroing
//! - `SecureTempFile`: RAII wrapper for temporary files with automatic cleanup
//! - `SecureTempDir`: RAII wrapper for temporary directories with automatic cleanup
//! - `SecurityError`: Enum representing security-related errors
//! - `InputEntryPoint`: Represents a user input entry point
//! - `ValidationGap`: Represents a validation gap or vulnerability
//! - `AuditReport`: Comprehensive audit report
//!
//! ## Example: Complete Security Workflow
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::{
//!     FileAccessAuditor, DefaultFileAccessAuditor,
//!     EnvironmentSecurer, DefaultEnvironmentSecurer,
//!     TemporaryFileManager, DefaultTemporaryFileManager,
//!     SecureErrorHandler, DefaultSecureErrorHandler,
//! };
//! use std::path::Path;
//!
//! // Initialize security components
//! let file_auditor = DefaultFileAccessAuditor::new();
//! let env_securer = DefaultEnvironmentSecurer::new()?;
//! let temp_manager = DefaultTemporaryFileManager::new();
//! let error_handler = DefaultSecureErrorHandler::new()?;
//!
//! // Verify file access
//! file_auditor.verify_readable(Path::new("config.toml"))?;
//!
//! // Load secret securely
//! let api_key = env_securer.load_secret("API_KEY")?;
//!
//! // Create temporary file securely
//! let temp_file = temp_manager.create_temp_file()?;
//!
//! // Handle errors securely
//! let error = workspace_tools::infrastructure::security::SecurityError::FileAccessDenied {
//!     path: std::path::PathBuf::from("secret.key"),
//!     required: "read".to_string(),
//! };
//! let user_msg = error_handler.user_message(&error);
//! println!("User sees: {}", user_msg);
//! ```

pub mod cli_argument_securer;
pub mod debug_controller;
pub mod environment_securer;
pub mod error_sanitizer;
pub mod file_access_auditor;
pub mod input_auditor;
pub mod input_sanitizer;
pub mod logging_review;
pub mod path_validator;
pub mod secure_error_handler;
pub mod secure_string;
pub mod temporary_file_manager;
pub mod types;

pub use cli_argument_securer::{
    ArgumentType, ArgumentValidator, CliArgumentSecurer, CliArgumentSecurerError,
};
pub use debug_controller::is_debug_mode;
pub use environment_securer::{
    DefaultEnvironmentSecurer, EnvironmentSecurer, EnvironmentSecurerError,
    SecureString as EnvironmentSecureString,
};
pub use error_sanitizer::{ErrorSanitizer, SanitizedError};
pub use file_access_auditor::{DefaultFileAccessAuditor, FileAccessAuditor, FileAccessError};
pub use input_auditor::{InputAuditor, InputAuditorError, ValidationAnalysis};
pub use input_sanitizer::{InputSanitizer, SanitizationContext, ValidationError, ValidationRules};
pub use logging_review::{LoggingFinding, LoggingReview, RiskLevel, SensitivePattern};
pub use path_validator::{PathValidationError, PathValidator};
pub use secure_error_handler::{
    DefaultSecureErrorHandler, SecureErrorHandler, SecureErrorHandlerError, SecurityError,
};
pub use secure_string::SecretString;
pub use temporary_file_manager::{
    DefaultTemporaryFileManager, SecureTempDir, SecureTempFile, TempFileError, TemporaryFileManager,
};
pub use types::{
    AuditReport, CodeLocation, InputEntryPoint, InputType, Priority, Recommendation, Severity,
    ValidationApproach, ValidationGap, VulnerabilityType,
};

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::security::prelude::*;
/// ```
pub mod prelude {
    pub use super::cli_argument_securer::{
        ArgumentType, ArgumentValidator, CliArgumentSecurer, CliArgumentSecurerError,
    };
    pub use super::debug_controller::is_debug_mode;
    pub use super::environment_securer::{
        DefaultEnvironmentSecurer, EnvironmentSecurer, EnvironmentSecurerError,
        SecureString as EnvironmentSecureString,
    };
    pub use super::error_sanitizer::{ErrorSanitizer, SanitizedError};
    pub use super::file_access_auditor::{
        DefaultFileAccessAuditor, FileAccessAuditor, FileAccessError,
    };
    pub use super::input_auditor::{InputAuditor, InputAuditorError, ValidationAnalysis};
    pub use super::input_sanitizer::{
        InputSanitizer, SanitizationContext, ValidationError, ValidationRules,
    };
    pub use super::logging_review::{LoggingFinding, LoggingReview, RiskLevel, SensitivePattern};
    pub use super::path_validator::{PathValidationError, PathValidator};
    pub use super::secure_error_handler::{
        DefaultSecureErrorHandler, SecureErrorHandler, SecureErrorHandlerError, SecurityError,
    };
    pub use super::secure_string::SecretString;
    pub use super::temporary_file_manager::{
        DefaultTemporaryFileManager, SecureTempDir, SecureTempFile, TempFileError,
        TemporaryFileManager,
    };
    pub use super::types::{
        AuditReport, CodeLocation, InputEntryPoint, InputType, Priority, Recommendation, Severity,
        ValidationApproach, ValidationGap, VulnerabilityType,
    };
}
