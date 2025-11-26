//! Project-related query types.

use super::Query;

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
        Self { filter, limit, offset }
    }
}

impl Query for ListProjectsQuery {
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
    fn query_type(&self) -> &'static str {
        "GetProjectStats"
    }
}
