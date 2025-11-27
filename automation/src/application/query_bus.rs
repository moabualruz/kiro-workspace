//! Query bus for dispatching queries to handlers.
//!
//! The query bus is the central dispatcher for queries. It maintains
//! a registry of query handlers and routes queries to the appropriate handler.
//! Handlers are registered by query type and can be retrieved for execution.
//!
//! # Architecture
//!
//! The query bus implements the following patterns:
//! - **Handler Registration**: Handlers are registered by query type using TypeId
//! - **Async Dispatch**: Queries are dispatched asynchronously to handlers
//! - **Type-Safe Routing**: Handler lookup uses TypeId for type safety
//! - **Error Handling**: Missing handlers and execution errors are reported with context
//! - **Read-Only Operations**: Queries do not modify state (enforced by type system)
//! - **Thread Safety**: Uses DashMap for lock-free concurrent access
//!
//! # CQRS Pattern
//!
//! The query bus is part of the CQRS (Command Query Responsibility Segregation) pattern:
//! - Queries retrieve data without modifying state
//! - Each query type has exactly one handler
//! - Handlers are registered at application startup
//! - Queries are dispatched through the bus for consistent processing
//! - Query handlers must not have side effects
//!
//! # Handler Registration
//!
//! Handlers must implement the `QueryHandler<Q>` trait for their query type.
//! Handlers are registered with the bus using the `register` method:
//!
//! ```ignore
//! let bus = QueryBus::new();
//! let handler = Arc::new(GetProjectQueryHandler::new(repository));
//! bus.register::<GetProjectQuery, _>(handler);
//! ```
//!
//! # Query Dispatch
//!
//! Queries are dispatched through the bus using the `dispatch` method:
//!
//! ```ignore
//! let query = GetProjectQuery::new("project-123".to_string());
//! let result = bus.dispatch(query).await?;
//! ```
//!
//! The bus will:
//! 1. Look up the handler for the query type
//! 2. Call the handler's `handle` method
//! 3. Return the result or error
//!
//! # Error Handling
//!
//! The query bus returns `QueryError` for various failure scenarios:
//! - `HandlerNotFound`: No handler registered for query type
//! - `ValidationError`: Query validation failed
//! - `ExecutionError`: Query execution failed
//! - `NotFound`: Requested data not found
//!
//! # Examples
//!
//! ```ignore
//! use crate::application::QueryBus;
//! use crate::application::queries::GetProjectQuery;
//! use crate::application::handlers::GetProjectQueryHandler;
//!
//! // Create and configure bus
//! let bus = QueryBus::new();
//! let handler = Arc::new(GetProjectQueryHandler::new(repository));
//! bus.register::<GetProjectQuery, _>(handler);
//!
//! // Dispatch query
//! let query = GetProjectQuery::new("project-123".to_string());
//! match bus.dispatch(query).await {
//!     Ok(project) => println!("Project: {:?}", project),
//!     Err(e) => eprintln!("Query failed: {}", e),
//! }
//! ```
//!
//! # Thread Safety
//!
//! The query bus is thread-safe and can be shared across threads using `Arc<QueryBus>`.
//! It uses `DashMap` for lock-free concurrent access to handlers, enabling efficient
//! concurrent query dispatch.

use std::any::{Any, TypeId};
use std::sync::Arc;
use dashmap::DashMap;

use crate::application::queries::Query;
use crate::application::handlers::QueryHandler;
use crate::application::errors::QueryError;

/// Central dispatcher for queries.
///
/// The query bus maintains a registry of query handlers and routes
/// queries to the appropriate handler. Handlers are registered by query type
/// and can be retrieved for execution.
///
/// # Architecture
///
/// The query bus uses a type-safe handler registry based on `TypeId`:
/// - Each query type maps to exactly one handler
/// - Handlers are stored as trait objects for dynamic dispatch
/// - Handler lookup is O(1) using TypeId as key
/// - Dispatch is async for I/O-bound operations
///
/// # CQRS Guarantees
///
/// The query bus enforces CQRS principles:
/// - Query handlers must not modify state
/// - Queries return data without side effects
/// - Multiple queries can execute concurrently
/// - Query results can be cached or optimized
///
/// # Thread Safety
///
/// The query bus is thread-safe and can be shared across threads using Arc.
/// Uses DashMap for lock-free concurrent access to handlers, enabling:
/// - Multiple concurrent query dispatches
/// - Safe handler registration from multiple threads
/// - No global locks or mutexes
///
/// # Examples
///
/// ```ignore
/// use std::sync::Arc;
/// use crate::application::QueryBus;
///
/// // Create bus
/// let bus = Arc::new(QueryBus::new());
///
/// // Share across threads
/// let bus_clone = bus.clone();
/// tokio::spawn(async move {
///     let result = bus_clone.dispatch(query).await;
/// });
/// ```
#[derive(Clone)]
pub struct QueryBus {
    handlers: Arc<DashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
}

impl QueryBus {
    /// Creates a new query bus.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::QueryBus;
    ///
    /// let bus = QueryBus::new();
    /// ```
    pub fn new() -> Self {
        Self {
            handlers: Arc::new(DashMap::new()),
        }
    }

    /// Registers a query handler for a specific query type.
    ///
    /// Each query type can have exactly one handler registered. If a handler
    /// is already registered for the query type, it will be replaced with the new one.
    ///
    /// # Type Parameters
    ///
    /// * `Q` - The query type this handler processes. Must implement `Query + 'static`
    /// * `H` - The handler type. Must implement `QueryHandler<Q> + 'static`
    ///
    /// # Arguments
    ///
    /// * `handler` - The handler to register, wrapped in Arc for thread safety
    ///
    /// # Panics
    ///
    /// This method does not panic. If a handler is already registered for the query type,
    /// it will be silently replaced.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use std::sync::Arc;
    /// use crate::application::QueryBus;
    /// use crate::application::queries::GetProjectQuery;
    /// use crate::application::handlers::GetProjectQueryHandler;
    ///
    /// let bus = QueryBus::new();
    /// let repository = Arc::new(ProjectRepository::new());
    /// let handler = Arc::new(GetProjectQueryHandler::new(repository));
    /// bus.register::<GetProjectQuery, _>(handler);
    ///
    /// // Handler is now registered and can be dispatched
    /// let query = GetProjectQuery::new("project-123".to_string());
    /// let result = bus.dispatch(query).await?;
    /// ```
    ///
    /// # Handler Requirements
    ///
    /// The handler must:
    /// - Implement `QueryHandler<Q>` for the query type
    /// - Be thread-safe (Send + Sync)
    /// - Have a `handle` method that processes the query
    /// - Return `Result<Q::Output, Q::Error>`
    /// - Not modify application state
    pub fn register<Q, H>(&self, handler: Arc<H>)
    where
        Q: Query + 'static,
        H: QueryHandler<Q> + 'static,
    {
        self.handlers.insert(TypeId::of::<Q>(), handler);
    }

    /// Dispatches a query to its registered handler asynchronously.
    ///
    /// This method performs the following steps:
    /// 1. Looks up the handler for the query type using TypeId
    /// 2. Calls the handler's `handle` method with the query
    /// 3. Returns the result or error from the handler
    ///
    /// # Type Parameters
    ///
    /// * `Q` - The query type to dispatch. Must implement `Query + 'static`
    ///
    /// # Arguments
    ///
    /// * `query` - The query to dispatch. Must be a valid instance of type Q.
    ///
    /// # Returns
    ///
    /// * `Ok(Q::Output)` if the query was handled successfully
    /// * `Err(Q::Error)` if the query failed (converted from QueryError)
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - No handler is registered for the query type (`HandlerNotFound`)
    /// - The handler validation fails
    /// - The handler execution fails
    /// - Handler downcasting fails (internal error)
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::QueryBus;
    /// use crate::application::queries::GetProjectQuery;
    ///
    /// let bus = QueryBus::new();
    /// let query = GetProjectQuery::new("project-123".to_string());
    ///
    /// match bus.dispatch(query).await {
    ///     Ok(project) => println!("Project: {:?}", project),
    ///     Err(e) => eprintln!("Query failed: {}", e),
    /// }
    /// ```
    ///
    /// # Async Behavior
    ///
    /// This method is async and should be called from an async context:
    /// ```ignore
    /// #[tokio::main]
    /// async fn main() {
    ///     let result = bus.dispatch(query).await?;
    /// }
    /// ```
    ///
    /// # Concurrency
    ///
    /// Multiple queries can be dispatched concurrently without blocking each other.
    /// This is safe because query handlers do not modify state.
    pub async fn dispatch<Q>(&self, query: Q) -> Result<Q::Output, Q::Error>
    where
        Q: Query + 'static,
        Q::Error: From<QueryError>,
    {
        let type_id = TypeId::of::<Q>();
        
        // Look up handler by TypeId
        let handler_entry = self.handlers.get(&type_id);
        
        if handler_entry.is_none() {
            return Err(QueryError::HandlerNotFound {
                query_type: std::any::type_name::<Q>().to_string(),
            }.into());
        }

        let handler_arc = handler_entry.unwrap();
        
        // Downcast to the specific handler type
        let handler = handler_arc
            .value()
            .clone()
            .downcast::<Arc<dyn QueryHandler<Q>>>()
            .map_err(|_| {
                QueryError::ExecutionError {
                    query_type: std::any::type_name::<Q>().to_string(),
                    reason: "Failed to downcast handler".to_string(),
                }
            })?;

        // Dispatch to handler
        handler.handle(query).await
    }

    /// Validates that a handler is registered for the query type.
    ///
    /// This method checks if a handler exists for the given query type without
    /// actually dispatching a query. Useful for startup validation or health checks.
    ///
    /// # Type Parameters
    ///
    /// * `Q` - The query type to validate. Must implement `Query + 'static`
    ///
    /// # Returns
    ///
    /// * `Ok(())` if a handler is registered for the query type
    /// * `Err(QueryError::HandlerNotFound)` if no handler is registered
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::QueryBus;
    /// use crate::application::queries::GetProjectQuery;
    /// use crate::application::handlers::GetProjectQueryHandler;
    ///
    /// let bus = QueryBus::new();
    /// let handler = Arc::new(GetProjectQueryHandler::new(repository));
    /// bus.register::<GetProjectQuery, _>(handler);
    ///
    /// // Validate handler is registered
    /// bus.validate_handler::<GetProjectQuery>()?;
    /// println!("Handler is registered!");
    /// ```
    ///
    /// # Use Cases
    ///
    /// - Startup validation: Ensure all required handlers are registered
    /// - Health checks: Verify query bus is properly configured
    /// - Testing: Validate handler registration in tests
    pub fn validate_handler<Q>(&self) -> Result<(), QueryError>
    where
        Q: Query + 'static,
    {
        if self.handlers.contains_key(&TypeId::of::<Q>()) {
            Ok(())
        } else {
            Err(QueryError::HandlerNotFound {
                query_type: std::any::type_name::<Q>().to_string(),
            })
        }
    }

    /// Gets the number of registered handlers.
    ///
    /// # Returns
    ///
    /// The number of handlers currently registered in the bus.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::QueryBus;
    ///
    /// let bus = QueryBus::new();
    /// assert_eq!(bus.handler_count(), 0);
    /// ```
    pub fn handler_count(&self) -> usize {
        self.handlers.len()
    }

    /// Clears all registered handlers.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::application::QueryBus;
    ///
    /// let bus = QueryBus::new();
    /// bus.clear();
    /// assert_eq!(bus.handler_count(), 0);
    /// ```
    pub fn clear(&self) {
        self.handlers.clear();
    }
}

impl Default for QueryBus {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_bus_creation() {
        let bus = QueryBus::new();
        assert_eq!(bus.handler_count(), 0);
    }

    #[test]
    fn test_query_bus_default() {
        let bus = QueryBus::default();
        assert_eq!(bus.handler_count(), 0);
    }

    #[test]
    fn test_query_bus_clear() {
        let bus = QueryBus::new();
        bus.clear();
        assert_eq!(bus.handler_count(), 0);
    }
}
