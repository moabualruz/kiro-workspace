# Generic Programming

## Overview

Generic programming in Rust allows you to write code that works with multiple types while maintaining type safety. This document explains how generics work, their mechanics, and best practices for using them effectively.

## Key Concepts

- **Generic Type Parameter**: A placeholder for a type to be specified later
- **Generic Function**: A function that works with multiple types
- **Generic Struct**: A struct that can hold values of different types
- **Generic Trait**: A trait with generic methods or associated types
- **Monomorphization**: Compile-time specialization of generic code
- **Trait Bound**: A constraint specifying which traits a generic type must implement

## Generic Functions

### Basic Generic Functions

```rust
// Generic function with one type parameter
fn print_it<T: std::fmt::Display>(val: T) {
    println!("{}", val);
}

// Generic function with multiple type parameters
fn pair<T, U>(first: T, second: U) -> (T, U) {
    (first, second)
}

// Usage
print_it(42);
print_it("hello");
let p = pair(1, "two");
```

### Generic Functions with Trait Bounds

```rust
// Function that requires Clone
fn duplicate<T: Clone>(val: T) -> (T, T) {
    (val.clone(), val.clone())
}

// Function with multiple bounds
fn process<T: Clone + std::fmt::Debug>(val: T) {
    let cloned = val.clone();
    println!("{:?}", cloned);
}

// Function with where clause
fn process_where<T>(val: T)
where
    T: Clone + std::fmt::Debug,
{
    let cloned = val.clone();
    println!("{:?}", cloned);
}
```

## Generic Structs

### Basic Generic Structs

```rust
struct Point<T> {
    x: T,
    y: T,
}

struct Pair<T, U> {
    first: T,
    second: U,
}

// Usage
let int_point = Point { x: 1, y: 2 };
let float_point = Point { x: 1.0, y: 2.0 };
let pair = Pair { first: 1, second: "two" };
```

### Generic Structs with Trait Bounds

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

### Generic Structs with Multiple Implementations

```rust
struct Box<T> {
    value: T,
}

// Implementation for all types
impl<T> Box<T> {
    fn new(value: T) -> Self {
        Box { value }
    }
    
    fn get(&self) -> &T {
        &self.value
    }
}

// Implementation only for Clone types
impl<T: Clone> Box<T> {
    fn clone_value(&self) -> T {
        self.value.clone()
    }
}

// Implementation only for Display types
impl<T: std::fmt::Display> Box<T> {
    fn print(&self) {
        println!("{}", self.value);
    }
}
```

## Generic Enums

### Basic Generic Enums

```rust
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}

// Usage
let some_value: Option<i32> = Option::Some(42);
let ok_value: Result<String, String> = Result::Ok("success".to_string());
```

### Generic Enums with Methods

```rust
impl<T> Option<T> {
    fn map<U, F: Fn(T) -> U>(self, f: F) -> Option<U> {
        match self {
            Option::Some(value) => Option::Some(f(value)),
            Option::None => Option::None,
        }
    }
}

// Usage
let result = Option::Some(5).map(|x| x * 2);
```

## Generic Traits

### Basic Generic Traits

```rust
trait Container<T> {
    fn add(&mut self, item: T);
    fn remove(&mut self) -> Option<T>;
}

impl<T> Container<T> for Vec<T> {
    fn add(&mut self, item: T) {
        self.push(item);
    }
    
    fn remove(&mut self) -> Option<T> {
        if self.is_empty() {
            None
        } else {
            Some(self.remove(0))
        }
    }
}
```

### Generic Methods in Traits

```rust
trait Converter {
    fn convert<T: std::fmt::Display>(&self, val: T) -> String;
}

struct StringConverter;

impl Converter for StringConverter {
    fn convert<T: std::fmt::Display>(&self, val: T) -> String {
        format!("{}", val)
    }
}
```

## Monomorphization

### How Monomorphization Works

```rust
fn print_it<T: std::fmt::Display>(val: T) {
    println!("{}", val);
}

// Compiler generates:
// fn print_it_i32(val: i32) { ... }
// fn print_it_String(val: String) { ... }

print_it(42);        // Calls print_it_i32
print_it("hello");   // Calls print_it_String
```

### Performance Implications

```rust
// ✅ Monomorphization: no runtime overhead
fn process<T: Clone>(val: T) -> T {
    val.clone()
}

// ❌ Dynamic dispatch: runtime overhead
fn process(val: &dyn Clone) -> Box<dyn Clone> {
    Box::new(val.clone())
}
```

### Code Bloat

Monomorphization can increase binary size:

```rust
// Each type gets its own copy of the function
fn generic_function<T>(val: T) {
    // ...
}

// If called with 100 different types, compiler generates 100 functions
```

## Trait Bounds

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

### Lifetime Bounds

```rust
fn longest<'a, T: std::fmt::Display>(x: &'a T, y: &'a T) -> &'a T {
    if format!("{}", x).len() > format!("{}", y).len() {
        x
    } else {
        y
    }
}
```

## Generic Patterns

### Builder Pattern

```rust
struct Builder<T> {
    value: Option<T>,
}

impl<T> Builder<T> {
    fn new() -> Self {
        Builder { value: None }
    }
    
    fn with_value(mut self, value: T) -> Self {
        self.value = Some(value);
        self
    }
    
    fn build(self) -> Option<T> {
        self.value
    }
}

// Usage
let result = Builder::new()
    .with_value(42)
    .build();
```

### Wrapper Pattern

```rust
struct Wrapper<T> {
    inner: T,
}

impl<T> Wrapper<T> {
    fn new(inner: T) -> Self {
        Wrapper { inner }
    }
    
    fn get(&self) -> &T {
        &self.inner
    }
    
    fn into_inner(self) -> T {
        self.inner
    }
}
```

## Common Pitfalls

### ❌ Unnecessary Generic Parameters

```rust
// ❌ Unnecessary: T is never used
fn process<T>(val: i32) -> i32 {
    val * 2
}

// ✅ Correct
fn process(val: i32) -> i32 {
    val * 2
}
```

### ❌ Overly Restrictive Bounds

```rust
// ❌ Too restrictive
fn process<T: Clone + std::fmt::Debug + Send + Sync>(val: T) {
    // ...
}

// ✅ Only require what you need
fn process<T: Clone>(val: T) {
    let cloned = val.clone();
}
```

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

## Performance Considerations

### Compile Time

Generic code can increase compile time:

```rust
// ✅ Specific implementation: fast compile
fn process(val: i32) -> i32 {
    val * 2
}

// ❌ Generic implementation: slower compile
fn process<T: std::ops::Mul<Output = T> + From<i32>>(val: T) -> T {
    val * T::from(2)
}
```

### Binary Size

Monomorphization can increase binary size. Use `#[inline]` carefully:

```rust
// ✅ Inline small generic functions
#[inline]
fn small_generic<T: Clone>(val: T) -> T {
    val.clone()
}

// ❌ Don't inline large generic functions
fn large_generic<T>(val: T) -> T {
    // Large implementation
    val
}
```

## Related Topics

- [Monomorphization](./monomorphization.md) - Compile-time specialization
- [Specialization](./specialization.md) - Specialized implementations
- [Generic Constraints](./generic-constraints.md) - Trait bounds and where clauses
- [Trait System Fundamentals](../traits/trait-system.md) - Core trait concepts
