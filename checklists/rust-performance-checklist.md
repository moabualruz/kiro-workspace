# Rust Performance Checklist

## Overview

This checklist ensures comprehensive performance optimization of Rust projects. Use this checklist to identify and address performance bottlenecks and optimization opportunities.

## Profiling & Measurement

- [ ] **Establish Performance Baseline**
  - Run: `cargo bench` (if benchmarks exist)
  - Verify: Baseline metrics are recorded
  - Check: Benchmarks are reproducible
  - Success Criteria: Baseline is established

- [ ] **Profile with Flamegraph**
  - Run: `cargo flamegraph --bin <binary>`
  - Verify: Flamegraph is generated
  - Check: Hot spots are identified
  - Success Criteria: Flamegraph shows performance profile

- [ ] **Profile with Perf** (Linux)
  - Run: `perf record ./target/release/<binary>`
  - Verify: Performance data is collected
  - Check: Hot functions are identified
  - Success Criteria: Perf profile is analyzed

- [ ] **Memory Profiling**
  - Run: `valgrind --tool=massif ./target/release/<binary>`
  - Verify: Memory usage is profiled
  - Check: Memory leaks are identified
  - Success Criteria: Memory profile is analyzed

- [ ] **Benchmark Critical Paths**
  - Verify: Benchmarks exist for hot paths
  - Check: Benchmarks are representative
  - Check: Benchmarks are stable
  - Success Criteria: Critical paths are benchmarked

## Compilation Optimization

- [ ] **Enable LTO in Release Build**
  - Verify: `lto = true` in Cargo.toml
  - Check: Release build uses LTO
  - Check: Build time is acceptable
  - Success Criteria: LTO is enabled

- [ ] **Optimize Codegen Units**
  - Verify: `codegen-units = 1` in Cargo.toml
  - Check: Release build uses single codegen unit
  - Check: Build time is acceptable
  - Success Criteria: Codegen units are optimized

- [ ] **Strip Debug Symbols**
  - Verify: `strip = true` in Cargo.toml
  - Check: Binary size is reduced
  - Check: Debugging is not needed
  - Success Criteria: Debug symbols are stripped

- [ ] **Optimize for Size** (if needed)
  - Verify: `opt-level = "z"` in Cargo.toml
  - Check: Binary size is minimized
  - Check: Performance is acceptable
  - Success Criteria: Size optimization is applied

- [ ] **Optimize for Speed**
  - Verify: `opt-level = 3` in Cargo.toml
  - Check: Release build is optimized
  - Check: Performance is maximized
  - Success Criteria: Speed optimization is applied

## Memory Optimization

- [ ] **Minimize Allocations**
  - Verify: No unnecessary allocations
  - Check: Reuse buffers where possible
  - Check: Use stack allocation for small data
  - Success Criteria: Allocations are minimized

- [ ] **Use Appropriate Data Structures**
  - Verify: Correct data structures for use case
  - Check: `Vec` for dynamic arrays
  - Check: `HashMap` for key-value pairs
  - Check: `BTreeMap` for ordered maps
  - Success Criteria: Data structures are optimal

- [ ] **Avoid Unnecessary Cloning**
  - Verify: No unnecessary `clone()` calls
  - Check: Use references where possible
  - Check: Use move semantics
  - Success Criteria: Cloning is minimized

- [ ] **Use Cow<T> for Conditional Cloning**
  - Verify: `Cow<T>` used where appropriate
  - Check: Avoids unnecessary allocations
  - Check: Provides flexibility
  - Success Criteria: Cow is used appropriately

- [ ] **Pool Objects** (if applicable)
  - Verify: Object pooling is implemented
  - Check: Reduces allocation overhead
  - Check: Improves cache locality
  - Success Criteria: Object pooling is in place

## Algorithm Optimization

- [ ] **Analyze Algorithm Complexity**
  - Verify: Time complexity is O(n) or better
  - Check: Space complexity is acceptable
  - Check: No unnecessary nested loops
  - Success Criteria: Algorithm complexity is optimal

- [ ] **Use Efficient Algorithms**
  - Verify: Sorting uses efficient algorithms
  - Check: Searching uses binary search where possible
  - Check: No redundant computations
  - Success Criteria: Algorithms are efficient

- [ ] **Cache Computation Results**
  - Verify: Expensive computations are cached
  - Check: Cache invalidation is correct
  - Check: Cache size is reasonable
  - Success Criteria: Caching is implemented

- [ ] **Lazy Evaluation**
  - Verify: Computations are deferred
  - Check: Only computed when needed
  - Check: Reduces unnecessary work
  - Success Criteria: Lazy evaluation is used

## Async/Await Optimization

- [ ] **No Blocking in Async Code**
  - Verify: No `std::thread::sleep()` in async
  - Check: Use `tokio::time::sleep()` instead
  - Check: No blocking I/O in async
  - Success Criteria: No blocking in async

- [ ] **Proper Task Spawning**
  - Verify: Tasks are spawned appropriately
  - Check: Not spawning too many tasks
  - Check: Task granularity is appropriate
  - Success Criteria: Task spawning is optimal

- [ ] **Efficient Channel Usage**
  - Verify: Channels are used correctly
  - Check: No unnecessary channel creation
  - Check: Channel capacity is appropriate
  - Success Criteria: Channel usage is efficient

- [ ] **Timeout Configuration**
  - Verify: Timeouts are set appropriately
  - Check: Not too short (false positives)
  - Check: Not too long (slow failure detection)
  - Success Criteria: Timeouts are configured

- [ ] **Concurrency Level Tuned**
  - Verify: Number of workers is appropriate
  - Check: Not too few (underutilization)
  - Check: Not too many (contention)
  - Success Criteria: Concurrency is tuned

## I/O Optimization

- [ ] **Buffered I/O**
  - Verify: Using `BufReader` and `BufWriter`
  - Check: Buffer size is appropriate
  - Check: Reduces system calls
  - Success Criteria: Buffered I/O is used

- [ ] **Batch Operations**
  - Verify: Operations are batched
  - Check: Reduces I/O overhead
  - Check: Improves throughput
  - Success Criteria: Batching is implemented

- [ ] **Async I/O**
  - Verify: Using async I/O where possible
  - Check: Not blocking on I/O
  - Check: Improves concurrency
  - Success Criteria: Async I/O is used

- [ ] **Memory-Mapped Files** (if applicable)
  - Verify: Using mmap for large files
  - Check: Improves performance
  - Check: Reduces memory usage
  - Success Criteria: Mmap is used appropriately

## String Optimization

- [ ] **Avoid String Allocations**
  - Verify: No unnecessary `String` allocations
  - Check: Use `&str` where possible
  - Check: Use `Cow<str>` for conditional allocation
  - Success Criteria: String allocations are minimized

- [ ] **String Interning** (if applicable)
  - Verify: Repeated strings are interned
  - Check: Reduces memory usage
  - Check: Improves comparison speed
  - Success Criteria: String interning is used

- [ ] **Efficient String Building**
  - Verify: Using `String::with_capacity()`
  - Check: Using `write!` macro
  - Check: Not concatenating in loops
  - Success Criteria: String building is efficient

## Vectorization & SIMD

- [ ] **Identify SIMD Opportunities**
  - Verify: Hot loops are analyzed
  - Check: Vectorizable operations identified
  - Check: SIMD benefits are significant
  - Success Criteria: SIMD opportunities identified

- [ ] **Use SIMD Libraries** (if applicable)
  - Verify: Using `packed_simd` or similar
  - Check: Significant performance improvement
  - Check: Portability is maintained
  - Success Criteria: SIMD is implemented

- [ ] **Compiler Vectorization**
  - Verify: Compiler can auto-vectorize
  - Check: Loop structure allows vectorization
  - Check: Data alignment is correct
  - Success Criteria: Compiler vectorization works

## Caching & Locality

- [ ] **Cache-Friendly Data Layout**
  - Verify: Hot data is together
  - Check: Reduces cache misses
  - Check: Improves memory bandwidth
  - Success Criteria: Data layout is cache-friendly

- [ ] **Prefetching** (if applicable)
  - Verify: Prefetch hints are used
  - Check: Reduces cache misses
  - Check: Improves performance
  - Success Criteria: Prefetching is implemented

- [ ] **Reduce Cache Misses**
  - Verify: Working set fits in cache
  - Check: Access patterns are sequential
  - Check: No false sharing
  - Success Criteria: Cache misses are minimized

## Dependency Optimization

- [ ] **Minimize Dependencies**
  - Verify: No unnecessary dependencies
  - Check: Each dependency is justified
  - Check: Reduces compile time
  - Success Criteria: Dependencies are minimal

- [ ] **Use Lightweight Alternatives**
  - Verify: Lightweight crates are preferred
  - Check: No bloated dependencies
  - Check: Reduces binary size
  - Success Criteria: Lightweight alternatives used

- [ ] **Feature Flags Optimized**
  - Verify: Only needed features enabled
  - Check: Reduces compile time
  - Check: Reduces binary size
  - Success Criteria: Feature flags are optimized

## Testing & Validation

- [ ] **Performance Regression Tests**
  - Verify: Benchmarks are in CI
  - Check: Regressions are detected
  - Check: Thresholds are appropriate
  - Success Criteria: Regression tests pass

- [ ] **Load Testing** (if applicable)
  - Run: `cargo bench` with high load
  - Verify: Performance under load
  - Check: No degradation
  - Success Criteria: Load testing passes

- [ ] **Stress Testing** (if applicable)
  - Verify: System handles stress
  - Check: No crashes or panics
  - Check: Graceful degradation
  - Success Criteria: Stress testing passes

## Documentation

- [ ] **Performance Characteristics Documented**
  - Verify: Time complexity documented
  - Check: Space complexity documented
  - Check: Assumptions documented
  - Success Criteria: Performance is documented

- [ ] **Optimization Decisions Documented**
  - Verify: Why optimizations were made
  - Check: Trade-offs are explained
  - Check: Benchmarks are referenced
  - Success Criteria: Decisions are documented

- [ ] **Performance Tips Documented**
  - Verify: Usage recommendations provided
  - Check: Configuration options documented
  - Check: Tuning guidance provided
  - Success Criteria: Tips are documented

## Related Documentation

- **Best Practices**: [best-practices/rust/performance-optimization.md](../../best-practices/rust/performance-optimization.md)
- **Rust Performance Book**: https://nnethercote.github.io/perf-book/
- **Flamegraph**: https://www.brendangregg.com/flamegraphs.html
- **Criterion.rs**: https://bheisler.github.io/criterion.rs/book/

## Notes

- Performance optimization is iterative - measure, optimize, repeat
- Profile before optimizing - don't guess where bottlenecks are
- Consider trade-offs between performance, readability, and maintainability
- Document performance-critical code
- Keep performance tests in CI to prevent regressions
