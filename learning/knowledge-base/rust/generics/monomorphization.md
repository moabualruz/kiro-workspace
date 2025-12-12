# Monomorphization

## Overview

Monomorphization is Rust's compile-time specialization process that transforms generic code into concrete implementations for each type used. This document explains how monomorphization works, its performance implications, and strategies for managing code bloat.

## Key Concepts

- **Monomorphization**: Compile-time generation of concrete implementations from generic code
- **Code Bloat**: Increased binary size from multiple monomorphized copies
- **Specialization**: Providing optimized implementations for specific types
- **Generics Erasure**: Removing generic information at runtime (not used in Rust)

## How Monomorphization Works

### Basic Example

```rust
fn print_it<T: std::fmt::Display>(val: T) {
    println!("{}", val);
}

// Compiler generates:
// fn print_it_i32(val: i32) { println!("{}", val); }
// fn print_it_String(val: String) { println!("{}", val); }

print_it(42);           // Calls print_it_i32
print_it("hello");      // Calls print_it_String
```

### Struct Monomorphization

```rust
struct Point<T> {
    x: T,
    y: T,
}

// Compiler generates:
// struct Point_i32 { x: i32, y: i32 }
// struct Point_f64 { x: f64, y: f64 }

let int_point = Point { x: 1, y: 2 };
let float_point = Point { x: 1.0, y: 2.0 };
```

### Trait Bound Monomorphization

```rust
fn process<T: Clone>(val: T) -> T {
    val.clone()
}

// Compiler generates:
// fn process_i32(val: i32) -> i32 { val.clone() }
// fn process_String(val: String) -> String { val.clone() }

process(42);
process("hello".to_string());
```

## Performance Implications

### Zero-Cost Abstraction

Monomorphization enables zero-cost abstractions:

```rust
// Generic code
fn double<T: std::ops::Mul<Output = T> + From<i32>>(val: T) -> T {
    val * T::from(2)
}

// Monomorphized for i32:
// fn double_i32(val: i32) -> i32 {
//     val * 2
// }

// No runtime overhead compared to:
fn double_i32(val: i32) -> i32 {
    val * 2
}
```

### Inlining Opportunities

Monomorphization enables aggressive inlining:

```rust
#[inline]
fn add<T: std::ops::Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

// Compiler can inline the monomorphized version
let result = add(1, 2); // Likely inlined to: let result = 1 + 2;
```

## Code Bloat

### Binary Size Impact

```rust
// Generic function called with many types
fn process<T: Clone>(val: T) -> T {
    val.clone()
}

// If called with 100 different types, compiler generates 100 functions
// Each function is a separate copy in the binary

process(1i32);
process(1i64);
process(1u32);
// ... 97 more types
```

### Measuring Code Bloat

```bash
# Check binary size
ls -lh target/release/my_app

# Use cargo-bloat to analyze
cargo install cargo-bloat
cargo bloat --release
```

### Strategies to Reduce Bloat

1. **Use Trait Objects**: Replace generics with dynamic dispatch
2. **Extract Common Code**: Move non-generic code outside generic functions
3. **Use Concrete Types**: Avoid unnecessary generics
4. **Link-Time Optimization**: Enable LTO in Cargo.toml

```toml
[profile.release]
lto = true
codegen-units = 1
```

## Compile Time

### Monomorphization Overhead

Monomorphization increases compile time:

```rust
// Each type requires compilation
fn generic<T>(val: T) -> T {
    val
}

// Compile time increases with each new type used
generic(1i32);      // Compile generic_i32
generic(1i64);      // Compile generic_i64
generic(1u32);      // Compile generic_u32
// ...
```

### Incremental Compilation

Monomorphization affects incremental compilation:

```rust
// Changing generic function requires recompiling all monomorphized versions
fn generic<T>(val: T) -> T {
    val // Change here
}

// All uses must be recompiled:
// generic_i32, generic_i64, generic_u32, ...
```

## Specialization (Unstable)

Specialization allows more specific implementations to override generic ones:

```rust
#![feature(specialization)]

trait Process {
    fn process(&self) -> String;
}

// Generic implementation
impl<T> Process for T {
    default fn process(&self) -> String {
        "generic".to_string()
    }
}

// Specialized implementation for String
impl Process for String {
    fn process(&self) -> String {
        format!("string: {}", self)
    }
}

// Specialized implementation for i32
impl Process for i32 {
    fn process(&self) -> String {
        format!("number: {}", self)
    }
}
```

## Monomorphization Patterns

### Extracting Common Code

```rust
// ❌ Monomorphizes for each type
fn process<T: Clone>(val: T) -> T {
    println!("Processing...");
    let cloned = val.clone();
    println!("Done!");
    cloned
}

// ✅ Extract common code
fn process_impl<T: Clone>(val: T) -> T {
    let cloned = val.clone();
    cloned
}

fn process<T: Clone>(val: T) -> T {
    println!("Processing...");
    let result = process_impl(val);
    println!("Done!");
    result
}
```

### Using Trait Objects

```rust
// ❌ Monomorphizes for each type
fn process<T: Clone>(val: T) -> T {
    val.clone()
}

// ✅ Use trait objects to reduce monomorphization
fn process(val: &dyn Clone) -> Box<dyn Clone> {
    Box::new(val.clone())
}
```

### Concrete Wrapper Types

```rust
// ❌ Monomorphizes for each type
fn process<T>(val: T) -> T {
    val
}

// ✅ Use concrete wrapper
struct Wrapper {
    data: Vec<u8>,
}

fn process(val: Wrapper) -> Wrapper {
    val
}
```

## Visibility into Monomorphization

### Compiler Messages

```bash
# Monomorphization statistics
rustc --crate-type lib src/lib.rs -Z print-mono-items
```

### Analyzing Monomorphization

```rust
// Use cargo-expand to see monomorphized code
cargo install cargo-expand
cargo expand
```

## Common Pitfalls

### ❌ Unnecessary Generics

```rust
// ❌ Unnecessary: only used with i32
fn process<T>(val: T) -> T {
    val
}

// ✅ Use concrete type
fn process(val: i32) -> i32 {
    val
}
```

### ❌ Overly Generic Implementations

```rust
// ❌ Monomorphizes for every type
impl<T> MyTrait for T {
    fn method(&self) {}
}

// ✅ Use trait bounds
impl<T: SomeTrait> MyTrait for T {
    fn method(&self) {}
}
```

### ❌ Ignoring Code Bloat

```rust
// ❌ Creates many monomorphized copies
fn generic<T>(val: T) -> T {
    // Large implementation
    val
}

// ✅ Monitor and optimize
#[inline(never)]
fn generic<T>(val: T) -> T {
    // Large implementation
    val
}
```

## Best Practices

1. **Be Aware**: Understand that generics are monomorphized
2. **Monitor Size**: Use `cargo bloat` to track binary size
3. **Extract Common Code**: Move non-generic code outside generic functions
4. **Use Trait Objects**: When appropriate, use dynamic dispatch instead
5. **Profile**: Measure compile time and binary size impact
6. **Document**: Explain why generics are used

## Related Topics

- [Generic Programming](./generic-programming.md) - Generic types and functions
- [Specialization](./specialization.md) - Specialized implementations
- [Generic Constraints](./generic-constraints.md) - Trait bounds and where clauses
- [Trait Objects](../traits/trait-objects.md) - Dynamic dispatch
