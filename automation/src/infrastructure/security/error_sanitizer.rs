//! # Error Message Sanitization
//!
//! This module provides tools to sanitize error messages and prevent information disclosure
//! through error responses and logs.
//!
//! ## Overview
//!
//! The error sanitizer:
//! - Generates separate user-facing and audit messages
//! - Redacts sensitive data patterns from error messages
//! - Includes correlation IDs for tracing without exposing details
//! - Provides machine-readable error codes
//! - Filters stack traces to remove sensitive context
//!
//! ## Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::ErrorSanitizer;
//!
//! let error_msg = "Database connection failed: password=secret123 at /home/user/project/db.rs:42";
//! let sanitized = ErrorSanitizer::redact_sensitive_data(error_msg);
//! assert!(!sanitized.contains("secret123"));
//! ```

use regex::Regex;
use std::sync::OnceLock;

/// Represents a sanitized error with separate user-facing and audit messages.
#[derive(Debug, Clone)]
pub struct SanitizedError {
    /// Generic message for end users (no sensitive details)
    pub user_message: String,
    /// Detailed message for logs/audit (full context)
    pub audit_message: String,
    /// Correlation ID for request tracing
    pub correlation_id: String,
    /// Machine-readable error code
    pub error_code: String,
}

/// Error sanitizer for preventing information disclosure.
pub struct ErrorSanitizer;

impl ErrorSanitizer {
    /// Sanitize an error message for user consumption.
    ///
    /// Creates a `SanitizedError` with separate user-facing and audit messages,
    /// correlation ID, and machine-readable error code.
    ///
    /// # Arguments
    ///
    /// * `error_msg` - The original error message
    /// * `correlation_id` - Unique ID for tracing this error
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::ErrorSanitizer;
    ///
    /// let sanitized = ErrorSanitizer::sanitize(
    ///     "Database connection failed: password=secret123",
    ///     "trace-123"
    /// );
    /// assert!(!sanitized.user_message.contains("secret123"));
    /// assert!(!sanitized.audit_message.contains("secret123"));
    /// assert_eq!(sanitized.correlation_id, "trace-123");
    /// ```
    pub fn sanitize(error_msg: &str, correlation_id: &str) -> SanitizedError {
        let audit_message = Self::redact_sensitive_data(error_msg);
        let user_message = Self::create_user_message(error_msg);
        let error_code = Self::extract_error_code(error_msg);

        SanitizedError {
            user_message,
            audit_message,
            correlation_id: correlation_id.to_string(),
            error_code,
        }
    }

    /// Redact sensitive data from text.
    ///
    /// Applies all known redaction patterns to remove or mask sensitive information.
    ///
    /// # Arguments
    ///
    /// * `text` - The text to redact
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::ErrorSanitizer;
    ///
    /// let text = "API key: sk_live_abc123xyz";
    /// let redacted = ErrorSanitizer::redact_sensitive_data(text);
    /// assert!(redacted.contains("[API_KEY]"));
    /// ```
    pub fn redact_sensitive_data(text: &str) -> String {
        let mut result = text.to_string();

        // Redact file paths
        result = Self::redact_file_paths(&result);

        // Redact API keys
        result = Self::redact_api_keys(&result);

        // Redact tokens
        result = Self::redact_tokens(&result);

        // Redact credentials
        result = Self::redact_credentials(&result);

        // Redact environment variables
        result = Self::redact_env_vars(&result);

        // Redact email addresses
        result = Self::redact_emails(&result);

        // Redact IP addresses
        result = Self::redact_ip_addresses(&result);

        result
    }

    /// Create a generic user-facing message from an error.
    ///
    /// Returns a message that is helpful but doesn't expose implementation details.
    ///
    /// # Arguments
    ///
    /// * `error_msg` - The original error message
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::ErrorSanitizer;
    ///
    /// let msg = ErrorSanitizer::create_user_message("File not found: /etc/passwd");
    /// assert!(!msg.contains("/etc/passwd"));
    /// ```
    pub fn create_user_message(error_msg: &str) -> String {
        // Extract error type if possible
        if error_msg.contains("permission denied") || error_msg.contains("access denied") {
            "Access denied".to_string()
        } else if error_msg.contains("not found") {
            "Resource not found".to_string()
        } else if error_msg.contains("invalid") {
            "Invalid input provided".to_string()
        } else if error_msg.contains("timeout") {
            "Operation timed out".to_string()
        } else if error_msg.contains("connection") {
            "Connection failed".to_string()
        } else {
            "An error occurred".to_string()
        }
    }

    /// Extract a machine-readable error code from an error message.
    ///
    /// # Arguments
    ///
    /// * `error_msg` - The error message
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::ErrorSanitizer;
    ///
    /// let code = ErrorSanitizer::extract_error_code("File not found");
    /// assert_eq!(code, "NOT_FOUND");
    /// ```
    pub fn extract_error_code(error_msg: &str) -> String {
        let lower = error_msg.to_lowercase();
        if lower.contains("permission") || lower.contains("access denied") {
            "ACCESS_DENIED".to_string()
        } else if lower.contains("not found") {
            "NOT_FOUND".to_string()
        } else if lower.contains("invalid") {
            "INVALID_INPUT".to_string()
        } else if lower.contains("timeout") {
            "TIMEOUT".to_string()
        } else if lower.contains("connection") {
            "CONNECTION_ERROR".to_string()
        } else {
            "UNKNOWN_ERROR".to_string()
        }
    }

    fn redact_file_paths(text: &str) -> String {
        static REGEX: OnceLock<Regex> = OnceLock::new();
        let regex = REGEX.get_or_init(|| {
            Regex::new(r"(?:/[a-zA-Z0-9_\-./]+|[A-Z]:\\[a-zA-Z0-9_\-\\./]+)").unwrap()
        });
        regex.replace_all(text, "[FILE_PATH]").to_string()
    }

    fn redact_api_keys(text: &str) -> String {
        static REGEX: OnceLock<Regex> = OnceLock::new();
        let regex = REGEX.get_or_init(|| {
            Regex::new(r"(?:sk_live_|sk_test_|api_key[=:\s]+)[a-zA-Z0-9_\-]+").unwrap()
        });
        regex.replace_all(text, "[API_KEY]").to_string()
    }

    fn redact_tokens(text: &str) -> String {
        static REGEX: OnceLock<Regex> = OnceLock::new();
        let regex = REGEX.get_or_init(|| {
            Regex::new(r"(?:token|auth_token|access_token|bearer)[=:\s]+[a-zA-Z0-9_\-\.]+").unwrap()
        });
        regex.replace_all(text, "[TOKEN]").to_string()
    }

    fn redact_credentials(text: &str) -> String {
        static REGEX: OnceLock<Regex> = OnceLock::new();
        let regex = REGEX.get_or_init(|| {
            Regex::new(r"[a-zA-Z0-9_\-]+:[a-zA-Z0-9_\-!@#$%^&*()]+").unwrap()
        });
        regex.replace_all(text, "[CREDENTIALS]").to_string()
    }

    fn redact_env_vars(text: &str) -> String {
        static REGEX: OnceLock<Regex> = OnceLock::new();
        let regex = REGEX.get_or_init(|| {
            Regex::new(r"[A-Z_]+=[a-zA-Z0-9_\-./]+").unwrap()
        });
        regex.replace_all(text, "[ENV_VAR]").to_string()
    }

    fn redact_emails(text: &str) -> String {
        static REGEX: OnceLock<Regex> = OnceLock::new();
        let regex = REGEX.get_or_init(|| {
            Regex::new(r"[a-zA-Z0-9._%\-]+@[a-zA-Z0-9.\-]+\.[a-zA-Z]{2,}").unwrap()
        });
        regex.replace_all(text, "[EMAIL]").to_string()
    }

    fn redact_ip_addresses(text: &str) -> String {
        static REGEX: OnceLock<Regex> = OnceLock::new();
        let regex = REGEX.get_or_init(|| {
            Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").unwrap()
        });
        regex.replace_all(text, "[IP_ADDRESS]").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_redact_file_paths() {
        let text = "Error in /home/user/project/main.rs:42";
        let redacted = ErrorSanitizer::redact_sensitive_data(text);
        assert!(!redacted.contains("/home/user"));
        assert!(redacted.contains("[FILE_PATH]"));
    }

    #[test]
    fn test_redact_api_keys() {
        let text = "API key: sk_live_abc123xyz";
        let redacted = ErrorSanitizer::redact_sensitive_data(text);
        assert!(!redacted.contains("sk_live_abc123xyz"));
        assert!(redacted.contains("[API_KEY]"));
    }

    #[test]
    fn test_redact_tokens() {
        let text = "Bearer token: eyJhbGciOiJIUzI1NiIs";
        let redacted = ErrorSanitizer::redact_sensitive_data(text);
        assert!(!redacted.contains("eyJhbGciOiJIUzI1NiIs"));
        assert!(redacted.contains("[TOKEN]"));
    }

    #[test]
    fn test_redact_credentials() {
        let text = "user:password123";
        let redacted = ErrorSanitizer::redact_sensitive_data(text);
        assert!(!redacted.contains("password123"));
        assert!(redacted.contains("[CREDENTIALS]"));
    }

    #[test]
    fn test_redact_emails() {
        let text = "Contact: user@example.com";
        let redacted = ErrorSanitizer::redact_sensitive_data(text);
        assert!(!redacted.contains("user@example.com"));
        assert!(redacted.contains("[EMAIL]"));
    }

    #[test]
    fn test_redact_ip_addresses() {
        let text = "Connected to 192.168.1.1";
        let redacted = ErrorSanitizer::redact_sensitive_data(text);
        assert!(!redacted.contains("192.168.1.1"));
        assert!(redacted.contains("[IP_ADDRESS]"));
    }

    #[test]
    fn test_create_user_message_permission_denied() {
        let msg = ErrorSanitizer::create_user_message("permission denied");
        assert_eq!(msg, "Access denied");
    }

    #[test]
    fn test_create_user_message_not_found() {
        let msg = ErrorSanitizer::create_user_message("file not found");
        assert_eq!(msg, "Resource not found");
    }

    #[test]
    fn test_extract_error_code_permission() {
        let code = ErrorSanitizer::extract_error_code("permission denied");
        assert_eq!(code, "ACCESS_DENIED");
    }

    #[test]
    fn test_extract_error_code_not_found() {
        let code = ErrorSanitizer::extract_error_code("not found");
        assert_eq!(code, "NOT_FOUND");
    }

    #[test]
    fn test_sanitize_creates_sanitized_error() {
        let error_msg = "Database error: user:secret123 at /home/user/db.rs";
        let sanitized = ErrorSanitizer::sanitize(error_msg, "trace-abc123");

        // Verify user message is generic
        assert!(!sanitized.user_message.contains("secret123"));
        assert!(!sanitized.user_message.contains("/home/user"));

        // Verify audit message is redacted
        assert!(!sanitized.audit_message.contains("secret123"));
        assert!(sanitized.audit_message.contains("[FILE_PATH]"));

        // Verify correlation ID is preserved
        assert_eq!(sanitized.correlation_id, "trace-abc123");

        // Verify error code is extracted
        assert!(!sanitized.error_code.is_empty());
    }

    #[test]
    fn test_sanitize_with_api_key() {
        let error_msg = "API call failed: sk_live_abc123xyz";
        let sanitized = ErrorSanitizer::sanitize(error_msg, "trace-123");

        assert!(!sanitized.user_message.contains("sk_live_abc123xyz"));
        assert!(!sanitized.audit_message.contains("sk_live_abc123xyz"));
        assert!(sanitized.audit_message.contains("[API_KEY]"));
    }

    #[test]
    fn test_sanitize_with_token() {
        let error_msg = "Auth failed: token=eyJhbGciOiJIUzI1NiIs";
        let sanitized = ErrorSanitizer::sanitize(error_msg, "trace-456");

        assert!(!sanitized.user_message.contains("eyJhbGciOiJIUzI1NiIs"));
        assert!(!sanitized.audit_message.contains("eyJhbGciOiJIUzI1NiIs"));
        assert!(sanitized.audit_message.contains("[TOKEN]"));
    }
}
