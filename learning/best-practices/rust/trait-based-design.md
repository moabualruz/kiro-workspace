# Trait-Based Design in Rust

## Overview

Trait-based design is Rust's primary approach to polymorphism and abstraction. This guide covers trait objects vs generics, plugin architectures, strategy patterns, trait composition, and API design principles.

## Key Concepts

- **Trait**: A collection of methods defining a behavior contract
- **Trait Object**: Dynamic dispatch using `dyn Trait`, resolved at runtime
- **Generic Trait**: Static dispatch using generics, resolved at compile time
- **Trait Composition**: Combining multiple traits for complex behaviors
- **Sealed Traits**: Preventing external implementations
- **Blanket Implementations**: Implementing traits for all types satisfying conditions

## Trait Fundamentals

### Defining Traits

```rust
// Simple trait
trait Animal {
    fn speak(&self) -> String;
}

// Trait with multiple methods
trait Processor {
    fn process(&mut self, data: &[u8]) -> Result<Vec<u8>, String>;
    fn reset(&mut self);
}

// Trait with associated types
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

// Trait with default implementations
trait Logger {
    fn log(&self, message: &str);
    
    fn log_error(&self, message: &str) {
        self.log(&format!("ERROR: {}", message));
    }
}

// Trait with generic methods
trait Converter {
    fn convert<T: std::fmt::Display>(&self, val: T) -> String {
        format!("{}", val)
    }
}
```

### Implementing Traits

```rust
struct Dog;

impl Animal for Dog {
    fn speak(&self) -> String {
        "Woof!".to_string()
    }
}

// Multiple trait implementations
struct Logger;

impl std::fmt::Display for Logger {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Logger")
    }
}

impl std::fmt::Debug for Logger {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Logger {{ }}")
    }
}
```

## Trait Objects vs Generics

### Static Dispatch with Generics

```rust
// Generic approach: static dispatch
fn process_generic<T: Processor>(processor: T, data: &[u8]) -> Result<Vec<u8>, String> {
    let mut p = processor;
    p.process(data)
}

// Advantages:
// - Zero runtime overhead (no dynamic dispatch)
// - Compiler can inline and optimize
// - Better performance
// - Type information available at compile time

// Disadvantages:
// - Monomorphization increases binary size
// - Longer compilation time
// - Can't mix different types in collections
```

### Dynamic Dispatch with Trait Objects

```rust
// Trait object approach: dynamic dispatch
fn process_dynamic(processor: &mut dyn Processor, data: &[u8]) -> Result<Vec<u8>, String> {
    processor.process(data)
}

// Advantages:
// - Smaller binary size (no monomorphization)
// - Can mix different types in collections
// - Faster compilation
// - Flexible at runtime

// Disadvantages:
// - Runtime overhead (vtable lookup)
// - Can't use generic methods
// - Can't use associated types
// - Less compiler optimization
```

### Choosing Between Them

```rust
// ✅ Use generics when:
// - Performance is critical
// - All types are known at compile time
// - You need associated types or generic methods

fn high_performance<T: Processor>(p: T, data: &[u8]) {
    // Generic: zero-cost abstraction
}

// ✅ Use trait objects when:
// - You need heterogeneous collections
// - Types are determined at runtime
// - You want smaller binary size

fn flexible_processing(processors: Vec<Box<dyn Processor>>) {
    for mut p in processors {
        // Can process different types
    }
}
```

## Plugin Architecture

Trait-based plugin systems enable extensibility:

```rust
// Define plugin interface
pub trait Plugin: Send + Sync {
    fn name(&self) -> &str;
    fn version(&self) -> &str;
    fn execute(&self, input: &str) -> Result<String, String>;
}

// Plugin registry
pub struct PluginRegistry {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        PluginRegistry {
            plugins: Vec::new(),
        }
    }
    
    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        println!("Registered plugin: {}", plugin.name());
        self.plugins.push(plugin);
    }
    
    pub fn execute(&self, name: &str, input: &str) -> Result<String, String> {
        self.plugins
            .iter()
            .find(|p| p.name() == name)
            .ok_or_else(|| format!("Plugin not found: {}", name))?
            .execute(input)
    }
}

// Concrete plugin implementation
struct UppercasePlugin;

impl Plugin for UppercasePlugin {
    fn name(&self) -> &str {
        "uppercase"
    }
    
    fn version(&self) -> &str {
        "1.0.0"
    }
    
    fn execute(&self, input: &str) -> Result<String, String> {
        Ok(input.to_uppercase())
    }
}

// Usage
fn demo() {
    let mut registry = PluginRegistry::new();
    registry.register(Box::new(UppercasePlugin));
    
    match registry.execute("uppercase", "hello") {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }
}
```

## Strategy Pattern

Traits enable the strategy pattern without inheritance:

```rust
// Strategy trait
trait SortStrategy {
    fn sort(&self, items: &mut [i32]);
}

// Concrete strategies
struct BubbleSort;

impl SortStrategy for BubbleSort {
    fn sort(&self, items: &mut [i32]) {
        for i in 0..items.len() {
            for j in 0..items.len() - i - 1 {
                if items[j] > items[j + 1] {
                    items.swap(j, j + 1);
                }
            }
        }
    }
}

struct QuickSort;

impl SortStrategy for QuickSort {
    fn sort(&self, items: &mut [i32]) {
        // Quick sort implementation
    }
}

// Context using strategy
struct Sorter<S: SortStrategy> {
    strategy: S,
}

impl<S: SortStrategy> Sorter<S> {
    fn new(strategy: S) -> Self {
        Sorter { strategy }
    }
    
    fn sort(&self, items: &mut [i32]) {
        self.strategy.sort(items);
    }
}

// Usage
fn demo() {
    let mut items = vec![3, 1, 4, 1, 5, 9];
    
    let sorter = Sorter::new(BubbleSort);
    sorter.sort(&mut items);
    println!("Sorted: {:?}", items);
}
```

## Trait Composition

Combining multiple traits for complex behaviors:

```rust
// Base traits
trait Reader {
    fn read(&mut self) -> Result<Vec<u8>, String>;
}

trait Writer {
    fn write(&mut self, data: &[u8]) -> Result<(), String>;
}

// Composed trait
trait ReadWrite: Reader + Writer {}

// Blanket implementation
impl<T: Reader + Writer> ReadWrite for T {}

// Concrete implementation
struct FileHandler;

impl Reader for FileHandler {
    fn read(&mut self) -> Result<Vec<u8>, String> {
        Ok(vec![1, 2, 3])
    }
}

impl Writer for FileHandler {
    fn write(&mut self, _data: &[u8]) -> Result<(), String> {
        Ok(())
    }
}

// Using composed trait
fn process<T: ReadWrite>(handler: &mut T) -> Result<(), String> {
    let data = handler.read()?;
    handler.write(&data)?;
    Ok(())
}
```

## Sealed Traits

Prevent external implementations of a trait:

```rust
// Sealed trait pattern
pub trait PublicTrait: private::Sealed {
    fn public_method(&self);
}

mod private {
    pub trait Sealed {}
}

// Only types in this module can implement PublicTrait
struct Internal;

impl private::Sealed for Internal {}

impl PublicTrait for Internal {
    fn public_method(&self) {
        println!("Public method");
    }
}

// ❌ External code cannot implement PublicTrait
// impl PublicTrait for ExternalType { }  // Error!
```

## API Design Guidelines

### 1. Use Trait Bounds for Flexibility

```rust
// ✅ Flexible: accepts any type implementing Display
fn print_item<T: std::fmt::Display>(item: T) {
    println!("{}", item);
}

// ❌ Rigid: only accepts String
fn print_string(item: String) {
    println!("{}", item);
}
```

### 2. Prefer Trait Objects for Heterogeneous Collections

```rust
// ✅ Can store different types
let handlers: Vec<Box<dyn Handler>> = vec![
    Box::new(FileHandler),
    Box::new(NetworkHandler),
];

// ❌ Can only store one type
let handlers: Vec<FileHandler> = vec![FileHandler];
```

### 3. Document Trait Requirements

```rust
/// Processes data using a custom handler.
///
/// # Generic Parameters
/// - `H`: Handler type implementing `Handler` trait
///
/// # Requirements
/// - `H` must be `Send + Sync` for thread safety
/// - `H::process` must not panic
///
/// # Example
/// ```
/// let handler = MyHandler;
/// process_data(&handler, &data)?;
/// ```
fn process_data<H: Handler + Send + Sync>(handler: &H, data: &[u8]) -> Result<(), String> {
    handler.process(data)
}
```

### 4. Use Associated Types for Related Types

```rust
// ✅ Associated type for related type
trait Container {
    type Item;
    fn get(&self) -> &Self::Item;
}

// ❌ Generic parameter (less clean)
trait ContainerGeneric<T> {
    fn get(&self) -> &T;
}
```

### 5. Provide Default Implementations

```rust
trait Logger {
    fn log(&self, message: &str);
    
    // Default implementations reduce boilerplate
    fn log_info(&self, message: &str) {
        self.log(&format!("INFO: {}", message));
    }
    
    fn log_error(&self, message: &str) {
        self.log(&format!("ERROR: {}", message));
    }
}
```

## Best Practices

### 1. Keep Traits Focused

```rust
// ✅ Single responsibility
trait Reader {
    fn read(&mut self) -> Result<Vec<u8>, String>;
}

// ❌ Too many responsibilities
trait FileHandler {
    fn read(&mut self) -> Result<Vec<u8>, String>;
    fn write(&mut self, data: &[u8]) -> Result<(), String>;
    fn delete(&mut self) -> Result<(), String>;
    fn compress(&mut self) -> Result<(), String>;
}
```

### 2. Use Trait Bounds Over Concrete Types

```rust
// ✅ Generic over trait
fn process<T: Processor>(p: T) {
    // Works with any Processor
}

// ❌ Tied to concrete type
fn process(p: FileProcessor) {
    // Only works with FileProcessor
}
```

### 3. Implement Common Traits

```rust
// ✅ Implement standard traits
#[derive(Clone, Debug, PartialEq)]
struct MyType {
    value: i32,
}

// Implement Display for user-friendly output
impl std::fmt::Display for MyType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "MyType({})", self.value)
    }
}
```

### 4. Document Trait Contracts

```rust
/// Processes data and returns a result.
///
/// # Contract
/// - Must not panic
/// - Must be thread-safe (Send + Sync)
/// - Must complete in reasonable time
///
/// # Errors
/// Returns error if processing fails
pub trait Processor: Send + Sync {
    fn process(&self, data: &[u8]) -> Result<Vec<u8>, String>;
}
```

## Common Pitfalls

### 1. Over-Abstracting with Traits

```rust
// ❌ Too many traits for simple code
trait Readable { fn read(&self) -> Vec<u8>; }
trait Writable { fn write(&mut self, data: &[u8]); }
trait Closeable { fn close(&mut self); }

// ✅ Combine related functionality
trait FileOps {
    fn read(&self) -> Vec<u8>;
    fn write(&mut self, data: &[u8]);
    fn close(&mut self);
}
```

### 2. Trait Objects with Generic Methods

```rust
// ❌ Can't use generic methods with trait objects
// trait Converter {
//     fn convert<T>(&self, val: T) -> String;
// }
// let obj: Box<dyn Converter> = ...;  // Error!

// ✅ Use concrete types or trait objects for parameters
trait Converter {
    fn convert(&self, val: &dyn std::any::Any) -> String;
}
```

### 3. Forgetting Lifetime Bounds

```rust
// ❌ Missing lifetime bound
// trait Handler<'a> {
//     fn handle(&self, data: &'a str);
// }

// ✅ Explicit lifetime bound
trait Handler<'a> {
    fn handle(&self, data: &'a str);
}
```

## Related Topics

- [Generics and Traits](./generics-and-traits.md) - Generic trait bounds
- [Functional Programming](./functional-programming.md) - Traits with closures
- [Architecture Patterns](../architecture-patterns/rust/trait-based-polymorphism.md) - Trait-based architecture
