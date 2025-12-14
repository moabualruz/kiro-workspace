//! Project-related query types.

use super::Query;
use crate::application::errors::QueryError;
use crate::application::validation::QueryValidator;

/// Query to retrieve a project by ID.
#[derive(Debug, Clone)]
pub struct GetProjectQuery {
    pub project_id: String,
}

impl GetProjectQuery {
    /// Creates a new GetProjectQuery.
    pub fn new(project_id: String) -> Self {
        Self { project_id }
    }
}

impl Query for GetProjectQuery {
    type Output = String;
    type Error = QueryError;

    fn query_type(&self) -> &'static str {
        "GetProject"
    }
}

/// Query to list all projects.
#[derive(Debug, Clone)]
pub struct ListProjectsQuery {
    pub filter: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

impl ListProjectsQuery {
    /// Creates a new ListProjectsQuery.
    pub fn new(filter: Option<String>, limit: Option<usize>, offset: Option<usize>) -> Self {
        Self {
            filter,
            limit,
            offset,
        }
    }
}

impl Query for ListProjectsQuery {
    type Output = Vec<String>;
    type Error = QueryError;

    fn query_type(&self) -> &'static str {
        "ListProjects"
    }
}

/// Query to get project statistics.
#[derive(Debug, Clone)]
pub struct GetProjectStatsQuery {
    pub project_id: String,
}

impl GetProjectStatsQuery {
    /// Creates a new GetProjectStatsQuery.
    pub fn new(project_id: String) -> Self {
        Self { project_id }
    }
}

impl Query for GetProjectStatsQuery {
    type Output = String;
    type Error = QueryError;

    fn query_type(&self) -> &'static str {
        "GetProjectStats"
    }
}

// Validation implementations

impl QueryValidator for GetProjectQuery {
    fn validate(&self) -> Result<(), QueryError> {
        if self.project_id.is_empty() {
            return Err(QueryError::ValidationError {
                query_type: self.query_type().to_string(),
                reason: "Project ID cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}

impl QueryValidator for ListProjectsQuery {
    fn validate(&self) -> Result<(), QueryError> {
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

        if let Some(offset) = self.offset {
            if offset > 1000000 {
                return Err(QueryError::ValidationError {
                    query_type: self.query_type().to_string(),
                    reason: "Offset must be at most 1000000".to_string(),
                });
            }
        }

        Ok(())
    }
}

impl QueryValidator for GetProjectStatsQuery {
    fn validate(&self) -> Result<(), QueryError> {
        if self.project_id.is_empty() {
            return Err(QueryError::ValidationError {
                query_type: self.query_type().to_string(),
                reason: "Project ID cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}
