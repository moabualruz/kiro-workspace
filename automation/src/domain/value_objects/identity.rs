//! Identity value object - Represents a unique identifier.
//!
//! Identity is an immutable value object that represents a unique identifier
//! for domain entities.

use std::fmt;

/// Identity value object representing a unique identifier.
///
/// Identity is immutable and compared by value. It ensures that identifiers
/// are always valid and non-empty.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identity(String);

impl Identity {
    /// Create a new identity
    ///
    /// # Errors
    ///
    /// Returns an error if the identity is empty.
    pub fn new(value: String) -> Result<Self, String> {
        if value.is_empty() {
            return Err("Identity cannot be empty".to_string());
        }
        Ok(Identity(value))
    }

    /// Get the identity as a string slice
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for Identity {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
