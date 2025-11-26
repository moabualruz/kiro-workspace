//! Query handler implementations.
//!
//! Query handlers process queries by retrieving data from repositories
//! and transforming it into DTOs for the presentation layer. Each handler
//! is responsible for a specific query type and uses dependency injection
//! for repository access.
//!
//! # Architecture
//!
//! Query handlers follow these patterns:
//! - **Single Responsibility**: Each handler processes one query type
//! - **Dependency Injection**: All external dependencies are injected
//! - **Data Transformation**: Results are transformed into DTOs
//! - **Error Handling**: Errors are propagated with context
//! - **Validation**: Queries are validated before processing

pub mod project_queries;
pub mod entity_queries;
pub mod generation_queries;

pub use project_queries::{
    GetProjectQueryHandler, ListProjectsQueryHandler, GetProjectStatsQueryHandler,
};
pub use entity_queries::{
    GetEntityQueryHandler, ListEntitiesQueryHandler, GetEntityRelationshipsQueryHandler,
};
pub use generation_queries::{
    ListTemplatesQueryHandler, GetTemplateQueryHandler, ListBoilerplatesQueryHandler,
    ValidateGenerationContextQueryHandler,
};

/// Base trait for query handlers.
pub trait QueryHandler<Q>: Send + Sync {
    /// The result type returned by the handler.
    type Result: Send + Sync;

    /// Handles the query and returns the result.
    fn handle(&self, query: Q) -> Result<Self::Result, Box<dyn std::error::Error + Send + Sync>>;
}
