//! Environment Variable Securer Module
//!
//! Provides secure handling of environment variables containing sensitive data.
//! Protects against exposure of credentials and secrets in process listings or logs.

use regex::Regex;
use std::collections::HashMap;
use std::env;
use thiserror::Error;
use zeroize::Zeroize;

/// Errors that can occur during environment variable operations
#[derive(Error, Debug)]
pub enum EnvironmentSecurerError {
    #[error("Environment variable not found: {key}")]
    VariableNotFound { key: String },

    #[error("Invalid environment variable: {key} - {reason}")]
    InvalidVariable { key: String, reason: String },

    #[error("Regex error: {0}")]
    RegexError(String),
}

/// A secure string that automatically zeros its memory when dropped
#[derive(Clone, Zeroize)]
#[zeroize(drop)]
pub struct SecureString {
    inner: Vec<u8>,
}

impl SecureString {
    /// Create a new secure string from a string slice
    pub fn new(value: &str) -> Self {
        Self {
            inner: value.as_bytes().to_vec(),
        }
    }

    /// Get temporary access to the secret value
    pub fn expose_secret(&self) -> &str {
        // We know the inner Vec contains valid UTF-8 because we created it from a &str
        std::str::from_utf8(&self.inner).unwrap_or("")
    }

    /// Get the length of the secret
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Check if the secret is empty
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

impl std::fmt::Debug for SecureString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureString")
            .field("inner", &"[REDACTED]")
            .finish()
    }
}

impl PartialEq for SecureString {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl Eq for SecureString {}

/// Trait for securing environment variables
pub trait EnvironmentSecurer {
    /// Load an environment variable securely into a SecureString
    fn load_secret(&self, key: &str) -> Result<SecureString, EnvironmentSecurerError>;

    /// Check if a variable name matches a secret pattern
    fn is_secret_pattern(&self, key: &str) -> bool;

    /// Get whitelisted environment variables for child processes
    fn get_whitelisted_env(&self) -> HashMap<String, String>;

    /// Redact sensitive values in text
    fn redact_sensitive(&self, text: &str) -> String;
}

/// Default implementation of EnvironmentSecurer
#[derive(Debug, Clone)]
pub struct DefaultEnvironmentSecurer {
    secret_patterns: Vec<Regex>,
    whitelist: Vec<String>,
}

impl DefaultEnvironmentSecurer {
    /// Create a new environment securer with default patterns and whitelist
    pub fn new() -> Result<Self, EnvironmentSecurerError> {
        let secret_patterns = vec![
            Regex::new("(?i).*API_KEY.*")
                .map_err(|e| EnvironmentSecurerError::RegexError(e.to_string()))?,
            Regex::new("(?i).*PASSWORD.*")
                .map_err(|e| EnvironmentSecurerError::RegexError(e.to_string()))?,
            Regex::new("(?i).*TOKEN.*")
                .map_err(|e| EnvironmentSecurerError::RegexError(e.to_string()))?,
            Regex::new("(?i).*SECRET.*")
                .map_err(|e| EnvironmentSecurerError::RegexError(e.to_string()))?,
            Regex::new("(?i).*CREDENTIAL.*")
                .map_err(|e| EnvironmentSecurerError::RegexError(e.to_string()))?,
            Regex::new("(?i).*AUTH.*")
                .map_err(|e| EnvironmentSecurerError::RegexError(e.to_string()))?,
            Regex::new("(?i).*KEY.*")
                .map_err(|e| EnvironmentSecurerError::RegexError(e.to_string()))?,
        ];

        let whitelist = vec![
            "PATH".to_string(),
            "HOME".to_string(),
            "USER".to_string(),
            "LANG".to_string(),
            "LC_ALL".to_string(),
            "LC_CTYPE".to_string(),
            "LC_NUMERIC".to_string(),
            "LC_TIME".to_string(),
            "LC_COLLATE".to_string(),
            "LC_MONETARY".to_string(),
            "LC_MESSAGES".to_string(),
            "LC_PAPER".to_string(),
            "LC_NAME".to_string(),
            "LC_ADDRESS".to_string(),
            "LC_TELEPHONE".to_string(),
            "LC_MEASUREMENT".to_string(),
            "LC_IDENTIFICATION".to_string(),
            "RUST_LOG".to_string(),
            "RUST_BACKTRACE".to_string(),
            "RUST_TEST_THREADS".to_string(),
        ];

        Ok(Self {
            secret_patterns,
            whitelist,
        })
    }

    /// Add a custom secret pattern
    pub fn add_secret_pattern(&mut self, pattern: &str) -> Result<(), EnvironmentSecurerError> {
        let regex =
            Regex::new(pattern).map_err(|e| EnvironmentSecurerError::RegexError(e.to_string()))?;
        self.secret_patterns.push(regex);
        Ok(())
    }

    /// Add a variable to the whitelist
    pub fn add_to_whitelist(&mut self, key: &str) {
        self.whitelist.push(key.to_string());
    }

    /// Remove a variable from the whitelist
    pub fn remove_from_whitelist(&mut self, key: &str) {
        self.whitelist.retain(|k| k != key);
    }
}

impl Default for DefaultEnvironmentSecurer {
    fn default() -> Self {
        Self::new().expect("Failed to create default environment securer")
    }
}

impl EnvironmentSecurer for DefaultEnvironmentSecurer {
    fn load_secret(&self, key: &str) -> Result<SecureString, EnvironmentSecurerError> {
        env::var(key)
            .map(|value| SecureString::new(&value))
            .map_err(|_| EnvironmentSecurerError::VariableNotFound {
                key: key.to_string(),
            })
    }

    fn is_secret_pattern(&self, key: &str) -> bool {
        self.secret_patterns
            .iter()
            .any(|pattern| pattern.is_match(key))
    }

    fn get_whitelisted_env(&self) -> HashMap<String, String> {
        let mut result = HashMap::new();

        for key in &self.whitelist {
            if let Ok(value) = env::var(key) {
                result.insert(key.clone(), value);
            }
        }

        // Locale (LC_*) and Rust tooling (RUST_*) variables are whitelisted as families
        for (key, value) in env::vars() {
            if (key.starts_with("LC_") || key.starts_with("RUST_")) && !self.is_secret_pattern(&key)
            {
                result.entry(key).or_insert(value);
            }
        }

        result
    }

    fn redact_sensitive(&self, text: &str) -> String {
        let mut result = text.to_string();

        // Redact environment variable values that match secret patterns
        for (key, value) in env::vars() {
            if self.is_secret_pattern(&key) && !value.is_empty() {
                // Escape special regex characters in the value
                let escaped_value = regex::escape(&value);
                if let Ok(pattern) = Regex::new(&escaped_value) {
                    result = pattern.replace_all(&result, "[REDACTED]").to_string();
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_secure_string_creation() {
        let secret = SecureString::new("my_secret_value");
        assert_eq!(secret.expose_secret(), "my_secret_value");
        assert_eq!(secret.len(), 15);
        assert!(!secret.is_empty());
    }

    #[test]
    fn test_secure_string_empty() {
        let secret = SecureString::new("");
        assert_eq!(secret.expose_secret(), "");
        assert_eq!(secret.len(), 0);
        assert!(secret.is_empty());
    }

    #[test]
    fn test_secure_string_equality() {
        let secret1 = SecureString::new("test");
        let secret2 = SecureString::new("test");
        let secret3 = SecureString::new("different");

        assert_eq!(secret1, secret2);
        assert_ne!(secret1, secret3);
    }

    #[test]
    fn test_secure_string_debug() {
        let secret = SecureString::new("my_secret");
        let debug_str = format!("{:?}", secret);
        assert!(debug_str.contains("[REDACTED]"));
        assert!(!debug_str.contains("my_secret"));
    }

    #[test]
    fn test_environment_securer_creation() {
        let securer = DefaultEnvironmentSecurer::new();
        assert!(securer.is_ok());
    }

    #[test]
    fn test_is_secret_pattern_api_key() {
        let securer = DefaultEnvironmentSecurer::new().unwrap();
        assert!(securer.is_secret_pattern("API_KEY"));
        assert!(securer.is_secret_pattern("api_key"));
        assert!(securer.is_secret_pattern("MY_API_KEY"));
    }

    #[test]
    fn test_is_secret_pattern_password() {
        let securer = DefaultEnvironmentSecurer::new().unwrap();
        assert!(securer.is_secret_pattern("PASSWORD"));
        assert!(securer.is_secret_pattern("password"));
        assert!(securer.is_secret_pattern("DB_PASSWORD"));
    }

    #[test]
    fn test_is_secret_pattern_token() {
        let securer = DefaultEnvironmentSecurer::new().unwrap();
        assert!(securer.is_secret_pattern("TOKEN"));
        assert!(securer.is_secret_pattern("token"));
        assert!(securer.is_secret_pattern("AUTH_TOKEN"));
    }

    #[test]
    fn test_is_secret_pattern_secret() {
        let securer = DefaultEnvironmentSecurer::new().unwrap();
        assert!(securer.is_secret_pattern("SECRET"));
        assert!(securer.is_secret_pattern("secret"));
        assert!(securer.is_secret_pattern("CLIENT_SECRET"));
    }

    #[test]
    fn test_is_secret_pattern_credential() {
        let securer = DefaultEnvironmentSecurer::new().unwrap();
        assert!(securer.is_secret_pattern("CREDENTIAL"));
        assert!(securer.is_secret_pattern("credential"));
        assert!(securer.is_secret_pattern("AWS_CREDENTIAL"));
    }

    #[test]
    fn test_is_secret_pattern_auth() {
        let securer = DefaultEnvironmentSecurer::new().unwrap();
        assert!(securer.is_secret_pattern("AUTH"));
        assert!(securer.is_secret_pattern("auth"));
        assert!(securer.is_secret_pattern("OAUTH_AUTH"));
    }

    #[test]
    fn test_is_secret_pattern_key() {
        let securer = DefaultEnvironmentSecurer::new().unwrap();
        assert!(securer.is_secret_pattern("KEY"));
        assert!(securer.is_secret_pattern("key"));
        assert!(securer.is_secret_pattern("PRIVATE_KEY"));
    }

    #[test]
    fn test_is_secret_pattern_non_secret() {
        let securer = DefaultEnvironmentSecurer::new().unwrap();
        assert!(!securer.is_secret_pattern("PATH"));
        assert!(!securer.is_secret_pattern("HOME"));
        assert!(!securer.is_secret_pattern("USER"));
    }

    #[test]
    fn test_load_secret_existing_variable() {
        env::set_var("TEST_SECRET_VAR", "secret_value");
        let securer = DefaultEnvironmentSecurer::new().unwrap();
        let result = securer.load_secret("TEST_SECRET_VAR");
        assert!(result.is_ok());
        assert_eq!(result.unwrap().expose_secret(), "secret_value");
        env::remove_var("TEST_SECRET_VAR");
    }

    #[test]
    fn test_load_secret_nonexistent_variable() {
        let securer = DefaultEnvironmentSecurer::new().unwrap();
        let result = securer.load_secret("NONEXISTENT_VAR_12345");
        assert!(result.is_err());
        assert!(matches!(
            result,
            Err(EnvironmentSecurerError::VariableNotFound { .. })
        ));
    }

    #[test]
    fn test_get_whitelisted_env() {
        env::set_var("PATH", "/usr/bin");
        env::set_var("HOME", "/home/user");
        env::set_var("SECRET_VAR", "should_not_appear");

        let securer = DefaultEnvironmentSecurer::new().unwrap();
        let whitelisted = securer.get_whitelisted_env();

        assert!(whitelisted.contains_key("PATH"));
        assert!(whitelisted.contains_key("HOME"));
        assert!(!whitelisted.contains_key("SECRET_VAR"));

        env::remove_var("SECRET_VAR");
    }

    #[test]
    fn test_add_to_whitelist() {
        let mut securer = DefaultEnvironmentSecurer::new().unwrap();
        env::set_var("CUSTOM_VAR", "custom_value");

        securer.add_to_whitelist("CUSTOM_VAR");
        let whitelisted = securer.get_whitelisted_env();

        assert!(whitelisted.contains_key("CUSTOM_VAR"));

        env::remove_var("CUSTOM_VAR");
    }

    #[test]
    fn test_remove_from_whitelist() {
        let mut securer = DefaultEnvironmentSecurer::new().unwrap();
        env::set_var("PATH", "/usr/bin");

        securer.remove_from_whitelist("PATH");
        let whitelisted = securer.get_whitelisted_env();

        assert!(!whitelisted.contains_key("PATH"));
    }

    #[test]
    fn test_redact_sensitive_with_secret_value() {
        env::set_var("MY_API_KEY", "super_secret_key_12345");
        let securer = DefaultEnvironmentSecurer::new().unwrap();

        let text = "Connecting with API key: super_secret_key_12345";
        let redacted = securer.redact_sensitive(text);

        assert!(redacted.contains("[REDACTED]"));
        assert!(!redacted.contains("super_secret_key_12345"));

        env::remove_var("MY_API_KEY");
    }

    #[test]
    fn test_redact_sensitive_without_secret_value() {
        let securer = DefaultEnvironmentSecurer::new().unwrap();

        let text = "This is a normal message without secrets";
        let redacted = securer.redact_sensitive(text);

        assert_eq!(redacted, text);
    }

    #[test]
    fn test_add_custom_secret_pattern() {
        let mut securer = DefaultEnvironmentSecurer::new().unwrap();
        let result = securer.add_secret_pattern("(?i).*CUSTOM_SECRET.*");

        assert!(result.is_ok());
        assert!(securer.is_secret_pattern("CUSTOM_SECRET"));
        assert!(securer.is_secret_pattern("custom_secret"));
    }

    #[test]
    fn test_add_invalid_secret_pattern() {
        let mut securer = DefaultEnvironmentSecurer::new().unwrap();
        let result = securer.add_secret_pattern("[invalid(regex");

        assert!(result.is_err());
        assert!(matches!(
            result,
            Err(EnvironmentSecurerError::RegexError(_))
        ));
    }
}
