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
#[derive(Debug, Clone)]
pub struct Project {
    id: String,
    workspace_id: String,
    name: String,
    description: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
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

        let now = Utc::now();
        Ok(Project {
            id,
            workspace_id,
            name,
            description: None,
            created_at: now,
            updated_at: now,
        })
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
