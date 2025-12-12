# Generics and Traits in Rust

## Overview

Generics and traits are fundamental to Rust's type system, enabling code reuse and abstraction without sacrificing performance. This guide covers generic programming, trait bounds, associated types, blanket implementations, trait objects, and monomorphization with performance implications.

## Key Concepts

- **Generic Type Parameters**: Placeholders for concrete types, resolved at compile time
- **Trait Bounds**: Constraints specifying which traits a generic type must implement
- **Associated Types**: Type placeholders in trait definitions, resolved by implementations
- **Blanket Implementations**: Trait implementations for all types satisfying a condition
- **Trait Objects**: Dynamic dispatch using `dyn Trait`, resolved at runtime
- **Monomorphization**: Compile-time specialization of generic code for each concrete type
- **Zero-Cost Abstraction**: Generics compile to the same code as hand-written implementations

## Generic Programming Fundamentals

### Basic Generic Functions

```rust
// Generic function with single type parameter
fn first<T>(items: &[T]) -> Option<&T> {
    items.first()
}

// Generic function with multiple type parameters
fn pair<T, U>(first: T, second: U) -> (T, U) {
    (first, second)
}

// Generic function with trait bounds
fn print_it<T: std::fmt::Display>(val: T) {
    println!("{}", val);
}

// Multiple trait bounds
fn process<T: Clone + std::fmt::Debug>(val: T) {
    let cloned = val.clone();
    println!("{:?}", cloned);
}
```

### Generic Structs and Enums

```rust
// Generic struct
struct Container<T> {
    value: T,
}

impl<T> Container<T> {
    fn new(value: T) -> Self {
        Container { value }
    }
    
    fn get(&self) -> &T {
        &self.value
    }
}

// Generic enum
enum Result<T, E> {
    Ok(T),
    Err(E),
}

// Generic with multiple parameters
struct Pair<T, U> {
    first: T,
    second: U,
}
```

### Trait Bounds

```rust
// Single trait bound
fn clone_and_print<T: Clone + std::fmt::Display>(val: T) {
    let cloned = val.clone();
    println!("{}", cloned);
}

// Where clause for complex bounds
fn process<T, U>(t: T, u: U) 
where
    T: Clone + std::fmt::Debug,
    U: std::fmt::Display,
{
    println!("{:?} and {}", t, u);
}

// Lifetime bounds
fn longest<'a, T: std::fmt::Display>(x: &'a T, y: &'a T) -> &'a T {
    if format!("{}", x).len() > format!("{}", y).len() {
        x
    } else {
        y
    }
}

// Higher-ranked trait bounds (for function pointers)
fn apply_twice<F>(f: F, x: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(f(x))
}
```

## Associated Types

Associated types are type placeholders in traits that implementations must define:

```rust
// Trait with associated type
trait Iterator {
    type Item;
    
    fn next(&mut self) -> Option<Self::Item>;
}

// Implementation specifies the associated type
struct CountUp {
    current: u32,
}

impl Iterator for CountUp {
    type Item = u32;
    
    fn next(&mut self) -> Option<Self::Item> {
        self.current += 1;
        Some(self.current)
    }
}

// Using associated types in generic code
fn sum_iterator<I: Iterator<Item = i32>>(mut iter: I) -> i32 {
    let mut sum = 0;
    while let Some(val) = iter.next() {
        sum += val;
    }
    sum
}
```

### Associated Types vs Generic Parameters

```rust
// ❌ Generic parameter approach (less flexible)
trait Container<T> {
    fn get(&self) -> &T;
}

// ✅ Associated type approach (more flexible)
trait Container {
    type Item;
    fn get(&self) -> &Self::Item;
}

// Why associated types are better:
// - Each type implements the trait only once
// - Cleaner syntax when using the trait
// - Better for method chaining
```

## Blanket Implementations

Blanket implementations allow you to implement a trait for all types satisfying a condition:

```rust
// Implement Display for all types that implement Debug
impl<T: std::fmt::Debug> std::fmt::Display for T {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

// Implement Clone for all types that implement Copy
impl<T: Copy> Clone for T {
    fn clone(&self) -> Self {
        *self
    }
}

// Implement From for all types that implement Into
impl<T, U> From<U> for T
where
    U: Into<T>,
{
    fn from(u: U) -> Self {
        u.into()
    }
}

// Implement a custom trait for all types implementing another trait
trait Printable: std::fmt::Display {
    fn print(&self) {
        println!("{}", self);
    }
}

impl<T: std::fmt::Display> Printable for T {}
```

## Trait Objects and Dynamic Dispatch

Trait objects enable runtime polymorphism at the cost of dynamic dispatch:

```rust
// Define a trait
trait Animal {
    fn speak(&self) -> String;
    fn name(&self) -> &str;
}

// Implement for different types
struct Dog {
    name: String,
}

impl Animal for Dog {
    fn speak(&self) -> String {
        "Woof!".to_string()
    }
    
    fn name(&self) -> &str {
        &self.name
    }
}

struct Cat {
    name: String,
}

impl Animal for Cat {
    fn speak(&self) -> String {
        "Meow!".to_string()
    }
    
    fn name(&self) -> &str {
        &self.name
    }
}

// Using trait objects for heterogeneous collections
fn demo_trait_objects() {
    let animals: Vec<Box<dyn Animal>> = vec![
        Box::new(Dog { name: "Rex".to_string() }),
        Box::new(Cat { name: "Whiskers".to_string() }),
    ];
    
    for animal in animals {
        println!("{}: {}", animal.name(), animal.speak());
    }
}

// Trait objects with multiple traits
trait Drawable {
    fn draw(&self);
}

trait Movable {
    fn move_to(&mut self, x: i32, y: i32);
}

fn process_drawable(obj: &dyn Drawable) {
    obj.draw();
}

fn process_both(obj: &(dyn Drawable + Movable)) {
    obj.draw();
}
```

### Trait Object Limitations

```rust
// ❌ Cannot use associated types with trait objects
// trait Container {
//     type Item;
//     fn get(&self) -> &Self::Item;
// }
// let obj: Box<dyn Container> = ...;  // Error!

// ✅ Use generic associated types or concrete types instead
trait Container {
    fn get(&self) -> &dyn std::any::Any;
}

// ❌ Cannot use generic methods with trait objects
trait Processor {
    fn process<T>(&self, val: T);  // Generic method
}
// let obj: Box<dyn Processor> = ...;  // Error!

// ✅ Use concrete types or trait objects for the parameter
trait Processor {
    fn process(&self, val: &dyn std::any::Any);
}
```

## Monomorphization and Performance

Monomorphization is Rust's compile-time specialization of generic code:

```rust
// Generic function
fn add<T: std::ops::Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

// Compiler generates specialized versions:
// fn add_i32(a: i32, b: i32) -> i32 { a + b }
// fn add_f64(a: f64, b: f64) -> f64 { a + b }
// fn add_string(a: String, b: String) -> String { a + b }

fn main() {
    let _ = add(1i32, 2i32);      // Uses add_i32
    let _ = add(1.0f64, 2.0f64);  // Uses add_f64
    let _ = add("a".to_string(), "b".to_string());  // Uses add_string
}
```

### Monomorphization Trade-offs

**Advantages**:
- Zero runtime overhead (no dynamic dispatch)
- Compiler can optimize for specific types
- Better cache locality
- Inlining opportunities

**Disadvantages**:
- Larger binary size (code duplication)
- Longer compilation time
- Potential code bloat

### Controlling Monomorphization

```rust
// ✅ Minimize monomorphization with trait objects
fn process_items(items: &[Box<dyn std::fmt::Display>]) {
    for item in items {
        println!("{}", item);
    }
}

// ❌ Causes monomorphization for each type
fn process_items_generic<T: std::fmt::Display>(items: &[T]) {
    for item in items {
        println!("{}", item);
    }
}

// ✅ Use trait bounds to reduce code duplication
fn print_all<T: std::fmt::Display>(items: &[T]) {
    for item in items {
        println!("{}", item);
    }
}

// ✅ Extract non-generic code
fn print_all_generic<T: std::fmt::Display>(items: &[T]) {
    print_all_impl(items, |item| println!("{}", item));
}

fn print_all_impl<T: std::fmt::Display, F: Fn(&T)>(items: &[T], f: F) {
    for item in items {
        f(item);
    }
}
```

## Best Practices

### 1. Prefer Generics Over Trait Objects

```rust
// ✅ Preferred: Generic (zero-cost abstraction)
fn process<T: Processor>(processor: T, data: &[u8]) {
    processor.process(data);
}

// ⚠️ Use trait objects only when necessary
fn process_dynamic(processor: &dyn Processor, data: &[u8]) {
    processor.process(data);
}
```

### 2. Use Where Clauses for Complex Bounds

```rust
// ✅ Clearer with where clause
fn complex_function<T, U, V>(t: T, u: U, v: V)
where
    T: Clone + std::fmt::Debug,
    U: std::fmt::Display + std::cmp::PartialEq,
    V: std::ops::Add<Output = V>,
{
    // Implementation
}

// ❌ Hard to read with inline bounds
fn complex_function<T: Clone + std::fmt::Debug, U: std::fmt::Display + std::cmp::PartialEq, V: std::ops::Add<Output = V>>(t: T, u: U, v: V) {
    // Implementation
}
```

### 3. Use Associated Types for Single Implementations

```rust
// ✅ Associated type (cleaner)
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

// ❌ Generic parameter (less clean)
trait IteratorGeneric<T> {
    fn next(&mut self) -> Option<T>;
}
```

### 4. Implement Blanket Traits Carefully

```rust
// ✅ Specific blanket implementation
impl<T: Clone> Clone for Vec<T> {
    fn clone(&self) -> Self {
        // Implementation
    }
}

// ⚠️ Avoid overly broad blanket implementations
// impl<T> SomeTrait for T { }  // Too broad!
```

### 5. Document Generic Constraints

```rust
/// Processes items that can be displayed.
///
/// # Generic Parameters
/// - `T`: Must implement `Display` for output formatting
///
/// # Example
/// ```
/// fn process<T: std::fmt::Display>(item: T) {
///     println!("{}", item);
/// }
/// ```
fn process<T: std::fmt::Display>(item: T) {
    println!("{}", item);
}
```

## Common Pitfalls

### 1. Over-Constraining Generic Parameters

```rust
// ❌ Too restrictive
fn process<T: Clone + std::fmt::Debug + std::fmt::Display>(val: T) {
    println!("{:?} {}", val, val);
}

// ✅ Only require what you need
fn process<T: std::fmt::Debug + std::fmt::Display>(val: T) {
    println!("{:?} {}", val, val);
}
```

### 2. Mixing Generics and Trait Objects Inefficiently

```rust
// ❌ Unnecessary trait object
fn process(items: &[Box<dyn std::fmt::Display>]) {
    for item in items {
        println!("{}", item);
    }
}

// ✅ Use generic when possible
fn process<T: std::fmt::Display>(items: &[T]) {
    for item in items {
        println!("{}", item);
    }
}
```

### 3. Forgetting Lifetime Bounds

```rust
// ❌ Missing lifetime bound
fn longest<'a, T>(x: &'a T, y: &'a T) -> &'a T {
    if std::mem::size_of_val(x) > std::mem::size_of_val(y) {
        x
    } else {
        y
    }
}

// ✅ Explicit lifetime bound
fn longest<'a, T: 'a>(x: &'a T, y: &'a T) -> &'a T {
    if std::mem::size_of_val(x) > std::mem::size_of_val(y) {
        x
    } else {
        y
    }
}
```

## Related Topics

- [Lifetimes](./lifetimes.md) - Understanding Rust's lifetime system
- [Trait-Based Design](./trait-based-design.md) - Designing with traits
- [Functional Programming](./functional-programming.md) - Functional patterns with generics
- [Performance Optimization](./performance-optimization.md) - Monomorphization trade-offs
