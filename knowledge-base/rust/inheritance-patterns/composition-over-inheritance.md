# Composition Over Inheritance

## Overview

Rust doesn't have traditional inheritance. Instead, it uses composition and traits to achieve code reuse and polymorphism. This document explains why composition is preferred and how to use it effectively.

## Key Concepts

- **Composition**: Building complex types from simpler ones
- **Trait Composition**: Combining multiple traits
- **Delegation**: Forwarding method calls to composed types
- **Wrapper Types**: Types that wrap other types
- **Newtype Pattern**: Creating a new type around an existing type

## Why Composition Over Inheritance?

### Problems with Inheritance

Traditional inheritance has several issues:

1. **Fragile Base Class Problem**: Changes to base classes break subclasses
2. **Deep Hierarchies**: Hard to understand and maintain
3. **Multiple Inheritance Conflicts**: Diamond problem
4. **Tight Coupling**: Subclasses depend on implementation details

### Composition Advantages

Composition avoids these problems:

1. **Flexibility**: Easy to change implementations
2. **Clarity**: Explicit relationships between types
3. **Reusability**: Combine traits in any way
4. **Testability**: Easy to mock composed types

## Trait Composition

### Combining Traits

Combine multiple traits for complex behavior:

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

let mut shape = Shape { x: 0, y: 0 };
shape.draw();
shape.move_to(10, 20);
shape.draw();
```

### Trait Bounds

Use trait bounds to express relationships:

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
```

## Struct Composition

### Embedding Types

Embed types to reuse their behavior:

```rust
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn distance_from_origin(&self) -> f64 {
        ((self.x.pow(2) + self.y.pow(2)) as f64).sqrt()
    }
}

struct Circle {
    center: Point,
    radius: i32,
}

impl Circle {
    fn contains_point(&self, point: &Point) -> bool {
        let distance = ((point.x - self.center.x).pow(2) + 
                       (point.y - self.center.y).pow(2)) as f64;
        distance.sqrt() <= self.radius as f64
    }
}
```

### Delegation

Forward method calls to composed types:

```rust
struct Logger {
    name: String,
}

impl Logger {
    fn log(&self, message: &str) {
        println!("[{}] {}", self.name, message);
    }
}

struct Application {
    logger: Logger,
}

impl Application {
    fn log(&self, message: &str) {
        self.logger.log(message);
    }
}

let app = Application {
    logger: Logger {
        name: "MyApp".to_string(),
    },
};

app.log("Starting");
```

## Newtype Pattern

### Creating New Types

Use the newtype pattern to create distinct types:

```rust
// Create a new type around an existing type
struct UserId(u32);
struct PostId(u32);

fn get_user(id: UserId) -> User {
    // ...
}

fn get_post(id: PostId) -> Post {
    // ...
}

// ✅ Type-safe - can't accidentally pass PostId to get_user
let user_id = UserId(1);
let user = get_user(user_id);
```

### Deriving Traits

Derive traits for newtype:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct UserId(u32);

let id = UserId(1);
println!("{:?}", id);  // Debug
let id2 = id.clone();  // Clone
```

## Wrapper Types

### Wrapping Behavior

Wrap types to add behavior:

```rust
struct Validated<T> {
    value: T,
}

impl<T> Validated<T> {
    fn new(value: T) -> Self {
        Validated { value }
    }
    
    fn get(&self) -> &T {
        &self.value
    }
}

struct Email(String);

impl Email {
    fn validate(email: String) -> Result<Validated<Email>, String> {
        if email.contains('@') {
            Ok(Validated::new(Email(email)))
        } else {
            Err("Invalid email".to_string())
        }
    }
}
```

## Common Patterns

### Builder Pattern

Use composition for builder pattern:

```rust
struct User {
    name: String,
    email: String,
    age: Option<u32>,
}

struct UserBuilder {
    name: String,
    email: String,
    age: Option<u32>,
}

impl UserBuilder {
    fn new(name: String, email: String) -> Self {
        UserBuilder {
            name,
            email,
            age: None,
        }
    }
    
    fn age(mut self, age: u32) -> Self {
        self.age = Some(age);
        self
    }
    
    fn build(self) -> User {
        User {
            name: self.name,
            email: self.email,
            age: self.age,
        }
    }
}

let user = UserBuilder::new("Alice".to_string(), "alice@example.com".to_string())
    .age(30)
    .build();
```

### Decorator Pattern

Use composition for decorator pattern:

```rust
trait Component {
    fn operation(&self) -> String;
}

struct ConcreteComponent;

impl Component for ConcreteComponent {
    fn operation(&self) -> String {
        "ConcreteComponent".to_string()
    }
}

struct Decorator {
    component: Box<dyn Component>,
}

impl Component for Decorator {
    fn operation(&self) -> String {
        format!("Decorator({})", self.component.operation())
    }
}

let component: Box<dyn Component> = Box::new(ConcreteComponent);
let decorated: Box<dyn Component> = Box::new(Decorator {
    component,
});

println!("{}", decorated.operation());  // Decorator(ConcreteComponent)
```

## Common Pitfalls

### ❌ Over-Composing

```rust
// ❌ Too many levels of composition
struct A {
    b: B,
}

struct B {
    c: C,
}

struct C {
    d: D,
}

// ✅ Keep composition simple
struct A {
    b: B,
    c: C,
}
```

### ❌ Forgetting to Delegate

```rust
// ❌ Composed type's methods aren't accessible
struct Logger {
    name: String,
}

impl Logger {
    fn log(&self, message: &str) {
        println!("[{}] {}", self.name, message);
    }
}

struct App {
    logger: Logger,
}

let app = App { logger: Logger { name: "App".to_string() } };
// app.log("message");  // Error - log method not accessible

// ✅ Delegate the method
impl App {
    fn log(&self, message: &str) {
        self.logger.log(message);
    }
}

app.log("message");  // Works
```

## Best Practices

1. **Prefer composition** - Use composition over inheritance
2. **Keep it simple** - Don't over-compose
3. **Use traits** - Combine traits for flexibility
4. **Delegate explicitly** - Make delegation clear
5. **Use newtype** - Create distinct types for type safety
6. **Document relationships** - Make it clear how types relate

## Related Topics

- [Trait Composition](./trait-composition.md) - Combining traits
- [Mixin Patterns](./mixin-patterns.md) - Mixin-like patterns in Rust
- [OOP Patterns in Rust](../oop-vs-traits/oop-patterns-in-rust.md) - How OOP patterns map to Rust
