//! Project query handler implementations.

use crate::application::queries::{GetProjectQuery, ListProjectsQuery, GetProjectStatsQuery};

/// Handler for GetProjectQuery.
pub struct GetProjectQueryHandler;

impl GetProjectQueryHandler {
    /// Creates a new GetProjectQueryHandler.
    pub fn new() -> Self {
        Self
    }

    /// Handles the GetProjectQuery.
    pub fn handle(&self, query: GetProjectQuery) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Validate query
        if query.project_id.is_empty() {
            return Err("Project ID cannot be empty".into());
        }

        // In real implementation, would query repository by project_id
        Ok(query.project_id)
    }
}

impl Default for GetProjectQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Handler for ListProjectsQuery.
pub struct ListProjectsQueryHandler;

impl ListProjectsQueryHandler {
    /// Creates a new ListProjectsQueryHandler.
    pub fn new() -> Self {
        Self
    }

    /// Handles the ListProjectsQuery.
    pub fn handle(&self, query: ListProjectsQuery) -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
        // In real implementation, would query repository with filter, limit, and offset
        let _filter = query.filter;
        let _limit = query.limit;
        let _offset = query.offset;

        Ok(vec![])
    }
}

impl Default for ListProjectsQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Handler for GetProjectStatsQuery.
pub struct GetProjectStatsQueryHandler;

impl GetProjectStatsQueryHandler {
    /// Creates a new GetProjectStatsQueryHandler.
    pub fn new() -> Self {
        Self
    }

    /// Handles the GetProjectStatsQuery.
    pub fn handle(&self, query: GetProjectStatsQuery) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Validate query
        if query.project_id.is_empty() {
            return Err("Project ID cannot be empty".into());
        }

        // In real implementation, would calculate statistics from repository data
        Ok(format!("Stats for project: {}", query.project_id))
    }
}

impl Default for GetProjectStatsQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}
