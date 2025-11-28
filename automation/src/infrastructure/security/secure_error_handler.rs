//! Secure Error Handler Module
//!
//! Provides secure error handling that prevents information disclosure through
//! error messages and logs. Separates user-facing generic messages from detailed
//! internal debug messages.

use regex::Regex;
use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur during error handling operations
#[derive(Error, Debug)]
pub enum SecureErrorHandlerError {
    #[error("Regex error: {0}")]
    RegexError(String),
}

/// Represents security-related errors with sensitive information
#[derive(Debug, Clone)]
pub enum SecurityError {
    /// File access denied
    FileAccessDenied {
        path: PathBuf,
        required: String,
    },

    /// File not found
    FileNotFound {
        path: PathBuf,
    },

    /// Invalid file permissions
    InvalidPermissions {
        path: PathBuf,
        actual: u32,
        expected: u32,
    },

    /// Environment variable not found
    EnvironmentVariableNotFound {
        key: String,
    },

    /// Invalid environment variable
    EnvironmentVariableInvalid {
        key: String,
        reason: String,
    },

    /// Temporary file creation failed
    TemporaryFileCreationFailed {
        reason: String,
    },

    /// Temporary file deletion failed
    TemporaryFileDeletionFailed {
        path: PathBuf,
        reason: String,
    },

    /// IO error
    IoError {
        message: String,
    },

    /// Permission error
    PermissionError {
        message: String,
    },

    /// General security error
    General {
        message: String,
    },
}

/// Trait for secure error handling
pub trait SecureErrorHandler {
    /// Get a user-facing error message (generic, no sensitive details)
    fn user_message(&self, error: &SecurityError) -> String;

    /// Get an internal debug message (detailed, for logging)
    fn debug_message(&self, error: &SecurityError) -> String;

    /// Redact sensitive information from text
    fn redact_message(&self, text: &str) -> String;
}

/// Default implementation of SecureErrorHandler
#[derive(Debug, Clone)]
pub struct DefaultSecureErrorHandler {
    redaction_patterns: Vec<(Regex, &'static str)>,
}

impl DefaultSecureErrorHandler {
    /// Create a new secure error handler with default redaction patterns
    pub fn new() -> Result<Self, SecureErrorHandlerError> {
        let redaction_patterns = vec![
            // Redact file paths (common patterns)
            (
                Regex::new(r"(/[a-zA-Z0-9_\-./]*)+")
                    .map_err(|e| SecureErrorHandlerError::RegexError(e.to_string()))?,
                "[PATH]",
            ),
            // Redact environment variable values (KEY=value pattern)
            (
                Regex::new(r"([A-Z_]+)=([^\s]+)")
                    .map_err(|e| SecureErrorHandlerError::RegexError(e.to_string()))?,
                "$1=[REDACTED]",
            ),
            // Redact API keys and tokens (common patterns)
            (
                Regex::new(r"(?i)(api[_-]?key|token|secret|password|credential|auth)[:\s=]+([^\s]+)")
                    .map_err(|e| SecureErrorHandlerError::RegexError(e.to_string()))?,
                "$1=[REDACTED]",
            ),
            // Redact hex strings that look like tokens/hashes (32+ hex chars)
            (
                Regex::new(r"\b[a-fA-F0-9]{32,}\b")
                    .map_err(|e| SecureErrorHandlerError::RegexError(e.to_string()))?,
                "[REDACTED]",
            ),
        ];

        Ok(Self {
            redaction_patterns,
        })
    }

    /// Add a custom redaction pattern
    pub fn add_redaction_pattern(
        &mut self,
        pattern: &str,
        replacement: &'static str,
    ) -> Result<(), SecureErrorHandlerError> {
        let regex = Regex::new(pattern)
            .map_err(|e| SecureErrorHandlerError::RegexError(e.to_string()))?;
        self.redaction_patterns.push((regex, replacement));
        Ok(())
    }
}

impl Default for DefaultSecureErrorHandler {
    fn default() -> Self {
        Self::new().expect("Failed to create default secure error handler")
    }
}

impl SecureErrorHandler for DefaultSecureErrorHandler {
    fn user_message(&self, error: &SecurityError) -> String {
        match error {
            SecurityError::FileAccessDenied { .. } => "Access denied".to_string(),
            SecurityError::FileNotFound { .. } => "File not found".to_string(),
            SecurityError::InvalidPermissions { .. } => "Invalid permissions".to_string(),
            SecurityError::EnvironmentVariableNotFound { .. } => {
                "Environment variable not found".to_string()
            }
            SecurityError::EnvironmentVariableInvalid { .. } => {
                "Invalid environment variable".to_string()
            }
            SecurityError::TemporaryFileCreationFailed { .. } => {
                "Failed to create temporary file".to_string()
            }
            SecurityError::TemporaryFileDeletionFailed { .. } => {
                "Failed to delete temporary file".to_string()
            }
            SecurityError::IoError { .. } => "An I/O error occurred".to_string(),
            SecurityError::PermissionError { .. } => "Permission denied".to_string(),
            SecurityError::General { .. } => "An error occurred".to_string(),
        }
    }

    fn debug_message(&self, error: &SecurityError) -> String {
        match error {
            SecurityError::FileAccessDenied { path, required } => {
                format!(
                    "File access denied: {} (required: {})",
                    path.display(),
                    required
                )
            }
            SecurityError::FileNotFound { path } => {
                format!("File not found: {}", path.display())
            }
            SecurityError::InvalidPermissions {
                path,
                actual,
                expected,
            } => {
                format!(
                    "Invalid permissions: {} (actual: {:o}, expected: {:o})",
                    path.display(),
                    actual,
                    expected
                )
            }
            SecurityError::EnvironmentVariableNotFound { key } => {
                format!("Environment variable not found: {}", key)
            }
            SecurityError::EnvironmentVariableInvalid { key, reason } => {
                format!("Invalid environment variable: {} - {}", key, reason)
            }
            SecurityError::TemporaryFileCreationFailed { reason } => {
                format!("Failed to create temporary file: {}", reason)
            }
            SecurityError::TemporaryFileDeletionFailed { path, reason } => {
                format!(
                    "Failed to delete temporary file: {} - {}",
                    path.display(),
                    reason
                )
            }
            SecurityError::IoError { message } => {
                format!("I/O error: {}", message)
            }
            SecurityError::PermissionError { message } => {
                format!("Permission error: {}", message)
            }
            SecurityError::General { message } => {
                format!("Error: {}", message)
            }
        }
    }

    fn redact_message(&self, text: &str) -> String {
        let mut result = text.to_string();

        // Apply each redaction pattern
        for (pattern, replacement) in &self.redaction_patterns {
            result = pattern.replace_all(&result, *replacement).to_string();
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_message_file_access_denied() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let error = SecurityError::FileAccessDenied {
            path: PathBuf::from("/etc/passwd"),
            required: "read".to_string(),
        };

        let msg = handler.user_message(&error);
        assert_eq!(msg, "Access denied");
        assert!(!msg.contains("/etc/passwd"));
    }

    #[test]
    fn test_user_message_file_not_found() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let error = SecurityError::FileNotFound {
            path: PathBuf::from("/home/user/secret.txt"),
        };

        let msg = handler.user_message(&error);
        assert_eq!(msg, "File not found");
        assert!(!msg.contains("/home/user/secret.txt"));
    }

    #[test]
    fn test_user_message_invalid_permissions() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let error = SecurityError::InvalidPermissions {
            path: PathBuf::from("/var/log/app.log"),
            actual: 0o644,
            expected: 0o600,
        };

        let msg = handler.user_message(&error);
        assert_eq!(msg, "Invalid permissions");
        assert!(!msg.contains("/var/log/app.log"));
        assert!(!msg.contains("0644"));
    }

    #[test]
    fn test_user_message_environment_variable_not_found() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let error = SecurityError::EnvironmentVariableNotFound {
            key: "DATABASE_PASSWORD".to_string(),
        };

        let msg = handler.user_message(&error);
        assert_eq!(msg, "Environment variable not found");
        assert!(!msg.contains("DATABASE_PASSWORD"));
    }

    #[test]
    fn test_user_message_temporary_file_creation_failed() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let error = SecurityError::TemporaryFileCreationFailed {
            reason: "Permission denied".to_string(),
        };

        let msg = handler.user_message(&error);
        assert_eq!(msg, "Failed to create temporary file");
        assert!(!msg.contains("Permission denied"));
    }

    #[test]
    fn test_debug_message_file_access_denied() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let error = SecurityError::FileAccessDenied {
            path: PathBuf::from("/etc/passwd"),
            required: "read".to_string(),
        };

        let msg = handler.debug_message(&error);
        assert!(msg.contains("/etc/passwd"));
        assert!(msg.contains("read"));
        assert!(msg.contains("File access denied"));
    }

    #[test]
    fn test_debug_message_invalid_permissions() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let error = SecurityError::InvalidPermissions {
            path: PathBuf::from("/var/log/app.log"),
            actual: 0o644,
            expected: 0o600,
        };

        let msg = handler.debug_message(&error);
        assert!(msg.contains("/var/log/app.log"));
        assert!(msg.contains("644"));
        assert!(msg.contains("600"));
    }

    #[test]
    fn test_debug_message_environment_variable_not_found() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let error = SecurityError::EnvironmentVariableNotFound {
            key: "DATABASE_PASSWORD".to_string(),
        };

        let msg = handler.debug_message(&error);
        assert!(msg.contains("DATABASE_PASSWORD"));
    }

    #[test]
    fn test_redact_message_file_paths() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let text = "Error accessing /home/user/secret.txt";

        let redacted = handler.redact_message(text);
        assert!(!redacted.contains("/home/user/secret.txt"));
        assert!(redacted.contains("[PATH]"));
    }

    #[test]
    fn test_redact_message_api_keys() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let text = "API_KEY=sk_live_abc123def456";

        let redacted = handler.redact_message(text);
        assert!(!redacted.contains("sk_live_abc123def456"));
        assert!(redacted.contains("[REDACTED]"));
    }

    #[test]
    fn test_redact_message_environment_variables() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let text = "DATABASE_PASSWORD=mysecretpassword";

        let redacted = handler.redact_message(text);
        assert!(!redacted.contains("mysecretpassword"));
        assert!(redacted.contains("[REDACTED]"));
    }

    #[test]
    fn test_redact_message_hex_tokens() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let text = "Token: abcdef0123456789abcdef0123456789";

        let redacted = handler.redact_message(text);
        assert!(!redacted.contains("abcdef0123456789abcdef0123456789"));
        assert!(redacted.contains("[REDACTED]"));
    }

    #[test]
    fn test_redact_message_multiple_patterns() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let text = "Error in /home/user/app with API_KEY=secret123";

        let redacted = handler.redact_message(text);
        assert!(!redacted.contains("/home/user/app"));
        assert!(!redacted.contains("secret123"));
        assert!(redacted.contains("[PATH]"));
        assert!(redacted.contains("[REDACTED]"));
    }

    #[test]
    fn test_redact_message_preserves_non_sensitive_data() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let text = "Error occurred at line 42";

        let redacted = handler.redact_message(text);
        assert!(redacted.contains("Error occurred"));
        assert!(redacted.contains("line 42"));
    }

    #[test]
    fn test_user_message_does_not_expose_file_paths() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let error = SecurityError::FileAccessDenied {
            path: PathBuf::from("/etc/shadow"),
            required: "read".to_string(),
        };

        let msg = handler.user_message(&error);
        assert!(!msg.contains("/etc/shadow"));
        assert!(!msg.contains("shadow"));
    }

    #[test]
    fn test_user_message_does_not_expose_environment_variables() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let error = SecurityError::EnvironmentVariableNotFound {
            key: "AWS_SECRET_ACCESS_KEY".to_string(),
        };

        let msg = handler.user_message(&error);
        assert!(!msg.contains("AWS_SECRET_ACCESS_KEY"));
        assert!(!msg.contains("SECRET"));
    }

    #[test]
    fn test_user_message_does_not_include_stack_traces() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let error = SecurityError::IoError {
            message: "stack trace here".to_string(),
        };

        let msg = handler.user_message(&error);
        assert!(!msg.contains("stack trace"));
        assert_eq!(msg, "An I/O error occurred");
    }

    #[test]
    fn test_debug_message_includes_full_context() {
        let handler = DefaultSecureErrorHandler::new().unwrap();
        let error = SecurityError::FileAccessDenied {
            path: PathBuf::from("/var/log/app.log"),
            required: "write".to_string(),
        };

        let msg = handler.debug_message(&error);
        assert!(msg.contains("/var/log/app.log"));
        assert!(msg.contains("write"));
        assert!(msg.contains("File access denied"));
    }

    #[test]
    fn test_redaction_patterns_match_and_redact() {
        let handler = DefaultSecureErrorHandler::new().unwrap();

        // Test API key pattern
        let text1 = "api_key=sk_test_123456789";
        let redacted1 = handler.redact_message(text1);
        assert!(redacted1.contains("[REDACTED]"));
        assert!(!redacted1.contains("sk_test_123456789"));

        // Test password pattern
        let text2 = "password=mypassword123";
        let redacted2 = handler.redact_message(text2);
        assert!(redacted2.contains("[REDACTED]"));
        assert!(!redacted2.contains("mypassword123"));

        // Test token pattern
        let text3 = "token=abc123def456";
        let redacted3 = handler.redact_message(text3);
        assert!(redacted3.contains("[REDACTED]"));
        assert!(!redacted3.contains("abc123def456"));
    }
}
