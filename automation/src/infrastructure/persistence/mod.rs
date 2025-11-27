//! Persistence layer for database connections and migrations.
//!
//! This module manages database connections, connection pooling, and migrations.
//!
//! # Examples
//!
//! ```ignore
//! use workspace_tools::infrastructure::persistence::{
//!     InMemoryConnectionPool, ConnectionPool, DatabaseConnection,
//! };
//!
//! let pool = InMemoryConnectionPool::new(5);
//! let conn = pool.get_connection()?;
//! conn.execute("SELECT * FROM users")?;
//! ```

pub mod database;
pub mod migrations;

pub use database::{
    ConnectionPool, DatabaseConnection, DatabaseError, DatabaseResult, InMemoryConnection,
    InMemoryConnectionPool, PoolStats,
};
pub use migrations::{Migration, MigrationError, MigrationResult, MigrationTracker};

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::database::{
        ConnectionPool, DatabaseConnection, DatabaseError, DatabaseResult, InMemoryConnection,
        InMemoryConnectionPool, PoolStats,
    };
    pub use super::migrations::{Migration, MigrationError, MigrationResult, MigrationTracker};
}
