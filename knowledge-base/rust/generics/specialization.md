# Specialization

## Overview

Specialization allows you to provide more specific implementations of generic code that override the generic implementation. This document explains specialization, its current status in Rust, and patterns for working with it.

## Key Concepts

- **Specialization**: Providing specialized implementations for specific types
- **Default Implementation**: Generic implementation that can be overridden
- **Specialization Hierarchy**: More specific implementations override less specific ones
- **Coherence**: Rust's rules preventing conflicting implementations

## Current Status

Specialization is an **unstable feature** that requires nightly Rust:

```rust
#![feature(specialization)]
```

It is not available in stable Rust and may change before stabilization.

## Basic Specialization

### Simple Specialization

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

// Usage
println!("{}", "hello".process());  // "string: hello"
println!("{}", 42.process());       // "number: 42"
println!("{}", vec![1, 2].process()); // "generic"
```

### Specialization with Trait Bounds

```rust
#![feature(specialization)]

trait Optimize {
    fn optimize(&self) -> String;
}

// Generic implementation
impl<T> Optimize for T {
    default fn optimize(&self) -> String {
        "generic optimization".to_string()
    }
}

// Specialized for Clone types
impl<T: Clone> Optimize for T {
    default fn optimize(&self) -> String {
        "clone optimization".to_string()
    }
}

// Specialized for String
impl Optimize for String {
    fn optimize(&self) -> String {
        "string optimization".to_string()
    }
}
```

## Specialization Patterns

### Performance Optimization

```rust
#![feature(specialization)]

trait Sum {
    fn sum(&self) -> i32;
}

// Generic implementation
impl<T: IntoIterator<Item = i32>> Sum for T {
    default fn sum(&self) -> i32 {
        self.into_iter().sum()
    }
}

// Specialized for Vec (can use direct indexing)
impl Sum for Vec<i32> {
    fn sum(&self) -> i32 {
        self.iter().sum()
    }
}
```

### Type-Specific Behavior

```rust
#![feature(specialization)]

trait Display {
    fn display(&self) -> String;
}

// Generic implementation
impl<T: std::fmt::Debug> Display for T {
    default fn display(&self) -> String {
        format!("{:?}", self)
    }
}

// Specialized for String
impl Display for String {
    fn display(&self) -> String {
        self.clone()
    }
}

// Specialized for numbers
impl Display for i32 {
    fn display(&self) -> String {
        self.to_string()
    }
}
```

## Specialization Hierarchy

### Multiple Levels of Specialization

```rust
#![feature(specialization)]

trait Process {
    fn process(&self) -> String;
}

// Level 1: Generic
impl<T> Process for T {
    default fn process(&self) -> String {
        "level 1: generic".to_string()
    }
}

// Level 2: Clone types
impl<T: Clone> Process for T {
    default fn process(&self) -> String {
        "level 2: clone".to_string()
    }
}

// Level 3: Copy types
impl<T: Copy> Process for T {
    default fn process(&self) -> String {
        "level 3: copy".to_string()
    }
}

// Level 4: Specific type
impl Process for String {
    fn process(&self) -> String {
        "level 4: string".to_string()
    }
}
```

## Limitations and Concerns

### Coherence Issues

Specialization can create coherence problems:

```rust
#![feature(specialization)]

trait Trait {}

// Generic implementation
impl<T> Trait for T {}

// Specialized implementation
impl<T: Clone> Trait for T {}

// Problem: What if a type implements both?
// The compiler must choose which implementation to use
```

### Soundness Issues

Specialization can lead to unsoundness if not careful:

```rust
#![feature(specialization)]

trait Specialize {
    fn get_type(&self) -> &'static str;
}

// Generic implementation
impl<T> Specialize for T {
    default fn get_type(&self) -> &'static str {
        "generic"
    }
}

// Specialized implementation
impl<T: Clone> Specialize for T {
    fn get_type(&self) -> &'static str {
        "clone"
    }
}

// This can lead to type confusion if not handled carefully
```

## Alternatives to Specialization

### Using Trait Bounds

```rust
// Instead of specialization, use trait bounds
trait Process {
    fn process(&self) -> String;
}

impl<T> Process for T {
    fn process(&self) -> String {
        "generic".to_string()
    }
}

impl<T: Clone> Process for T {
    fn process(&self) -> String {
        "clone".to_string()
    }
}
```

### Using Separate Traits

```rust
// Define separate traits for different behaviors
trait GenericProcess {
    fn process(&self) -> String;
}

trait OptimizedProcess {
    fn process_optimized(&self) -> String;
}

impl<T> GenericProcess for T {
    fn process(&self) -> String {
        "generic".to_string()
    }
}

impl OptimizedProcess for String {
    fn process_optimized(&self) -> String {
        "optimized".to_string()
    }
}
```

### Using Enums

```rust
// Use enums to represent different types
enum Value {
    String(String),
    Number(i32),
    Generic(Box<dyn std::any::Any>),
}

impl Value {
    fn process(&self) -> String {
        match self {
            Value::String(s) => format!("string: {}", s),
            Value::Number(n) => format!("number: {}", n),
            Value::Generic(_) => "generic".to_string(),
        }
    }
}
```

## Common Pitfalls

### ❌ Relying on Unstable Features

```rust
// ❌ Don't rely on specialization in production code
#![feature(specialization)]

trait Process {
    fn process(&self) -> String;
}

impl<T> Process for T {
    default fn process(&self) -> String {
        "generic".to_string()
    }
}

// ✅ Use stable alternatives
trait Process {
    fn process(&self) -> String;
}

impl<T> Process for T {
    fn process(&self) -> String {
        "generic".to_string()
    }
}
```

### ❌ Overcomplicating Code

```rust
// ❌ Specialization can make code hard to understand
#![feature(specialization)]

impl<T> Trait for T { default fn method(&self) {} }
impl<T: Clone> Trait for T { default fn method(&self) {} }
impl<T: Copy> Trait for T { fn method(&self) {} }
impl Trait for String { fn method(&self) {} }

// ✅ Use simpler approaches
impl<T> Trait for T { fn method(&self) {} }
impl Trait for String { fn method(&self) {} }
```

## Best Practices

1. **Avoid in Production**: Don't rely on specialization in production code
2. **Use Alternatives**: Prefer stable alternatives like trait bounds
3. **Document Carefully**: If you use specialization, document the behavior clearly
4. **Test Thoroughly**: Specialization can have subtle bugs
5. **Monitor Stabilization**: Keep track of specialization's progress toward stabilization

## Related Topics

- [Generic Programming](./generic-programming.md) - Generic types and functions
- [Monomorphization](./monomorphization.md) - Compile-time specialization
- [Generic Constraints](./generic-constraints.md) - Trait bounds and where clauses
- [Trait System Fundamentals](../traits/trait-system.md) - Core trait concepts
