# Performance Profiling in Rust

## Overview

Performance profiling identifies bottlenecks and optimization opportunities. This guide covers CPU profiling with flamegraph, memory profiling with DHAT, benchmarking with criterion and divan, and interpreting profiling results.

## Key Concepts

- **Flamegraph**: Visualization of CPU time distribution
- **Profiling**: Measuring program performance
- **Benchmarking**: Comparing performance across versions
- **Hotspots**: Functions consuming most CPU time
- **Allocation Profiling**: Tracking memory allocations

## CPU Profiling with Flamegraph

### Installation

Install flamegraph tools:

```bash
# Install cargo-flamegraph
cargo install flamegraph

# On Linux, ensure perf is available
sudo apt-get install linux-tools-generic
```

### Generating Flamegraphs

Create a flamegraph:

```bash
# Generate flamegraph for release build
cargo flamegraph --release

# Generate with custom options
cargo flamegraph --release -- --arg1 --arg2

# Generate for specific binary
cargo flamegraph --bin my_binary --release
```

### Interpreting Flamegraphs

Understanding the visualization:

- **X-axis**: Time spent (wider = more time)
- **Y-axis**: Call stack depth
- **Color**: Random (helps distinguish functions)
- **Width**: Proportional to CPU time

### Reading Flamegraphs

```
┌─────────────────────────────────────────────────────┐
│                    main                             │
├─────────────────────────────────────────────────────┤
│         process_data (60%)    │  io_wait (40%)      │
├──────────────────────────────┼────────────────────┤
│ parse (30%) │ compute (30%)  │ read (20%) │ write  │
└──────────────────────────────┴────────────────────┘
```

### Optimization Workflow

1. Generate flamegraph
2. Identify hotspots (wide bars)
3. Optimize hottest functions
4. Regenerate to verify improvement

## Memory Profiling with DHAT

### Installation

Install DHAT:

```bash
# DHAT is part of Valgrind
sudo apt-get install valgrind
```

### Running DHAT

Profile memory usage:

```bash
# Profile memory allocations
valgrind --tool=dhat ./target/release/app

# Generate output file
DHAT_OUT_FILE=dhat.out valgrind --tool=dhat ./target/release/app
```

### Analyzing Results

View DHAT output:

```bash
# View in terminal
dhat_view.py dhat.out

# Or use web viewer
dhat_view.py --html dhat.out
```

### Memory Profiling Patterns

Track allocations:

```rust
use std::alloc::{GlobalAlloc, Layout};
use std::sync::atomic::{AtomicUsize, Ordering};

struct TrackingAllocator;

static ALLOCATED: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATED.fetch_add(layout.size(), Ordering::Relaxed);
        std::alloc::System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        ALLOCATED.fetch_sub(layout.size(), Ordering::Relaxed);
        std::alloc::System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static GLOBAL: TrackingAllocator = TrackingAllocator;
```

## Benchmarking with Criterion

### Installation

Add criterion to `Cargo.toml`:

```toml
[dev-dependencies]
criterion = { version = "0.5", features = ["html_reports"] }

[[bench]]
name = "my_benchmark"
harness = false
```

### Writing Benchmarks

Create `benches/my_benchmark.rs`:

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
    c.bench_function("fib 20", |b| {
        b.iter(|| fibonacci(black_box(20)))
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
```

### Running Benchmarks

Execute benchmarks:

```bash
# Run benchmarks
cargo bench

# Run specific benchmark
cargo bench -- fib

# Generate HTML report
cargo bench -- --verbose
```

### Interpreting Results

Criterion output shows:

- **Time**: Average execution time
- **Std Dev**: Standard deviation
- **Throughput**: Operations per second
- **Comparison**: vs previous runs

## Benchmarking with Divan

### Installation

Add divan to `Cargo.toml`:

```toml
[dev-dependencies]
divan = "0.1"

[[bench]]
name = "my_benchmark"
harness = false
```

### Writing Benchmarks

Create `benches/my_benchmark.rs`:

```rust
fn fibonacci(n: u32) -> u32 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

#[divan::bench]
fn bench_fibonacci(bencher: divan::Bencher) {
    bencher.bench_local(|| {
        fibonacci(divan::black_box(20))
    });
}

fn main() {
    divan::main();
}
```

### Running Divan Benchmarks

Execute benchmarks:

```bash
# Run benchmarks
cargo bench

# Run with specific options
cargo bench -- --sample-count 1000
```

## Profiling Patterns

### Identifying Hotspots

Find performance bottlenecks:

```rust
use std::time::Instant;

fn profile_function() {
    let start = Instant::now();

    // Function to profile
    expensive_operation();

    let elapsed = start.elapsed();
    println!("Time: {:?}", elapsed);
}
```

### Comparing Implementations

Benchmark different approaches:

```rust
#[divan::bench]
fn bench_vec_allocation(bencher: divan::Bencher) {
    bencher.bench_local(|| {
        let mut v = Vec::new();
        for i in 0..1000 {
            v.push(i);
        }
    });
}

#[divan::bench]
fn bench_vec_with_capacity(bencher: divan::Bencher) {
    bencher.bench_local(|| {
        let mut v = Vec::with_capacity(1000);
        for i in 0..1000 {
            v.push(i);
        }
    });
}
```

### Async Profiling

Profile async operations:

```rust
#[divan::bench]
async fn bench_async_operation(bencher: divan::Bencher) {
    bencher.bench_local(|| async {
        async_operation().await
    }).await;
}
```

## Optimization Techniques

### Reducing Allocations

Minimize memory allocations:

```rust
// ❌ Allocates every iteration
for _ in 0..1000 {
    let v = vec![1, 2, 3];
}

// ✅ Reuse allocation
let mut v = vec![1, 2, 3];
for _ in 0..1000 {
    v.clear();
    // Use v
}
```

### Inlining

Control function inlining:

```rust
// Force inline
#[inline]
fn small_function() {
    // Small function
}

// Prevent inline
#[inline(never)]
fn large_function() {
    // Large function
}
```

### SIMD Optimization

Use SIMD for vectorization:

```rust
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

fn simd_sum(data: &[f32]) -> f32 {
    // SIMD implementation
    data.iter().sum()
}
```

## Best Practices

### Profiling Strategy

1. **Measure First**: Profile before optimizing
2. **Focus on Hotspots**: Optimize functions using most time
3. **Verify Improvements**: Benchmark after optimization
4. **Avoid Premature Optimization**: Profile real workloads

### Benchmark Design

- Use `black_box()` to prevent compiler optimizations
- Run multiple iterations
- Measure realistic workloads
- Compare against baseline

### Interpretation

- Look for unexpected patterns
- Consider cache effects
- Account for system load
- Verify with multiple runs

## Common Issues

### Flamegraph Not Generated

Ensure perf is available:

```bash
# Check perf
perf --version

# Install if needed
sudo apt-get install linux-tools-generic
```

### Benchmark Variance

Reduce variance:

```rust
// Increase sample count
cargo bench -- --sample-count 1000

// Run on quiet system
# Close other applications
```

### Misleading Results

Avoid optimization:

```rust
// ✅ Correct - prevents optimization
criterion.bench_function("test", |b| {
    b.iter(|| black_box(expensive_operation()))
});

// ❌ Wrong - compiler optimizes away
criterion.bench_function("test", |b| {
    b.iter(|| expensive_operation())
});
```

## Related Topics

- **[Debugging Workflows](./debugging-workflows.md)** - Debugging techniques
- **[Structured Logging](./structured-logging.md)** - Logging framework
- **[Observability Setup](./observability-setup.md)** - Complete setup

## Resources

- [Flamegraph](https://www.brendangregg.com/flamegraphs.html)
- [Criterion Documentation](https://docs.rs/criterion)
- [Divan Documentation](https://docs.rs/divan)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)

