# OOP Patterns in Rust

## Overview

Object-oriented programming patterns can be implemented in Rust, but often Rust idioms provide better solutions. This document explains how OOP patterns map to Rust and when to use each approach.

## Key Concepts

- **Encapsulation**: Hiding implementation details
- **Inheritance**: Code reuse through class hierarchies
- **Polymorphism**: Different types responding to the same interface
- **Trait-Based Design**: Rust's approach to polymorphism
- **Composition**: Building complex types from simpler ones
- **Sealed Traits**: Preventing external implementations

## Encapsulation

### Module-Based Encapsulation

Rust uses modules for encapsulation:

```rust
mod person {
    pub struct Person {
        name: String,  // Private field
        age: u32,      // Private field
    }
    
    impl Person {
        pub fn new(name: String, age: u32) -> Self {
            Person { name, age }
        }
        
        pub fn name(&self) -> &str {
            &self.name
        }
        
        pub fn age(&self) -> u32 {
            self.age
        }
    }
}

use person::Person;

let person = Person::new("Alice".to_string(), 30);
println!("{} is {} years old", person.name(), person.age());
```

### Visibility Rules

Control visibility with pub:

```rust
pub struct Point {
    pub x: i32,      // Public field
    y: i32,          // Private field
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }
    
    pub fn y(&self) -> i32 {
        self.y
    }
}
```

## Inheritance vs Composition

### Inheritance in OOP

Traditional OOP uses inheritance:

```
Animal
  ├── Dog
  ├── Cat
  └── Bird
```

### Composition in Rust

Rust uses composition and traits:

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

fn make_sound(animal: &dyn Animal) {
    animal.speak();
}

let dog = Dog;
make_sound(&dog);
```

### Trait Composition

Combine traits for complex behavior:

```rust
trait Drawable {
    fn draw(&self);
}

trait Movable {
    fn move_to(&mut self, x: i32, y: i32);
}

struct Shape {
    x: i32,
    y: i32,
}

impl Drawable for Shape {
    fn draw(&self) {
        println!("Drawing at ({}, {})", self.x, self.y);
    }
}

impl Movable for Shape {
    fn move_to(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
    }
}
```

## Polymorphism

### Trait Objects (Dynamic Dispatch)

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
    animal.speak();
}
```

### Generics (Static Dispatch)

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

let dog = Dog;
make_sound(&dog);
```

## Design Patterns

### Strategy Pattern

Implement strategy pattern with traits:

```rust
trait Strategy {
    fn execute(&self, a: i32, b: i32) -> i32;
}

struct AddStrategy;
impl Strategy for AddStrategy {
    fn execute(&self, a: i32, b: i32) -> i32 {
        a + b
    }
}

struct MultiplyStrategy;
impl Strategy for MultiplyStrategy {
    fn execute(&self, a: i32, b: i32) -> i32 {
        a * b
    }
}

struct Calculator {
    strategy: Box<dyn Strategy>,
}

impl Calculator {
    fn execute(&self, a: i32, b: i32) -> i32 {
        self.strategy.execute(a, b)
    }
}

let calc = Calculator {
    strategy: Box::new(AddStrategy),
};
println!("{}", calc.execute(5, 3));  // 8
```

### Factory Pattern

Implement factory pattern:

```rust
trait Product {
    fn use_product(&self);
}

struct ConcreteProductA;
impl Product for ConcreteProductA {
    fn use_product(&self) {
        println!("Using product A");
    }
}

struct ConcreteProductB;
impl Product for ConcreteProductB {
    fn use_product(&self) {
        println!("Using product B");
    }
}

struct Factory;
impl Factory {
    fn create_product(product_type: &str) -> Box<dyn Product> {
        match product_type {
            "A" => Box::new(ConcreteProductA),
            "B" => Box::new(ConcreteProductB),
            _ => panic!("Unknown product type"),
        }
    }
}

let product = Factory::create_product("A");
product.use_product();
```

### Adapter Pattern

Implement adapter pattern:

```rust
trait Target {
    fn request(&self);
}

struct Adaptee {
    specific_request: String,
}

impl Adaptee {
    fn specific_request(&self) {
        println!("{}", self.specific_request);
    }
}

struct Adapter {
    adaptee: Adaptee,
}

impl Target for Adapter {
    fn request(&self) {
        self.adaptee.specific_request();
    }
}

let adaptee = Adaptee {
    specific_request: "Specific request".to_string(),
};
let adapter = Adapter { adaptee };
adapter.request();
```

## Common Pitfalls

### ❌ Over-Using Inheritance

```rust
// ❌ Don't try to replicate inheritance hierarchies
// This is not idiomatic Rust

// ✅ Use trait composition instead
trait Animal {
    fn speak(&self);
}

trait Mammal: Animal {
    fn nurse_young(&self);
}
```

### ❌ Unnecessary Trait Objects

```rust
// ❌ Using trait objects when generics would work
fn process<T: Animal>(animal: &dyn Animal) {
    animal.speak();
}

// ✅ Use generics for better performance
fn process<T: Animal>(animal: &T) {
    animal.speak();
}
```

### ❌ Forgetting About Composition

```rust
// ❌ Trying to replicate inheritance
// struct Dog: Animal { ... }  // Not valid Rust

// ✅ Use composition
struct Dog {
    name: String,
}

impl Animal for Dog {
    fn speak(&self) {
        println!("Woof!");
    }
}
```

## Best Practices

1. **Prefer composition over inheritance** - Use traits and composition
2. **Use generics for performance** - Avoid trait objects when possible
3. **Use trait objects for flexibility** - When you need runtime polymorphism
4. **Keep traits focused** - Single responsibility principle
5. **Use sealed traits** - Prevent external implementations when needed
6. **Document trait contracts** - Make it clear what implementations must do

## Related Topics

- [Trait-Based Polymorphism](./trait-based-polymorphism.md) - Rust's approach to polymorphism
- [When to Use Each](./when-to-use-each.md) - Decision guidance
- [Trait-Based Design Best Practices](../../best-practices/rust/trait-based-design.md) - Practical guidance
