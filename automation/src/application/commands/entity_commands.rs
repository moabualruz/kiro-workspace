//! Entity-related command types.

use super::Command;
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
}

impl Command for CreateEntityCommand {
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
}

impl Command for ListEntitiesCommand {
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
        Self { project_id, entity_id }
    }
}

impl Command for GetEntityCommand {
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
        Self { project_id, entity_id }
    }
}

impl Command for DeleteEntityCommand {
    fn command_type(&self) -> &'static str {
        "DeleteEntity"
    }
}
