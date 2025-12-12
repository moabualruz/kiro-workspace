# Trait-Based Polymorphism in Rust

## Overview

Rust provides two primary mechanisms for polymorphism: **static dispatch** (generics) and **dynamic dispatch** (trait objects). Unlike traditional OOP languages with inheritance, Rust uses traits to define shared behavior and enable flexible, composable designs.

This guide explains when and how to use each approach, with performance trade-offs and practical examples.

## Key Concepts

### Static Dispatch (Generics)

Static dispatch uses **monomorphization**: the compiler generates specialized code for each concrete type at compile time.

**Characteristics:**
- Zero runtime overhead
- Larger binary size (code duplication)
- Type information available at compile time
- Compiler can inline and optimize aggressively
- Cannot store heterogeneous collections

**Example:**
```rust
// Generic function - monomorphized at compile time
pub fn process<T: Processor>(item: T) -> Result<()> {
    item.process()
}

// Compiler generates:
// - process::<FileProcessor>
// - process::<NetworkProcessor>
// - process::<MemoryProcessor>
```

### Dynamic Dispatch (Trait Objects)

Dynamic dispatch uses **vtables** (virtual method tables) to resolve method calls at runtime.

**Characteristics:**
- Small runtime overhead (~1-2% in most cases)
- Smaller binary size (shared code)
- Type information available at runtime
- Enables heterogeneous collections
- Cannot use generic methods or Self except in receiver position

**Example:**
```rust
// Trait object - resolved at runtime via vtable
pub fn process(item: &dyn Processor) -> Result<()> {
    item.process()
}

// Single implementation, dispatched via vtable
let items: Vec<Box<dyn Processor>> = vec![
    Box::new(FileProcessor),
    Box::new(NetworkProcessor),
    Box::new(MemoryProcessor),
];

for item in items {
    item.process()?;
}
```

## Performance Comparison

### Generics (Static Dispatch)

**Advantages:**
- Zero runtime overhead
- Compiler can inline and optimize
- Better for performance-critical code
- Type information enables compile-time checks

**Disadvantages:**
- Larger binary size (monomorphization)
- Longer compile times
- Cannot store heterogeneous collections
- Type must be known at compile time

**Benchmark Results:**
- Generics: ~0ns overhead (inlined)
- Trait objects: ~1-2ns overhead (vtable lookup)
- In practice: negligible for most applications

### Trait Objects (Dynamic Dispatch)

**Advantages:**
- Smaller binary size
- Faster compile times
- Enables heterogeneous collections
- Type can be determined at runtime

**Disadvantages:**
- Small runtime overhead (vtable lookup)
- Cannot use generic methods
- Cannot use Self except in receiver position
- Less compiler optimization

## When to Use Each Approach

### Use Generics When:

1. **Performance is critical** - You need zero-cost abstractions
2. **Type is known at compile time** - You can specify the concrete type
3. **You need compile-time optimization** - Inlining and specialization
4. **You want smaller runtime overhead** - No vtable lookups
5. **You need generic methods** - Methods with generic parameters

**Example:**
```rust
// Generic: type known at compile time
pub fn sort<T: Ord>(items: &mut [T]) {
    items.sort();
}

// Caller specifies type
sort(&mut vec![3, 1, 2]);
sort(&mut vec!["c", "a", "b"]);
```

### Use Trait Objects When:

1. **Type is unknown at compile time** - Determined at runtime
2. **You need heterogeneous collections** - Mix different types
3. **You want smaller binary size** - Shared implementation
4. **API flexibility is important** - Accept any type implementing trait
5. **You're building plugin systems** - Plugins loaded dynamically

**Example:**
```rust
// Trait object: type determined at runtime
pub fn process(handler: &dyn EventHandler) -> Result<()> {
    handler.handle_event()
}

// Heterogeneous collection
let handlers: Vec<Box<dyn EventHandler>> = vec![
    Box::new(LogHandler),
    Box::new(MetricsHandler),
    Box::new(AlertHandler),
];

for handler in handlers {
    handler.handle_event()?;
}
```

## Patterns and Examples

### Pattern 1: Generic Trait Bounds

Use generics for maximum performance and compile-time safety.

```rust
pub trait Processor {
    fn process(&self, data: &[u8]) -> Result<Vec<u8>>;
}

pub struct Pipeline<P: Processor> {
    processor: P,
}

impl<P: Processor> Pipeline<P> {
    pub fn new(processor: P) -> Self {
        Pipeline { processor }
    }

    pub fn execute(&self, data: &[u8]) -> Result<Vec<u8>> {
        self.processor.process(data)
    }
}

// Usage
let pipeline = Pipeline::new(FileProcessor);
let result = pipeline.execute(b"data")?;
```

### Pattern 2: Trait Objects for Heterogeneous Collections

Use trait objects when you need to store different types together.

```rust
pub trait Handler: Send + Sync {
    fn handle(&self, event: Event) -> Result<()>;
}

pub struct EventBus {
    handlers: Vec<Box<dyn Handler>>,
}

impl EventBus {
    pub fn new() -> Self {
        EventBus {
            handlers: Vec::new(),
        }
    }

    pub fn subscribe(&mut self, handler: Box<dyn Handler>) {
        self.handlers.push(handler);
    }

    pub fn publish(&self, event: Event) -> Result<()> {
        for handler in &self.handlers {
            handler.handle(event.clone())?;
        }
        Ok(())
    }
}

// Usage
let mut bus = EventBus::new();
bus.subscribe(Box::new(LogHandler));
bus.subscribe(Box::new(MetricsHandler));
bus.publish(Event::UserLogin)?;
```

### Pattern 3: Combining Generics and Trait Objects

Use generics for internal implementation, trait objects for external API.

```rust
pub trait Processor {
    fn process(&self, data: &[u8]) -> Result<Vec<u8>>;
}

pub struct Pipeline {
    stages: Vec<Box<dyn Processor>>,
}

impl Pipeline {
    pub fn new() -> Self {
        Pipeline {
            stages: Vec::new(),
        }
    }

    pub fn add_stage<P: Processor + 'static>(&mut self, processor: P) {
        self.stages.push(Box::new(processor));
    }

    pub fn execute(&self, mut data: Vec<u8>) -> Result<Vec<u8>> {
        for stage in &self.stages {
            data = stage.process(&data)?;
        }
        Ok(data)
    }
}

// Usage
let mut pipeline = Pipeline::new();
pipeline.add_stage(CompressionProcessor);
pipeline.add_stage(EncryptionProcessor);
pipeline.add_stage(SerializationProcessor);
let result = pipeline.execute(data)?;
```

### Pattern 4: Sealed Traits for API Stability

Use sealed traits to prevent external implementations while allowing trait objects.

```rust
// Sealed trait pattern
pub mod sealed {
    pub trait Sealed {}
}

pub trait Handler: sealed::Sealed {
    fn handle(&self, event: Event) -> Result<()>;
}

// Only types in this module can implement Handler
pub struct LogHandler;
impl sealed::Sealed for LogHandler {}
impl Handler for LogHandler {
    fn handle(&self, event: Event) -> Result<()> {
        println!("Event: {:?}", event);
        Ok(())
    }
}

// External code cannot implement Handler
// pub struct CustomHandler; // Error: cannot implement sealed trait
```

### Pattern 5: Associated Types for Flexibility

Use associated types to provide flexibility while maintaining type safety.

```rust
pub trait Processor {
    type Input;
    type Output;
    type Error;

    fn process(&self, input: Self::Input) -> Result<Self::Output, Self::Error>;
}

pub struct StringProcessor;

impl Processor for StringProcessor {
    type Input = String;
    type Output = String;
    type Error = std::string::FromUtf8Error;

    fn process(&self, input: String) -> Result<String, Self::Error> {
        Ok(input.to_uppercase())
    }
}

// Usage
let processor = StringProcessor;
let result = processor.process("hello".to_string())?;
```

## Best Practices

### 1. Default to Generics

Start with generics for better performance and compile-time safety. Only use trait objects when necessary.

```rust
// ✅ Prefer generics
pub fn process<T: Processor>(item: T) -> Result<()> {
    item.process()
}

// ❌ Avoid unnecessary trait objects
pub fn process(item: &dyn Processor) -> Result<()> {
    item.process()
}
```

### 2. Use Trait Objects at Boundaries

Use trait objects for external APIs and plugin systems where type flexibility is needed.

```rust
// ✅ Trait object at API boundary
pub fn register_handler(handler: Box<dyn Handler>) {
    // ...
}

// ❌ Generic in public API (forces caller to know type)
pub fn register_handler<H: Handler + 'static>(handler: H) {
    // ...
}
```

### 3. Combine Approaches Strategically

Use generics internally for performance, trait objects externally for flexibility.

```rust
// ✅ Generic internally, trait object externally
pub struct Pipeline {
    stages: Vec<Box<dyn Processor>>,
}

impl Pipeline {
    pub fn add_stage<P: Processor + 'static>(&mut self, processor: P) {
        self.stages.push(Box::new(processor));
    }
}
```

### 4. Document Trait Bounds Clearly

Make trait requirements explicit in documentation.

```rust
/// Processes data using the provided processor.
///
/// # Type Parameters
///
/// * `P` - The processor type, must implement `Processor` trait
///
/// # Performance
///
/// This function uses static dispatch (generics) for zero-cost abstraction.
pub fn process<P: Processor>(processor: P, data: &[u8]) -> Result<Vec<u8>> {
    processor.process(data)
}
```

### 5. Consider Lifetime Bounds

Be explicit about lifetime requirements in trait objects.

```rust
// ✅ Explicit lifetime bounds
pub fn handle(handler: &dyn Handler + 'static) {
    // ...
}

// ✅ Lifetime parameter
pub fn handle<'a>(handler: &'a dyn Handler) {
    // ...
}
```

## Common Pitfalls

### Pitfall 1: Trait Objects with Generic Methods

Trait objects cannot have generic methods.

```rust
// ❌ Won't compile
pub trait Processor {
    fn process<T: Serialize>(&self, item: T) -> Result<Vec<u8>>;
}

// ✅ Use associated types instead
pub trait Processor {
    type Item: Serialize;
    fn process(&self, item: Self::Item) -> Result<Vec<u8>>;
}
```

### Pitfall 2: Unnecessary Trait Objects

Don't use trait objects when generics would work.

```rust
// ❌ Unnecessary trait object
pub fn sort(items: &mut [Box<dyn Ord>]) {
    items.sort_by(|a, b| a.cmp(b));
}

// ✅ Use generic
pub fn sort<T: Ord>(items: &mut [T]) {
    items.sort();
}
```

### Pitfall 3: Ignoring Lifetime Issues

Trait objects require careful lifetime management.

```rust
// ❌ Dangling reference
pub fn get_handler() -> &'static dyn Handler {
    let handler = LogHandler;
    &handler // Error: handler doesn't live long enough
}

// ✅ Return owned trait object
pub fn get_handler() -> Box<dyn Handler> {
    Box::new(LogHandler)
}
```

### Pitfall 4: Over-Constraining Trait Bounds

Don't add unnecessary trait bounds.

```rust
// ❌ Over-constrained
pub fn process<T: Processor + Clone + Debug + Send + Sync>(item: T) {
    // ...
}

// ✅ Only required bounds
pub fn process<T: Processor>(item: T) {
    // ...
}
```

## Related Topics

- [Trait-Based Design Best Practices](../../best-practices/rust/trait-based-design.md)
- [Generics and Traits](../../best-practices/rust/generics-and-traits.md)
- [Trait System Knowledge Base](../../knowledge-base/rust/traits/trait-system.md)
- [Trait Objects Knowledge Base](../../knowledge-base/rust/traits/trait-objects.md)

## Summary

| Aspect | Generics | Trait Objects |
|--------|----------|---------------|
| Dispatch | Static (compile-time) | Dynamic (runtime) |
| Performance | Zero overhead | ~1-2ns overhead |
| Binary Size | Larger (monomorphization) | Smaller (shared code) |
| Heterogeneous Collections | No | Yes |
| Generic Methods | Yes | No |
| Type Known At | Compile time | Runtime |
| Best For | Performance-critical code | Flexible APIs, plugins |

