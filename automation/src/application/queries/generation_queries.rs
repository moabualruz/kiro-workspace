//! Code generation query types.

use super::Query;
use crate::application::errors::QueryError;
use crate::application::validation::QueryValidator;
use std::path::PathBuf;

/// Query to list available templates.
#[derive(Debug, Clone)]
pub struct ListTemplatesQuery {
    pub filter: Option<String>,
    pub language: Option<String>,
}

impl ListTemplatesQuery {
    /// Creates a new ListTemplatesQuery.
    pub fn new(filter: Option<String>, language: Option<String>) -> Self {
        Self { filter, language }
    }
}

impl Query for ListTemplatesQuery {
    type Output = Vec<String>;
    type Error = QueryError;

    fn query_type(&self) -> &'static str {
        "ListTemplates"
    }
}

/// Query to get template details.
#[derive(Debug, Clone)]
pub struct GetTemplateQuery {
    pub template_name: String,
}

impl GetTemplateQuery {
    /// Creates a new GetTemplateQuery.
    pub fn new(template_name: String) -> Self {
        Self { template_name }
    }
}

impl Query for GetTemplateQuery {
    type Output = String;
    type Error = QueryError;

    fn query_type(&self) -> &'static str {
        "GetTemplate"
    }
}

/// Query to list available boilerplates.
#[derive(Debug, Clone)]
pub struct ListBoilerplatesQuery {
    pub filter: Option<String>,
    pub language: Option<String>,
}

impl ListBoilerplatesQuery {
    /// Creates a new ListBoilerplatesQuery.
    pub fn new(filter: Option<String>, language: Option<String>) -> Self {
        Self { filter, language }
    }
}

impl Query for ListBoilerplatesQuery {
    type Output = Vec<String>;
    type Error = QueryError;

    fn query_type(&self) -> &'static str {
        "ListBoilerplates"
    }
}

/// Query to validate code generation context.
#[derive(Debug, Clone)]
pub struct ValidateGenerationContextQuery {
    pub template_name: String,
    pub context_path: PathBuf,
}

impl ValidateGenerationContextQuery {
    /// Creates a new ValidateGenerationContextQuery.
    pub fn new(template_name: String, context_path: PathBuf) -> Self {
        Self {
            template_name,
            context_path,
        }
    }
}

impl Query for ValidateGenerationContextQuery {
    type Output = ();
    type Error = QueryError;

    fn query_type(&self) -> &'static str {
        "ValidateGenerationContext"
    }
}

// Validation implementations

impl QueryValidator for ListTemplatesQuery {
    fn validate(&self) -> Result<(), QueryError> {
        // Both filter and language are optional, so no validation needed
        Ok(())
    }
}

impl QueryValidator for GetTemplateQuery {
    fn validate(&self) -> Result<(), QueryError> {
        if self.template_name.is_empty() {
            return Err(QueryError::ValidationError {
                query_type: self.query_type().to_string(),
                reason: "Template name cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}

impl QueryValidator for ListBoilerplatesQuery {
    fn validate(&self) -> Result<(), QueryError> {
        // Both filter and language are optional, so no validation needed
        Ok(())
    }
}

impl QueryValidator for ValidateGenerationContextQuery {
    fn validate(&self) -> Result<(), QueryError> {
        if self.template_name.is_empty() {
            return Err(QueryError::ValidationError {
                query_type: self.query_type().to_string(),
                reason: "Template name cannot be empty".to_string(),
            });
        }

        if self.context_path.as_os_str().is_empty() {
            return Err(QueryError::ValidationError {
                query_type: self.query_type().to_string(),
                reason: "Context path cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}
