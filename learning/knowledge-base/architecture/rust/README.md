# Rust Architecture Patterns

This directory contains comprehensive guides on architectural patterns and design approaches specific to Rust. These patterns leverage Rust's unique features (ownership, traits, type system) to build scalable, maintainable systems.

## Overview

Rust provides multiple approaches to solving architectural problems. This guide covers:

- **Trait-Based Polymorphism**: Using traits for flexible, composable designs
- **Event-Driven Architecture**: Building loosely-coupled systems with async/await
- **Plugin Architecture**: Creating extensible systems with dynamic loading
- **ECS Patterns**: Data-oriented design for high-performance systems

## Quick Navigation

### Polymorphism and Design

- [Trait-Based Polymorphism](./trait-based-polymorphism.md) - Static and dynamic dispatch patterns
- [Dependency Inversion](./dependency-inversion.md) - Inverting control flow with traits
- [Command Bus](./command-bus.md) - Command pattern implementation

### Event-Driven Systems

- [Event-Driven Architecture](./event-driven-architecture.md) - Event systems and pub/sub patterns
- [State Machines](./state-machines.md) - State management patterns

### Extensibility

- [Plugin Architecture](./plugin-architecture.md) - Dynamic loading and plugin systems
- [CLI Architecture Patterns](./cli-architecture-patterns.md) - CLI-specific patterns

### Data-Oriented Design

- [ECS Patterns](./ecs-patterns.md) - Entity-component-system design
- [Modular Composition](./modular-composition.md) - Layered and modular architectures

### Domain-Driven Design

- [Domain-Driven Design](./domain-driven-design.md) - DDD in Rust
- [Microservice Patterns](./microservice-patterns.md) - Microservice CLI workers

## Choosing an Architecture Pattern

### For CLI Applications

Start with **modular composition** and **trait-based polymorphism**. Add **event-driven architecture** if you need inter-component communication. Consider **plugin architecture** if extensibility is required.

### For High-Performance Systems

Use **ECS patterns** for data-oriented design with excellent cache locality. Combine with **event-driven architecture** for reactive systems.

### For Complex Business Logic

Apply **domain-driven design** with **trait-based polymorphism** for flexible, maintainable code. Use **state machines** for complex workflows.

### For Extensible Systems

Implement **plugin architecture** with **trait-based design**. Consider **event-driven architecture** for loose coupling.

## Key Principles

### 1. Leverage Rust's Type System

Use types to encode invariants and constraints. The compiler becomes your ally in catching errors early.

```rust
// Type-driven design: impossible states are unrepresentable
pub enum State {
    Idle,
    Running { task_id: TaskId },
    Completed { result: Result<Output, Error> },
}
```

### 2. Prefer Composition Over Inheritance

Rust doesn't have inheritance. Use trait composition and embedding to build complex types.

```rust
// Composition: combine traits for flexible behavior
pub struct Handler<T: Processor> {
    processor: T,
    logger: Logger,
}
```

### 3. Use Traits for Abstraction

Traits define contracts and enable polymorphism without inheritance.

```rust
// Trait-based abstraction
pub trait EventHandler: Send + Sync {
    async fn handle(&self, event: Event) -> Result<()>;
}
```

### 4. Embrace Async/Await

Rust's async/await enables efficient concurrent systems without threads.

```rust
// Async event handling
pub async fn process_events(rx: &mut Receiver<Event>) {
    while let Some(event) = rx.recv().await {
        handle_event(event).await;
    }
}
```

### 5. Minimize Unsafe Code

Keep unsafe code isolated and well-documented. Most Rust code should be safe.

```rust
// Unsafe code isolated in plugin loading
unsafe {
    let plugin = lib.get::<*mut dyn Plugin>(b"create_plugin")?;
    (*plugin).initialize();
}
```

## Common Patterns by Use Case

| Use Case | Primary Pattern | Secondary Patterns |
|----------|-----------------|-------------------|
| CLI tool | Modular composition | Trait-based polymorphism |
| Event processor | Event-driven | State machines |
| Game engine | ECS | Event-driven |
| Plugin system | Plugin architecture | Trait-based design |
| Microservice | Domain-driven design | Event-driven |
| Data pipeline | Modular composition | Functional patterns |

## Performance Considerations

### Static vs Dynamic Dispatch

- **Generics (Static Dispatch)**: Zero runtime overhead, larger binary
- **Trait Objects (Dynamic Dispatch)**: Small runtime overhead (~1-2%), flexible APIs

Choose based on your performance requirements and API design needs.

### Memory Layout

- **Trait-Based**: Flexible but may have pointer indirection
- **ECS**: Cache-friendly dense storage, excellent for bulk operations
- **Modular**: Depends on component organization

### Concurrency

- **Event-Driven**: Efficient async/await with tokio
- **ECS**: Massively parallel system execution
- **Plugin**: Depends on plugin implementation

## Anti-Patterns to Avoid

### 1. Over-Engineering

Don't use complex patterns for simple problems. Start simple and refactor as needed.

```rust
// ❌ Over-engineered for simple case
pub trait SimpleTask: Send + Sync {
    async fn execute(&self) -> Result<()>;
}

// ✅ Simple and direct
pub async fn execute_task(task: impl Fn() -> BoxFuture<'static, Result<()>>) {
    task().await?;
}
```

### 2. Trait Object Abuse

Don't use trait objects when generics would work better.

```rust
// ❌ Unnecessary trait object
pub fn process(handler: Box<dyn Handler>) { }

// ✅ Generic is better
pub fn process<H: Handler>(handler: H) { }
```

### 3. Ignoring Ownership

Don't fight Rust's ownership system. Embrace it.

```rust
// ❌ Unnecessary cloning
pub fn handle(data: Arc<Mutex<Data>>) {
    let data = data.lock().unwrap().clone();
}

// ✅ Borrow when possible
pub fn handle(data: &Data) {
    // Use reference
}
```

### 4. Premature Optimization

Don't optimize before profiling. Measure first.

```rust
// ❌ Premature optimization
pub fn process(items: Vec<Item>) -> Vec<Result> {
    items.into_iter()
        .map(|item| process_item(item))
        .collect()
}

// ✅ Profile first, then optimize if needed
```

## Related Documentation

- **Best Practices**: [best-practices/rust/](../../best-practices/rust/)
- **Knowledge Base**: [knowledge-base/rust/](../../knowledge-base/rust/)
- **Testing**: [testing/rust/](../../testing/rust/)
- **Steering**: [.ai/control-sack/architecture-standards.md](../../.ai/control-sack/architecture-standards.md)

## Further Reading

- [Rust Book - Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [Rust Book - Smart Pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)
- [Bevy ECS Documentation](https://docs.rs/bevy_ecs/)

