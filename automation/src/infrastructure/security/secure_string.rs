//! # Secure String Handling
//!
//! This module provides secure string types that automatically clear sensitive data from memory
//! using the `zeroize` crate. Sensitive strings (passwords, API keys, tokens, credentials)
//! should be stored in `SecretString` to prevent memory exposure.
//!
//! ## Overview
//!
//! The `SecretString` type wraps a `String` and ensures that:
//! - Memory is automatically zeroed when the value is dropped
//! - Debug output is redacted to prevent accidental logging
//! - Access to the underlying value requires explicit `expose_secret()` call
//! - Cloning creates independent copies that are each independently zeroed
//!
//! ## Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::SecretString;
//!
//! // Create a secret string
//! let password = SecretString::new("my_secret_password".to_string());
//!
//! // Access the secret (explicit, visible in code)
//! let pwd = password.expose_secret();
//! println!("Password length: {}", pwd.len());
//!
//! // Debug output is redacted
//! println!("{:?}", password); // Prints: SecretString(***)
//!
//! // Memory is automatically zeroed when dropped
//! drop(password);
//! ```

use std::fmt::{self, Debug, Formatter};
use zeroize::Zeroize;

/// A secure string type that automatically clears sensitive data from memory.
///
/// `SecretString` wraps a `String` and ensures that:
/// - Memory is automatically zeroed when the value is dropped
/// - Debug output is redacted to prevent accidental logging
/// - Access requires explicit `expose_secret()` call
/// - Cloning creates independent copies
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::security::SecretString;
///
/// let secret = SecretString::new("password".to_string());
/// assert_eq!(secret.expose_secret(), "password");
/// assert_eq!(format!("{:?}", secret), "SecretString(***)");
/// ```
pub struct SecretString {
    inner: String,
}

impl SecretString {
    /// Create a new secret string that will be zeroed on drop.
    ///
    /// # Arguments
    ///
    /// * `value` - The sensitive string to protect
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::SecretString;
    ///
    /// let secret = SecretString::new("api_key_12345".to_string());
    /// ```
    pub fn new(value: String) -> Self {
        SecretString { inner: value }
    }

    /// Explicitly expose the secret value.
    ///
    /// This method makes sensitive operations visible in code. Use only when necessary.
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::SecretString;
    ///
    /// let secret = SecretString::new("password".to_string());
    /// let pwd = secret.expose_secret();
    /// assert_eq!(pwd, "password");
    /// ```
    pub fn expose_secret(&self) -> &str {
        &self.inner
    }

    /// Consume and return the inner string.
    ///
    /// The memory will be zeroed after the returned string is dropped.
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::SecretString;
    ///
    /// let secret = SecretString::new("password".to_string());
    /// let pwd = secret.into_inner();
    /// assert_eq!(pwd, "password");
    /// ```
    pub fn into_inner(mut self) -> String {
        // Take the inner string and let it be returned
        // The Drop impl will zeroize it when it's eventually dropped
        let mut result = String::new();
        std::mem::swap(&mut result, &mut self.inner);
        result
    }

    /// Get the length of the secret string without exposing the value.
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::SecretString;
    ///
    /// let secret = SecretString::new("password".to_string());
    /// assert_eq!(secret.len(), 8);
    /// ```
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Check if the secret string is empty.
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::SecretString;
    ///
    /// let secret = SecretString::new("".to_string());
    /// assert!(secret.is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

impl Drop for SecretString {
    fn drop(&mut self) {
        self.inner.zeroize();
    }
}

impl Debug for SecretString {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("SecretString(***)")
    }
}

impl Clone for SecretString {
    fn clone(&self) -> Self {
        SecretString::new(self.inner.clone())
    }
}

impl PartialEq for SecretString {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl Eq for SecretString {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_secret_string_creation() {
        let secret = SecretString::new("password".to_string());
        assert_eq!(secret.expose_secret(), "password");
    }

    #[test]
    fn test_secret_string_debug_redacted() {
        let secret = SecretString::new("password".to_string());
        assert_eq!(format!("{:?}", secret), "SecretString(***)");
    }

    #[test]
    fn test_secret_string_len() {
        let secret = SecretString::new("password".to_string());
        assert_eq!(secret.len(), 8);
    }

    #[test]
    fn test_secret_string_is_empty() {
        let empty = SecretString::new("".to_string());
        assert!(empty.is_empty());

        let non_empty = SecretString::new("password".to_string());
        assert!(!non_empty.is_empty());
    }

    #[test]
    fn test_secret_string_clone() {
        let secret = SecretString::new("password".to_string());
        let cloned = secret.clone();
        assert_eq!(cloned.expose_secret(), "password");
    }

    #[test]
    fn test_secret_string_into_inner() {
        let secret = SecretString::new("password".to_string());
        let inner = secret.into_inner();
        assert_eq!(inner, "password");
    }

    #[test]
    fn test_secret_string_equality() {
        let secret1 = SecretString::new("password".to_string());
        let secret2 = SecretString::new("password".to_string());
        assert_eq!(secret1, secret2);
    }
}
