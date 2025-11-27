//! Project query handler implementations.

use async_trait::async_trait;
use crate::application::queries::{GetProjectQuery, ListProjectsQuery, GetProjectStatsQuery};
use crate::application::handlers::QueryHandler;
use crate::application::errors::QueryError;
use crate::application::validation::QueryValidator;

/// Handler for GetProjectQuery.
pub struct GetProjectQueryHandler;

impl GetProjectQueryHandler {
    /// Creates a new GetProjectQueryHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for GetProjectQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QueryHandler<GetProjectQuery> for GetProjectQueryHandler {
    async fn handle(&self, query: GetProjectQuery) -> Result<String, QueryError> {
        // Validate query
        query.validate()?;

        // In real implementation, would query repository by project_id
        Ok(query.project_id)
    }
}

/// Handler for ListProjectsQuery.
pub struct ListProjectsQueryHandler;

impl ListProjectsQueryHandler {
    /// Creates a new ListProjectsQueryHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for ListProjectsQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QueryHandler<ListProjectsQuery> for ListProjectsQueryHandler {
    async fn handle(&self, query: ListProjectsQuery) -> Result<Vec<String>, QueryError> {
        // Validate query
        query.validate()?;

        // In real implementation, would query repository with filter, limit, and offset
        let _filter = query.filter;
        let _limit = query.limit;
        let _offset = query.offset;

        Ok(vec![])
    }
}

/// Handler for GetProjectStatsQuery.
pub struct GetProjectStatsQueryHandler;

impl GetProjectStatsQueryHandler {
    /// Creates a new GetProjectStatsQueryHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for GetProjectStatsQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QueryHandler<GetProjectStatsQuery> for GetProjectStatsQueryHandler {
    async fn handle(&self, query: GetProjectStatsQuery) -> Result<String, QueryError> {
        // Validate query
        query.validate()?;

        // In real implementation, would calculate statistics from repository data
        Ok(format!("Stats for project: {}", query.project_id))
    }
}
