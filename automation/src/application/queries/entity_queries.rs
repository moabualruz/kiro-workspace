//! Entity-related query types.

use super::Query;

/// Query to retrieve an entity by ID.
#[derive(Debug, Clone)]
pub struct GetEntityQuery {
    pub project_id: String,
    pub entity_id: String,
}

impl GetEntityQuery {
    /// Creates a new GetEntityQuery.
    pub fn new(project_id: String, entity_id: String) -> Self {
        Self { project_id, entity_id }
    }
}

impl Query for GetEntityQuery {
    fn query_type(&self) -> &'static str {
        "GetEntity"
    }
}

/// Query to list entities in a project.
#[derive(Debug, Clone)]
pub struct ListEntitiesQuery {
    pub project_id: String,
    pub filter: Option<String>,
    pub limit: Option<usize>,
}

impl ListEntitiesQuery {
    /// Creates a new ListEntitiesQuery.
    pub fn new(project_id: String, filter: Option<String>, limit: Option<usize>) -> Self {
        Self {
            project_id,
            filter,
            limit,
        }
    }
}

impl Query for ListEntitiesQuery {
    fn query_type(&self) -> &'static str {
        "ListEntities"
    }
}

/// Query to get entity relationships.
#[derive(Debug, Clone)]
pub struct GetEntityRelationshipsQuery {
    pub project_id: String,
    pub entity_id: String,
}

impl GetEntityRelationshipsQuery {
    /// Creates a new GetEntityRelationshipsQuery.
    pub fn new(project_id: String, entity_id: String) -> Self {
        Self { project_id, entity_id }
    }
}

impl Query for GetEntityRelationshipsQuery {
    fn query_type(&self) -> &'static str {
        "GetEntityRelationships"
    }
}
