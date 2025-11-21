# Advanced Trait Patterns

## Overview

This document covers advanced trait patterns including Generic Associated Types (GATs), trait aliases, and other sophisticated trait techniques. These patterns enable powerful abstractions and flexible APIs.

## Key Concepts

- **Generic Associated Types (GATs)**: Associated types that can be generic
- **Trait Aliases**: Type aliases for trait bounds
- **Higher-Ranked Trait Bounds (HRTBs)**: Bounds that work with any lifetime
- **Implied Bounds**: Bounds inferred from trait definitions
- **Negative Trait Bounds**: Excluding types from implementations

## Generic Associated Types (GATs)

### Basic GATs

GATs allow associated types to be generic:

```rust
trait Container {
    type Item<'a>;
    
    fn get(&self) -> Self::Item<'_>;
}

struct StringContainer(String);

impl Container for StringContainer {
    type Item<'a> = &'a str;
    
    fn get(&self) -> Self::Item<'_> {
        &self.0
    }
}
```

### GATs with Multiple Parameters

```rust
trait Mapper {
    type Output<T>;
    
    fn map<T>(&self, val: T) -> Self::Output<T>;
}

struct DoubleMapper;

impl Mapper for DoubleMapper {
    type Output<T> = (T, T);
    
    fn map<T>(&self, val: T) -> Self::Output<T> {
        (val.clone(), val)
    }
}
```

### Practical GAT Example: Iterators

```rust
trait MyIterator {
    type Item<'a>;
    
    fn next(&mut self) -> Option<Self::Item<'_>>;
}

struct StringIterator {
    strings: Vec<String>,
    index: usize,
}

impl MyIterator for StringIterator {
    type Item<'a> = &'a str;
    
    fn next(&mut self) -> Option<Self::Item<'_>> {
        if self.index < self.strings.len() {
            let result = &self.strings[self.index];
            self.index += 1;
            Some(result)
        } else {
            None
        }
    }
}
```

## Trait Aliases

Trait aliases simplify complex trait bounds:

```rust
// Without aliases: verbose
fn process<T>(val: T)
where
    T: Clone + std::fmt::Debug + std::fmt::Display + Send + Sync,
{
    // ...
}

// With aliases: clearer
trait Processable = Clone + std::fmt::Debug + std::fmt::Display + Send + Sync;

fn process<T: Processable>(val: T) {
    // ...
}
```

## Higher-Ranked Trait Bounds (HRTBs)

HRTBs work with any lifetime:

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

fn apply<P: for<'a> Processor>(processor: &P, data: &str) {
    processor.process(data);
}
```

## Implied Bounds

Implied bounds are automatically inferred from trait definitions:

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

## Negative Trait Bounds (Unstable)

Negative trait bounds exclude types from implementations:

```rust
#![feature(negative_impls)]

trait NotClone {}

impl<T> NotClone for T where T: !Clone {}

// This type doesn't implement Clone
struct NonCloneable;
impl !Clone for NonCloneable {}
```

## Trait Composition

### Combining Traits

```rust
trait Drawable {
    fn draw(&self);
}

trait Movable {
    fn move_to(&mut self, x: i32, y: i32);
}

trait GameObject: Drawable + Movable {
    fn update(&mut self);
}

struct Circle {
    x: i32,
    y: i32,
}

impl Drawable for Circle {
    fn draw(&self) {
        println!("Drawing circle at ({}, {})", self.x, self.y);
    }
}

impl Movable for Circle {
    fn move_to(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
    }
}

impl GameObject for Circle {
    fn update(&mut self) {
        // ...
    }
}
```

### Trait Hierarchies

```rust
trait Base {
    fn base_method(&self);
}

trait Derived: Base {
    fn derived_method(&self);
}

trait Extended: Derived {
    fn extended_method(&self);
}

// Types implementing Extended must also implement Derived and Base
```

## Sealed Traits

Sealed traits prevent external implementations:

```rust
// Private module
mod sealed {
    pub trait Sealed {}
    
    impl Sealed for i32 {}
    impl Sealed for String {}
}

// Public trait
pub trait MyTrait: sealed::Sealed {
    fn my_method(&self);
}

impl MyTrait for i32 {
    fn my_method(&self) {
        println!("i32: {}", self);
    }
}

impl MyTrait for String {
    fn my_method(&self) {
        println!("String: {}", self);
    }
}

// External code cannot implement MyTrait for other types
```

## Trait Objects with Associated Types

```rust
trait Processor {
    type Input;
    type Output;
    
    fn process(&self, input: Self::Input) -> Self::Output;
}

// Trait object with associated types
fn process_data(processor: &dyn Processor<Input = i32, Output = String>) {
    let result = processor.process(42);
    println!("{}", result);
}
```

## Implementing Traits for Trait Objects

```rust
trait Animal {
    fn speak(&self) -> String;
}

trait Drawable {
    fn draw(&self);
}

// Implement Drawable for all types implementing Animal
impl<T: Animal + ?Sized> Drawable for T {
    fn draw(&self) {
        println!("{}", self.speak());
    }
}

// Now trait objects can be used as Drawable
let animal: Box<dyn Animal> = Box::new(Dog);
let drawable: &dyn Drawable = &animal;
drawable.draw();
```

## Common Patterns

### Builder Pattern with Traits

```rust
trait Builder {
    type Output;
    
    fn build(self) -> Self::Output;
}

struct ConfigBuilder {
    name: String,
    debug: bool,
}

impl Builder for ConfigBuilder {
    type Output = Config;
    
    fn build(self) -> Config {
        Config {
            name: self.name,
            debug: self.debug,
        }
    }
}
```

### Strategy Pattern with Traits

```rust
trait Strategy {
    fn execute(&self, data: &[i32]) -> i32;
}

struct SumStrategy;
impl Strategy for SumStrategy {
    fn execute(&self, data: &[i32]) -> i32 {
        data.iter().sum()
    }
}

struct MaxStrategy;
impl Strategy for MaxStrategy {
    fn execute(&self, data: &[i32]) -> i32 {
        *data.iter().max().unwrap_or(&0)
    }
}

fn process(strategy: &dyn Strategy, data: &[i32]) -> i32 {
    strategy.execute(data)
}
```

## Common Pitfalls

### ❌ Overly Complex Trait Bounds

```rust
// ❌ Too complex
fn process<T>(val: T)
where
    T: Clone + std::fmt::Debug + std::fmt::Display + Send + Sync + 'static,
{
    // ...
}

// ✅ Use trait aliases
trait Processable = Clone + std::fmt::Debug + std::fmt::Display + Send + Sync + 'static;

fn process<T: Processable>(val: T) {
    // ...
}
```

### ❌ Forgetting Lifetime Bounds

```rust
// ❌ Might not compile
trait Handler {
    fn handle(&self, data: &str);
}

fn store(h: Box<dyn Handler>) {
    // ...
}

// ✅ Add lifetime bounds
fn store(h: Box<dyn Handler + 'static>) {
    // ...
}
```

### ❌ Unnecessary Trait Objects

```rust
// ❌ Unnecessary dynamic dispatch
fn process(animal: &dyn Animal) {
    println!("{}", animal.speak());
}

// ✅ Use generics for static dispatch
fn process<T: Animal>(animal: &T) {
    println!("{}", animal.speak());
}
```

## Performance Considerations

### Static vs Dynamic Dispatch

- **Static Dispatch**: Monomorphized at compile time, no runtime overhead
- **Dynamic Dispatch**: Runtime method lookup, small overhead

### Compile Time

Complex trait bounds can increase compile time. Use trait aliases to improve readability and potentially reduce compile time.

## Related Topics

- [Trait System Fundamentals](./trait-system.md) - Core trait concepts
- [Trait Objects](./trait-objects.md) - Dynamic dispatch
- [Blanket Implementations](./blanket-implementations.md) - Generic trait implementations
- [Generic Programming](../generics/generic-programming.md) - Generic types and functions
