# Trait Composition

## Overview

Trait composition allows combining multiple traits to create complex behaviors. This document explains how to compose traits effectively and the patterns that emerge from trait composition.

## Key Concepts

- **Trait Bounds**: Expressing trait relationships
- **Supertrait**: A trait that another trait depends on
- **Blanket Implementations**: Implementing traits for all types satisfying conditions
- **Trait Objects**: Using composed traits with dynamic dispatch
- **Default Implementations**: Providing default behavior in traits

## Trait Bounds

### Single Trait Bound

Require a single trait:

```rust
trait Drawable {
    fn draw(&self);
}

fn render<T: Drawable>(item: &T) {
    item.draw();
}
```

### Multiple Trait Bounds

Require multiple traits:

```rust
trait Drawable {
    fn draw(&self);
}

trait Movable {
    fn move_to(&mut self, x: i32, y: i32);
}

fn render_and_move<T: Drawable + Movable>(item: &mut T) {
    item.draw();
    item.move_to(10, 20);
}
```

### Where Clauses

Use where clauses for complex bounds:

```rust
fn render<T>(item: &T)
where
    T: Drawable + Movable + Clone,
{
    item.draw();
}
```

## Supertraits

### Trait Inheritance

Create trait hierarchies:

```rust
trait Animal {
    fn speak(&self);
}

trait Mammal: Animal {
    fn nurse_young(&self);
}

struct Dog;

impl Animal for Dog {
    fn speak(&self) {
        println!("Woof!");
    }
}

impl Mammal for Dog {
    fn nurse_young(&self) {
        println!("Nursing puppies");
    }
}

fn care_for_mammal<T: Mammal>(mammal: &T) {
    mammal.speak();
    mammal.nurse_young();
}
```

### Multiple Supertraits

Combine multiple supertraits:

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

struct Shape;

impl Drawable for Shape {
    fn draw(&self) {
        println!("Drawing");
    }
}

impl Movable for Shape {
    fn move_to(&mut self, x: i32, y: i32) {
        println!("Moving to ({}, {})", x, y);
    }
}

impl GameObject for Shape {
    fn update(&mut self) {
        println!("Updating");
    }
}
```

## Blanket Implementations

### Implementing for All Types

Implement a trait for all types satisfying a condition:

```rust
trait Printable {
    fn print(&self);
}

// Implement Printable for all types that implement Display
impl<T: std::fmt::Display> Printable for T {
    fn print(&self) {
        println!("{}", self);
    }
}

let num = 42;
num.print();  // Works because i32 implements Display

let s = "hello";
s.print();  // Works because &str implements Display
```

### Conditional Implementations

Implement traits conditionally:

```rust
trait Cloneable {
    fn clone_me(&self) -> Self;
}

// Implement for all types that implement Clone
impl<T: Clone> Cloneable for T {
    fn clone_me(&self) -> Self {
        self.clone()
    }
}

let v = vec![1, 2, 3];
let v2 = v.clone_me();
```

## Default Implementations

### Providing Defaults

Provide default implementations in traits:

```rust
trait Animal {
    fn speak(&self);
    
    fn describe(&self) {
        println!("This is an animal");
    }
}

struct Dog;

impl Animal for Dog {
    fn speak(&self) {
        println!("Woof!");
    }
    // describe() uses default implementation
}

let dog = Dog;
dog.speak();
dog.describe();  // Uses default implementation
```

### Overriding Defaults

Override default implementations:

```rust
trait Animal {
    fn speak(&self);
    
    fn describe(&self) {
        println!("This is an animal");
    }
}

struct Dog;

impl Animal for Dog {
    fn speak(&self) {
        println!("Woof!");
    }
    
    fn describe(&self) {
        println!("This is a dog");
    }
}

let dog = Dog;
dog.describe();  // Uses overridden implementation
```

## Trait Objects with Composition

### Composing Trait Objects

Use trait objects with composed traits:

```rust
trait Drawable {
    fn draw(&self);
}

trait Movable {
    fn move_to(&mut self, x: i32, y: i32);
}

trait GameObject: Drawable + Movable {}

struct Shape;

impl Drawable for Shape {
    fn draw(&self) {
        println!("Drawing");
    }
}

impl Movable for Shape {
    fn move_to(&mut self, x: i32, y: i32) {
        println!("Moving to ({}, {})", x, y);
    }
}

impl GameObject for Shape {}

let mut objects: Vec<Box<dyn GameObject>> = vec![
    Box::new(Shape),
];

for obj in &objects {
    obj.draw();
}
```

## Common Patterns

### Extension Traits

Add methods to existing types:

```rust
trait StringExt {
    fn shout(&self) -> String;
}

impl StringExt for str {
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }
}

let s = "hello";
println!("{}", s.shout());  // HELLO!
```

### Sealed Traits

Prevent external implementations:

```rust
mod sealed {
    pub trait Sealed {}
    
    impl Sealed for i32 {}
    impl Sealed for String {}
}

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

// ❌ Can't implement MyTrait for other types
// impl MyTrait for f64 { ... }  // Error
```

## Common Pitfalls

### ❌ Over-Composing Traits

```rust
// ❌ Too many trait bounds
fn process<T: A + B + C + D + E + F>(item: &T) {
    // ...
}

// ✅ Create a composed trait
trait Complex: A + B + C + D + E + F {}

fn process<T: Complex>(item: &T) {
    // ...
}
```

### ❌ Circular Trait Dependencies

```rust
// ❌ Circular dependency
trait A: B {}
trait B: A {}

// ✅ Break the cycle
trait A {}
trait B: A {}
```

## Best Practices

1. **Keep traits focused** - Single responsibility principle
2. **Use trait bounds** - Express requirements clearly
3. **Provide defaults** - Reduce boilerplate
4. **Use blanket implementations** - Reduce code duplication
5. **Document trait relationships** - Make it clear how traits relate
6. **Use sealed traits** - Control implementations when needed

## Related Topics

- [Composition Over Inheritance](./composition-over-inheritance.md) - Using composition
- [Mixin Patterns](./mixin-patterns.md) - Mixin-like patterns in Rust
- [Trait-Based Design Best Practices](../../best-practices/rust/trait-based-design.md) - Practical guidance
