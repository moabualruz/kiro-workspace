//! External service adapters for third-party integrations.
//!
//! This module contains adapters for external services, APIs, and file system access.
//!
//! # Examples
//!
//! ```ignore
//! use workspace_tools::infrastructure::adapters::{
//!     ExternalServiceAdapter, InMemoryAdapter, AdapterResult,
//! };
//!
//! let adapter = InMemoryAdapter::new("api".to_string(), true);
//! let response = adapter.call("endpoint", "payload")?;
//! ```

pub mod adapter;

pub use adapter::{
    ExternalServiceAdapter, AdapterError, AdapterResult, RetryPolicy,
    InMemoryAdapter,
};

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::adapter::{
        ExternalServiceAdapter, AdapterError, AdapterResult, RetryPolicy,
        InMemoryAdapter,
    };
}
