# Trait Objects and Dynamic Dispatch

## Overview

Trait objects enable dynamic dispatch in Rust, allowing you to work with types that implement a trait without knowing the concrete type at compile time. This document explains how trait objects work, their performance characteristics, and when to use them.

## Key Concepts

- **Dynamic Dispatch**: Runtime method lookup using virtual function tables
- **Trait Object**: A reference or pointer to a type implementing a trait
- **Object Safety**: Requirements for a trait to be used as a trait object
- **Virtual Function Table (vtable)**: Runtime structure containing method pointers
- **Unsized Type**: A type whose size is not known at compile time

## Trait Objects Basics

### Creating Trait Objects

Trait objects are created using `dyn Trait` syntax:

```rust
trait Animal {
    fn speak(&self) -> String;
}

struct Dog;
impl Animal for Dog {
    fn speak(&self) -> String {
        "Woof!".to_string()
    }
}

// Trait object references
let dog = Dog;
let animal_ref: &dyn Animal = &dog;
let animal_box: Box<dyn Animal> = Box::new(Dog);

// Collections of trait objects
let animals: Vec<Box<dyn Animal>> = vec![
    Box::new(Dog),
];
```

### Using Trait Objects

Trait objects are used like any other reference:

```rust
fn make_sound(animal: &dyn Animal) {
    println!("{}", animal.speak());
}

let dog = Dog;
make_sound(&dog);
```

## Object Safety

Not all traits can be used as trait objects. A trait is object-safe if:

1. All methods return `Self` or `Box<Self>` (not bare `Self`)
2. No generic methods
3. No `Self: Sized` bounds

### ✅ Object-Safe Traits

```rust
// ✅ Object-safe: no generic methods, no Self returns
trait Drawable {
    fn draw(&self);
    fn get_name(&self) -> String;
}

// ✅ Object-safe: returns Box<Self>
trait Cloneable {
    fn clone_box(&self) -> Box<dyn Cloneable>;
}
```

### ❌ Non-Object-Safe Traits

```rust
// ❌ Not object-safe: generic method
trait Generic {
    fn process<T>(&self, val: T);
}

// ❌ Not object-safe: returns Self
trait Factory {
    fn create() -> Self;
}

// ❌ Not object-safe: Self in parameter
trait Comparable {
    fn compare(&self, other: Self) -> bool;
}
```

## Dynamic Dispatch Mechanism

### Virtual Function Tables

When you create a trait object, Rust creates a virtual function table (vtable):

```rust
trait Animal {
    fn speak(&self) -> String;
    fn move_around(&mut self);
}

// Trait object contains:
// 1. Pointer to the actual data
// 2. Pointer to the vtable
struct TraitObject {
    data: *mut (),
    vtable: *const VTable,
}

struct VTable {
    drop: fn(*mut ()),
    speak: fn(*const ()) -> String,
    move_around: fn(*mut ()),
}
```

### Performance Implications

Dynamic dispatch has runtime overhead:

```rust
// ✅ Static dispatch: no runtime overhead
fn process_dog(dog: &Dog) {
    println!("{}", dog.speak());
}

// ❌ Dynamic dispatch: runtime method lookup
fn process_animal(animal: &dyn Animal) {
    println!("{}", animal.speak());
}
```

The overhead is typically small (one indirect function call), but it prevents inlining and other optimizations.

## Trait Object Patterns

### Heterogeneous Collections

Store different types implementing the same trait:

```rust
trait Shape {
    fn area(&self) -> f64;
}

struct Circle { radius: f64 }
impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

struct Rectangle { width: f64, height: f64 }
impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

let shapes: Vec<Box<dyn Shape>> = vec![
    Box::new(Circle { radius: 5.0 }),
    Box::new(Rectangle { width: 3.0, height: 4.0 }),
];

for shape in shapes {
    println!("Area: {}", shape.area());
}
```

### Returning Different Types

Return different types from a function:

```rust
trait Reader {
    fn read(&mut self) -> Option<String>;
}

fn get_reader(source: &str) -> Box<dyn Reader> {
    if source.starts_with("http") {
        Box::new(HttpReader::new(source))
    } else {
        Box::new(FileReader::new(source))
    }
}
```

### Callback Functions

Store callbacks with different types:

```rust
trait EventHandler {
    fn handle(&self, event: &str);
}

struct EventBus {
    handlers: Vec<Box<dyn EventHandler>>,
}

impl EventBus {
    fn subscribe(&mut self, handler: Box<dyn EventHandler>) {
        self.handlers.push(handler);
    }
    
    fn emit(&self, event: &str) {
        for handler in &self.handlers {
            handler.handle(event);
        }
    }
}
```

## Trait Object Ownership

### References

```rust
// Borrowed trait object
fn process(animal: &dyn Animal) {
    println!("{}", animal.speak());
}

// Mutable borrowed trait object
fn modify(animal: &mut dyn Animal) {
    animal.move_around();
}
```

### Boxes

```rust
// Owned trait object
fn take_ownership(animal: Box<dyn Animal>) {
    println!("{}", animal.speak());
}

// Trait object in a struct
struct Zoo {
    animals: Vec<Box<dyn Animal>>,
}
```

### Custom Pointers

```rust
use std::rc::Rc;
use std::sync::Arc;

// Reference-counted trait object
let animal: Rc<dyn Animal> = Rc::new(Dog);

// Thread-safe trait object
let animal: Arc<dyn Animal> = Arc::new(Dog);
```

## Implementing Clone for Trait Objects

Since `Clone` is not object-safe, you need a workaround:

```rust
trait Cloneable: Clone {
    fn clone_box(&self) -> Box<dyn Cloneable>;
}

impl<T: 'static + Clone> Cloneable for T {
    fn clone_box(&self) -> Box<dyn Cloneable> {
        Box::new(self.clone())
    }
}

impl Clone for Box<dyn Cloneable> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}
```

## Common Pitfalls

### ❌ Forgetting Lifetime Bounds

```rust
// ❌ Might not compile: lifetime issues
trait Handler {
    fn handle(&self, data: &str);
}

// ✅ Explicit lifetime bounds
trait Handler {
    fn handle(&self, data: &str);
}

fn store_handler(h: Box<dyn Handler + 'static>) {
    // ...
}
```

### ❌ Trying to Use Non-Object-Safe Traits

```rust
// ❌ Won't compile: not object-safe
trait Generic {
    fn process<T>(&self, val: T);
}

let handlers: Vec<Box<dyn Generic>> = vec![]; // Error!

// ✅ Use a wrapper type
struct GenericWrapper<T> {
    handler: Box<dyn Fn(T)>,
}
```

### ❌ Unnecessary Dynamic Dispatch

```rust
// ❌ Unnecessary: use generics instead
fn process(animal: &dyn Animal) {
    println!("{}", animal.speak());
}

// ✅ Better: use generics for static dispatch
fn process<T: Animal>(animal: &T) {
    println!("{}", animal.speak());
}
```

## Performance Considerations

### Static vs Dynamic Dispatch

```rust
// Static dispatch: monomorphized at compile time
fn static_dispatch<T: Animal>(animal: &T) {
    animal.speak();
}

// Dynamic dispatch: runtime method lookup
fn dynamic_dispatch(animal: &dyn Animal) {
    animal.speak();
}

// Benchmark results (typical):
// Static: ~1ns (inlined)
// Dynamic: ~5-10ns (one indirect call)
```

### When to Use Each

- **Static Dispatch**: When you know the type at compile time, or when performance is critical
- **Dynamic Dispatch**: When you need heterogeneous collections or flexible APIs

## Related Topics

- [Trait System Fundamentals](./trait-system.md) - Core trait concepts
- [Blanket Implementations](./blanket-implementations.md) - Generic trait implementations
- [Advanced Trait Patterns](./advanced-trait-patterns.md) - GATs and specialization
- [Trait-Based Design](../oop-vs-traits/trait-based-polymorphism.md) - Design patterns with traits
