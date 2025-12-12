# When to Use Each Approach

## Overview

This document provides decision guidance for choosing between OOP patterns, trait-based design, and functional approaches in Rust.

## Decision Matrix

| Scenario | Approach | Reason |
|----------|----------|--------|
| Heterogeneous collections | Trait objects | Need to store different types |
| Performance-critical code | Generics | Zero-cost abstraction |
| Plugin systems | Trait objects | Runtime flexibility |
| Library APIs | Generics | Better performance for users |
| Simple data structures | Structs | No polymorphism needed |
| Shared behavior | Traits | Code reuse without inheritance |
| Runtime type checking | Trait objects + Any | Need to determine type at runtime |
| Compile-time polymorphism | Generics | Type known at compile time |

## Choosing Polymorphism Approach

### Use Generics When:

- You know all types at compile time
- Performance is critical
- You're building generic libraries
- You want zero runtime overhead

```rust
// ✅ Use generics
fn process<T: Animal>(animal: &T) {
    animal.speak();
}
```

### Use Trait Objects When:

- You have heterogeneous collections
- You need runtime flexibility
- You're building plugin systems
- The performance overhead is acceptable

```rust
// ✅ Use trait objects
let animals: Vec<Box<dyn Animal>> = vec![
    Box::new(Dog),
    Box::new(Cat),
];
```

### Use Structs When:

- You don't need polymorphism
- You want simple, concrete types
- Performance is critical

```rust
// ✅ Use structs
struct Point {
    x: i32,
    y: i32,
}
```

## Choosing Data Organization

### Use Composition When:

- You want to combine multiple behaviors
- You want to avoid deep inheritance hierarchies
- You want flexibility in combining traits

```rust
// ✅ Use composition
struct Shape {
    drawable: Box<dyn Drawable>,
    movable: Box<dyn Movable>,
}
```

### Use Inheritance (Trait Bounds) When:

- You want to express "is-a" relationships
- You want to build trait hierarchies
- You want to constrain generic types

```rust
// ✅ Use trait bounds
trait Mammal: Animal {
    fn nurse_young(&self);
}
```

### Use Enums When:

- You have a fixed set of variants
- You want exhaustive pattern matching
- You want type safety

```rust
// ✅ Use enums
enum Animal {
    Dog,
    Cat,
    Bird,
}
```

## Choosing Error Handling

### Use Result When:

- Operations can fail
- You want to propagate errors
- You want the caller to handle errors

```rust
// ✅ Use Result
fn parse(input: &str) -> Result<i32, ParseError> {
    input.parse()
}
```

### Use Option When:

- A value might not exist
- You want to handle absence explicitly
- You want to avoid null pointer errors

```rust
// ✅ Use Option
fn find_user(id: u32) -> Option<User> {
    // ...
}
```

### Use Panic When:

- The error is unrecoverable
- The error indicates a programming bug
- You're in a test or example

```rust
// ✅ Use panic for unrecoverable errors
fn unwrap_or_panic(value: Option<i32>) -> i32 {
    value.expect("Value must exist")
}
```

## Choosing Concurrency Approach

### Use Channels When:

- You need to communicate between tasks
- You want to decouple producers and consumers
- You want to apply backpressure

```rust
// ✅ Use channels
let (tx, rx) = tokio::sync::mpsc::channel(10);
```

### Use Shared State When:

- You need to share mutable state
- You want to coordinate access
- You need atomic operations

```rust
// ✅ Use shared state
let counter = Arc::new(Mutex::new(0));
```

### Use Message Passing When:

- You want to avoid shared state
- You want to decouple components
- You want to build actor systems

```rust
// ✅ Use message passing
let (tx, rx) = tokio::sync::mpsc::channel(10);
```

## Choosing Testing Approach

### Use Unit Tests When:

- Testing individual functions
- Testing business logic
- Testing error cases

```rust
// ✅ Use unit tests
#[test]
fn test_add() {
    assert_eq!(add(2, 2), 4);
}
```

### Use Integration Tests When:

- Testing multiple components together
- Testing public APIs
- Testing end-to-end workflows

```rust
// ✅ Use integration tests
#[test]
fn test_user_creation() {
    let user = create_user("Alice");
    assert_eq!(user.name, "Alice");
}
```

### Use Property-Based Tests When:

- Testing invariants
- Testing with random inputs
- Testing edge cases

```rust
// ✅ Use property-based tests
#[test]
fn test_sort_is_sorted() {
    // Generate random vectors and verify they're sorted
}
```

## Real-World Examples

### Example 1: Web Framework

```rust
// ✅ Use trait objects for handlers
trait Handler {
    fn handle(&self, request: &Request) -> Response;
}

let handlers: Vec<Box<dyn Handler>> = vec![
    Box::new(UserHandler),
    Box::new(PostHandler),
];
```

### Example 2: Data Processing Pipeline

```rust
// ✅ Use generics for type safety
fn process<T: Transform>(data: T) -> T::Output {
    data.transform()
}
```

### Example 3: Plugin System

```rust
// ✅ Use trait objects for plugins
trait Plugin {
    fn execute(&self);
}

let plugins: Vec<Box<dyn Plugin>> = load_plugins();
```

### Example 4: Configuration

```rust
// ✅ Use structs for configuration
struct Config {
    host: String,
    port: u16,
    debug: bool,
}
```

## Common Mistakes

### ❌ Over-Engineering

```rust
// ❌ Too complex for simple problem
trait Value {
    fn get(&self) -> i32;
}

struct IntValue(i32);
impl Value for IntValue {
    fn get(&self) -> i32 {
        self.0
    }
}

// ✅ Just use the value directly
let value = 42;
```

### ❌ Wrong Abstraction Level

```rust
// ❌ Trait is too specific
trait Animal {
    fn speak(&self);
    fn eat(&self);
    fn sleep(&self);
}

// ✅ Keep traits focused
trait Drawable {
    fn draw(&self);
}
```

### ❌ Premature Optimization

```rust
// ❌ Optimizing before measuring
fn process(animal: &dyn Animal) {  // Trait object
    animal.speak();
}

// ✅ Use generics if performance matters
fn process<T: Animal>(animal: &T) {
    animal.speak();
}
```

## Best Practices

1. **Start simple** - Use the simplest approach that works
2. **Measure before optimizing** - Profile to find real bottlenecks
3. **Keep abstractions focused** - Single responsibility principle
4. **Document design decisions** - Make it clear why you chose each approach
5. **Refactor as needed** - Change approaches as requirements evolve
6. **Consider maintainability** - Simple code is easier to maintain

## Related Topics

- [OOP Patterns in Rust](./oop-patterns-in-rust.md) - How OOP patterns map to Rust
- [Trait-Based Polymorphism](./trait-based-polymorphism.md) - Rust's approach to polymorphism
- [Trait-Based Design Best Practices](../../best-practices/rust/trait-based-design.md) - Practical guidance
