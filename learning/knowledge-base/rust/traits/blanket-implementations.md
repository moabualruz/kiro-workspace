# Blanket Implementations

## Overview

Blanket implementations allow you to implement a trait for all types satisfying a condition. This powerful feature enables generic trait implementations that apply to entire families of types. This document explains how blanket implementations work, their benefits, and best practices.

## Key Concepts

- **Blanket Implementation**: A trait implementation for all types satisfying a condition
- **Generic Implementation**: Using generic parameters in trait implementations
- **Specialization**: Providing more specific implementations for particular types
- **Coherence**: Rust's rules preventing conflicting implementations

## Basic Blanket Implementations

### Simple Generic Implementation

```rust
// Implement Display for all types implementing Debug
impl<T: std::fmt::Debug> std::fmt::Display for T {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
```

This single implementation provides `Display` for all types that implement `Debug`.

### Multiple Trait Bounds

```rust
// Implement Serializable for all types implementing Clone and Debug
trait Serializable {
    fn serialize(&self) -> String;
}

impl<T: Clone + std::fmt::Debug> Serializable for T {
    fn serialize(&self) -> String {
        format!("{:?}", self)
    }
}
```

## Standard Library Examples

### Clone for Copy Types

```rust
// All Copy types automatically implement Clone
impl<T: Copy> Clone for T {
    fn clone(&self) -> Self {
        *self
    }
}
```

### From for Into

```rust
// Implement Into for all types implementing From
impl<T, U> Into<U> for T
where
    U: From<T>,
{
    fn into(self) -> U {
        U::from(self)
    }
}
```

### Iterator Adapters

```rust
// Implement IntoIterator for all references to iterables
impl<'a, T> IntoIterator for &'a Vec<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
```

## Practical Patterns

### Implementing Traits for Collections

```rust
trait Summable {
    fn sum(&self) -> i32;
}

// Implement for all iterables of integers
impl<T: IntoIterator<Item = i32>> Summable for T {
    fn sum(&self) -> i32 {
        self.into_iter().sum()
    }
}

let vec = vec![1, 2, 3];
println!("{}", vec.sum()); // 6
```

### Conditional Implementations

```rust
trait Printable {
    fn print(&self);
}

// Implement for all types implementing Display
impl<T: std::fmt::Display> Printable for T {
    fn print(&self) {
        println!("{}", self);
    }
}

// Implement for all types implementing Debug
impl<T: std::fmt::Debug> Printable for T {
    fn print(&self) {
        println!("{:?}", self);
    }
}
```

### Wrapper Types

```rust
trait Wrapped {
    type Inner;
    fn unwrap(&self) -> &Self::Inner;
}

// Implement for all Option types
impl<T> Wrapped for Option<T> {
    type Inner = T;
    
    fn unwrap(&self) -> &T {
        self.as_ref().unwrap()
    }
}

// Implement for all Result types
impl<T, E> Wrapped for Result<T, E> {
    type Inner = T;
    
    fn unwrap(&self) -> &T {
        self.as_ref().unwrap()
    }
}
```

## Coherence and Conflicts

### Coherence Rules

Rust's coherence rules prevent conflicting implementations:

```rust
// ✅ Allowed: blanket implementation
impl<T> MyTrait for T {}

// ❌ Not allowed: conflicts with blanket implementation
impl MyTrait for String {}

// ✅ Allowed: more specific than blanket
impl<T: Clone> MyTrait for T {}
impl MyTrait for String {} // More specific than Clone bound
```

### Avoiding Conflicts

```rust
// ❌ Conflicting implementations
impl<T> Trait1 for T {}
impl<T: Trait2> Trait1 for T {}

// ✅ Use different bounds
impl<T: Trait2> Trait1 for T {}
impl<T: Trait3> Trait1 for T {}

// ✅ Use negative trait bounds (unstable)
// impl<T> Trait1 for T where T: !Trait2 {}
```

## Specialization (Unstable)

Specialization allows more specific implementations to override blanket implementations:

```rust
#![feature(specialization)]

trait Process {
    fn process(&self) -> String;
}

// Blanket implementation
impl<T> Process for T {
    default fn process(&self) -> String {
        "generic".to_string()
    }
}

// Specialized implementation
impl Process for String {
    fn process(&self) -> String {
        format!("string: {}", self)
    }
}
```

Note: Specialization is unstable and requires a nightly compiler.

## Performance Implications

### Monomorphization

Blanket implementations are monomorphized at compile time:

```rust
impl<T: Clone> MyTrait for T {
    fn my_method(&self) {
        let cloned = self.clone();
        // ...
    }
}

// Compiler generates:
// impl MyTrait for String { ... }
// impl MyTrait for Vec<i32> { ... }
// impl MyTrait for i32 { ... }
// etc.
```

This can lead to code bloat if not careful.

### Compile Time

Blanket implementations can increase compile time:

```rust
// ✅ Specific implementation: fast compile
impl MyTrait for String { ... }

// ❌ Blanket implementation: slower compile
impl<T> MyTrait for T { ... }
```

## Common Patterns

### Implementing Traits for Smart Pointers

```rust
trait Drawable {
    fn draw(&self);
}

// Implement for all types implementing Drawable
impl<T: Drawable> Drawable for Box<T> {
    fn draw(&self) {
        (**self).draw();
    }
}

impl<T: Drawable> Drawable for std::rc::Rc<T> {
    fn draw(&self) {
        (**self).draw();
    }
}
```

### Implementing Traits for Containers

```rust
trait Container {
    type Item;
    fn is_empty(&self) -> bool;
}

impl<T> Container for Vec<T> {
    type Item = T;
    
    fn is_empty(&self) -> bool {
        Vec::is_empty(self)
    }
}

impl<T> Container for Option<T> {
    type Item = T;
    
    fn is_empty(&self) -> bool {
        self.is_none()
    }
}
```

### Implementing Traits for Function Types

```rust
trait Callable {
    fn call(&self);
}

impl<F: Fn()> Callable for F {
    fn call(&self) {
        self();
    }
}

let f = || println!("Hello");
f.call();
```

## Common Pitfalls

### ❌ Overly Broad Blanket Implementations

```rust
// ❌ Too broad: implements for everything
impl<T> MyTrait for T {
    fn my_method(&self) {
        // ...
    }
}

// ✅ More specific: only for types implementing a trait
impl<T: SomeTrait> MyTrait for T {
    fn my_method(&self) {
        // ...
    }
}
```

### ❌ Conflicting Implementations

```rust
// ❌ Conflicting
impl<T> Trait for T {}
impl<T: Clone> Trait for T {}

// ✅ Use different bounds
impl<T: Clone> Trait for T {}
impl<T: Copy> Trait for T {}
```

### ❌ Unexpected Behavior

```rust
// ❌ Surprising: Display implemented for all Debug types
impl<T: std::fmt::Debug> std::fmt::Display for T {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

// This might not be what users expect!
```

## Best Practices

1. **Be Specific**: Use trait bounds to limit the scope of blanket implementations
2. **Document Behavior**: Clearly document what blanket implementations do
3. **Avoid Surprises**: Don't implement traits in unexpected ways
4. **Consider Alternatives**: Sometimes explicit implementations are clearer
5. **Monitor Compile Time**: Watch for compile time regressions

## Related Topics

- [Trait System Fundamentals](./trait-system.md) - Core trait concepts
- [Trait Objects](./trait-objects.md) - Dynamic dispatch
- [Advanced Trait Patterns](./advanced-trait-patterns.md) - GATs and specialization
- [Generic Programming](../generics/generic-programming.md) - Generic types and functions
