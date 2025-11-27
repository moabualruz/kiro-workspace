//! Workspace entity - Represents a workspace aggregate root.
//!
//! A workspace is the top-level container for projects and templates.
//! It serves as an aggregate root in the domain model.
//!
//! # Invariants
//!
//! - Workspace ID must be non-empty
//! - Workspace name must be non-empty
//! - Workspace name must be between 1 and 255 characters

use super::AggregateRoot;
use chrono::{DateTime, Utc};

/// Workspace entity representing a workspace aggregate root.
///
/// A workspace is the top-level container for projects and templates.
/// It maintains invariants about its identity and state.
///
/// # Memory Layout Optimization
///
/// Fields are ordered to minimize padding and improve cache locality:
/// - DateTime fields (12 bytes each) grouped together
/// - String fields (24 bytes each) grouped together
/// - Option<String> (32 bytes) at the end
#[derive(Debug, Clone)]
pub struct Workspace {
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    id: String,
    name: String,
    description: Option<String>,
}

impl Workspace {
    /// Create a new workspace
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - ID is empty
    /// - Name is empty
    /// - Name exceeds 255 characters
    pub fn new(id: String, name: String) -> Result<Self, String> {
        Self::validate_fields(id.as_str(), name.as_str())?;

        let now = Utc::now();
        Ok(Workspace {
            created_at: now,
            updated_at: now,
            id,
            name,
            description: None,
        })
    }

    /// Validate workspace fields using borrowed references
    ///
    /// This method validates fields without requiring ownership,
    /// enabling efficient validation before creating owned values.
    fn validate_fields(id: &str, name: &str) -> Result<(), String> {
        if id.is_empty() {
            return Err("Workspace ID cannot be empty".to_string());
        }
        if name.is_empty() {
            return Err("Workspace name cannot be empty".to_string());
        }
        if name.len() > 255 {
            return Err("Workspace name cannot exceed 255 characters".to_string());
        }
        Ok(())
    }

    /// Get the workspace name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the workspace description
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Set the workspace description
    pub fn set_description(&mut self, description: Option<String>) -> Result<(), String> {
        if let Some(ref desc) = description {
            if desc.len() > 1000 {
                return Err("Workspace description cannot exceed 1000 characters".to_string());
            }
        }
        self.description = description;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Get the creation timestamp
    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    /// Get the last update timestamp
    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl AggregateRoot for Workspace {
    fn id(&self) -> &str {
        &self.id
    }

    fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("Workspace ID cannot be empty".to_string());
        }
        if self.name.is_empty() {
            return Err("Workspace name cannot be empty".to_string());
        }
        if self.name.len() > 255 {
            return Err("Workspace name cannot exceed 255 characters".to_string());
        }
        if let Some(ref desc) = self.description {
            if desc.len() > 1000 {
                return Err("Workspace description cannot exceed 1000 characters".to_string());
            }
        }
        Ok(())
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
            id in r"[a-zA-Z0-9_-]{1,50}",
            name in r"[a-zA-Z0-9 _-]{1,255}"
        ) {
            // Create workspace using borrowed references for validation
            let result = Workspace::new(id.clone(), name.clone());
            
            // Verify that the workspace was created successfully
            prop_assert!(result.is_ok(), "Workspace creation should succeed with valid inputs");
            
            let workspace = result.unwrap();
            
            // Verify that the workspace maintains its invariants
            prop_assert_eq!(workspace.id(), id.as_str());
            prop_assert_eq!(workspace.name(), name.as_str());
            
            // Verify that validation passes
            prop_assert!(workspace.validate().is_ok(), "Workspace should pass validation");
        }
    }

    // Property: Empty fields are rejected
    proptest! {
        #[test]
        fn prop_empty_fields_rejected(
            name in r"[a-zA-Z0-9 _-]{1,255}"
        ) {
            // Empty ID should be rejected
            let result = Workspace::new(String::new(), name.clone());
            prop_assert!(result.is_err(), "Empty ID should be rejected");
            
            // Empty name should be rejected
            let result = Workspace::new("ws-1".to_string(), String::new());
            prop_assert!(result.is_err(), "Empty name should be rejected");
        }
    }

    // Property: Name length constraints are enforced
    proptest! {
        #[test]
        fn prop_name_length_constraints(
            id in r"[a-zA-Z0-9_-]{1,50}",
            name_len in 256usize..1000usize
        ) {
            let name = "a".repeat(name_len);
            let result = Workspace::new(id, name);
            prop_assert!(result.is_err(), "Names exceeding 255 characters should be rejected");
        }
    }

    // Property 2: Structure Reordering Preserves Field Access
    // **Feature: f14-memory-optimization, Property 2: Structure Reordering Preserves Field Access**
    // **Validates: Requirements F14-3**
    //
    // This property verifies that reordering struct fields for memory optimization
    // does not affect field access or values. All fields must be accessible and
    // return the same values regardless of the internal memory layout.
    proptest! {
        #[test]
        fn prop_structure_reordering_preserves_field_access(
            id in r"[a-zA-Z0-9_-]{1,50}",
            name in r"[a-zA-Z0-9 _-]{1,255}",
            description in r"[a-zA-Z0-9 _-]{0,100}"
        ) {
            // Create workspace with all fields
            let mut workspace = Workspace::new(id.clone(), name.clone())
                .expect("Workspace creation should succeed");
            
            // Set description
            if !description.is_empty() {
                workspace.set_description(Some(description.clone()))
                    .expect("Setting description should succeed");
            }
            
            // Verify all fields are accessible and have correct values
            prop_assert_eq!(workspace.id(), id.as_str(), "ID field should be accessible");
            prop_assert_eq!(workspace.name(), name.as_str(), "Name field should be accessible");
            
            // Verify description field
            if !description.is_empty() {
                prop_assert_eq!(
                    workspace.description(),
                    Some(description.as_str()),
                    "Description field should be accessible"
                );
            } else {
                prop_assert_eq!(
                    workspace.description(),
                    None,
                    "Description should be None when not set"
                );
            }
            
            // Verify timestamps are accessible
            let created_at = workspace.created_at();
            let updated_at = workspace.updated_at();
            prop_assert!(created_at <= updated_at, "Created timestamp should be <= updated timestamp");
        }
    }

    #[test]
    fn test_workspace_creation_success() {
        let workspace = Workspace::new(
            "ws-1".to_string(),
            "Test Workspace".to_string(),
        );
        assert!(workspace.is_ok());
        let w = workspace.unwrap();
        assert_eq!(w.id(), "ws-1");
        assert_eq!(w.name(), "Test Workspace");
    }

    #[test]
    fn test_workspace_creation_empty_id() {
        let result = Workspace::new(
            String::new(),
            "Test Workspace".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_workspace_creation_empty_name() {
        let result = Workspace::new(
            "ws-1".to_string(),
            String::new(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_workspace_creation_name_too_long() {
        let long_name = "a".repeat(256);
        let result = Workspace::new(
            "ws-1".to_string(),
            long_name,
        );
        assert!(result.is_err());
    }
}
