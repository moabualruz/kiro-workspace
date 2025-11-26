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
#[derive(Debug, Clone)]
pub struct Template {
    id: String,
    project_id: String,
    name: String,
    description: Option<String>,
    content: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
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

        let now = Utc::now();
        Ok(Template {
            id,
            project_id,
            name,
            description: None,
            content: None,
            created_at: now,
            updated_at: now,
        })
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
