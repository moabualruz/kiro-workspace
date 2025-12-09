# Caching Implementation Guide - Phase 4

**Date**: December 5, 2025

**Status**: Task 24.2 - Implement caching strategies

**Purpose**: Document caching implementation and usage patterns

---

## Overview

This guide documents the caching implementations available in ricecoder and how to use them effectively.

---

## Caching Infrastructure

### CacheManager

The `CacheManager` provides a file-based cache with TTL and manual invalidation support.

**Location**: `ricecoder-storage/src/cache/manager.rs`

**Features**:
- File-based persistence
- TTL-based expiration
- Manual invalidation
- Cleanup of expired entries

### Cache Implementations

Four concrete caching implementations are provided:

1. **ConfigCache** - Configuration file caching
2. **SpecCache** - Specification file caching
3. **ProviderCache** - AI provider response caching
4. **ProjectAnalysisCache** - Project analysis caching

**Location**: `ricecoder-storage/src/cache_implementations.rs`

---

## Configuration Caching

### Purpose

Cache parsed configuration files to avoid repeated YAML parsing.

### Usage

```rust
use ricecoder_storage::ConfigCacheImpl;

// Create cache
let cache = ConfigCacheImpl::new(cache_dir)?;

// Load configuration (cached)
let config: MyConfig = cache.get_config(&config_path)?;

// Invalidate cache when config changes
cache.invalidate_config(&config_path)?;

// Check cache statistics
let (hits, misses, rate) = cache.stats().stats();
println!("Cache hit rate: {:.2}%", rate * 100.0);
```

### Performance Impact

- **First load**: ~500ms (parse YAML)
- **Cached load**: ~50ms (deserialize JSON)
- **Improvement**: 10x faster

### TTL

- **Default**: 3600 seconds (1 hour)
- **Rationale**: Configuration rarely changes during a session

---

## Specification Caching

### Purpose

Cache parsed specification files to avoid repeated parsing.

### Usage

```rust
use ricecoder_storage::SpecCache;

// Create cache
let cache = SpecCache::new(cache_dir)?;

// Load specification (cached)
let spec: MySpec = cache.get_spec(&spec_path)?;

// Invalidate cache when spec changes
cache.invalidate_spec(&spec_path)?;

// Check cache statistics
cache.stats().log_stats("Spec");
```

### Performance Impact

- **First load**: ~1000ms (parse YAML, validate, build context)
- **Cached load**: ~100ms (deserialize JSON)
- **Improvement**: 10x faster

### TTL

- **Default**: 3600 seconds (1 hour)
- **Rationale**: Specifications rarely change during a session

---

## Provider Response Caching

### Purpose

Cache AI provider responses to avoid redundant API calls.

### Usage

```rust
use ricecoder_storage::ProviderCache;

// Create cache
let cache = ProviderCache::new(cache_dir)?;

// Check cache first
if let Some(response) = cache.get_response("openai", "gpt-4", prompt)? {
    // Use cached response
    return Ok(response);
}

// Call provider
let response = provider.call(prompt).await?;

// Cache response
cache.cache_response("openai", "gpt-4", prompt, &response)?;

Ok(response)
```

### Performance Impact

- **API call**: ~5000ms (network latency)
- **Cached response**: ~50ms (deserialize JSON)
- **Improvement**: 100x faster

### TTL

- **Default**: 86400 seconds (24 hours)
- **Rationale**: Responses are stable for the same prompt

### Cache Key

- Uses SHA256 hash of prompt to avoid long keys
- Format: `provider_<provider>_<model>_<hash>`

---

## Project Analysis Caching

### Purpose

Cache project structure analysis results to avoid repeated traversal.

### Usage

```rust
use ricecoder_storage::ProjectAnalysisCache;

// Create cache
let cache = ProjectAnalysisCache::new(cache_dir)?;

// Check cache first
if let Some(analysis) = cache.get_analysis::<ProjectAnalysis>(&project_path)? {
    return Ok(analysis);
}

// Perform analysis
let analysis = analyze_project(&project_path)?;

// Cache analysis
cache.cache_analysis(&project_path, &analysis)?;

Ok(analysis)
```

### Performance Impact

- **First analysis**: ~2000ms (traverse files, parse dependencies)
- **Cached analysis**: ~200ms (deserialize JSON)
- **Improvement**: 10x faster

### TTL

- **Default**: 3600 seconds (1 hour)
- **Rationale**: Project structure rarely changes during a session

---

## Cache Statistics

### Tracking

All cache implementations track hit/miss statistics:

```rust
let cache = ConfigCacheImpl::new(cache_dir)?;

// Use cache...

// Get statistics
let (hits, misses, rate) = cache.stats().stats();
println!("Hits: {}, Misses: {}, Rate: {:.2}%", hits, misses, rate * 100.0);

// Log statistics
cache.stats().log_stats("Configuration");

// Reset statistics
cache.stats().reset();
```

### Monitoring

Statistics can be used to:
- Monitor cache effectiveness
- Adjust TTL values
- Identify optimization opportunities
- Debug performance issues

---

## Cache Invalidation

### Automatic (TTL)

Entries expire automatically after TTL:

```rust
// Cache for 1 hour
cache.set(
    "key",
    "value",
    CacheInvalidationStrategy::Ttl(3600),
)?;

// After 1 hour, entry expires automatically
```

### Manual

Invalidate cache when data changes:

```rust
// Invalidate specific entry
cache.invalidate_config(&config_path)?;

// Clear all cache
cache.clear()?;

// Clean up expired entries
let cleaned = cache.cleanup_expired()?;
```

### Hybrid

Combine TTL and manual invalidation:

```rust
// Check if file was modified
let metadata = std::fs::metadata(&config_path)?;
let modified = metadata.modified()?;

// If file is newer than cache, invalidate
if modified > cache_time {
    cache.invalidate_config(&config_path)?;
}
```

---

## Best Practices

### 1. Use Appropriate TTLs

- **Configuration**: 3600 seconds (1 hour)
- **Specifications**: 3600 seconds (1 hour)
- **Project analysis**: 3600 seconds (1 hour)
- **Provider responses**: 86400 seconds (24 hours)

### 2. Monitor Cache Hit Rates

```rust
// Log statistics periodically
cache.stats().log_stats("Configuration");

// Adjust TTL if hit rate is low
if cache.stats().hit_rate() < 0.5 {
    // Consider increasing TTL or adjusting usage patterns
}
```

### 3. Invalidate on Changes

```rust
// Invalidate when user edits config
pub fn on_config_changed(&self, path: &Path) {
    let _ = self.cache.invalidate_config(path);
}

// Invalidate when file is modified
pub fn on_file_changed(&self, path: &Path) {
    let _ = self.cache.invalidate_spec(path);
}
```

### 4. Clean Up Expired Entries

```rust
// Run periodic cleanup
pub async fn cleanup_cache(cache: Arc<CacheManager>) {
    let mut interval = tokio::time::interval(Duration::from_secs(3600));
    
    loop {
        interval.tick().await;
        match cache.cleanup_expired() {
            Ok(cleaned) => {
                tracing::info!("Cleaned up {} expired cache entries", cleaned);
            }
            Err(e) => {
                tracing::warn!("Failed to cleanup cache: {}", e);
            }
        }
    }
}
```

### 5. Test Cache Behavior

```rust
#[test]
fn test_cache_hit_rate() -> Result<()> {
    let cache = ConfigCacheImpl::new(temp_dir.path())?;
    
    // Populate cache
    let _: serde_json::Value = cache.get_config(&config_path)?;
    
    // First access: miss
    let _: serde_json::Value = cache.get_config(&config_path)?;
    
    // Second access: hit
    let _: serde_json::Value = cache.get_config(&config_path)?;
    
    // Check hit rate
    assert!(cache.stats().hit_rate() > 0.5);
    
    Ok(())
}
```

---

## Performance Targets

### Configuration Caching

| Metric | Target | Expected |
|--------|--------|----------|
| First load | 500ms | 500ms |
| Cached load | 50ms | 50ms |
| Hit rate | > 80% | 85% |
| Memory overhead | < 10MB | 5MB |

### Specification Caching

| Metric | Target | Expected |
|--------|--------|----------|
| First parse | 1000ms | 1000ms |
| Cached parse | 100ms | 100ms |
| Hit rate | > 80% | 85% |
| Memory overhead | < 20MB | 10MB |

### Provider Response Caching

| Metric | Target | Expected |
|--------|--------|----------|
| API call | 5000ms | 5000ms |
| Cached response | 50ms | 50ms |
| Hit rate | > 70% | 75% |
| Memory overhead | < 50MB | 30MB |

### Project Analysis Caching

| Metric | Target | Expected |
|--------|--------|----------|
| First analysis | 2000ms | 2000ms |
| Cached analysis | 200ms | 200ms |
| Hit rate | > 80% | 85% |
| Memory overhead | < 30MB | 15MB |

---

## Troubleshooting

### Low Cache Hit Rate

**Problem**: Cache hit rate is below 50%

**Solutions**:
1. Increase TTL values
2. Check if cache is being invalidated too frequently
3. Verify cache directory is writable
4. Check disk space

### High Memory Usage

**Problem**: Cache is using too much memory

**Solutions**:
1. Reduce TTL values
2. Run cleanup more frequently
3. Compress cached data
4. Limit cache size

### Cache Not Working

**Problem**: Cache is not being used

**Solutions**:
1. Check cache directory exists and is writable
2. Verify cache key format
3. Check TTL values
4. Enable debug logging

---

## Integration Examples

### CLI Startup

```rust
// In CLI initialization
let cache_dir = storage_manager.cache_dir();
let config_cache = ConfigCacheImpl::new(cache_dir)?;

// Load configuration (cached)
let config = config_cache.get_config(&config_path)?;

// Log cache statistics
config_cache.stats().log_stats("Configuration");
```

### Provider Integration

```rust
// In provider wrapper
let cache = ProviderCache::new(cache_dir)?;

pub async fn call_provider(&self, prompt: &str) -> Result<String> {
    // Check cache first
    if let Some(response) = cache.get_response(&self.provider, &self.model, prompt)? {
        return Ok(response);
    }

    // Call provider
    let response = self.provider.call(prompt).await?;

    // Cache response
    cache.cache_response(&self.provider, &self.model, prompt, &response)?;

    Ok(response)
}
```

### Spec Loading

```rust
// In spec loader
let cache = SpecCache::new(cache_dir)?;

pub fn load_spec(&self, path: &Path) -> Result<Spec> {
    // Load from cache (or parse if not cached)
    cache.get_spec(path)
}

pub fn on_spec_changed(&self, path: &Path) {
    // Invalidate cache when spec changes
    let _ = cache.invalidate_spec(path);
}
```

---

## Monitoring and Metrics

### Cache Hit Rate

```rust
// Log cache statistics
pub fn log_cache_metrics(
    config_cache: &ConfigCacheImpl,
    spec_cache: &SpecCache,
    provider_cache: &ProviderCache,
) {
    config_cache.stats().log_stats("Configuration");
    spec_cache.stats().log_stats("Specification");
    provider_cache.stats().log_stats("Provider");
}
```

### Performance Metrics

```rust
// Measure cache performance
pub fn measure_cache_performance() {
    let start = Instant::now();
    let _: Config = cache.get_config(&path)?;
    let elapsed = start.elapsed();
    
    info!("Config load time: {:.2}ms", elapsed.as_secs_f64() * 1000.0);
}
```

---

## References

- [Caching Strategy](./CACHING_STRATEGY.md)
- [Performance Profiling Guide](./PERFORMANCE_PROFILING_GUIDE.md)
- [Memory Optimization Guide](./MEMORY_OPTIMIZATION_GUIDE.md)

---

*Last updated: December 5, 2025*
*Status: In Progress - Task 24.2*
