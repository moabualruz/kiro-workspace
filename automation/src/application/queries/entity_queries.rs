//! Entity-related query types.

use super::Query;
use crate::application::errors::QueryError;
use crate::application::validation::QueryValidator;

/// Query to retrieve an entity by ID.
#[derive(Debug, Clone)]
pub struct GetEntityQuery {
    pub project_id: String,
    pub entity_id: String,
}

impl GetEntityQuery {
    /// Creates a new GetEntityQuery.
    pub fn new(project_id: String, entity_id: String) -> Self {
        Self {
            project_id,
            entity_id,
        }
    }
}

impl Query for GetEntityQuery {
    type Output = String;
    type Error = QueryError;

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
    type Output = Vec<String>;
    type Error = QueryError;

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
        Self {
            project_id,
            entity_id,
        }
    }
}

impl Query for GetEntityRelationshipsQuery {
    type Output = String;
    type Error = QueryError;

    fn query_type(&self) -> &'static str {
        "GetEntityRelationships"
    }
}

// Validation implementations

impl QueryValidator for GetEntityQuery {
    fn validate(&self) -> Result<(), QueryError> {
        if self.project_id.is_empty() {
            return Err(QueryError::ValidationError {
                query_type: self.query_type().to_string(),
                reason: "Project ID cannot be empty".to_string(),
            });
        }

        if self.entity_id.is_empty() {
            return Err(QueryError::ValidationError {
                query_type: self.query_type().to_string(),
                reason: "Entity ID cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}

impl QueryValidator for ListEntitiesQuery {
    fn validate(&self) -> Result<(), QueryError> {
        if self.project_id.is_empty() {
            return Err(QueryError::ValidationError {
                query_type: self.query_type().to_string(),
                reason: "Project ID cannot be empty".to_string(),
            });
        }

        if let Some(limit) = self.limit {
            if limit == 0 {
                return Err(QueryError::ValidationError {
                    query_type: self.query_type().to_string(),
                    reason: "Limit must be greater than 0".to_string(),
                });
            }
            if limit > 10000 {
                return Err(QueryError::ValidationError {
                    query_type: self.query_type().to_string(),
                    reason: "Limit must be at most 10000".to_string(),
                });
            }
        }

        Ok(())
    }
}

impl QueryValidator for GetEntityRelationshipsQuery {
    fn validate(&self) -> Result<(), QueryError> {
        if self.project_id.is_empty() {
            return Err(QueryError::ValidationError {
                query_type: self.query_type().to_string(),
                reason: "Project ID cannot be empty".to_string(),
            });
        }

        if self.entity_id.is_empty() {
            return Err(QueryError::ValidationError {
                query_type: self.query_type().to_string(),
                reason: "Entity ID cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}
