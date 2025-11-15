use crate::domain::entities::{{entity_name}}::{{EntityName}};
use crate::domain::repositories::{{repository_name}}::{{RepositoryName}};
use chrono::{DateTime, Utc};
use std::sync::Arc;

/// {{QueryName}} query
/// 
/// Represents a request to {{query_name}}.
/// Queries are immutable and represent read operations.
#[derive(Debug, Clone)]
pub struct {{QueryName}}Query {
    pub {{parameter_1}}: String,
    // Add more query parameters as needed
}

/// Result DTO for {{QueryName}} query
#[derive(Debug, Clone)]
pub struct {{ResultType}} {
    pub {{field_1}}: String,
    pub {{field_2}}: String,
    pub created_at: DateTime<Utc>,
    // Add more result fields as needed
}

/// {{QueryName}} query handler
/// 
/// Executes the {{query_name}} query by retrieving data from repositories.
/// Queries are read-only and do not modify system state.
pub struct {{QueryName}}QueryHandler {
    {{repository_name}}: Arc<dyn {{RepositoryName}}>,
    // Inject additional repositories or read models here
}

impl {{QueryName}}QueryHandler {
    pub fn new({{repository_name}}: Arc<dyn {{RepositoryName}}>) -> Self {
        Self {
            {{repository_name}},
        }
    }

    /// Handles the {{query_name}} query
    pub async fn handle(&self, query: {{QueryName}}Query) -> Result<{{ResultType}}, QueryError> {
        // 1. Validate query parameters
        self.validate(&query)?;

        // 2. Fetch data from repository or read model
        let {{entity_name}} = self.fetch_{{entity_name}}(&query).await?;

        // 3. Map to DTO
        Ok(self.to_dto(&{{entity_name}}))
    }

    fn validate(&self, query: &{{QueryName}}Query) -> Result<(), QueryError> {
        if query.{{parameter_1}}.trim().is_empty() {
            return Err(QueryError::ValidationError("{{Parameter1}} is required".to_string()));
        }
        Ok(())
    }

    async fn fetch_{{entity_name}}(&self, query: &{{QueryName}}Query) -> Result<{{EntityName}}, QueryError> {
        // Example: Find by ID
        let {{entity_name}} = self.{{repository_name}}.find_by_id(&query.{{parameter_1}}).await
            .map_err(|e| QueryError::RepositoryError(e.to_string()))?
            .ok_or_else(|| QueryError::NotFoundError(format!("{{EntityName}} {} not found", query.{{parameter_1}})))?;

        Ok({{entity_name}})
    }

    fn to_dto(&self, {{entity_name}}: &{{EntityName}}) -> {{ResultType}} {
        {{ResultType}} {
            {{field_1}}: {{entity_name}}.id().value().to_string(),
            {{field_2}}: {{entity_name}}.{{field_2}}().clone(),
            created_at: {{entity_name}}.created_at(),
            // Map more fields as needed
        }
    }
}

/// Query error type
#[derive(Debug, thiserror::Error)]
pub enum QueryError {
    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Not found error: {0}")]
    NotFoundError(String),

    #[error("Repository error: {0}")]
    RepositoryError(String),
}
