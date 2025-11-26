//! Query types for the application layer.
//!
//! Queries represent requests to retrieve data without modifying state.
//! Each query should be immutable and contain all information needed
//! to execute the retrieval operation.
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::queries::GetProjectQuery;
//!
//! let query = GetProjectQuery::new("project-123".to_string());
//! ```

pub mod project_queries;
pub mod entity_queries;
pub mod generation_queries;

pub use project_queries::{GetProjectQuery, ListProjectsQuery, GetProjectStatsQuery};
pub use entity_queries::{GetEntityQuery, ListEntitiesQuery, GetEntityRelationshipsQuery};
pub use generation_queries::{
    ListTemplatesQuery, GetTemplateQuery, ListBoilerplatesQuery, ValidateGenerationContextQuery,
};

/// Base trait for all queries.
pub trait Query: Send + Sync {
    /// Returns the query type name for logging and debugging.
    fn query_type(&self) -> &'static str;
}
