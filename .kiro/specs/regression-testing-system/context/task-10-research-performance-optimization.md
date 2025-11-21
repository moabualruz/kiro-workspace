# Research: Performance Optimization Strategies

## Design Sections Reviewed

- **Performance Considerations**: Optimization strategies and performance targets
- **Architecture**: System components and data flow
- **Components 1-4**: Snapshot API, normalization, file system snapshots, workspace integration

## Requirements Reviewed

- **Requirement 17: Performance Optimization**
  - THE Test Runner SHALL add less than 10% overhead vs. current tests
  - THE Diff Engine SHALL efficiently compare large files (> 1MB)
  - THE System SHALL cache snapshot comparisons where appropriate
  - THE System SHALL support parallel test execution
  - THE System SHALL provide progress indicators for long-running tests

## Performance Targets

| Operation | Target | Measurement |
|-----------|--------|-------------|
| Snapshot capture | < 100ms | Per test |
| Snapshot comparison | < 50ms | Per snapshot |
| Normalization | < 10ms | Per string |
| File system snapshot | < 200ms | Per directory |
| Total overhead | < 10% | vs. current tests |

## Current Implementation Analysis

### Snapshot Capture (snapshot.rs)

- Re-exports `insta` macros for value snapshots
- Provides `CommandOutput` struct for CLI output formatting
- Macros apply normalization before snapshot comparison
- No caching currently implemented

### File System Snapshots (fs_snapshot.rs)

- Recursive directory traversal with sorting for consistent ordering
- Text file detection based on file extensions (comprehensive list)
- Binary file handling:
  - Small files (< 1MB): stored as bytes
  - Large files (>= 1MB): stored as SHA256 hash
- Validation support for JSON/YAML files
- No parallel traversal currently implemented

### Normalization (normalization.rs)

- 6 default regex-based normalization rules
- Rules applied sequentially to text
- No caching of compiled regexes (OnceLock available but not used)
- No parallel rule application

## Best Practices Researched

### 1. Snapshot Caching Strategies

- **In-Memory Caching**: Cache parsed snapshots to avoid re-reading from disk
- **Invalidation**: Invalidate cache when snapshot files change
- **Cache Hit Rate**: Track and measure cache effectiveness
- **Cache Size**: Limit cache size to prevent memory bloat

### 2. File System Optimization

- **Parallel Directory Traversal**: Use rayon for parallel directory walking
- **Streaming Large Files**: Stream file hashing instead of loading into memory
- **Skip Unnecessary Reads**: Cache file metadata to avoid redundant reads
- **Lazy Serialization**: Only serialize entries that are needed

### 3. Normalization Optimization

- **Regex Compilation Caching**: Compile regexes once, reuse across runs
- **Rule Ordering**: Apply most common rules first for early termination
- **Parallel Rule Application**: Apply independent rules in parallel
- **String Interning**: Reuse common replacement strings

### 4. Comparison Optimization

- **Incremental Comparison**: Only compare changed files
- **Diff Caching**: Cache diff results for unchanged snapshots
- **Early Termination**: Stop comparison on first difference if only checking existence
- **Streaming Comparison**: Compare large files in chunks

### 5. Parallel Test Execution

- **Test Independence**: Ensure tests don't share state
- **Workspace Isolation**: Each test gets isolated temporary workspace
- **Cargo Support**: Leverage `cargo test --test-threads` for parallelization
- **No Additional Work**: Already supported by Rust test framework

### 6. Progress Indicators

- **Test Count**: Report total tests and progress
- **Timing**: Show elapsed time and estimated remaining time
- **Verbose Output**: Optional detailed progress for long-running tests
- **Integration**: Work with `cargo test` output

## Recommended Optimization Approach

### Phase 1: Quick Wins (10.1-10.2)

1. **Snapshot Caching**: Implement in-memory cache with file change detection
2. **File System Optimization**: Add parallel directory traversal with rayon
3. **Streaming Hashing**: Stream large file hashing to reduce memory usage

### Phase 2: Benchmarking (10.3)

1. Create benchmarks for each operation
2. Measure baseline performance
3. Identify actual bottlenecks

### Phase 3: Targeted Optimization (10.4)

1. Apply optimizations based on benchmark results
2. Re-benchmark to verify improvements
3. Document performance characteristics

## Implementation Considerations

### Snapshot Caching

- Use `std::sync::Mutex<HashMap>` for thread-safe caching
- Cache key: snapshot file path + modification time
- Cache value: parsed snapshot content
- Invalidation: Check file modification time on each access

### File System Optimization

- Use `rayon::fs::read_dir` for parallel directory traversal
- Limit parallelism to avoid excessive thread spawning
- Maintain consistent ordering after parallel collection

### Normalization Optimization

- Use `OnceLock` for lazy regex compilation (already available)
- Consider rule ordering based on frequency
- Profile to determine if parallel application is beneficial

### Comparison Optimization

- Leverage `insta` built-in diff caching
- Use `similar` crate efficiently for large file comparison
- Consider streaming comparison for very large files

## Potential Risks and Mitigations

| Risk | Mitigation |
|------|-----------|
| Cache invalidation bugs | Comprehensive testing of cache invalidation logic |
| Parallel traversal race conditions | Use thread-safe data structures, test thoroughly |
| Memory bloat from caching | Implement cache size limits and eviction policies |
| Regex compilation overhead | Use OnceLock for lazy compilation |
| Benchmark noise | Run benchmarks multiple times, use statistical analysis |

## Sources and References

- Rust `rayon` crate: Parallel iterators
- Rust `regex` crate: Regex compilation and caching
- `insta` crate: Snapshot testing and diff generation
- `similar` crate: Efficient diff algorithms
- Rust `std::sync::OnceLock`: Lazy static initialization

## Conclusion

The current implementation is functional but has several optimization opportunities:

1. **Snapshot Caching**: Can significantly reduce I/O overhead
2. **Parallel Directory Traversal**: Can speed up file system snapshots
3. **Streaming Hashing**: Can reduce memory usage for large files
4. **Regex Compilation Caching**: Already available via OnceLock

The target of < 10% overhead is achievable with these optimizations. Benchmarking will be essential to identify which optimizations provide the most benefit.
