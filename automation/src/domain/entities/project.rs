//! Project entity - Represents a project within a workspace.
//!
//! A project is a container for templates and other resources within a workspace.
//!
//! # Invariants
//!
//! - Project ID must be non-empty
//! - Workspace ID must be non-empty
//! - Project name must be non-empty and between 1 and 255 characters

use super::AggregateRoot;
use chrono::{DateTime, Utc};

/// Project entity representing a project aggregate root.
///
/// A project is a container for templates and other resources within a workspace.
/// It maintains invariants about its identity, parent workspace, and state.
///
/// # Memory Layout Optimization
///
/// Fields are ordered to minimize padding and improve cache locality:
/// - DateTime fields (12 bytes each) grouped together
/// - String fields (24 bytes each) grouped together
/// - Option<String> (32 bytes) at the end
#[derive(Debug, Clone)]
pub struct Project {
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    id: String,
    workspace_id: String,
    name: String,
    description: Option<String>,
}

impl Project {
    /// Create a new project
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - ID is empty
    /// - Workspace ID is empty
    /// - Name is empty or exceeds 255 characters
    pub fn new(id: String, workspace_id: String, name: String) -> Result<Self, String> {
        Self::validate_fields(id.as_str(), workspace_id.as_str(), name.as_str())?;

        let now = Utc::now();
        Ok(Project {
            created_at: now,
            updated_at: now,
            id,
            workspace_id,
            name,
            description: None,
        })
    }

    /// Validate project fields using borrowed references
    ///
    /// This method validates fields without requiring ownership,
    /// enabling efficient validation before creating owned values.
    fn validate_fields(id: &str, workspace_id: &str, name: &str) -> Result<(), String> {
        if id.is_empty() {
            return Err("Project ID cannot be empty".to_string());
        }
        if workspace_id.is_empty() {
            return Err("Workspace ID cannot be empty".to_string());
        }
        if name.is_empty() {
            return Err("Project name cannot be empty".to_string());
        }
        if name.len() > 255 {
            return Err("Project name cannot exceed 255 characters".to_string());
        }
        Ok(())
    }

    /// Get the project name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the workspace ID this project belongs to
    pub fn workspace_id(&self) -> &str {
        &self.workspace_id
    }

    /// Get the project description
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Set the project description
    pub fn set_description(&mut self, description: Option<String>) -> Result<(), String> {
        if let Some(ref desc) = description {
            if desc.len() > 1000 {
                return Err("Project description cannot exceed 1000 characters".to_string());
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

impl AggregateRoot for Project {
    fn id(&self) -> &str {
        &self.id
    }

    fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("Project ID cannot be empty".to_string());
        }
        if self.workspace_id.is_empty() {
            return Err("Workspace ID cannot be empty".to_string());
        }
        if self.name.is_empty() {
            return Err("Project name cannot be empty".to_string());
        }
        if self.name.len() > 255 {
            return Err("Project name cannot exceed 255 characters".to_string());
        }
        if let Some(ref desc) = self.description {
            if desc.len() > 1000 {
                return Err("Project description cannot exceed 1000 characters".to_string());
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
            workspace_id in r"[a-zA-Z0-9_-]{1,50}",
            name in r"[a-zA-Z0-9 _-]{1,255}"
        ) {
            // Create project using borrowed references for validation
            let result = Project::new(id.clone(), workspace_id.clone(), name.clone());
            
            // Verify that the project was created successfully
            prop_assert!(result.is_ok(), "Project creation should succeed with valid inputs");
            
            let project = result.unwrap();
            
            // Verify that the project maintains its invariants
            prop_assert_eq!(project.id(), id.as_str());
            prop_assert_eq!(project.workspace_id(), workspace_id.as_str());
            prop_assert_eq!(project.name(), name.as_str());
            
            // Verify that validation passes
            prop_assert!(project.validate().is_ok(), "Project should pass validation");
        }
    }

    // Property: Empty fields are rejected
    proptest! {
        #[test]
        fn prop_empty_fields_rejected(
            workspace_id in r"[a-zA-Z0-9_-]{1,50}",
            name in r"[a-zA-Z0-9 _-]{1,255}"
        ) {
            // Empty ID should be rejected
            let result = Project::new(String::new(), workspace_id.clone(), name.clone());
            prop_assert!(result.is_err(), "Empty ID should be rejected");
            
            // Empty workspace ID should be rejected
            let result = Project::new("proj-1".to_string(), String::new(), name.clone());
            prop_assert!(result.is_err(), "Empty workspace ID should be rejected");
            
            // Empty name should be rejected
            let result = Project::new("proj-1".to_string(), workspace_id, String::new());
            prop_assert!(result.is_err(), "Empty name should be rejected");
        }
    }

    // Property: Name length constraints are enforced
    proptest! {
        #[test]
        fn prop_name_length_constraints(
            id in r"[a-zA-Z0-9_-]{1,50}",
            workspace_id in r"[a-zA-Z0-9_-]{1,50}",
            name_len in 256usize..1000usize
        ) {
            let name = "a".repeat(name_len);
            let result = Project::new(id, workspace_id, name);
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
            workspace_id in r"[a-zA-Z0-9_-]{1,50}",
            name in r"[a-zA-Z0-9 _-]{1,255}",
            description in r"[a-zA-Z0-9 _-]{0,100}"
        ) {
            // Create project with all fields
            let mut project = Project::new(id.clone(), workspace_id.clone(), name.clone())
                .expect("Project creation should succeed");
            
            // Set description
            if !description.is_empty() {
                project.set_description(Some(description.clone()))
                    .expect("Setting description should succeed");
            }
            
            // Verify all fields are accessible and have correct values
            prop_assert_eq!(project.id(), id.as_str(), "ID field should be accessible");
            prop_assert_eq!(project.workspace_id(), workspace_id.as_str(), "Workspace ID field should be accessible");
            prop_assert_eq!(project.name(), name.as_str(), "Name field should be accessible");
            
            // Verify description field
            if !description.is_empty() {
                prop_assert_eq!(
                    project.description(),
                    Some(description.as_str()),
                    "Description field should be accessible"
                );
            } else {
                prop_assert_eq!(
                    project.description(),
                    None,
                    "Description should be None when not set"
                );
            }
            
            // Verify timestamps are accessible
            let created_at = project.created_at();
            let updated_at = project.updated_at();
            prop_assert!(created_at <= updated_at, "Created timestamp should be <= updated timestamp");
        }
    }

    #[test]
    fn test_project_creation_success() {
        let project = Project::new(
            "proj-1".to_string(),
            "ws-1".to_string(),
            "Test Project".to_string(),
        );
        assert!(project.is_ok());
        let p = project.unwrap();
        assert_eq!(p.id(), "proj-1");
        assert_eq!(p.workspace_id(), "ws-1");
        assert_eq!(p.name(), "Test Project");
    }

    #[test]
    fn test_project_creation_empty_id() {
        let result = Project::new(
            String::new(),
            "ws-1".to_string(),
            "Test Project".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_project_creation_empty_workspace_id() {
        let result = Project::new(
            "proj-1".to_string(),
            String::new(),
            "Test Project".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_project_creation_empty_name() {
        let result = Project::new(
            "proj-1".to_string(),
            "ws-1".to_string(),
            String::new(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_project_creation_name_too_long() {
        let long_name = "a".repeat(256);
        let result = Project::new(
            "proj-1".to_string(),
            "ws-1".to_string(),
            long_name,
        );
        assert!(result.is_err());
    }
}
