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
//! - **Async Operations**: All handlers support async/await for concurrent processing
//! - **Read-Only**: Query handlers must not modify application state
//!
//! # Associated Types
//!
//! QueryHandler is generic over query type `Q` which must implement the `Query` trait.
//! The handler uses the query's associated types:
//! - `Q::Output`: The result type returned on success
//! - `Q::Error`: The error type returned on failure
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::handlers::query_handlers::QueryHandler;
//! use crate::application::queries::GetProjectQuery;
//! use crate::application::errors::QueryError;
//!
//! pub struct GetProjectQueryHandler {
//!     repository: Arc<ProjectRepository>,
//! }
//!
//! #[async_trait::async_trait]
//! impl QueryHandler<GetProjectQuery> for GetProjectQueryHandler {
//!     async fn handle(&self, query: GetProjectQuery) -> Result<String, QueryError> {
//!         // Validate query
//!         if query.project_id.is_empty() {
//!             return Err(QueryError::ValidationError {
//!                 query_type: "GetProject".to_string(),
//!                 reason: "Project ID cannot be empty".to_string(),
//!             });
//!         }
//!
//!         // Retrieve data (read-only)
//!         let project = self.repository.get(&query.project_id)
//!             .await
//!             .map_err(|e| QueryError::ExecutionError {
//!                 query_type: "GetProject".to_string(),
//!                 reason: e.to_string(),
//!             })?;
//!
//!         Ok(project)
//!     }
//! }
//! ```

pub mod entity_queries;
pub mod generation_queries;
pub mod project_queries;

pub use entity_queries::{
    GetEntityQueryHandler, GetEntityRelationshipsQueryHandler, ListEntitiesQueryHandler,
};
pub use generation_queries::{
    GetTemplateQueryHandler, ListBoilerplatesQueryHandler, ListTemplatesQueryHandler,
    ValidateGenerationContextQueryHandler,
};
pub use project_queries::{
    GetProjectQueryHandler, GetProjectStatsQueryHandler, ListProjectsQueryHandler,
};

use async_trait::async_trait;

/// Base trait for query handlers.
///
/// Query handlers process queries by retrieving data without modifying state.
/// Handlers must be async to support concurrent query processing.
///
/// # Type Parameters
///
/// - `Q`: The query type being handled. Must implement the `Query` trait.
///
/// # Associated Methods
///
/// - `handle`: Async method that processes the query and returns the result.
///
/// # Invariants
///
/// - Each query type has exactly one handler implementation
/// - Handlers must validate queries before processing
/// - Handlers must NOT modify application state
/// - Handlers must propagate errors with context information
/// - Handlers must be thread-safe (Send + Sync)
/// - Handlers must support concurrent execution (async)
/// - Multiple handlers can execute concurrently (read-only operations)
///
/// # Error Handling
///
/// Handlers should return appropriate error types:
/// - `ValidationError`: Query fields failed validation
/// - `ExecutionError`: Query execution failed
/// - `NotFound`: Requested data doesn't exist
///
/// # Examples
///
/// ```ignore
/// use crate::application::handlers::query_handlers::QueryHandler;
/// use crate::application::queries::GetProjectQuery;
/// use crate::application::errors::QueryError;
///
/// pub struct GetProjectQueryHandler {
///     repository: Arc<ProjectRepository>,
/// }
///
/// #[async_trait::async_trait]
/// impl QueryHandler<GetProjectQuery> for GetProjectQueryHandler {
///     async fn handle(&self, query: GetProjectQuery) -> Result<String, QueryError> {
///         // Validate
///         if query.project_id.is_empty() {
///             return Err(QueryError::ValidationError {
///                 query_type: "GetProject".to_string(),
///                 reason: "Project ID cannot be empty".to_string(),
///             });
///         }
///
///         // Retrieve data (read-only, no state modification)
///         let project = self.repository.get(&query.project_id)
///             .await
///             .map_err(|e| QueryError::ExecutionError {
///                 query_type: "GetProject".to_string(),
///                 reason: e.to_string(),
///             })?;
///
///         Ok(project)
///     }
/// }
/// ```
#[async_trait]
pub trait QueryHandler<Q>: Send + Sync
where
    Q: crate::application::queries::Query,
{
    /// Handles the query and returns the result.
    ///
    /// This method is async to support concurrent query processing.
    /// Implementations should:
    /// 1. Validate the query fields
    /// 2. Retrieve data from repositories
    /// 3. Transform data into DTOs
    /// 4. Return the result or error
    ///
    /// IMPORTANT: Query handlers must NOT modify application state.
    /// This is a read-only operation.
    ///
    /// # Arguments
    ///
    /// * `query` - The query to handle
    ///
    /// # Returns
    ///
    /// * `Ok(Q::Output)` if the query was handled successfully
    /// * `Err(Q::Error)` if the query failed
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Query validation fails
    /// - Query execution fails
    /// - Requested data doesn't exist
    async fn handle(&self, query: Q) -> Result<Q::Output, Q::Error>;
}
