//! Entity-related command types.

use super::Command;
use crate::application::errors::CommandError;
use crate::application::validation::CommandValidator;
use std::collections::HashMap;

/// Command to create a new entity.
#[derive(Debug, Clone)]
pub struct CreateEntityCommand {
    pub project_id: String,
    pub entity_name: String,
    pub properties: HashMap<String, String>,
    pub relationships: Vec<EntityRelationship>,
}

impl CreateEntityCommand {
    /// Creates a new CreateEntityCommand.
    pub fn new(
        project_id: String,
        entity_name: String,
        properties: HashMap<String, String>,
        relationships: Vec<EntityRelationship>,
    ) -> Self {
        Self {
            project_id,
            entity_name,
            properties,
            relationships,
        }
    }

    /// Creates a new CreateEntityCommand from borrowed data.
    pub fn from_borrowed(
        project_id: &str,
        entity_name: &str,
        properties: HashMap<String, String>,
        relationships: Vec<EntityRelationship>,
    ) -> Self {
        Self {
            project_id: project_id.to_string(),
            entity_name: entity_name.to_string(),
            properties,
            relationships,
        }
    }
}

impl Command for CreateEntityCommand {
    type Output = String;
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "CreateEntity"
    }
}

/// Represents a relationship between entities.
#[derive(Debug, Clone)]
pub struct EntityRelationship {
    pub target_entity: String,
    pub relationship_type: String,
    pub cardinality: String,
}

/// Command to list entities in a project.
#[derive(Debug, Clone)]
pub struct ListEntitiesCommand {
    pub project_id: String,
    pub filter: Option<String>,
}

impl ListEntitiesCommand {
    /// Creates a new ListEntitiesCommand.
    pub fn new(project_id: String, filter: Option<String>) -> Self {
        Self { project_id, filter }
    }

    /// Creates a new ListEntitiesCommand from borrowed data.
    pub fn from_borrowed(project_id: &str, filter: Option<&str>) -> Self {
        Self {
            project_id: project_id.to_string(),
            filter: filter.map(|s| s.to_string()),
        }
    }
}

impl Command for ListEntitiesCommand {
    type Output = Vec<String>;
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "ListEntities"
    }
}

/// Command to get entity information.
#[derive(Debug, Clone)]
pub struct GetEntityCommand {
    pub project_id: String,
    pub entity_id: String,
}

impl GetEntityCommand {
    /// Creates a new GetEntityCommand.
    pub fn new(project_id: String, entity_id: String) -> Self {
        Self {
            project_id,
            entity_id,
        }
    }

    /// Creates a new GetEntityCommand from borrowed data.
    pub fn from_borrowed(project_id: &str, entity_id: &str) -> Self {
        Self {
            project_id: project_id.to_string(),
            entity_id: entity_id.to_string(),
        }
    }
}

impl Command for GetEntityCommand {
    type Output = String;
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "GetEntity"
    }
}

/// Command to delete an entity.
#[derive(Debug, Clone)]
pub struct DeleteEntityCommand {
    pub project_id: String,
    pub entity_id: String,
}

impl DeleteEntityCommand {
    /// Creates a new DeleteEntityCommand.
    pub fn new(project_id: String, entity_id: String) -> Self {
        Self {
            project_id,
            entity_id,
        }
    }

    /// Creates a new DeleteEntityCommand from borrowed data.
    pub fn from_borrowed(project_id: &str, entity_id: &str) -> Self {
        Self {
            project_id: project_id.to_string(),
            entity_id: entity_id.to_string(),
        }
    }
}

impl Command for DeleteEntityCommand {
    type Output = ();
    type Error = CommandError;

    fn command_type(&self) -> &'static str {
        "DeleteEntity"
    }
}

// Validation implementations

impl CommandValidator for CreateEntityCommand {
    fn validate(&self) -> Result<(), CommandError> {
        if self.project_id.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Project ID cannot be empty".to_string(),
            });
        }

        if self.entity_name.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Entity name cannot be empty".to_string(),
            });
        }

        if self.entity_name.len() > 255 {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Entity name must be at most 255 characters".to_string(),
            });
        }

        // Validate properties
        for (key, value) in &self.properties {
            if key.is_empty() {
                return Err(CommandError::ValidationError {
                    command_type: self.command_type().to_string(),
                    reason: "Property names cannot be empty".to_string(),
                });
            }
            if value.is_empty() {
                return Err(CommandError::ValidationError {
                    command_type: self.command_type().to_string(),
                    reason: format!("Property '{}' cannot have empty value", key),
                });
            }
        }

        // Validate relationships
        for rel in &self.relationships {
            if rel.target_entity.is_empty() {
                return Err(CommandError::ValidationError {
                    command_type: self.command_type().to_string(),
                    reason: "Relationship target entity cannot be empty".to_string(),
                });
            }
            if rel.relationship_type.is_empty() {
                return Err(CommandError::ValidationError {
                    command_type: self.command_type().to_string(),
                    reason: "Relationship type cannot be empty".to_string(),
                });
            }
            if rel.cardinality.is_empty() {
                return Err(CommandError::ValidationError {
                    command_type: self.command_type().to_string(),
                    reason: "Relationship cardinality cannot be empty".to_string(),
                });
            }
        }

        Ok(())
    }
}

impl CommandValidator for ListEntitiesCommand {
    fn validate(&self) -> Result<(), CommandError> {
        if self.project_id.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Project ID cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}

impl CommandValidator for GetEntityCommand {
    fn validate(&self) -> Result<(), CommandError> {
        if self.project_id.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Project ID cannot be empty".to_string(),
            });
        }

        if self.entity_id.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Entity ID cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}

impl CommandValidator for DeleteEntityCommand {
    fn validate(&self) -> Result<(), CommandError> {
        if self.project_id.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Project ID cannot be empty".to_string(),
            });
        }

        if self.entity_id.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: self.command_type().to_string(),
                reason: "Entity ID cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}
