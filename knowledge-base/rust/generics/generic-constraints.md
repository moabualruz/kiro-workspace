# Generic Constraints

## Overview

Generic constraints (trait bounds and where clauses) specify what operations can be performed on generic types. This document explains how to write effective constraints and best practices for using them.

## Key Concepts

- **Trait Bound**: A constraint specifying which traits a generic type must implement
- **Where Clause**: An alternative syntax for expressing trait bounds
- **Associated Type Bounds**: Constraints on associated types
- **Lifetime Bounds**: Constraints on lifetimes
- **Implied Bounds**: Bounds inferred from trait definitions

## Trait Bounds

### Single Trait Bound

```rust
fn print_it<T: std::fmt::Display>(val: T) {
    println!("{}", val);
}

// Usage
print_it(42);
print_it("hello");
```

### Multiple Trait Bounds

```rust
fn process<T: Clone + std::fmt::Debug>(val: T) {
    let cloned = val.clone();
    println!("{:?}", cloned);
}

// Usage
process(42);
process("hello".to_string());
```

### Trait Bounds on Structs

```rust
struct Container<T: Clone> {
    value: T,
}

impl<T: Clone> Container<T> {
    fn duplicate(&self) -> (T, T) {
        (self.value.clone(), self.value.clone())
    }
}
```

## Where Clauses

### Basic Where Clause

```rust
// Equivalent to: fn process<T: Clone + Debug>(val: T)
fn process<T>(val: T)
where
    T: Clone + std::fmt::Debug,
{
    let cloned = val.clone();
    println!("{:?}", cloned);
}
```

### Complex Where Clauses

```rust
fn process<T, U>(first: T, second: U)
where
    T: Clone + std::fmt::Debug,
    U: Clone + std::fmt::Display,
{
    // ...
}
```

### Where Clauses on Associated Types

```rust
fn process_iter<I>(iter: I)
where
    I: Iterator,
    I::Item: std::fmt::Display,
{
    for item in iter {
        println!("{}", item);
    }
}
```

### Where Clauses on Lifetimes

```rust
fn longest<'a, T>(x: &'a T, y: &'a T) -> &'a T
where
    T: std::fmt::Display,
{
    if format!("{}", x).len() > format!("{}", y).len() {
        x
    } else {
        y
    }
}
```

## Constraint Patterns

### Requiring Clone

```rust
fn duplicate<T: Clone>(val: T) -> (T, T) {
    (val.clone(), val.clone())
}
```

### Requiring Display

```rust
fn print_it<T: std::fmt::Display>(val: T) {
    println!("{}", val);
}
```

### Requiring Debug

```rust
fn debug_print<T: std::fmt::Debug>(val: T) {
    println!("{:?}", val);
}
```

### Requiring Default

```rust
fn create_default<T: Default>() -> T {
    T::default()
}
```

### Requiring Sized

```rust
// Explicit Sized bound (usually implicit)
fn process<T: Sized>(val: T) {
    // ...
}

// Relaxing Sized bound
fn process<T: ?Sized>(val: &T) {
    // ...
}
```

## Associated Type Constraints

### Constraining Associated Types

```rust
fn process_iter<I>(iter: I)
where
    I: Iterator,
    I::Item: std::fmt::Display,
{
    for item in iter {
        println!("{}", item);
    }
}

// Usage
let vec = vec![1, 2, 3];
process_iter(vec.iter());
```

### Multiple Associated Type Constraints

```rust
fn process<T>(val: T)
where
    T: Iterator,
    T::Item: Clone + std::fmt::Debug,
{
    // ...
}
```

## Lifetime Constraints

### Lifetime Bounds

```rust
// T must live at least as long as 'a
fn process<'a, T: 'a>(val: &'a T) {
    // ...
}

// T must live as long as 'static
fn process<T: 'static>(val: T) {
    // ...
}
```

### Lifetime Bounds on Traits

```rust
trait Handler<'a> {
    fn handle(&self, data: &'a str);
}

impl<'a> Handler<'a> for MyHandler {
    fn handle(&self, data: &'a str) {
        println!("{}", data);
    }
}
```

## Higher-Ranked Trait Bounds (HRTBs)

### Basic HRTB

```rust
// Function that works with any lifetime
fn call_on_ref<F>(f: F)
where
    F: for<'a> Fn(&'a str),
{
    f("hello");
    f("world");
}

// Usage
let print = |s: &str| println!("{}", s);
call_on_ref(print);
```

### HRTB with Traits

```rust
trait Processor {
    fn process(&self, data: &str);
}

fn apply<P>(processor: &P)
where
    P: for<'a> Processor,
{
    processor.process("hello");
}
```

## Implied Bounds

### Bounds Inferred from Trait Definitions

```rust
trait Container {
    type Item: Clone;
    
    fn get(&self) -> Self::Item;
}

// The bound `Self::Item: Clone` is implied
fn clone_item<C: Container>(container: &C) -> C::Item {
    container.get().clone()
}
```

## Constraint Composition

### Combining Constraints

```rust
fn process<T>(val: T)
where
    T: Clone + std::fmt::Debug + Send + Sync,
{
    // ...
}

// Using trait aliases (unstable)
trait Processable = Clone + std::fmt::Debug + Send + Sync;

fn process<T: Processable>(val: T) {
    // ...
}
```

### Conditional Constraints

```rust
fn process<T, U>(first: T, second: U)
where
    T: Clone,
    U: Clone,
    T: std::fmt::Display,
    U: std::fmt::Debug,
{
    // ...
}
```

## Common Patterns

### Requiring Specific Operations

```rust
// Require addition
fn add<T: std::ops::Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

// Require multiplication
fn multiply<T: std::ops::Mul<Output = T>>(a: T, b: T) -> T {
    a * b
}

// Require comparison
fn max<T: std::cmp::Ord>(a: T, b: T) -> T {
    if a > b { a } else { b }
}
```

### Requiring Conversion

```rust
fn convert<T: Into<String>>(val: T) -> String {
    val.into()
}

fn convert_from<T: From<i32>>(val: i32) -> T {
    T::from(val)
}
```

### Requiring Iteration

```rust
fn sum_all<I>(iter: I) -> i32
where
    I: IntoIterator<Item = i32>,
{
    iter.into_iter().sum()
}
```

## Best Practices

### ✅ Be Specific

```rust
// ✅ Only require what you need
fn process<T: Clone>(val: T) -> T {
    val.clone()
}

// ❌ Overly restrictive
fn process<T: Clone + std::fmt::Debug + Send + Sync>(val: T) -> T {
    val.clone()
}
```

### ✅ Use Where Clauses for Clarity

```rust
// ✅ Clear and readable
fn process<T, U>(first: T, second: U)
where
    T: Clone + std::fmt::Debug,
    U: Clone + std::fmt::Display,
{
    // ...
}

// ❌ Hard to read
fn process<T: Clone + std::fmt::Debug, U: Clone + std::fmt::Display>(first: T, second: U) {
    // ...
}
```

### ✅ Document Constraints

```rust
/// Processes a value that can be cloned and displayed.
///
/// # Constraints
/// - `T` must implement `Clone` for duplication
/// - `T` must implement `Display` for output
fn process<T: Clone + std::fmt::Display>(val: T) {
    // ...
}
```

## Common Pitfalls

### ❌ Forgetting Trait Bounds

```rust
// ❌ Won't compile: T might not implement Clone
fn duplicate<T>(val: T) -> (T, T) {
    (val.clone(), val.clone())
}

// ✅ Add Clone bound
fn duplicate<T: Clone>(val: T) -> (T, T) {
    (val.clone(), val.clone())
}
```

### ❌ Overly Restrictive Bounds

```rust
// ❌ Too restrictive
fn process<T: Clone + std::fmt::Debug + Send + Sync + 'static>(val: T) {
    let cloned = val.clone();
}

// ✅ Only require Clone
fn process<T: Clone>(val: T) {
    let cloned = val.clone();
}
```

### ❌ Conflicting Constraints

```rust
// ❌ Conflicting constraints
fn process<T>(val: T)
where
    T: Clone,
    T: !Clone,  // Negative bounds are unstable
{
    // ...
}
```

## Related Topics

- [Generic Programming](./generic-programming.md) - Generic types and functions
- [Monomorphization](./monomorphization.md) - Compile-time specialization
- [Specialization](./specialization.md) - Specialized implementations
- [Trait System Fundamentals](../traits/trait-system.md) - Core trait concepts
