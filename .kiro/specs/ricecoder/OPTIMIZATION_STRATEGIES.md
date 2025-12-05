# Performance Optimization Strategies for RiceCoder

**Date**: December 5, 2025

**Status**: Task 24.1 - Profile and optimize hot paths

**Purpose**: Document concrete optimization strategies and implementation patterns

---

## Overview

This document provides concrete optimization strategies for ricecoder performance. Each strategy includes:
- Problem description
- Solution approach
- Code examples
- Expected impact
- Implementation effort

---

## Strategy 1: Lazy Initialization

### Problem

Expensive initialization happens upfront even if not needed.

### Solution

Defer initialization until first use.

### Implementation

#### Before: Eager Initialization

```rust
pub struct CliApp {
    providers: Vec<Box<dyn Provider>>,
    config: Config,
    storage: StorageManager,
}

impl CliApp {
    pub fn new() -> Result<Self> {
        // All providers initialized upfront
        let providers = vec![
            Box::new(OpenAiProvider::new()?),
            Box::new(AnthropicProvider::new()?),
            Box::new(OllamaProvider::new()?),
        ];

        let config = Config::load()?;
        let storage = StorageManager::new()?;

        Ok(Self {
            providers,
            config,
            storage,
        })
    }
}
```

#### After: Lazy Initialization

```rust
use lazy_static::lazy_static;
use std::sync::Mutex;

lazy_static! {
    static ref PROVIDER_CACHE: Mutex<Option<Box<dyn Provider>>> = Mutex::new(None);
}

pub struct CliApp {
    config: Config,
    storage: StorageManager,
}

impl CliApp {
    pub fn new() -> Result<Self> {
        // Only load config and storage
        let config = Config::load()?;
        let storage = StorageManager::new()?;

        Ok(Self { config, storage })
    }

    pub fn get_provider(&self, name: &str) -> Result<Box<dyn Provider>> {
        // Initialize provider only when needed
        match name {
            "openai" => Ok(Box::new(OpenAiProvider::new()?)),
            "anthropic" => Ok(Box::new(AnthropicProvider::new()?)),
            "ollama" => Ok(Box::new(OllamaProvider::new()?)),
            _ => Err("Unknown provider".into()),
        }
    }
}
```

### Expected Impact

- CLI startup: 20-30% improvement
- Memory usage: 30-50% reduction for unused providers

### Implementation Effort

- Low (1-2 hours)

---

## Strategy 2: Configuration Caching

### Problem

Configuration files are parsed repeatedly even though they rarely change.

### Solution

Cache parsed configuration with TTL-based invalidation.

### Implementation

#### Before: No Caching

```rust
pub fn load_config(path: &Path) -> Result<Config> {
    let content = std::fs::read_to_string(path)?;
    let config: Config = serde_yaml::from_str(&content)?;
    Ok(config)
}

// Called multiple times
let config1 = load_config(&path)?;
let config2 = load_config(&path)?;  // Parsed again!
```

#### After: With Caching

```rust
use ricecoder_storage::{CacheManager, CacheInvalidationStrategy};

pub struct ConfigCache {
    cache: CacheManager,
}

impl ConfigCache {
    pub fn new(cache_dir: &Path) -> Result<Self> {
        Ok(Self {
            cache: CacheManager::new(cache_dir)?,
        })
    }

    pub fn load_config(&self, path: &Path) -> Result<Config> {
        let cache_key = format!("config_{}", path.display());

        // Check cache first
        if let Some(cached) = self.cache.get(&cache_key)? {
            tracing::debug!("Config cache hit");
            return Ok(serde_json::from_str(&cached)?);
        }

        // Load and parse config
        let content = std::fs::read_to_string(path)?;
        let config: Config = serde_yaml::from_str(&content)?;

        // Cache for 1 hour
        let json = serde_json::to_string(&config)?;
        self.cache.set(
            &cache_key,
            json,
            CacheInvalidationStrategy::Ttl(3600),
        )?;

        Ok(config)
    }

    pub fn invalidate_config(&self, path: &Path) -> Result<()> {
        let cache_key = format!("config_{}", path.display());
        self.cache.invalidate(&cache_key)?;
        Ok(())
    }
}

// Usage
let cache = ConfigCache::new(cache_dir)?;
let config1 = cache.load_config(&path)?;  // Parsed
let config2 = cache.load_config(&path)?;  // From cache!
```

### Expected Impact

- Config loading: 50-80% improvement
- Repeated config loads: 90%+ improvement

### Implementation Effort

- Low (2-3 hours)

---

## Strategy 3: Spec Parsing Caching

### Problem

Specification files are parsed repeatedly even though they rarely change.

### Solution

Cache parsed specs with TTL-based invalidation.

### Implementation

```rust
pub struct SpecCache {
    cache: CacheManager,
}

impl SpecCache {
    pub fn new(cache_dir: &Path) -> Result<Self> {
        Ok(Self {
            cache: CacheManager::new(cache_dir)?,
        })
    }

    pub fn load_spec(&self, path: &Path) -> Result<Spec> {
        let cache_key = format!("spec_{}", path.display());

        // Check cache first
        if let Some(cached) = self.cache.get(&cache_key)? {
            tracing::debug!("Spec cache hit");
            return Ok(serde_json::from_str(&cached)?);
        }

        // Parse spec
        let spec = parse_spec_file(path)?;

        // Cache for 1 hour
        let json = serde_json::to_string(&spec)?;
        self.cache.set(
            &cache_key,
            json,
            CacheInvalidationStrategy::Ttl(3600),
        )?;

        Ok(spec)
    }

    pub fn invalidate_spec(&self, path: &Path) -> Result<()> {
        let cache_key = format!("spec_{}", path.display());
        self.cache.invalidate(&cache_key)?;
        Ok(())
    }
}
```

### Expected Impact

- Spec parsing: 50-80% improvement
- Repeated spec loads: 90%+ improvement

### Implementation Effort

- Low (2-3 hours)

---

## Strategy 4: Async File I/O

### Problem

Blocking file I/O operations block the entire thread.

### Solution

Use async file I/O with tokio.

### Implementation

#### Before: Blocking I/O

```rust
pub fn read_file(path: &Path) -> Result<String> {
    std::fs::read_to_string(path)
}

pub fn write_file(path: &Path, content: &str) -> Result<()> {
    std::fs::write(path, content)
}

// Blocks thread
let content = read_file(&path)?;
```

#### After: Async I/O

```rust
pub async fn read_file(path: &Path) -> Result<String> {
    tokio::fs::read_to_string(path).await
}

pub async fn write_file(path: &Path, content: &str) -> Result<()> {
    tokio::fs::write(path, content).await
}

// Doesn't block thread
let content = read_file(&path).await?;
```

### Expected Impact

- File operations: 30-50% improvement
- Concurrent operations: 2-5x improvement

### Implementation Effort

- Medium (4-6 hours)

---

## Strategy 5: Streaming for Large Files

### Problem

Loading entire files into memory wastes memory and is slow.

### Solution

Stream files line by line or in chunks.

### Implementation

#### Before: Load Entire File

```rust
pub fn process_file(path: &Path) -> Result<()> {
    let content = std::fs::read_to_string(path)?;  // Entire file in memory
    for line in content.lines() {
        process_line(line)?;
    }
    Ok(())
}
```

#### After: Stream File

```rust
use std::io::{BufRead, BufReader};

pub fn process_file(path: &Path) -> Result<()> {
    let file = std::fs::File::open(path)?;
    let reader = BufReader::new(file);
    
    for line in reader.lines() {
        process_line(&line?)?;
    }
    Ok(())
}
```

### Expected Impact

- Memory usage: 50-80% reduction
- Large file processing: 30-50% improvement

### Implementation Effort

- Low (2-3 hours)

---

## Strategy 6: Reduce Unnecessary Clones

### Problem

Cloning large data structures wastes memory and CPU.

### Solution

Use references and borrowing instead of cloning.

### Implementation

#### Before: Excessive Clones

```rust
pub fn process_config(config: Config) -> Result<()> {
    let config_copy = config.clone();  // Unnecessary clone
    let config_copy2 = config.clone(); // Another clone
    
    do_something(&config_copy)?;
    do_something_else(&config_copy2)?;
    Ok(())
}
```

#### After: Use References

```rust
pub fn process_config(config: &Config) -> Result<()> {
    do_something(config)?;
    do_something_else(config)?;
    Ok(())
}
```

### Expected Impact

- Memory usage: 20-30% reduction
- Performance: 5-10% improvement

### Implementation Effort

- Low (1-2 hours)

---

## Strategy 7: Connection Pooling

### Problem

Creating new HTTP connections for each request is slow.

### Solution

Reuse HTTP connections with connection pooling.

### Implementation

#### Before: New Connection Per Request

```rust
pub async fn make_request(url: &str) -> Result<String> {
    let client = reqwest::Client::new();  // New client each time
    let response = client.get(url).send().await?;
    Ok(response.text().await?)
}
```

#### After: Connection Pooling

```rust
use lazy_static::lazy_static;

lazy_static! {
    static ref HTTP_CLIENT: reqwest::Client = reqwest::Client::new();
}

pub async fn make_request(url: &str) -> Result<String> {
    let response = HTTP_CLIENT.get(url).send().await?;
    Ok(response.text().await?)
}
```

### Expected Impact

- Provider requests: 20-40% improvement
- Concurrent requests: 2-3x improvement

### Implementation Effort

- Low (1-2 hours)

---

## Strategy 8: Parallel Processing

### Problem

Sequential processing is slow for CPU-bound tasks.

### Solution

Use parallel processing with rayon.

### Implementation

#### Before: Sequential

```rust
pub fn parse_specs(specs: Vec<&str>) -> Result<Vec<Spec>> {
    specs.iter().map(|s| parse_spec(s)).collect()
}
```

#### After: Parallel

```rust
use rayon::prelude::*;

pub fn parse_specs(specs: Vec<&str>) -> Result<Vec<Spec>> {
    specs.par_iter().map(|s| parse_spec(s)).collect()
}
```

### Expected Impact

- Multi-spec parsing: 2-4x improvement (on multi-core systems)
- CPU-bound operations: 2-8x improvement

### Implementation Effort

- Low (1-2 hours)

---

## Strategy 9: Lazy Evaluation

### Problem

Computing values upfront wastes memory if not all are used.

### Solution

Use lazy evaluation with iterators.

### Implementation

#### Before: Eager Evaluation

```rust
pub fn analyze_project(path: &Path) -> Result<Vec<FileInfo>> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        let path = entry.path();
        let info = analyze_file(&path)?;  // Analyze all files upfront
        files.push(info);
    }
    Ok(files)
}
```

#### After: Lazy Evaluation

```rust
pub fn analyze_project(path: &Path) -> Result<impl Iterator<Item = Result<FileInfo>>> {
    let path = path.to_path_buf();
    Ok(std::fs::read_dir(path)?
        .filter_map(|entry| {
            entry.ok().and_then(|e| {
                analyze_file(&e.path()).ok()
            })
        }))
}
```

### Expected Impact

- Memory usage: 30-50% reduction
- Startup time: 20-40% improvement

### Implementation Effort

- Medium (3-4 hours)

---

## Strategy 10: Memory Optimization

### Problem

Large data structures waste memory.

### Solution

Use compact representations and pooling.

### Implementation

#### Before: Large Structures

```rust
struct FileInfo {
    path: String,           // 24 bytes + string data
    size: u64,              // 8 bytes
    modified: DateTime,     // 16 bytes
    permissions: String,    // 24 bytes + string data
    owner: String,          // 24 bytes + string data
}
```

#### After: Compact Structures

```rust
struct FileInfo {
    path: Arc<str>,         // 8 bytes (shared)
    size: u32,              // 4 bytes (smaller type)
    modified: u64,          // 8 bytes (timestamp)
    permissions: u16,       // 2 bytes (bitmask)
    owner: u16,             // 2 bytes (ID)
}
```

### Expected Impact

- Memory usage: 20-40% reduction
- Cache efficiency: 10-20% improvement

### Implementation Effort

- Medium (4-6 hours)

---

## Optimization Priority Matrix

| Strategy | Impact | Effort | Priority |
|----------|--------|--------|----------|
| Lazy Initialization | High | Low | 1 |
| Config Caching | High | Low | 1 |
| Spec Caching | High | Low | 1 |
| Async File I/O | Medium | Medium | 2 |
| Connection Pooling | Medium | Low | 2 |
| Reduce Clones | Medium | Low | 2 |
| Streaming | Medium | Low | 2 |
| Parallel Processing | Medium | Low | 2 |
| Lazy Evaluation | Medium | Medium | 3 |
| Memory Optimization | Low | High | 3 |

---

## Implementation Roadmap

### Phase 1: High Priority (Week 1)

- [ ] Lazy initialization of providers
- [ ] Configuration caching
- [ ] Spec parsing caching
- [ ] Reduce unnecessary clones

**Expected Improvement**: 40-60% overall

### Phase 2: Medium Priority (Week 2)

- [ ] Async file I/O
- [ ] Connection pooling
- [ ] Streaming for large files
- [ ] Parallel spec parsing

**Expected Improvement**: 20-40% additional

### Phase 3: Lower Priority (Week 3)

- [ ] Lazy evaluation
- [ ] Memory optimization
- [ ] Advanced profiling

**Expected Improvement**: 10-20% additional

---

## Verification

### Before Optimization

```bash
# Run baseline benchmarks
cargo bench --all -- --baseline main

# Profile with flamegraph
cargo flamegraph --release --bin ricecoder-cli -- --help

# Profile memory
valgrind --tool=massif ./target/debug/ricecoder-cli --help
```

### After Optimization

```bash
# Run benchmarks again
cargo bench --all -- --baseline main

# Compare results
# Should see improvement in target metrics
```

---

## References

- [Performance Profiling Guide](./PERFORMANCE_PROFILING_GUIDE.md)
- [Memory Optimization Guide](./MEMORY_OPTIMIZATION_GUIDE.md)
- [Caching Strategy](./CACHING_STRATEGY.md)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)

---

*Last updated: December 5, 2025*
*Status: In Progress - Task 24.1*
