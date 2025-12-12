# Mixin Patterns

## Overview

Mixins are a way to add functionality to types without using inheritance. This document explains how to implement mixin-like patterns in Rust using traits and composition.

## Key Concepts

- **Mixin**: A class or trait that provides functionality to be mixed into other classes
- **Trait Composition**: Combining traits to create complex behavior
- **Default Implementations**: Providing default behavior in traits
- **Blanket Implementations**: Implementing traits for all types satisfying conditions
- **Extension Traits**: Adding methods to existing types

## Trait-Based Mixins

### Simple Mixin

Create a mixin using traits:

```rust
trait Loggable {
    fn log(&self, message: &str) {
        println!("[LOG] {}", message);
    }
}

struct User {
    name: String,
}

impl Loggable for User {}

let user = User { name: "Alice".to_string() };
user.log("User created");  // Mixin provides log method
```

### Mixin with State

Mixins can access the implementing type's state:

```rust
trait Identifiable {
    fn id(&self) -> u32;
    
    fn describe(&self) {
        println!("ID: {}", self.id());
    }
}

struct User {
    id: u32,
    name: String,
}

impl Identifiable for User {
    fn id(&self) -> u32 {
        self.id
    }
}

let user = User { id: 1, name: "Alice".to_string() };
user.describe();  // Uses mixin's default implementation
```

## Composing Mixins

### Multiple Mixins

Combine multiple mixins:

```rust
trait Loggable {
    fn log(&self, message: &str) {
        println!("[LOG] {}", message);
    }
}

trait Identifiable {
    fn id(&self) -> u32;
}

trait Timestamped {
    fn created_at(&self) -> String;
}

struct User {
    id: u32,
    name: String,
    created_at: String,
}

impl Loggable for User {}

impl Identifiable for User {
    fn id(&self) -> u32 {
        self.id
    }
}

impl Timestamped for User {
    fn created_at(&self) -> String {
        self.created_at.clone()
    }
}

let user = User {
    id: 1,
    name: "Alice".to_string(),
    created_at: "2024-01-01".to_string(),
};

user.log("User created");
println!("ID: {}", user.id());
println!("Created: {}", user.created_at());
```

## Blanket Mixin Implementations

### Implementing for All Types

Implement a mixin for all types satisfying a condition:

```rust
trait Debuggable {
    fn debug_info(&self);
}

// Implement for all types that implement Debug
impl<T: std::fmt::Debug> Debuggable for T {
    fn debug_info(&self) {
        println!("{:?}", self);
    }
}

let num = 42;
num.debug_info();  // Works for i32

let s = "hello";
s.debug_info();  // Works for &str
```

### Conditional Mixins

Implement mixins conditionally:

```rust
trait Serializable {
    fn serialize(&self) -> String;
}

// Implement for all types that implement Serialize
impl<T: serde::Serialize> Serializable for T {
    fn serialize(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
}
```

## Extension Traits

### Adding Methods to Existing Types

Use extension traits to add methods:

```rust
trait StringExt {
    fn shout(&self) -> String;
    fn whisper(&self) -> String;
}

impl StringExt for str {
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }
    
    fn whisper(&self) -> String {
        format!("{}...", self.to_lowercase())
    }
}

let s = "hello";
println!("{}", s.shout());    // HELLO!
println!("{}", s.whisper());  // hello...
```

### Extending Collections

Extend collection types:

```rust
trait VecExt<T> {
    fn shuffle(&mut self);
    fn sample(&self) -> Option<&T>;
}

impl<T> VecExt<T> for Vec<T> {
    fn shuffle(&mut self) {
        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();
        self.shuffle(&mut rng);
    }
    
    fn sample(&self) -> Option<&T> {
        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();
        self.choose(&mut rng)
    }
}

let mut v = vec![1, 2, 3, 4, 5];
v.shuffle();
if let Some(item) = v.sample() {
    println!("Random item: {}", item);
}
```

## Mixin Patterns

### Decorator Mixin

Use mixins for decoration:

```rust
trait Decorated {
    fn decorate(&self) -> String;
}

trait Decoratable {
    fn content(&self) -> String;
}

impl<T: Decoratable> Decorated for T {
    fn decorate(&self) -> String {
        format!("*** {} ***", self.content())
    }
}

struct Message {
    text: String,
}

impl Decoratable for Message {
    fn content(&self) -> String {
        self.text.clone()
    }
}

let msg = Message { text: "Hello".to_string() };
println!("{}", msg.decorate());  // *** Hello ***
```

### Validator Mixin

Use mixins for validation:

```rust
trait Validatable {
    fn is_valid(&self) -> bool;
}

trait Validator {
    fn validate(&self) -> Result<(), String>;
}

impl<T: Validatable> Validator for T {
    fn validate(&self) -> Result<(), String> {
        if self.is_valid() {
            Ok(())
        } else {
            Err("Validation failed".to_string())
        }
    }
}

struct Email(String);

impl Validatable for Email {
    fn is_valid(&self) -> bool {
        self.0.contains('@')
    }
}

let email = Email("alice@example.com".to_string());
match email.validate() {
    Ok(()) => println!("Valid email"),
    Err(e) => println!("Error: {}", e),
}
```

## Common Pitfalls

### ❌ Over-Using Mixins

```rust
// ❌ Too many mixins
impl Loggable for User {}
impl Identifiable for User {}
impl Timestamped for User {}
impl Serializable for User {}
impl Validatable for User {}
// ...

// ✅ Group related functionality
trait Entity: Identifiable + Timestamped {}
impl Entity for User {}
```

### ❌ Conflicting Mixin Implementations

```rust
// ❌ Conflicting implementations
trait Mixin1 {
    fn method(&self) {}
}

trait Mixin2 {
    fn method(&self) {}
}

// impl Mixin1 for User {}
// impl Mixin2 for User {}  // Error: conflicting implementations

// ✅ Use different method names
trait Mixin1 {
    fn method1(&self) {}
}

trait Mixin2 {
    fn method2(&self) {}
}

impl Mixin1 for User {}
impl Mixin2 for User {}
```

## Best Practices

1. **Keep mixins focused** - Single responsibility principle
2. **Use meaningful names** - Make it clear what the mixin does
3. **Provide defaults** - Reduce boilerplate in implementations
4. **Document mixins** - Explain what functionality they add
5. **Avoid conflicts** - Use unique method names
6. **Test mixins** - Ensure they work correctly

## Related Topics

- [Composition Over Inheritance](./composition-over-inheritance.md) - Using composition
- [Trait Composition](./trait-composition.md) - Combining traits
- [Trait-Based Design Best Practices](../../best-practices/rust/trait-based-design.md) - Practical guidance
