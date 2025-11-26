//! Code generation query types.

use super::Query;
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
    fn query_type(&self) -> &'static str {
        "ValidateGenerationContext"
    }
}
