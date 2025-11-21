# Ownership System

## Overview

Ownership is the core concept of Rust's memory management. Every value has exactly one owner, and when the owner is dropped, the value is cleaned up. This document explains how ownership works, the rules that govern it, and how it enables memory safety without garbage collection.

## Key Concepts

- **Owner**: The variable that holds a value
- **Move**: Transferring ownership from one variable to another
- **Drop**: Automatically cleaning up a value when its owner is dropped
- **RAII**: Resource Acquisition Is Initialization pattern
- **Scope**: The region of code where a variable is valid
- **Lifetime**: How long a reference is valid

## The Three Rules of Ownership

### Rule 1: Each Value Has One Owner

Every value in Rust has exactly one owner:

```rust
let s = String::from("hello");  // s owns the string
// Only s can access the string
```

### Rule 2: Moving Ownership

When you assign a value to another variable, ownership moves:

```rust
let s1 = String::from("hello");
let s2 = s1;  // Ownership moves from s1 to s2

// ❌ This doesn't compile - s1 no longer owns the string
println!("{}", s1);

// ✅ This works - s2 owns the string
println!("{}", s2);
```

### Rule 3: Dropping Values

When the owner goes out of scope, the value is dropped:

```rust
{
    let s = String::from("hello");
    // s owns the string
}  // s goes out of scope, string is dropped

// ❌ s is no longer valid
// println!("{}", s);
```

## Move Semantics

### Moving Ownership

Ownership is transferred when you move a value:

```rust
fn takes_ownership(s: String) {
    println!("{}", s);
}  // s is dropped here

let s = String::from("hello");
takes_ownership(s);  // Ownership moves to the function

// ❌ s is no longer valid
// println!("{}", s);
```

### Returning Ownership

Functions can return ownership:

```rust
fn gives_ownership() -> String {
    String::from("hello")
}

let s = gives_ownership();  // Ownership moves to s
println!("{}", s);  // s owns the string
```

### Multiple Moves

You can move ownership multiple times:

```rust
let s1 = String::from("hello");
let s2 = s1;  // Ownership moves to s2
let s3 = s2;  // Ownership moves to s3

println!("{}", s3);  // s3 owns the string
```

## Copy Semantics

### Copy Types

Some types implement Copy, which means they're copied instead of moved:

```rust
let x = 5;
let y = x;  // x is copied, not moved

println!("x: {}, y: {}", x, y);  // Both are valid
```

### Copy vs Move

Types that implement Copy:
- Integers (i32, u64, etc.)
- Floats (f32, f64)
- Booleans
- Characters
- Tuples of Copy types

Types that don't implement Copy:
- String
- Vec
- HashMap
- Custom types (unless they implement Copy)

### Implementing Copy

You can implement Copy for your types:

```rust
#[derive(Copy, Clone)]
struct Point {
    x: i32,
    y: i32,
}

let p1 = Point { x: 1, y: 2 };
let p2 = p1;  // p1 is copied, not moved

println!("p1: {:?}, p2: {:?}", p1, p2);  // Both are valid
```

## Ownership and Functions

### Taking Ownership

Functions can take ownership of values:

```rust
fn takes_ownership(s: String) {
    println!("{}", s);
}  // s is dropped here

let s = String::from("hello");
takes_ownership(s);  // Ownership moves to the function
```

### Returning Ownership

Functions can return ownership:

```rust
fn returns_ownership() -> String {
    String::from("hello")
}

let s = returns_ownership();  // Ownership moves to s
```

### Tuple Return

Return multiple values using tuples:

```rust
fn calculate_and_return_ownership(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)  // Return ownership and length
}

let s = String::from("hello");
let (s, len) = calculate_and_return_ownership(s);
println!("String: {}, Length: {}", s, len);
```

## Ownership and Collections

### Vectors

Vectors own their elements:

```rust
let mut v = vec![1, 2, 3];
v.push(4);  // v owns all elements

// When v goes out of scope, all elements are dropped
```

### HashMaps

HashMaps own their keys and values:

```rust
use std::collections::HashMap;

let mut map = HashMap::new();
map.insert(String::from("key"), String::from("value"));

// When map goes out of scope, all keys and values are dropped
```

## RAII Pattern

### Resource Acquisition Is Initialization

Rust uses RAII to manage resources:

```rust
use std::fs::File;

{
    let file = File::open("file.txt").unwrap();
    // file owns the file handle
}  // file is dropped, file handle is closed

// File is automatically closed
```

### Custom RAII Types

You can implement RAII for your types:

```rust
struct Resource {
    name: String,
}

impl Resource {
    fn new(name: &str) -> Self {
        println!("Acquiring resource: {}", name);
        Resource {
            name: name.to_string(),
        }
    }
}

impl Drop for Resource {
    fn drop(&mut self) {
        println!("Releasing resource: {}", self.name);
    }
}

{
    let _resource = Resource::new("my_resource");
    // resource is used
}  // resource is dropped, cleanup happens
```

## Common Patterns

### Ownership Transfer

Transfer ownership explicitly:

```rust
fn process(s: String) -> String {
    let mut s = s;
    s.push_str(" processed");
    s
}

let s = String::from("hello");
let s = process(s);  // Ownership moves to function and back
println!("{}", s);
```

### Conditional Ownership

Transfer ownership conditionally:

```rust
fn maybe_take_ownership(s: String, take: bool) -> Option<String> {
    if take {
        Some(s)  // Ownership moves into Some
    } else {
        None  // Ownership is dropped
    }
}
```

## Common Pitfalls

### ❌ Using After Move

```rust
// ❌ This doesn't compile
let s1 = String::from("hello");
let s2 = s1;
println!("{}", s1);  // Error: s1 no longer owns the string
```

### ❌ Returning References to Local Variables

```rust
// ❌ This doesn't compile
fn bad() -> &'static str {
    let s = String::from("hello");
    &s  // Error: s is dropped when function returns
}
```

### ❌ Forgetting About Ownership

```rust
// ❌ This doesn't compile
let v = vec![1, 2, 3];
let first = &v[0];
v.clear();  // Error: can't clear while first is borrowed
println!("{}", first);
```

## Best Practices

1. **Understand ownership** - It's the foundation of Rust
2. **Use borrowing when possible** - Avoid unnecessary moves
3. **Return ownership when needed** - Don't force borrowing
4. **Use Copy for small types** - Improves ergonomics
5. **Implement Drop for resources** - Ensure cleanup
6. **Think about lifetimes** - Understand how long values live

## Related Topics

- [Borrowing Rules](./borrowing-rules.md) - Temporary access without ownership
- [Lifetime System](./lifetime-system.md) - Tracking reference validity
- [Drop and Cleanup](./drop-and-cleanup.md) - Resource cleanup
- [Ownership and Borrowing Best Practices](../../best-practices/rust/ownership-and-borrowing.md) - Practical guidance
