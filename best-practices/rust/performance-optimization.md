# Performance Optimization in Rust

## Overview

Performance optimization in Rust involves identifying bottlenecks, understanding trade-offs, and applying targeted improvements. Rust's zero-cost abstractions and compile-time guarantees provide a strong foundation, but careful design and profiling are essential for building fast applications. This guide covers profiling tools, allocation patterns, algorithmic optimization, compilation tuning, and benchmarking strategies.

## Key Concepts

- **Profiling**: Measuring where your program spends time
- **Flamegraph**: Visualization of CPU time distribution across functions
- **Allocation**: Memory allocation patterns and their performance impact
- **Benchmark**: Measuring performance improvements with statistical rigor
- **Optimization Level**: Compiler settings that trade compilation speed for runtime performance
- **Inlining**: Compiler decision to replace function calls with function bodies
- **Cache Locality**: Organizing data to maximize CPU cache hits
- **SIMD**: Single Instruction Multiple Data for data-parallel operations

## Profiling and Bottleneck Identification

### Using Flamegraph

Flamegraph visualizes where your program spends CPU time:

```bash
# Install flamegraph
cargo install flamegraph

# Generate flamegraph for your binary
cargo flamegraph --bin my_app

# Generate flamegraph for tests
cargo flamegraph --test my_test

# View the generated flamegraph.svg in a browser
```

**Interpreting Flamegraphs**:
- X-axis: Time spent (wider = more time)
- Y-axis: Call stack (higher = deeper in call stack)
- Color: Random (helps distinguish functions)
- Look for wide bars at the top (hot functions)

**Example Analysis**:

```rust
// ❌ Inefficient: Creates many allocations
fn process_data(items: Vec<String>) -> Vec<String> {
    items.iter()
        .map(|s| {
            let mut result = String::new();
            for c in s.chars() {
                result.push(c);
                result.push(' ');
            }
            result
        })
        .collect()
}

// ✅ Efficient: Pre-allocates capacity
fn process_data(items: Vec<String>) -> Vec<String> {
    items.iter()
        .map(|s| {
            let mut result = String::with_capacity(s.len() * 2);
            for c in s.chars() {
                result.push(c);
                result.push(' ');
            }
            result
        })
        .collect()
}
```

### Using Perf (Linux)

For detailed performance analysis on Linux:

```bash
# Record performance data
perf record ./target/release/my_app

# Generate report
perf report

# Generate flamegraph from perf data
perf script | stackcollapse-perf.pl | flamegraph.pl > flamegraph.svg
```

### Using Criterion for Benchmarking

Criterion provides statistical benchmarking:

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn fibonacci(n: u32) -> u32 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("fib 20", |b| b.iter(|| fibonacci(black_box(20))));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
```

Run benchmarks:

```bash
cargo bench
```

## Allocation Patterns and Optimization

### Avoiding Unnecessary Allocations

**Use References Instead of Cloning**:

```rust
// ❌ Unnecessary clone
fn process(data: Vec<String>) -> usize {
    let copy = data.clone();  // Expensive!
    copy.len()
}

// ✅ Use reference
fn process(data: &[String]) -> usize {
    data.len()
}
```

**Use `&str` Instead of `String`**:

```rust
// ❌ Allocates unnecessarily
fn greet(name: String) {
    println!("Hello, {}", name);
}

// ✅ Use reference
fn greet(name: &str) {
    println!("Hello, {}", name);
}
```

**Use `Cow<str>` for Conditional Cloning**:

```rust
use std::borrow::Cow;

// ✅ Only allocates when necessary
fn normalize(input: &str) -> Cow<str> {
    if input.contains(' ') {
        Cow::Owned(input.replace(' ', "_"))
    } else {
        Cow::Borrowed(input)
    }
}
```

### Pre-allocating Capacity

```rust
// ❌ Reallocates multiple times
let mut result = String::new();
for i in 0..1000 {
    result.push_str(&format!("Item {}\n", i));
}

// ✅ Pre-allocate capacity
let mut result = String::with_capacity(15000);  // Estimate needed capacity
for i in 0..1000 {
    result.push_str(&format!("Item {}\n", i));
}
```

### Arena Allocators

For bulk allocations, consider arena allocators:

```rust
use bumpalo::Bump;

fn process_many_items() {
    let arena = Bump::new();
    
    // All allocations use the arena
    let items: Vec<_> = (0..1000)
        .map(|i| arena.alloc(format!("Item {}", i)))
        .collect();
    
    // All memory freed when arena is dropped
}
```

## Algorithmic Optimization

### Choosing the Right Data Structure

```rust
// ❌ O(n) lookup
let mut items = Vec::new();
items.push("apple");
items.push("banana");
if items.contains(&"apple") {  // O(n) search
    println!("Found!");
}

// ✅ O(1) lookup
use std::collections::HashSet;
let mut items = HashSet::new();
items.insert("apple");
items.insert("banana");
if items.contains(&"apple") {  // O(1) search
    println!("Found!");
}
```

### Reducing Algorithmic Complexity

```rust
// ❌ O(n²) - nested loops
fn find_duplicates(items: &[i32]) -> Vec<i32> {
    let mut duplicates = Vec::new();
    for i in 0..items.len() {
        for j in (i + 1)..items.len() {
            if items[i] == items[j] {
                duplicates.push(items[i]);
            }
        }
    }
    duplicates
}

// ✅ O(n) - single pass with HashSet
fn find_duplicates(items: &[i32]) -> Vec<i32> {
    use std::collections::HashSet;
    let mut seen = HashSet::new();
    let mut duplicates = HashSet::new();
    
    for &item in items {
        if !seen.insert(item) {
            duplicates.insert(item);
        }
    }
    
    duplicates.into_iter().collect()
}
```

### Lazy Evaluation with Iterators

```rust
// ❌ Eager evaluation - processes all items
let result: Vec<_> = (0..1000000)
    .map(|x| x * 2)
    .filter(|x| x % 3 == 0)
    .collect();

// ✅ Lazy evaluation - stops early if needed
let result = (0..1000000)
    .map(|x| x * 2)
    .filter(|x| x % 3 == 0)
    .take(10);  // Only processes until 10 items found
```

## Compilation Optimization

### Release Profile Configuration

In `Cargo.toml`:

```toml
[profile.release]
opt-level = 3           # Maximum optimization
lto = true              # Link-time optimization (slower build, faster binary)
codegen-units = 1       # Single codegen unit (slower build, better optimization)
strip = true            # Strip symbols (smaller binary)

[profile.bench]
inherits = "release"
```

### Optimization Trade-offs

```toml
# Fast compilation, slower binary
[profile.dev]
opt-level = 0

# Balanced (default)
[profile.release]
opt-level = 3
lto = false
codegen-units = 16

# Maximum optimization (very slow build)
[profile.release-optimized]
inherits = "release"
lto = true
codegen-units = 1
```

### Inlining Hints

```rust
// ✅ Inline small hot functions
#[inline]
fn add(a: i32, b: i32) -> i32 {
    a + b
}

// ✅ Always inline (use sparingly)
#[inline(always)]
fn get_constant() -> i32 {
    42
}

// ✅ Never inline (for debugging)
#[inline(never)]
fn expensive_operation() {
    // ...
}
```

## Cache-Friendly Data Layout

### Struct Field Ordering

```rust
// ❌ Poor cache locality
struct DataPoint {
    id: u64,           // 8 bytes
    name: String,      // 24 bytes (pointer, capacity, length)
    value: f64,        // 8 bytes
    active: bool,      // 1 byte
    timestamp: u64,    // 8 bytes
}

// ✅ Better cache locality - group by size
struct DataPoint {
    id: u64,           // 8 bytes
    timestamp: u64,    // 8 bytes
    value: f64,        // 8 bytes
    active: bool,      // 1 byte
    name: String,      // 24 bytes (pointer, capacity, length)
}
```

### Avoiding False Sharing

```rust
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

// ❌ False sharing - counters on same cache line
struct Counters {
    counter1: AtomicUsize,
    counter2: AtomicUsize,
}

// ✅ Padding to prevent false sharing
struct Counters {
    counter1: AtomicUsize,
    _pad1: [u8; 56],  // Pad to cache line size (64 bytes)
    counter2: AtomicUsize,
    _pad2: [u8; 56],
}
```

## SIMD and Data-Parallel Operations

### Using SIMD for Vectorization

```rust
// ✅ SIMD operations for data-parallel work
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

fn sum_simd(data: &[f32]) -> f32 {
    unsafe {
        let mut sum = _mm_setzero_ps();
        let mut i = 0;
        
        // Process 4 floats at a time
        while i + 4 <= data.len() {
            let chunk = _mm_loadu_ps(&data[i]);
            sum = _mm_add_ps(sum, chunk);
            i += 4;
        }
        
        // Sum the 4 values in the SIMD register
        let mut result = [0.0; 4];
        _mm_storeu_ps(result.as_mut_ptr(), sum);
        result.iter().sum()
    }
}
```

## Benchmarking and Regression Detection

### Criterion Benchmarks with Comparisons

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};

fn benchmark_algorithms(c: &mut Criterion) {
    let mut group = c.benchmark_group("algorithms");
    
    for size in [100, 1000, 10000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            let data: Vec<i32> = (0..size).collect();
            b.iter(|| {
                // Your algorithm here
                data.iter().sum::<i32>()
            });
        });
    }
    
    group.finish();
}

criterion_group!(benches, benchmark_algorithms);
criterion_main!(benches);
```

### Baseline Comparisons

```bash
# Save baseline
cargo bench -- --save-baseline my_baseline

# Compare against baseline
cargo bench -- --baseline my_baseline
```

## Performance Checklist

- [ ] Profile with flamegraph to identify hot spots
- [ ] Measure with criterion for statistical rigor
- [ ] Avoid unnecessary allocations
- [ ] Use appropriate data structures
- [ ] Optimize algorithms (Big O analysis)
- [ ] Pre-allocate capacity when known
- [ ] Use references instead of cloning
- [ ] Consider cache locality
- [ ] Use release profile for benchmarking
- [ ] Enable LTO for final releases
- [ ] Verify improvements with benchmarks
- [ ] Document performance-critical code
- [ ] Consider SIMD for data-parallel work
- [ ] Profile on target hardware

## Common Pitfalls

- ❌ **Premature Optimization**: Profile first, optimize second
- ❌ **Ignoring Allocations**: Allocations are expensive in hot paths
- ❌ **Wrong Data Structures**: HashMap vs Vec vs BTreeMap have different performance
- ❌ **Benchmarking in Debug Mode**: Always use release mode
- ❌ **Ignoring Compiler Hints**: Use `#[inline]` appropriately
- ❌ **Not Measuring**: Always verify improvements with benchmarks

## Related Topics

- [Async/Await and Concurrency](./async-concurrency.md) - Concurrent performance
- [Modular Design](./modular-design.md) - Architectural performance
- [Security](./security.md) - Security vs performance trade-offs
- [Testing Strategies](../testing/rust/property-based-testing.md) - Performance testing

