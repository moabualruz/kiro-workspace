//! Namespace value object - Represents a namespace identifier.
//!
//! Namespace is an immutable value object that represents a namespace or
//! organizational unit within the system.

use std::fmt;

/// Namespace value object representing a namespace identifier.
///
/// Namespace is immutable and compared by value. It ensures that namespaces
/// follow naming conventions and are always valid.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Namespace(String);

impl Namespace {
    /// Create a new namespace
    ///
    /// # Errors
    ///
    /// Returns an error if the namespace is empty or contains invalid characters.
    pub fn new(value: String) -> Result<Self, String> {
        if value.is_empty() {
            return Err("Namespace cannot be empty".to_string());
        }

        // Validate namespace format (alphanumeric and hyphens only)
        if !value
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
        {
            return Err(
                "Namespace can only contain alphanumeric characters, hyphens, and underscores"
                    .to_string(),
            );
        }

        Ok(Namespace(value))
    }

    /// Get the namespace as a string slice
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Namespace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for Namespace {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
