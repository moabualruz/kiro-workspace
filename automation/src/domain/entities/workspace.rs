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
#[derive(Debug, Clone)]
pub struct Workspace {
    id: String,
    name: String,
    description: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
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
        if id.is_empty() {
            return Err("Workspace ID cannot be empty".to_string());
        }
        if name.is_empty() {
            return Err("Workspace name cannot be empty".to_string());
        }
        if name.len() > 255 {
            return Err("Workspace name cannot exceed 255 characters".to_string());
        }

        let now = Utc::now();
        Ok(Workspace {
            id,
            name,
            description: None,
            created_at: now,
            updated_at: now,
        })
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
