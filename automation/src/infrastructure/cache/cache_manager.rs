//! Cache management and abstraction
//!
//! Provides caching abstractions and implementations for performance optimization.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

/// Cache error type
#[derive(Debug, Clone)]
pub enum CacheError {
    /// Key not found
    NotFound(String),
    /// Serialization error
    SerializationError(String),
    /// Deserialization error
    DeserializationError(String),
    /// Cache full
    CacheFull(String),
    /// Other error
    Other(String),
}

impl std::fmt::Display for CacheError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CacheError::NotFound(msg) => write!(f, "Not found: {}", msg),
            CacheError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            CacheError::DeserializationError(msg) => write!(f, "Deserialization error: {}", msg),
            CacheError::CacheFull(msg) => write!(f, "Cache full: {}", msg),
            CacheError::Other(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl std::error::Error for CacheError {}

/// Result type for cache operations
pub type CacheResult<T> = Result<T, CacheError>;

/// Cache entry with expiration
#[derive(Clone)]
struct CacheEntry {
    value: String,
    expires_at: Option<Instant>,
}

impl CacheEntry {
    /// Check if the entry has expired
    fn is_expired(&self) -> bool {
        if let Some(expires_at) = self.expires_at {
            Instant::now() > expires_at
        } else {
            false
        }
    }
}

/// Cache trait
///
/// Defines the interface for cache implementations.
pub trait Cache: Send + Sync {
    /// Get a value from the cache
    fn get(&self, key: &str) -> CacheResult<String>;

    /// Set a value in the cache
    fn set(&self, key: &str, value: String) -> CacheResult<()>;

    /// Set a value with expiration
    fn set_with_expiration(&self, key: &str, value: String, ttl: Duration) -> CacheResult<()>;

    /// Delete a value from the cache
    fn delete(&self, key: &str) -> CacheResult<()>;

    /// Check if a key exists
    fn exists(&self, key: &str) -> CacheResult<bool>;

    /// Clear all entries from the cache
    fn clear(&self) -> CacheResult<()>;

    /// Get cache statistics
    fn get_stats(&self) -> CacheStats;
}

/// Cache statistics
#[derive(Debug, Clone)]
pub struct CacheStats {
    /// Total entries in cache
    pub total_entries: usize,
    /// Cache hits
    pub hits: usize,
    /// Cache misses
    pub misses: usize,
}

/// In-memory cache implementation
///
/// This is a reference implementation for testing purposes.
/// In production, this would be replaced with Redis or similar.
pub struct InMemoryCache {
    entries: Arc<RwLock<HashMap<String, CacheEntry>>>,
    stats: Arc<RwLock<CacheStats>>,
}

impl InMemoryCache {
    /// Create a new in-memory cache
    pub fn new() -> Self {
        Self {
            entries: Arc::new(RwLock::new(HashMap::new())),
            stats: Arc::new(RwLock::new(CacheStats {
                total_entries: 0,
                hits: 0,
                misses: 0,
            })),
        }
    }
}

impl Default for InMemoryCache {
    fn default() -> Self {
        Self::new()
    }
}

impl Cache for InMemoryCache {
    fn get(&self, key: &str) -> CacheResult<String> {
        let mut entries = self
            .entries
            .write()
            .map_err(|e| CacheError::Other(format!("Lock error: {}", e)))?;

        if let Some(entry) = entries.get(key) {
            if entry.is_expired() {
                entries.remove(key);
                let mut stats = self
                    .stats
                    .write()
                    .map_err(|e| CacheError::Other(format!("Lock error: {}", e)))?;
                stats.misses += 1;
                return Err(CacheError::NotFound(key.to_string()));
            }

            let mut stats = self
                .stats
                .write()
                .map_err(|e| CacheError::Other(format!("Lock error: {}", e)))?;
            stats.hits += 1;
            Ok(entry.value.clone())
        } else {
            let mut stats = self
                .stats
                .write()
                .map_err(|e| CacheError::Other(format!("Lock error: {}", e)))?;
            stats.misses += 1;
            Err(CacheError::NotFound(key.to_string()))
        }
    }

    fn set(&self, key: &str, value: String) -> CacheResult<()> {
        let mut entries = self
            .entries
            .write()
            .map_err(|e| CacheError::Other(format!("Lock error: {}", e)))?;

        entries.insert(
            key.to_string(),
            CacheEntry {
                value,
                expires_at: None,
            },
        );

        let mut stats = self
            .stats
            .write()
            .map_err(|e| CacheError::Other(format!("Lock error: {}", e)))?;
        stats.total_entries = entries.len();

        Ok(())
    }

    fn set_with_expiration(&self, key: &str, value: String, ttl: Duration) -> CacheResult<()> {
        let mut entries = self
            .entries
            .write()
            .map_err(|e| CacheError::Other(format!("Lock error: {}", e)))?;

        entries.insert(
            key.to_string(),
            CacheEntry {
                value,
                expires_at: Some(Instant::now() + ttl),
            },
        );

        let mut stats = self
            .stats
            .write()
            .map_err(|e| CacheError::Other(format!("Lock error: {}", e)))?;
        stats.total_entries = entries.len();

        Ok(())
    }

    fn delete(&self, key: &str) -> CacheResult<()> {
        let mut entries = self
            .entries
            .write()
            .map_err(|e| CacheError::Other(format!("Lock error: {}", e)))?;

        entries
            .remove(key)
            .ok_or_else(|| CacheError::NotFound(key.to_string()))?;

        let mut stats = self
            .stats
            .write()
            .map_err(|e| CacheError::Other(format!("Lock error: {}", e)))?;
        stats.total_entries = entries.len();

        Ok(())
    }

    fn exists(&self, key: &str) -> CacheResult<bool> {
        let entries = self
            .entries
            .read()
            .map_err(|e| CacheError::Other(format!("Lock error: {}", e)))?;

        if let Some(entry) = entries.get(key) {
            Ok(!entry.is_expired())
        } else {
            Ok(false)
        }
    }

    fn clear(&self) -> CacheResult<()> {
        let mut entries = self
            .entries
            .write()
            .map_err(|e| CacheError::Other(format!("Lock error: {}", e)))?;

        entries.clear();

        let mut stats = self
            .stats
            .write()
            .map_err(|e| CacheError::Other(format!("Lock error: {}", e)))?;
        stats.total_entries = 0;

        Ok(())
    }

    fn get_stats(&self) -> CacheStats {
        self.stats
            .read()
            .map(|s| s.clone())
            .unwrap_or_else(|_| CacheStats {
                total_entries: 0,
                hits: 0,
                misses: 0,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_set_and_get() -> CacheResult<()> {
        let cache = InMemoryCache::new();

        cache.set("key1", "value1".to_string())?;
        let value = cache.get("key1")?;

        assert_eq!(value, "value1");
        Ok(())
    }

    #[test]
    fn test_cache_not_found() {
        let cache = InMemoryCache::new();
        let result = cache.get("nonexistent");

        assert!(result.is_err());
    }

    #[test]
    fn test_cache_delete() -> CacheResult<()> {
        let cache = InMemoryCache::new();

        cache.set("key1", "value1".to_string())?;
        cache.delete("key1")?;

        let result = cache.get("key1");
        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn test_cache_exists() -> CacheResult<()> {
        let cache = InMemoryCache::new();

        cache.set("key1", "value1".to_string())?;

        assert!(cache.exists("key1")?);
        assert!(!cache.exists("nonexistent")?);
        Ok(())
    }

    #[test]
    fn test_cache_clear() -> CacheResult<()> {
        let cache = InMemoryCache::new();

        cache.set("key1", "value1".to_string())?;
        cache.set("key2", "value2".to_string())?;

        cache.clear()?;

        assert!(!cache.exists("key1")?);
        assert!(!cache.exists("key2")?);
        Ok(())
    }
}
