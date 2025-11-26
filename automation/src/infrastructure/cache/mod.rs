//! Caching layer for performance optimization.
//!
//! This module provides caching abstractions and implementations for performance optimization.
//!
//! # Examples
//!
//! ```ignore
//! use workspace_tools::infrastructure::cache::{Cache, InMemoryCache};
//!
//! let cache = InMemoryCache::new();
//! cache.set("key", "value".to_string())?;
//! let value = cache.get("key")?;
//! ```

pub mod cache_manager;

pub use cache_manager::{
    Cache, CacheError, CacheResult, CacheStats,
    InMemoryCache,
};

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::cache_manager::{
        Cache, CacheError, CacheResult, CacheStats,
        InMemoryCache,
    };
}
