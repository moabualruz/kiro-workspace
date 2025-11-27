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
        Self::validate(value.as_str())?;
        Ok(Identity(value))
    }

    /// Validate an identity using a borrowed reference
    ///
    /// This method validates an identity without requiring ownership,
    /// enabling efficient validation before creating owned values.
    fn validate(value: &str) -> Result<(), String> {
        if value.is_empty() {
            return Err("Identity cannot be empty".to_string());
        }
        Ok(())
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
            // Create identity using borrowed references for validation
            let result = Identity::new(value.clone());
            
            // Verify that the identity was created successfully
            prop_assert!(result.is_ok(), "Identity creation should succeed with valid inputs");
            
            let identity = result.unwrap();
            
            // Verify that the identity maintains its value
            prop_assert_eq!(identity.as_str(), value.as_str());
        }
    }

    // Property: Empty values are rejected
    proptest! {
        #[test]
        fn prop_empty_values_rejected(_unit in Just(())) {
            let result = Identity::new(String::new());
            prop_assert!(result.is_err(), "Empty identity should be rejected");
        }
    }

    #[test]
    fn test_identity_creation_success() {
        let identity = Identity::new("test-id".to_string());
        assert!(identity.is_ok());
        let id = identity.unwrap();
        assert_eq!(id.as_str(), "test-id");
    }

    #[test]
    fn test_identity_creation_empty() {
        let result = Identity::new(String::new());
        assert!(result.is_err());
    }

    #[test]
    fn test_identity_display() {
        let identity = Identity::new("test-id".to_string()).unwrap();
        assert_eq!(identity.to_string(), "test-id");
    }

    #[test]
    fn test_identity_as_ref() {
        let identity = Identity::new("test-id".to_string()).unwrap();
        assert_eq!(identity.as_ref(), "test-id");
    }
}
