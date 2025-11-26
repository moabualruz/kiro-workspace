//! Code generation query handler implementations.

use crate::application::queries::{
    ListTemplatesQuery, GetTemplateQuery, ListBoilerplatesQuery, ValidateGenerationContextQuery,
};

/// Handler for ListTemplatesQuery.
pub struct ListTemplatesQueryHandler;

impl ListTemplatesQueryHandler {
    /// Creates a new ListTemplatesQueryHandler.
    pub fn new() -> Self {
        Self
    }

    /// Handles the ListTemplatesQuery.
    pub fn handle(&self, query: ListTemplatesQuery) -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
        // In real implementation, would query template registry with filter and language
        let _filter = query.filter;
        let _language = query.language;

        Ok(vec![])
    }
}

impl Default for ListTemplatesQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Handler for GetTemplateQuery.
pub struct GetTemplateQueryHandler;

impl GetTemplateQueryHandler {
    /// Creates a new GetTemplateQueryHandler.
    pub fn new() -> Self {
        Self
    }

    /// Handles the GetTemplateQuery.
    pub fn handle(&self, query: GetTemplateQuery) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Validate query
        if query.template_name.is_empty() {
            return Err("Template name cannot be empty".into());
        }

        // In real implementation, would query template registry by name
        Ok(query.template_name)
    }
}

impl Default for GetTemplateQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Handler for ListBoilerplatesQuery.
pub struct ListBoilerplatesQueryHandler;

impl ListBoilerplatesQueryHandler {
    /// Creates a new ListBoilerplatesQueryHandler.
    pub fn new() -> Self {
        Self
    }

    /// Handles the ListBoilerplatesQuery.
    pub fn handle(&self, query: ListBoilerplatesQuery) -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
        // In real implementation, would query boilerplate registry with filter and language
        let _filter = query.filter;
        let _language = query.language;

        Ok(vec![])
    }
}

impl Default for ListBoilerplatesQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Handler for ValidateGenerationContextQuery.
pub struct ValidateGenerationContextQueryHandler;

impl ValidateGenerationContextQueryHandler {
    /// Creates a new ValidateGenerationContextQueryHandler.
    pub fn new() -> Self {
        Self
    }

    /// Handles the ValidateGenerationContextQuery.
    pub fn handle(&self, query: ValidateGenerationContextQuery) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
        // Validate query
        if query.template_name.is_empty() {
            return Err("Template name cannot be empty".into());
        }

        // In real implementation, would validate context against template schema
        let _context_path = query.context_path;

        Ok(true)
    }
}

impl Default for ValidateGenerationContextQueryHandler {
    fn default() -> Self {
        Self::new()
    }
}
