# Memory Optimization Guide for RiceCoder

**Status**: Phase 4 - Performance Optimization (Task 24.3)

**Date**: December 5, 2025

**Purpose**: Guide for profiling and optimizing memory usage in ricecoder

---

## Overview

This guide documents memory optimization strategies and techniques for ricecoder. The goal is to minimize memory usage while maintaining performance.

---

## Memory Optimization Targets

| Operation | Target | Current | Status |
|-----------|--------|---------|--------|
| CLI startup | < 50MB | TBD | 📋 To Profile |
| Config loading | < 10MB | TBD | 📋 To Profile |
| Spec parsing | < 20MB | TBD | 📋 To Profile |
| Project analysis | < 50MB | TBD | 📋 To Profile |
| Provider responses | < 100MB | TBD | 📋 To Profile |

---

## Memory Profiling Tools

### 1. Valgrind (Linux)

Valgrind is a memory profiling tool that detects memory leaks and excessive allocations.

**Installation**:

```bash
sudo apt-get install valgrind
```

**Running Valgrind**:

```bash
# Memory profiling
valgrind --tool=massif --massif-out-file=massif.out ./target/debug/ricecoder-cli --help

# Generate report
ms_print massif.out

# Leak detection
valgrind --leak-check=full --show-leak-kinds=all ./target/debug/ricecoder-cli --help
```

### 2. Heaptrack (Linux)

Heaptrack is a heap memory profiler for Linux.

**Installation**:

```bash
sudo apt-get install heaptrack heaptrack-gui
```

**Running Heaptrack**:

```bash
# Profile application
heaptrack ./target/debug/ricecoder-cli --help

# View results
heaptrack_gui heaptrack.ricecoder-cli.*.gz
```

### 3. Instruments (macOS)

Instruments is part of Xcode and provides memory profiling.

**Running Instruments**:

```bash
# Profile with Xcode Instruments
xcrun xctrace record --template "Allocations" ./target/debug/ricecoder-cli --help
```

### 4. Windows Performance Analyzer

Windows Performance Analyzer is part of Windows Performance Toolkit.

**Installation**:

```powershell
# Download from Microsoft
# https://www.microsoft.com/en-us/download/details.aspx?id=102837
```

---

## Memory Optimization Strategies

### 1. Reduce Unnecessary Clones

**Problem**: Cloning large data structures wastes memory

**Solution**: Use references and borrowing

**Before**:

```rust
fn process_config(config: Config) -> Result<()> {
    let config_copy = config.clone();  // Unnecessary clone
    let config_copy2 = config.clone(); // Another clone
    
    do_something(&config_copy)?;
    do_something_else(&config_copy2)?;
    Ok(())
}
```

**After**:

```rust
fn process_config(config: &Config) -> Result<()> {
    do_something(config)?;
    do_something_else(config)?;
    Ok(())
}
```

### 2. Use Streaming for Large Files

**Problem**: Loading entire files into memory wastes memory

**Solution**: Stream files line by line

**Before**:

```rust
fn process_file(path: &str) -> Result<()> {
    let content = std::fs::read_to_string(path)?;  // Entire file in memory
    for line in content.lines() {
        process_line(line)?;
    }
    Ok(())
}
```

**After**:

```rust
fn process_file(path: &str) -> Result<()> {
    let file = std::fs::File::open(path)?;
    let reader = std::io::BufReader::new(file);
    for line in reader.lines() {
        process_line(&line?)?;
    }
    Ok(())
}
```

### 3. Use Lazy Evaluation

**Problem**: Computing values upfront wastes memory if not all are used

**Solution**: Use lazy evaluation with iterators

**Before**:

```rust
fn analyze_project(path: &Path) -> Result<Vec<FileInfo>> {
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

**After**:

```rust
fn analyze_project(path: &Path) -> Result<impl Iterator<Item = Result<FileInfo>>> {
    let path = path.to_path_buf();
    Ok(std::fs::read_dir(path)?
        .filter_map(|entry| {
            entry.ok().and_then(|e| {
                analyze_file(&e.path()).ok()
            })
        }))
}
```

### 4. Use String Interning

**Problem**: Duplicate strings waste memory

**Solution**: Use string interning for common strings

**Before**:

```rust
let provider1 = "openai".to_string();
let provider2 = "openai".to_string();  // Duplicate string
let provider3 = "openai".to_string();  // Another duplicate
```

**After**:

```rust
use std::sync::Arc;

let provider = Arc::new("openai".to_string());
let provider1 = provider.clone();
let provider2 = provider.clone();
let provider3 = provider.clone();
```

### 5. Use Compact Data Structures

**Problem**: Large data structures waste memory

**Solution**: Use compact representations

**Before**:

```rust
struct FileInfo {
    path: String,           // 24 bytes + string data
    size: u64,              // 8 bytes
    modified: DateTime,     // 16 bytes
    permissions: String,    // 24 bytes + string data
    owner: String,          // 24 bytes + string data
}
```

**After**:

```rust
struct FileInfo {
    path: Arc<str>,         // 8 bytes (shared)
    size: u32,              // 4 bytes (smaller type)
    modified: u64,          // 8 bytes (timestamp)
    permissions: u16,       // 2 bytes (bitmask)
    owner: u16,             // 2 bytes (ID)
}
```

### 6. Use Pooling for Temporary Objects

**Problem**: Creating and destroying many objects wastes memory

**Solution**: Use object pooling

**Before**:

```rust
fn process_items(items: Vec<Item>) -> Result<Vec<Result>> {
    items.iter().map(|item| {
        let buffer = Vec::new();  // New buffer for each item
        process_item(item, buffer)
    }).collect()
}
```

**After**:

```rust
fn process_items(items: Vec<Item>) -> Result<Vec<Result>> {
    let mut buffer = Vec::with_capacity(1024);  // Reuse buffer
    items.iter().map(|item| {
        buffer.clear();
        process_item(item, &mut buffer)
    }).collect()
}
```

### 7. Use Compression for Cached Data

**Problem**: Cached data uses lots of memory

**Solution**: Compress cached data

**Before**:

```rust
cache.set(
    "large_response",
    large_json_string,  // Uncompressed
    CacheInvalidationStrategy::Ttl(3600),
)?;
```

**After**:

```rust
use flate2::Compression;
use flate2::write::GzEncoder;

let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
encoder.write_all(large_json_string.as_bytes())?;
let compressed = encoder.finish()?;

cache.set(
    "large_response",
    String::from_utf8(compressed)?,
    CacheInvalidationStrategy::Ttl(3600),
)?;
```

---

## Memory Leak Detection

### Using Valgrind

```bash
# Run with leak detection
valgrind --leak-check=full --show-leak-kinds=all \
  ./target/debug/ricecoder-cli --help

# Check for memory leaks
# Look for "definitely lost" and "indirectly lost" blocks
```

### Using Heaptrack

```bash
# Profile application
heaptrack ./target/debug/ricecoder-cli --help

# View results
heaptrack_gui heaptrack.ricecoder-cli.*.gz

# Look for:
# - Allocations that grow over time
# - Allocations that are never freed
# - Unexpected large allocations
```

### Common Memory Leaks in Rust

1. **Circular References**: Use `Rc<RefCell<T>>` or `Arc<Mutex<T>>` carefully
2. **Unbounded Collections**: Ensure collections are bounded
3. **Global State**: Be careful with `lazy_static` and `thread_local`
4. **FFI Leaks**: Ensure proper cleanup of C resources

---

## Memory Optimization Checklist

Before releasing:

- [ ] Profile memory usage with valgrind or heaptrack
- [ ] No memory leaks detected
- [ ] No unnecessary clones in hot paths
- [ ] Streaming used for large files
- [ ] Lazy evaluation used where appropriate
- [ ] Compact data structures used
- [ ] Object pooling used for temporary objects
- [ ] Cached data is compressed
- [ ] Memory usage < 100MB for typical operations

---

## Performance Impact

### Expected Improvements

| Optimization | Memory Reduction | Performance Impact |
|--------------|------------------|-------------------|
| Reduce clones | 20-30% | +5-10% faster |
| Streaming | 50-80% | +10-20% faster |
| Lazy evaluation | 30-50% | +5-15% faster |
| String interning | 10-20% | +2-5% faster |
| Compact structures | 20-40% | +5-10% faster |
| Object pooling | 10-30% | +10-20% faster |
| Compression | 50-80% | -5-10% slower (I/O bound) |

---

## Memory Profiling Workflow

### Step 1: Establish Baseline

```bash
# Profile current memory usage
valgrind --tool=massif ./target/debug/ricecoder-cli --help
ms_print massif.out > baseline.txt
```

### Step 2: Identify Hot Spots

```bash
# Look for:
# - Largest allocations
# - Most frequent allocations
# - Allocations that grow over time
```

### Step 3: Implement Optimization

- Apply optimization strategy
- Ensure correctness with tests
- Verify no regressions

### Step 4: Measure Improvement

```bash
# Profile again
valgrind --tool=massif ./target/debug/ricecoder-cli --help
ms_print massif.out > optimized.txt

# Compare results
diff baseline.txt optimized.txt
```

### Step 5: Document Results

- Record before/after metrics
- Document optimization applied
- Update memory targets if needed

---

## Memory Optimization Examples

### Example 1: Reduce Clones in Config Loading

**Before**:

```rust
pub fn load_config(path: &Path) -> Result<Config> {
    let content = std::fs::read_to_string(path)?;
    let config: Config = serde_yaml::from_str(&content)?;
    
    // Multiple clones
    let config1 = config.clone();
    let config2 = config.clone();
    
    process_config(&config1)?;
    process_config(&config2)?;
    
    Ok(config)
}
```

**After**:

```rust
pub fn load_config(path: &Path) -> Result<Config> {
    let content = std::fs::read_to_string(path)?;
    let config: Config = serde_yaml::from_str(&content)?;
    
    // Use references instead of clones
    process_config(&config)?;
    process_config(&config)?;
    
    Ok(config)
}
```

### Example 2: Stream Large Files

**Before**:

```rust
pub fn analyze_project(path: &Path) -> Result<ProjectAnalysis> {
    let mut files = Vec::new();
    
    // Load all files into memory
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        let content = std::fs::read_to_string(entry.path())?;
        files.push(content);
    }
    
    // Process all files
    let analysis = analyze_files(&files)?;
    Ok(analysis)
}
```

**After**:

```rust
pub fn analyze_project(path: &Path) -> Result<ProjectAnalysis> {
    let mut analysis = ProjectAnalysis::new();
    
    // Stream files one at a time
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        let file = std::fs::File::open(entry.path())?;
        let reader = std::io::BufReader::new(file);
        
        for line in reader.lines() {
            analyze_line(&line?, &mut analysis)?;
        }
    }
    
    Ok(analysis)
}
```

---

## References

- [Valgrind Manual](https://valgrind.org/docs/manual/)
- [Heaptrack Documentation](https://github.com/KDE/heaptrack)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)
- [Memory Profiling Guide](https://en.wikipedia.org/wiki/Memory_profiler)

---

## Next Steps

1. Profile current memory usage (Task 24.3)
2. Identify memory optimization opportunities
3. Implement optimizations
4. Verify improvements with profiling
5. Document results

---

*Last updated: December 5, 2025*
