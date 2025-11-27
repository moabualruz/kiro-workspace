//! Query types for the application layer.
//!
//! Queries represent requests to retrieve data without modifying state.
//! Each query should be immutable and contain all information needed
//! to execute the retrieval operation.
//!
//! # Architecture
//!
//! Queries follow the CQRS (Command Query Responsibility Segregation) pattern:
//! - Queries retrieve data without modifying state
//! - Each query type has exactly one corresponding handler
//! - Handlers are registered with the query bus for dispatch
//! - Queries are immutable after creation
//! - Query handlers must not have side effects
//!
//! # Associated Types
//!
//! Each query defines two associated types:
//! - `Output`: The result type returned by the handler on success
//! - `Error`: The error type returned by the handler on failure
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::queries::{Query, GetProjectQuery};
//! use crate::application::errors::QueryError;
//!
//! // Define a query
//! let query = GetProjectQuery::new("project-123".to_string());
//!
//! // Queries implement the Query trait with associated types
//! // type Output = String (the project data)
//! // type Error = QueryError (error handling)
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
///
/// Queries represent requests to retrieve data without modifying state.
/// Each query must define its output type and error type for type-safe dispatch.
///
/// # Associated Types
///
/// - `Output`: The result type returned by the handler on success. Must be `Send + Sync`.
/// - `Error`: The error type returned by the handler on failure. Must implement `std::error::Error`.
///
/// # Invariants
///
/// - Queries are immutable after creation
/// - Queries contain only input data for filtering/searching
/// - Queries are thread-safe (Send + Sync)
/// - Query handlers must not modify application state
/// - Each query type has exactly one corresponding handler
///
/// # Examples
///
/// ```ignore
/// use crate::application::queries::Query;
/// use crate::application::errors::QueryError;
///
/// #[derive(Debug, Clone)]
/// pub struct GetUserQuery {
///     pub user_id: String,
/// }
///
/// impl Query for GetUserQuery {
///     type Output = String;  // Returns user data
///     type Error = QueryError;
///
///     fn query_type(&self) -> &'static str {
///         "GetUser"
///     }
/// }
/// ```
pub trait Query: Send + Sync {
    /// The output type returned by the query handler.
    ///
    /// This is the result type on successful query execution.
    /// Must be `Send + Sync` for thread-safe dispatch.
    type Output: Send + Sync;

    /// The error type returned if the query fails.
    ///
    /// Must implement `std::error::Error` for proper error handling.
    /// Must be `Send + Sync` for thread-safe error propagation.
    type Error: Send + Sync + std::error::Error;

    /// Returns the query type name for logging and debugging.
    ///
    /// This is used for error messages, logging, and query bus routing.
    /// Should return a descriptive name like "GetProject" or "ListUsers".
    fn query_type(&self) -> &'static str;
}
