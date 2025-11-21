# Rust Trait-Based Polymorphism Demo

A comprehensive demonstration of trait-based design patterns in Rust, showing how to use traits for polymorphism instead of inheritance.

## Architecture

This project demonstrates four key trait-based patterns:

### 1. Generic Trait Implementations (Compile-Time Polymorphism)

Using generics with trait bounds provides zero-cost abstractions where the compiler generates specialized code for each type.

```rust
fn log_with_generic<L: Logger>(logger: &L, message: &str) {
    logger.log(message);
}
```

**Advantages**:
- Zero runtime overhead
- Monomorphization generates optimized code
- Type information available at compile time

**Disadvantages**:
- Code bloat from monomorphization
- Cannot store different types in collections
- Requires type information at compile time

### 2. Trait Objects (Runtime Polymorphism)

Trait objects (`dyn Trait`) enable runtime polymorphism through dynamic dispatch.

```rust
fn log_with_trait_object(logger: &dyn Logger, message: &str) {
    logger.log(message);
}
```

**Advantages**:
- Can store different types in collections
- Flexible runtime behavior
- No code bloat

**Disadvantages**:
- Runtime overhead from virtual dispatch
- Cannot use associated types directly
- Requires object safety

### 3. Associated Types

Associated types allow traits to define output types that depend on the implementing type.

```rust
pub trait DataProcessor {
    type Input;
    type Output;
    fn process(&self, input: Self::Input) -> Self::Output;
}
```

**Use Cases**:
- Iterator trait with `Item` type
- Future trait with `Output` type
- Custom domain-specific types

### 4. Strategy Pattern

The strategy pattern uses traits to select algorithms at runtime.

```rust
pub trait SortStrategy {
    fn sort(&self, data: &mut [i32]);
}
```

**Benefits**:
- Encapsulates algorithms
- Makes algorithms interchangeable
- Follows Open/Closed Principle

## Running the Demo

```bash
# Run the main program
cargo run

# Run tests
cargo test

# Run with output
cargo run -- 2>&1 | head -20
```

## Key Concepts

### Trait Bounds

Trait bounds specify which traits a generic type must implement:

```rust
fn process<T: DataProcessor>(processor: &T, input: T::Input) -> T::Output {
    processor.process(input)
}
```

### Blanket Implementations

Implement a trait for all types satisfying a condition:

```rust
impl<T: Logger> SomeOtherTrait for T {
    // Implementation for all types implementing Logger
}
```

### Object Safety

Not all traits can be used as trait objects. A trait is object-safe if:
- It doesn't have `Self` in method signatures (except `self`)
- It doesn't have generic type parameters
- It doesn't have associated types (in most cases)

## Performance Considerations

### Compile-Time Polymorphism (Generics)

- **Monomorphization**: Compiler generates specialized code for each type
- **Code Size**: Can increase binary size significantly
- **Runtime**: Zero overhead, as fast as hand-written code
- **Best For**: Performance-critical code, small number of types

### Runtime Polymorphism (Trait Objects)

- **Virtual Dispatch**: One level of indirection per method call
- **Code Size**: Smaller binaries, shared code
- **Runtime**: Small overhead from virtual dispatch (typically 1-2% for most applications)
- **Best For**: Flexible designs, many types, when code size matters

## Security Considerations

- Trait objects require object safety, which prevents some unsafe patterns
- Trait bounds help enforce type safety at compile time
- Associated types provide type-safe abstractions

## Testing

The project includes unit tests for all implementations:

```bash
cargo test
```

Tests verify:
- Logger implementations work correctly
- Data processors handle various inputs
- Sorting strategies produce correct results
- Generic and trait object approaches work identically

## Further Reading

- [Rust Book: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [Rust Book: Trait Objects](https://doc.rust-lang.org/book/ch17-02-using-trait-objects.html)
- [Rust API Guidelines: Trait Objects](https://rust-lang.github.io/api-guidelines/type-safety.html#c-generic-reader-writer)
- [Rust Design Patterns: Strategy](https://rust-lang.github.io/api-guidelines/type-safety.html)

## License

MIT
