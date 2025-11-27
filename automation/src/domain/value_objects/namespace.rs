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
        Self::validate(value.as_str())?;
        Ok(Namespace(value))
    }

    /// Validate a namespace using a borrowed reference
    ///
    /// This method validates a namespace without requiring ownership,
    /// enabling efficient validation before creating owned values.
    fn validate(value: &str) -> Result<(), String> {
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

        Ok(())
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


#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // Property 1: Borrowing Preserves Semantics
    // **Feature: f14-memory-optimization, Property 1: Borrowing Preserves Semantics**
    // **Validates: Requirements F14-2**
    //
    // This property verifies that using borrowed references for validation
    // produces the same results as the original implementation.
    proptest! {
        #[test]
        fn prop_borrowing_preserves_validation_semantics(
            value in r"[a-zA-Z0-9_-]{1,100}"
        ) {
            // Create namespace using borrowed references for validation
            let result = Namespace::new(value.clone());
            
            // Verify that the namespace was created successfully
            prop_assert!(result.is_ok(), "Namespace creation should succeed with valid inputs");
            
            let namespace = result.unwrap();
            
            // Verify that the namespace maintains its value
            prop_assert_eq!(namespace.as_str(), value.as_str());
        }
    }

    // Property: Empty values are rejected
    proptest! {
        #[test]
        fn prop_empty_values_rejected(_unit in Just(())) {
            let result = Namespace::new(String::new());
            prop_assert!(result.is_err(), "Empty namespace should be rejected");
        }
    }

    // Property: Invalid characters are rejected
    proptest! {
        #[test]
        fn prop_invalid_characters_rejected(
            value in r"[a-zA-Z0-9_-]{1,50}[!@#$%^&*()]{1,5}"
        ) {
            let result = Namespace::new(value);
            prop_assert!(result.is_err(), "Namespaces with invalid characters should be rejected");
        }
    }

    #[test]
    fn test_namespace_creation_success() {
        let namespace = Namespace::new("test-namespace".to_string());
        assert!(namespace.is_ok());
        let ns = namespace.unwrap();
        assert_eq!(ns.as_str(), "test-namespace");
    }

    #[test]
    fn test_namespace_creation_empty() {
        let result = Namespace::new(String::new());
        assert!(result.is_err());
    }

    #[test]
    fn test_namespace_creation_invalid_chars() {
        let result = Namespace::new("test@namespace".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_namespace_display() {
        let namespace = Namespace::new("test-namespace".to_string()).unwrap();
        assert_eq!(namespace.to_string(), "test-namespace");
    }

    #[test]
    fn test_namespace_as_ref() {
        let namespace = Namespace::new("test-namespace".to_string()).unwrap();
        assert_eq!(namespace.as_ref(), "test-namespace");
    }
}
