# Trait System Fundamentals

## Overview

Rust's trait system is the foundation of its approach to polymorphism and abstraction. Unlike traditional object-oriented languages that use inheritance hierarchies, Rust uses traits to define shared behavior that types can implement. This document provides a deep understanding of how traits work, their mechanics, and their role in Rust's type system.

## Key Concepts

- **Trait**: A collection of methods that define a set of behaviors
- **Trait Bound**: A constraint specifying which traits a generic type must implement
- **Trait Object**: A dynamically-dispatched reference to a type implementing a trait
- **Associated Type**: A type placeholder in a trait definition
- **Blanket Implementation**: A trait implementation for all types satisfying a condition
- **Coherence**: Rust's rule preventing conflicting trait implementations
- **Orphan Rule**: Restriction on where trait implementations can be defined

## Trait Basics

### Defining Traits

A trait defines a set of methods that types can implement:

```rust
trait Animal {
    fn speak(&self) -> String;
    fn move_around(&mut self);
}
```

Traits can include:
- Required methods (no implementation)
- Provided methods (with default implementation)
- Associated types
- Associated constants

### Implementing Traits

Types implement traits by providing implementations for all required methods:

```rust
struct Dog;

impl Animal for Dog {
    fn speak(&self) -> String {
        "Woof!".to_string()
    }
    
    fn move_around(&mut self) {
        println!("Dog runs around");
    }
}
```

### Trait Bounds

Trait bounds constrain generic types to only those implementing specific traits:

```rust
fn make_sound<T: Animal>(animal: &T) {
    println!("{}", animal.speak());
}

// Multiple bounds
fn process<T: Animal + Clone>(animal: T) {
    let cloned = animal.clone();
    // ...
}

// Where clause syntax
fn process_where<T>(animal: T)
where
    T: Animal + Clone,
{
    // ...
}
```

## Trait Mechanics

### Method Resolution

When calling a method on a type, Rust searches for implementations in this order:

1. Direct implementation on the type
2. Trait implementations in scope
3. Blanket implementations
4. Deref coercions

```rust
trait Drawable {
    fn draw(&self);
}

impl Drawable for String {
    fn draw(&self) {
        println!("Drawing: {}", self);
    }
}

let s = String::from("Hello");
s.draw(); // Calls Drawable::draw
```

### Trait Coherence

Rust's coherence rules prevent conflicting implementations:

```rust
// ✅ Allowed: implementing local trait for local type
trait MyTrait {}
struct MyType;
impl MyTrait for MyType {}

// ✅ Allowed: implementing external trait for local type
impl std::fmt::Display for MyType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "MyType")
    }
}

// ❌ Not allowed: implementing external trait for external type
// impl std::fmt::Display for String { ... }
```

### The Orphan Rule

You can only implement a trait if:
- The trait is local to your crate, OR
- The type is local to your crate

This prevents conflicting implementations across crates.

## Associated Types

Associated types are type placeholders in traits:

```rust
trait Iterator {
    type Item;
    
    fn next(&mut self) -> Option<Self::Item>;
}

impl Iterator for Vec<i32> {
    type Item = i32;
    
    fn next(&mut self) -> Option<i32> {
        // ...
    }
}
```

Associated types are more flexible than generic parameters:

```rust
// With associated types: one implementation per type
trait Container {
    type Item;
    fn get(&self) -> Self::Item;
}

// With generics: multiple implementations possible
trait Container2<T> {
    fn get(&self) -> T;
}
```

## Trait Objects

Trait objects enable dynamic dispatch:

```rust
trait Animal {
    fn speak(&self) -> String;
}

let animals: Vec<Box<dyn Animal>> = vec![
    Box::new(Dog),
    Box::new(Cat),
];

for animal in animals {
    println!("{}", animal.speak());
}
```

Trait objects require:
- The trait to be object-safe (no generic methods, no `Self` in return types)
- Dynamic dispatch (runtime method lookup)
- Heap allocation (trait objects are unsized)

## Supertrait Relationships

Traits can require other traits to be implemented:

```rust
trait Drawable {
    fn draw(&self);
}

trait Movable: Drawable {
    fn move_to(&mut self, x: i32, y: i32);
}

// Types implementing Movable must also implement Drawable
impl Movable for Circle {
    fn move_to(&mut self, x: i32, y: i32) {
        // ...
    }
}

impl Drawable for Circle {
    fn draw(&self) {
        // ...
    }
}
```

## Blanket Implementations

Blanket implementations provide trait implementations for all types satisfying a condition:

```rust
// Implement Display for all types implementing Debug
impl<T: std::fmt::Debug> std::fmt::Display for T {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

// Implement Clone for all types implementing Copy
impl<T: Copy> Clone for T {
    fn clone(&self) -> Self {
        *self
    }
}
```

Blanket implementations are powerful but can make code harder to understand. Use them carefully.

## Trait Bounds in Practice

### Single Bound

```rust
fn print_it<T: std::fmt::Display>(val: T) {
    println!("{}", val);
}
```

### Multiple Bounds

```rust
fn process<T: Clone + std::fmt::Debug>(val: T) {
    let cloned = val.clone();
    println!("{:?}", cloned);
}
```

### Bound on Associated Types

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

### Higher-Ranked Trait Bounds

```rust
// Function that works with any lifetime
fn call_on_ref<F>(f: F)
where
    F: for<'a> Fn(&'a str),
{
    f("hello");
}
```

## Common Pitfalls

### ❌ Forgetting Trait Bounds

```rust
// ❌ Won't compile: T might not implement Clone
fn duplicate<T>(val: T) -> (T, T) {
    (val.clone(), val.clone())
}

// ✅ Correct: Add Clone bound
fn duplicate<T: Clone>(val: T) -> (T, T) {
    (val.clone(), val.clone())
}
```

### ❌ Conflicting Implementations

```rust
// ❌ Conflicting implementations
impl<T> MyTrait for T {}
impl MyTrait for String {}

// ✅ Use more specific bounds
impl<T: SomeTrait> MyTrait for T {}
impl MyTrait for String {}
```

### ❌ Object Safety Violations

```rust
// ❌ Not object-safe: generic method
trait NotObjectSafe {
    fn generic_method<T>(&self, val: T);
}

// ❌ Not object-safe: returns Self
trait AlsoNotObjectSafe {
    fn create() -> Self;
}

// ✅ Object-safe
trait ObjectSafe {
    fn method(&self);
}
```

## Related Topics

- [Trait Objects](./trait-objects.md) - Dynamic dispatch with trait objects
- [Blanket Implementations](./blanket-implementations.md) - Generic trait implementations
- [Advanced Trait Patterns](./advanced-trait-patterns.md) - GATs and specialization
- [Trait-Based Design](../oop-vs-traits/trait-based-polymorphism.md) - Using traits for polymorphism
