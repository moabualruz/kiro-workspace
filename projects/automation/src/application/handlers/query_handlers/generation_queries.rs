//! Code generation query handler implementations.

use crate::application::errors::QueryError;
use crate::application::handlers::QueryHandler;
use crate::application::queries::{
    GetTemplateQuery, ListBoilerplatesQuery, ListTemplatesQuery, ValidateGenerationContextQuery,
};
use crate::application::validation::QueryValidator;
use async_trait::async_trait;

/// Handler for ListTemplatesQuery.
pub struct ListTemplatesQueryHandler;

impl ListTemplatesQueryHandler {
    /// Creates a new ListTemplatesQueryHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for ListTemplatesQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QueryHandler<ListTemplatesQuery> for ListTemplatesQueryHandler {
    async fn handle(&self, query: ListTemplatesQuery) -> Result<Vec<String>, QueryError> {
        // Validate query
        query.validate()?;

        // In real implementation, would query template registry with filter and language
        let _filter = query.filter;
        let _language = query.language;

        Ok(vec![])
    }
}

/// Handler for GetTemplateQuery.
pub struct GetTemplateQueryHandler;

impl GetTemplateQueryHandler {
    /// Creates a new GetTemplateQueryHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for GetTemplateQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QueryHandler<GetTemplateQuery> for GetTemplateQueryHandler {
    async fn handle(&self, query: GetTemplateQuery) -> Result<String, QueryError> {
        // Validate query
        query.validate()?;

        // In real implementation, would query template registry by name
        Ok(query.template_name)
    }
}

/// Handler for ListBoilerplatesQuery.
pub struct ListBoilerplatesQueryHandler;

impl ListBoilerplatesQueryHandler {
    /// Creates a new ListBoilerplatesQueryHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for ListBoilerplatesQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QueryHandler<ListBoilerplatesQuery> for ListBoilerplatesQueryHandler {
    async fn handle(&self, query: ListBoilerplatesQuery) -> Result<Vec<String>, QueryError> {
        // Validate query
        query.validate()?;

        // In real implementation, would query boilerplate registry with filter and language
        let _filter = query.filter;
        let _language = query.language;

        Ok(vec![])
    }
}

/// Handler for ValidateGenerationContextQuery.
pub struct ValidateGenerationContextQueryHandler;

impl ValidateGenerationContextQueryHandler {
    /// Creates a new ValidateGenerationContextQueryHandler.
    pub fn new() -> Self {
        Self
    }
}

impl Default for ValidateGenerationContextQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QueryHandler<ValidateGenerationContextQuery> for ValidateGenerationContextQueryHandler {
    async fn handle(&self, query: ValidateGenerationContextQuery) -> Result<(), QueryError> {
        // Validate query
        query.validate()?;

        // In real implementation, would validate context against template schema
        let _context_path = query.context_path;

        Ok(())
    }
}
