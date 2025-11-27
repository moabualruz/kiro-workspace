//! Template entity - Represents a template within a project.
//!
//! A template is a reusable configuration or code template within a project.
//!
//! # Invariants
//!
//! - Template ID must be non-empty
//! - Project ID must be non-empty
//! - Template name must be non-empty and between 1 and 255 characters

use super::AggregateRoot;
use chrono::{DateTime, Utc};

/// Template entity representing a template aggregate root.
///
/// A template is a reusable configuration or code template within a project.
/// It maintains invariants about its identity, parent project, and state.
///
/// # Memory Layout Optimization
///
/// Fields are ordered to minimize padding and improve cache locality:
/// - DateTime fields (12 bytes each) grouped together at the beginning
/// - String fields (24 bytes each) grouped together in the middle
/// - Option<String> fields (32 bytes each) at the end
#[derive(Debug, Clone)]
pub struct Template {
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    id: String,
    project_id: String,
    name: String,
    description: Option<String>,
    content: Option<String>,
}

impl Template {
    /// Create a new template
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - ID is empty
    /// - Project ID is empty
    /// - Name is empty or exceeds 255 characters
    pub fn new(id: String, project_id: String, name: String) -> Result<Self, String> {
        Self::validate_fields(id.as_str(), project_id.as_str(), name.as_str())?;

        let now = Utc::now();
        Ok(Template {
            created_at: now,
            updated_at: now,
            id,
            project_id,
            name,
            description: None,
            content: None,
        })
    }

    /// Validate template fields using borrowed references
    ///
    /// This method validates fields without requiring ownership,
    /// enabling efficient validation before creating owned values.
    fn validate_fields(id: &str, project_id: &str, name: &str) -> Result<(), String> {
        if id.is_empty() {
            return Err("Template ID cannot be empty".to_string());
        }
        if project_id.is_empty() {
            return Err("Project ID cannot be empty".to_string());
        }
        if name.is_empty() {
            return Err("Template name cannot be empty".to_string());
        }
        if name.len() > 255 {
            return Err("Template name cannot exceed 255 characters".to_string());
        }
        Ok(())
    }

    /// Get the template name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the project ID this template belongs to
    pub fn project_id(&self) -> &str {
        &self.project_id
    }

    /// Get the template description
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Set the template description
    pub fn set_description(&mut self, description: Option<String>) -> Result<(), String> {
        if let Some(ref desc) = description {
            if desc.len() > 1000 {
                return Err("Template description cannot exceed 1000 characters".to_string());
            }
        }
        self.description = description;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Get the template content
    pub fn content(&self) -> Option<&str> {
        self.content.as_deref()
    }

    /// Set the template content
    pub fn set_content(&mut self, content: Option<String>) -> Result<(), String> {
        self.content = content;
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

impl AggregateRoot for Template {
    fn id(&self) -> &str {
        &self.id
    }

    fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("Template ID cannot be empty".to_string());
        }
        if self.project_id.is_empty() {
            return Err("Project ID cannot be empty".to_string());
        }
        if self.name.is_empty() {
            return Err("Template name cannot be empty".to_string());
        }
        if self.name.len() > 255 {
            return Err("Template name cannot exceed 255 characters".to_string());
        }
        if let Some(ref desc) = self.description {
            if desc.len() > 1000 {
                return Err("Template description cannot exceed 1000 characters".to_string());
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
            project_id in r"[a-zA-Z0-9_-]{1,50}",
            name in r"[a-zA-Z0-9 _-]{1,255}"
        ) {
            // Create template using borrowed references for validation
            let result = Template::new(id.clone(), project_id.clone(), name.clone());
            
            // Verify that the template was created successfully
            prop_assert!(result.is_ok(), "Template creation should succeed with valid inputs");
            
            let template = result.unwrap();
            
            // Verify that the template maintains its invariants
            prop_assert_eq!(template.id(), id.as_str());
            prop_assert_eq!(template.project_id(), project_id.as_str());
            prop_assert_eq!(template.name(), name.as_str());
            
            // Verify that validation passes
            prop_assert!(template.validate().is_ok(), "Template should pass validation");
        }
    }

    // Property: Empty fields are rejected
    proptest! {
        #[test]
        fn prop_empty_fields_rejected(
            project_id in r"[a-zA-Z0-9_-]{1,50}",
            name in r"[a-zA-Z0-9 _-]{1,255}"
        ) {
            // Empty ID should be rejected
            let result = Template::new(String::new(), project_id.clone(), name.clone());
            prop_assert!(result.is_err(), "Empty ID should be rejected");
            
            // Empty project ID should be rejected
            let result = Template::new("tmpl-1".to_string(), String::new(), name.clone());
            prop_assert!(result.is_err(), "Empty project ID should be rejected");
            
            // Empty name should be rejected
            let result = Template::new("tmpl-1".to_string(), project_id, String::new());
            prop_assert!(result.is_err(), "Empty name should be rejected");
        }
    }

    // Property: Name length constraints are enforced
    proptest! {
        #[test]
        fn prop_name_length_constraints(
            id in r"[a-zA-Z0-9_-]{1,50}",
            project_id in r"[a-zA-Z0-9_-]{1,50}",
            name_len in 256usize..1000usize
        ) {
            let name = "a".repeat(name_len);
            let result = Template::new(id, project_id, name);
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
            project_id in r"[a-zA-Z0-9_-]{1,50}",
            name in r"[a-zA-Z0-9 _-]{1,255}",
            description in r"[a-zA-Z0-9 _-]{0,100}",
            content in r"[a-zA-Z0-9 _-]{0,100}"
        ) {
            // Create template with all fields
            let mut template = Template::new(id.clone(), project_id.clone(), name.clone())
                .expect("Template creation should succeed");
            
            // Set description
            if !description.is_empty() {
                template.set_description(Some(description.clone()))
                    .expect("Setting description should succeed");
            }
            
            // Set content
            if !content.is_empty() {
                template.set_content(Some(content.clone()))
                    .expect("Setting content should succeed");
            }
            
            // Verify all fields are accessible and have correct values
            prop_assert_eq!(template.id(), id.as_str(), "ID field should be accessible");
            prop_assert_eq!(template.project_id(), project_id.as_str(), "Project ID field should be accessible");
            prop_assert_eq!(template.name(), name.as_str(), "Name field should be accessible");
            
            // Verify description field
            if !description.is_empty() {
                prop_assert_eq!(
                    template.description(),
                    Some(description.as_str()),
                    "Description field should be accessible"
                );
            } else {
                prop_assert_eq!(
                    template.description(),
                    None,
                    "Description should be None when not set"
                );
            }
            
            // Verify content field
            if !content.is_empty() {
                prop_assert_eq!(
                    template.content(),
                    Some(content.as_str()),
                    "Content field should be accessible"
                );
            } else {
                prop_assert_eq!(
                    template.content(),
                    None,
                    "Content should be None when not set"
                );
            }
            
            // Verify timestamps are accessible
            let created_at = template.created_at();
            let updated_at = template.updated_at();
            prop_assert!(created_at <= updated_at, "Created timestamp should be <= updated timestamp");
        }
    }

    #[test]
    fn test_template_creation_success() {
        let template = Template::new(
            "tmpl-1".to_string(),
            "proj-1".to_string(),
            "Test Template".to_string(),
        );
        assert!(template.is_ok());
        let t = template.unwrap();
        assert_eq!(t.id(), "tmpl-1");
        assert_eq!(t.project_id(), "proj-1");
        assert_eq!(t.name(), "Test Template");
    }

    #[test]
    fn test_template_creation_empty_id() {
        let result = Template::new(
            String::new(),
            "proj-1".to_string(),
            "Test Template".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_template_creation_empty_project_id() {
        let result = Template::new(
            "tmpl-1".to_string(),
            String::new(),
            "Test Template".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_template_creation_empty_name() {
        let result = Template::new(
            "tmpl-1".to_string(),
            "proj-1".to_string(),
            String::new(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_template_creation_name_too_long() {
        let long_name = "a".repeat(256);
        let result = Template::new(
            "tmpl-1".to_string(),
            "proj-1".to_string(),
            long_name,
        );
        assert!(result.is_err());
    }
}
