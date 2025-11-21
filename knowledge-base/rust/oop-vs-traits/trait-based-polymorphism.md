# Trait-Based Polymorphism

## Overview

Trait-based polymorphism is Rust's primary approach to achieving polymorphic behavior. This document explains how traits enable polymorphism, the differences between static and dynamic dispatch, and when to use each approach.

## Key Concepts

- **Trait**: A collection of methods that types can implement
- **Static Dispatch**: Compile-time polymorphism using generics
- **Dynamic Dispatch**: Runtime polymorphism using trait objects
- **Trait Object**: A pointer to a type that implements a trait
- **Object Safety**: Requirements for using trait objects
- **Monomorphization**: Generating specialized code for each type

## Static Dispatch with Generics

### Generic Functions

Use generics for compile-time polymorphism:

```rust
trait Animal {
    fn speak(&self);
}

fn make_sound<T: Animal>(animal: &T) {
    animal.speak();
}

struct Dog;
impl Animal for Dog {
    fn speak(&self) {
        println!("Woof!");
    }
}

struct Cat;
impl Animal for Cat {
    fn speak(&self) {
        println!("Meow!");
    }
}

let dog = Dog;
make_sound(&dog);  // Generates Dog-specific code

let cat = Cat;
make_sound(&cat);  // Generates Cat-specific code
```

### Monomorphization

Rust generates specialized code for each type:

```rust
// This generic function:
fn print_value<T: std::fmt::Display>(value: T) {
    println!("{}", value);
}

// Generates these specialized functions:
// fn print_value_i32(value: i32) { ... }
// fn print_value_String(value: String) { ... }
// fn print_value_f64(value: f64) { ... }
```

### Performance Benefits

Static dispatch has zero runtime overhead:

```rust
// ✅ No runtime cost - dispatch is resolved at compile time
fn process<T: Animal>(animal: &T) {
    animal.speak();
}

// ❌ Runtime cost - dispatch is resolved at runtime
fn process(animal: &dyn Animal) {
    animal.speak();
}
```

## Dynamic Dispatch with Trait Objects

### Trait Objects

Use trait objects for runtime polymorphism:

```rust
trait Animal {
    fn speak(&self);
}

struct Dog;
impl Animal for Dog {
    fn speak(&self) {
        println!("Woof!");
    }
}

struct Cat;
impl Animal for Cat {
    fn speak(&self) {
        println!("Meow!");
    }
}

let animals: Vec<Box<dyn Animal>> = vec![
    Box::new(Dog),
    Box::new(Cat),
];

for animal in animals {
    animal.speak();  // Dispatch resolved at runtime
}
```

### Creating Trait Objects

Different ways to create trait objects:

```rust
trait Animal {
    fn speak(&self);
}

struct Dog;
impl Animal for Dog {
    fn speak(&self) {
        println!("Woof!");
    }
}

// Box<dyn Trait>
let animal: Box<dyn Animal> = Box::new(Dog);

// &dyn Trait
let animal: &dyn Animal = &Dog;

// &mut dyn Trait
let mut dog = Dog;
let animal: &mut dyn Animal = &mut dog;
```

### Virtual Method Tables

Trait objects use virtual method tables:

```rust
// Trait object contains:
// 1. Pointer to the actual data
// 2. Pointer to the virtual method table (vtable)

let animal: Box<dyn Animal> = Box::new(Dog);
// animal contains:
// - pointer to Dog instance
// - pointer to Dog's vtable for Animal trait
```

## Object Safety

### Object-Safe Traits

Traits must be object-safe to use as trait objects:

```rust
// ✅ Object-safe trait
trait Animal {
    fn speak(&self);
}

// ❌ Not object-safe - has generic methods
trait Container {
    fn get<T>(&self) -> T;  // Generic method
}

// ❌ Not object-safe - returns Self
trait Cloneable {
    fn clone(&self) -> Self;
}
```

### Making Traits Object-Safe

Avoid generic methods and Self returns:

```rust
// ❌ Not object-safe
trait Drawable {
    fn draw<T: Canvas>(&self, canvas: &T);
}

// ✅ Object-safe
trait Drawable {
    fn draw(&self, canvas: &dyn Canvas);
}
```

## Choosing Between Static and Dynamic Dispatch

### Use Static Dispatch When:

- You know all types at compile time
- Performance is critical
- You want zero runtime overhead
- You're building generic libraries

```rust
// ✅ Static dispatch
fn process<T: Animal>(animal: &T) {
    animal.speak();
}
```

### Use Dynamic Dispatch When:

- You have heterogeneous collections
- You need runtime flexibility
- You're building plugin systems
- The performance overhead is acceptable

```rust
// ✅ Dynamic dispatch
let animals: Vec<Box<dyn Animal>> = vec![
    Box::new(Dog),
    Box::new(Cat),
];
```

## Common Patterns

### Heterogeneous Collections

Store different types in a collection:

```rust
trait Animal {
    fn speak(&self);
}

struct Dog;
impl Animal for Dog {
    fn speak(&self) {
        println!("Woof!");
    }
}

struct Cat;
impl Animal for Cat {
    fn speak(&self) {
        println!("Meow!");
    }
}

let animals: Vec<Box<dyn Animal>> = vec![
    Box::new(Dog),
    Box::new(Cat),
    Box::new(Dog),
];

for animal in animals {
    animal.speak();
}
```

### Plugin Systems

Use trait objects for plugin systems:

```rust
trait Plugin {
    fn name(&self) -> &str;
    fn execute(&self);
}

struct PluginA;
impl Plugin for PluginA {
    fn name(&self) -> &str {
        "Plugin A"
    }
    
    fn execute(&self) {
        println!("Executing Plugin A");
    }
}

let plugins: Vec<Box<dyn Plugin>> = vec![
    Box::new(PluginA),
];

for plugin in plugins {
    println!("Running {}", plugin.name());
    plugin.execute();
}
```

## Performance Considerations

### Static Dispatch Overhead

Monomorphization can increase binary size:

```rust
// This generic function:
fn print_value<T: std::fmt::Display>(value: T) {
    println!("{}", value);
}

// Generates code for every type used:
// print_value_i32, print_value_String, print_value_f64, ...
// This can increase binary size
```

### Dynamic Dispatch Overhead

Trait objects have runtime cost:

```rust
// ✅ No runtime cost
fn process<T: Animal>(animal: &T) {
    animal.speak();  // Direct call
}

// ❌ Runtime cost
fn process(animal: &dyn Animal) {
    animal.speak();  // Virtual method call through vtable
}
```

## Common Pitfalls

### ❌ Over-Using Trait Objects

```rust
// ❌ Unnecessary trait object
fn process(animal: &dyn Animal) {
    animal.speak();
}

// ✅ Use generics when possible
fn process<T: Animal>(animal: &T) {
    animal.speak();
}
```

### ❌ Forgetting Object Safety

```rust
// ❌ This doesn't compile - not object-safe
trait Container {
    fn get<T>(&self) -> T;
}

let container: Box<dyn Container> = Box::new(MyContainer);

// ✅ Make it object-safe
trait Container {
    fn get(&self) -> Box<dyn std::any::Any>;
}
```

## Best Practices

1. **Use static dispatch by default** - Better performance
2. **Use dynamic dispatch when needed** - For heterogeneous collections
3. **Keep traits object-safe** - Avoid generic methods and Self returns
4. **Document dispatch choice** - Make it clear why you chose each approach
5. **Profile before optimizing** - Measure the actual performance impact
6. **Consider binary size** - Monomorphization can increase binary size

## Related Topics

- [OOP Patterns in Rust](./oop-patterns-in-rust.md) - How OOP patterns map to Rust
- [When to Use Each](./when-to-use-each.md) - Decision guidance
- [Trait-Based Design Best Practices](../../best-practices/rust/trait-based-design.md) - Practical guidance
