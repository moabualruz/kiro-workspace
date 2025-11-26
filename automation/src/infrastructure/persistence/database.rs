//! Database connection management
//!
//! Provides database connection management and pooling abstractions.

use std::sync::Arc;

/// Database connection error type
#[derive(Debug, Clone)]
pub enum DatabaseError {
    /// Connection failed
    ConnectionFailed(String),
    /// Query failed
    QueryFailed(String),
    /// Transaction failed
    TransactionFailed(String),
    /// Configuration error
    ConfigurationError(String),
    /// Other error
    Other(String),
}

impl std::fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DatabaseError::ConnectionFailed(msg) => write!(f, "Connection failed: {}", msg),
            DatabaseError::QueryFailed(msg) => write!(f, "Query failed: {}", msg),
            DatabaseError::TransactionFailed(msg) => write!(f, "Transaction failed: {}", msg),
            DatabaseError::ConfigurationError(msg) => write!(f, "Configuration error: {}", msg),
            DatabaseError::Other(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl std::error::Error for DatabaseError {}

/// Result type for database operations
pub type DatabaseResult<T> = Result<T, DatabaseError>;

/// Database connection trait
///
/// Defines the interface for database connections.
pub trait DatabaseConnection: Send + Sync {
    /// Execute a query
    fn execute(&self, query: &str) -> DatabaseResult<()>;

    /// Execute a query and return results
    fn query(&self, query: &str) -> DatabaseResult<Vec<String>>;

    /// Begin a transaction
    fn begin_transaction(&self) -> DatabaseResult<()>;

    /// Commit a transaction
    fn commit(&self) -> DatabaseResult<()>;

    /// Rollback a transaction
    fn rollback(&self) -> DatabaseResult<()>;
}

/// Database connection pool trait
///
/// Defines the interface for connection pooling.
pub trait ConnectionPool: Send + Sync {
    /// Get a connection from the pool
    fn get_connection(&self) -> DatabaseResult<Arc<dyn DatabaseConnection>>;

    /// Return a connection to the pool
    fn return_connection(&self, conn: Arc<dyn DatabaseConnection>) -> DatabaseResult<()>;

    /// Close all connections in the pool
    fn close(&self) -> DatabaseResult<()>;

    /// Get pool statistics
    fn get_stats(&self) -> PoolStats;
}

/// Connection pool statistics
#[derive(Debug, Clone)]
pub struct PoolStats {
    /// Total connections in pool
    pub total_connections: usize,
    /// Available connections
    pub available_connections: usize,
    /// In-use connections
    pub in_use_connections: usize,
}

/// In-memory database connection (for testing)
///
/// This is a reference implementation for testing purposes.
/// In production, this would be replaced with a real database driver.
pub struct InMemoryConnection {
    id: String,
}

impl InMemoryConnection {
    /// Create a new in-memory connection
    pub fn new(id: String) -> Self {
        Self { id }
    }
}

impl DatabaseConnection for InMemoryConnection {
    fn execute(&self, _query: &str) -> DatabaseResult<()> {
        Ok(())
    }

    fn query(&self, _query: &str) -> DatabaseResult<Vec<String>> {
        Ok(vec![])
    }

    fn begin_transaction(&self) -> DatabaseResult<()> {
        Ok(())
    }

    fn commit(&self) -> DatabaseResult<()> {
        Ok(())
    }

    fn rollback(&self) -> DatabaseResult<()> {
        Ok(())
    }
}

/// In-memory connection pool (for testing)
///
/// This is a reference implementation for testing purposes.
/// In production, this would be replaced with a real connection pool.
pub struct InMemoryConnectionPool {
    connections: Vec<Arc<dyn DatabaseConnection>>,
}

impl InMemoryConnectionPool {
    /// Create a new in-memory connection pool
    pub fn new(size: usize) -> Self {
        let mut connections = Vec::new();
        for i in 0..size {
            connections.push(Arc::new(InMemoryConnection::new(format!("conn-{}", i)))
                as Arc<dyn DatabaseConnection>);
        }
        Self { connections }
    }
}

impl ConnectionPool for InMemoryConnectionPool {
    fn get_connection(&self) -> DatabaseResult<Arc<dyn DatabaseConnection>> {
        self.connections.first()
            .cloned()
            .ok_or_else(|| DatabaseError::ConnectionFailed("No connections available".to_string()))
    }

    fn return_connection(&self, _conn: Arc<dyn DatabaseConnection>) -> DatabaseResult<()> {
        Ok(())
    }

    fn close(&self) -> DatabaseResult<()> {
        Ok(())
    }

    fn get_stats(&self) -> PoolStats {
        PoolStats {
            total_connections: self.connections.len(),
            available_connections: self.connections.len(),
            in_use_connections: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_in_memory_connection() -> DatabaseResult<()> {
        let conn = InMemoryConnection::new("test-conn".to_string());
        
        conn.execute("SELECT * FROM users")?;
        conn.begin_transaction()?;
        conn.commit()?;
        
        Ok(())
    }

    #[test]
    fn test_in_memory_connection_pool() -> DatabaseResult<()> {
        let pool = InMemoryConnectionPool::new(5);
        
        let conn = pool.get_connection()?;
        pool.return_connection(conn)?;
        
        let stats = pool.get_stats();
        assert_eq!(stats.total_connections, 5);
        
        Ok(())
    }
}
