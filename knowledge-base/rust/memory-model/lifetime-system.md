# Lifetime System

## Overview

Lifetimes are Rust's way of tracking how long references are valid. This document explains lifetime syntax, elision rules, and how to use lifetimes to write correct code that prevents use-after-free bugs.

## Key Concepts

- **Lifetime**: How long a reference is valid
- **Lifetime Parameter**: A generic parameter for lifetimes
- **Lifetime Elision**: Rules that allow omitting lifetime annotations
- **Lifetime Bounds**: Constraints on lifetimes
- **Higher-Ranked Trait Bounds (HRTB)**: Lifetimes in trait bounds

## Lifetime Basics

### What Are Lifetimes?

Lifetimes track how long references are valid:

```rust
// 'a is a lifetime parameter
fn print_string<'a>(s: &'a str) {
    println!("{}", s);
}

let s = String::from("hello");
print_string(&s);  // Reference is valid for the duration of the call
```

### Lifetime Syntax

Lifetimes are written with a single quote:

```rust
// 'a, 'b, 'c are lifetime names
fn example<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    x
}
```

## Lifetime Elision

### Elision Rules

Rust has rules that allow omitting lifetime annotations:

**Rule 1**: Each parameter gets its own lifetime
```rust
// These are equivalent:
fn example(x: &str, y: &str) -> &str { x }
fn example<'a, 'b>(x: &'a str, y: &'b str) -> &'a str { x }
```

**Rule 2**: If there's only one input lifetime, it's assigned to the output
```rust
// These are equivalent:
fn example(x: &str) -> &str { x }
fn example<'a>(x: &'a str) -> &'a str { x }
```

**Rule 3**: If there's a &self or &mut self, its lifetime is assigned to the output
```rust
impl String {
    // These are equivalent:
    fn as_str(&self) -> &str { self }
    fn as_str<'a>(&'a self) -> &'a str { self }
}
```

### When Elision Doesn't Work

Sometimes you need explicit lifetimes:

```rust
// ❌ This doesn't compile - ambiguous which reference to return
// fn example(x: &str, y: &str) -> &str { x }

// ✅ This works - explicit lifetime
fn example<'a>(x: &'a str, y: &str) -> &'a str { x }
```

## Lifetime Parameters

### Single Lifetime Parameter

Use a single lifetime for all references:

```rust
fn print_string<'a>(s: &'a str) {
    println!("{}", s);
}

let s = String::from("hello");
print_string(&s);
```

### Multiple Lifetime Parameters

Use multiple lifetimes for different references:

```rust
fn compare<'a, 'b>(x: &'a str, y: &'b str) -> bool {
    x == y
}

let s1 = String::from("hello");
let s2 = String::from("hello");
println!("{}", compare(&s1, &s2));
```

### Lifetime Relationships

Express relationships between lifetimes:

```rust
// 'a must live at least as long as 'b
fn example<'a, 'b: 'a>(x: &'a str, y: &'b str) -> &'a str {
    x
}
```

## Struct Lifetimes

### Structs with References

Structs can hold references:

```rust
struct Person<'a> {
    name: &'a str,
    age: u32,
}

let name = String::from("Alice");
let person = Person {
    name: &name,
    age: 30,
};

println!("{} is {} years old", person.name, person.age);
```

### Multiple Lifetimes in Structs

Structs can have multiple lifetime parameters:

```rust
struct Pair<'a, 'b> {
    first: &'a str,
    second: &'b str,
}

let s1 = String::from("hello");
let s2 = String::from("world");
let pair = Pair {
    first: &s1,
    second: &s2,
};

println!("{} {}", pair.first, pair.second);
```

## Trait Lifetimes

### Traits with Lifetimes

Traits can have lifetime parameters:

```rust
trait Drawable<'a> {
    fn draw(&self, canvas: &'a mut Canvas);
}

struct Shape;

impl<'a> Drawable<'a> for Shape {
    fn draw(&self, canvas: &'a mut Canvas) {
        // Draw the shape
    }
}
```

### Higher-Ranked Trait Bounds

Use HRTB for lifetimes in trait bounds:

```rust
// This function works with any lifetime
fn example<F>(f: F)
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    let s = String::from("hello");
    f(&s);
}
```

## Lifetime Bounds

### Lifetime Constraints

Constrain lifetimes in generic code:

```rust
// 'a must live at least as long as 'b
fn example<'a, 'b: 'a>(x: &'a str, y: &'b str) -> &'a str {
    x
}

// 'a must live at least as long as 'static
fn example<'a: 'static>(x: &'a str) {
    println!("{}", x);
}
```

### Outlives Bounds

Use outlives bounds to express lifetime relationships:

```rust
// T must not contain references that outlive 'a
fn example<'a, T: 'a>(x: &'a T) {
    // x is valid for 'a
}
```

## Static Lifetime

### 'static Lifetime

The 'static lifetime means the reference is valid for the entire program:

```rust
let s: &'static str = "hello";  // String literal has 'static lifetime

fn example() -> &'static str {
    "world"  // String literals have 'static lifetime
}
```

### 'static Trait Bounds

Use 'static bounds to require owned data:

```rust
fn example<T: 'static>(x: T) {
    // T must not contain references
}

// ✅ This works - String is owned
example(String::from("hello"));

// ❌ This doesn't work - &str contains a reference
// example("hello");
```

## Common Patterns

### Returning References

Return references with explicit lifetimes:

```rust
fn first_word<'a>(s: &'a str) -> &'a str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

let s = String::from("hello world");
let word = first_word(&s);
println!("{}", word);
```

### Struct Methods

Implement methods on structs with lifetimes:

```rust
struct Person<'a> {
    name: &'a str,
}

impl<'a> Person<'a> {
    fn new(name: &'a str) -> Self {
        Person { name }
    }
    
    fn get_name(&self) -> &'a str {
        self.name
    }
}

let name = String::from("Alice");
let person = Person::new(&name);
println!("{}", person.get_name());
```

## Common Pitfalls

### ❌ Returning References to Local Variables

```rust
// ❌ This doesn't compile
fn bad<'a>() -> &'a str {
    let s = String::from("hello");
    &s  // Error: s is dropped when function returns
}
```

### ❌ Mismatched Lifetimes

```rust
// ❌ This doesn't compile
fn bad<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y  // Error: y has lifetime 'b, not 'a
    }
}
```

### ❌ Forgetting Lifetime Parameters

```rust
// ❌ This doesn't compile
struct Person {
    name: &str,  // Error: missing lifetime parameter
}

// ✅ This works
struct Person<'a> {
    name: &'a str,
}
```

## Best Practices

1. **Use lifetime elision** - Let Rust infer lifetimes when possible
2. **Be explicit when needed** - Use lifetime parameters for clarity
3. **Keep lifetimes simple** - Avoid complex lifetime relationships
4. **Use 'static for owned data** - Require owned data when appropriate
5. **Document lifetime requirements** - Make it clear what lifetimes mean
6. **Test lifetime constraints** - Ensure your code compiles correctly

## Related Topics

- [Ownership System](./ownership-system.md) - How ownership works
- [Borrowing Rules](./borrowing-rules.md) - Temporary access without ownership
- [Drop and Cleanup](./drop-and-cleanup.md) - Resource cleanup
- [Lifetimes Best Practices](../../best-practices/rust/lifetimes.md) - Practical guidance
