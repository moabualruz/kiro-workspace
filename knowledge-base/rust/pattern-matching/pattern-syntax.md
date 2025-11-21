# Pattern Syntax

## Overview

Rust's pattern matching is a powerful feature for destructuring and matching values. This document provides a comprehensive guide to all pattern types and their syntax.

## Key Concepts

- **Pattern**: A syntax for matching against values
- **Destructuring**: Breaking down complex types into components
- **Exhaustiveness**: Compiler ensures all cases are handled
- **Irrefutable Pattern**: A pattern that always matches
- **Refutable Pattern**: A pattern that might not match

## Literal Patterns

### Matching Literals

```rust
match value {
    1 => println!("one"),
    2 => println!("two"),
    _ => println!("other"),
}

// String literals
match name {
    "Alice" => println!("Hello Alice"),
    "Bob" => println!("Hello Bob"),
    _ => println!("Hello stranger"),
}

// Boolean literals
match flag {
    true => println!("enabled"),
    false => println!("disabled"),
}
```

## Range Patterns

### Matching Ranges

```rust
match value {
    1..=5 => println!("one to five"),
    6..=10 => println!("six to ten"),
    _ => println!("other"),
}

// Character ranges
match ch {
    'a'..='z' => println!("lowercase"),
    'A'..='Z' => println!("uppercase"),
    _ => println!("other"),
}
```

## Identifier Patterns

### Binding Values

```rust
match value {
    x => println!("value: {}", x),
}

// Ignoring values
match value {
    _ => println!("ignored"),
}

// Binding with underscore prefix (unused warning suppression)
match value {
    _x => println!("ignored"),
}
```

## Struct Patterns

### Destructuring Structs

```rust
struct Point {
    x: i32,
    y: i32,
}

match point {
    Point { x, y } => println!("({}, {})", x, y),
}

// Renaming fields
match point {
    Point { x: a, y: b } => println!("({}, {})", a, b),
}

// Partial destructuring
match point {
    Point { x, .. } => println!("x: {}", x),
}
```

## Enum Patterns

### Matching Enum Variants

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

match message {
    Message::Quit => println!("quit"),
    Message::Move { x, y } => println!("move to ({}, {})", x, y),
    Message::Write(text) => println!("write: {}", text),
    Message::ChangeColor(r, g, b) => println!("color: ({}, {}, {})", r, g, b),
}
```

## Tuple Patterns

### Destructuring Tuples

```rust
match tuple {
    (x, y) => println!("({}, {})", x, y),
}

// Nested tuples
match tuple {
    ((x, y), z) => println!("({}, {}, {})", x, y, z),
}

// Partial destructuring
match tuple {
    (x, ..) => println!("first: {}", x),
}
```

## Array and Slice Patterns

### Matching Arrays

```rust
match array {
    [x, y] => println!("two elements: {}, {}", x, y),
    [x, y, z] => println!("three elements: {}, {}, {}", x, y, z),
    _ => println!("other"),
}

// Slice patterns
match slice {
    [first, .., last] => println!("first: {}, last: {}", first, last),
    [x] => println!("single: {}", x),
    [] => println!("empty"),
}
```

## Reference Patterns

### Matching References

```rust
match &value {
    &x => println!("value: {}", x),
}

// Dereferencing
match &value {
    x => println!("value: {}", x),
}

// Multiple levels of references
match &&value {
    &&x => println!("value: {}", x),
}
```

## Or Patterns

### Matching Multiple Patterns

```rust
match value {
    1 | 2 | 3 => println!("one, two, or three"),
    4 | 5 => println!("four or five"),
    _ => println!("other"),
}

// With destructuring
match point {
    Point { x: 0, y } | Point { x: y, y: 0 } => println!("on axis"),
    _ => println!("other"),
}
```

## Wildcard Pattern

### Ignoring Values

```rust
match value {
    _ => println!("ignored"),
}

// In tuples
match tuple {
    (x, _) => println!("first: {}", x),
}

// In structs
match point {
    Point { x, .. } => println!("x: {}", x),
}
```

## Binding Patterns

### Creating Bindings

```rust
match value {
    x @ 1..=5 => println!("one to five: {}", x),
    x @ 6..=10 => println!("six to ten: {}", x),
    x => println!("other: {}", x),
}

// With destructuring
match point {
    Point { x, y: top @ 10..=20 } => println!("x: {}, top: {}", x, top),
    _ => println!("other"),
}
```

## Nested Patterns

### Complex Destructuring

```rust
enum Message {
    Move { x: i32, y: i32 },
    Write(String),
}

match message {
    Message::Move { x: 0, y } => println!("vertical: {}", y),
    Message::Move { x, y: 0 } => println!("horizontal: {}", x),
    Message::Move { x, y } => println!("diagonal: ({}, {})", x, y),
    Message::Write(text) => println!("write: {}", text),
}
```

## Irrefutable Patterns

### Patterns That Always Match

```rust
// Irrefutable: always matches
let x = 5;
let (x, y) = (1, 2);
let Point { x, y } = point;

// Refutable: might not match
match value {
    1 => println!("one"),
    _ => println!("other"),
}
```

## Pattern Combinations

### Complex Patterns

```rust
match value {
    // Literal
    1 => println!("one"),
    
    // Range
    2..=5 => println!("two to five"),
    
    // Binding
    x @ 6..=10 => println!("six to ten: {}", x),
    
    // Or
    11 | 12 | 13 => println!("eleven to thirteen"),
    
    // Wildcard
    _ => println!("other"),
}
```

## Common Patterns

### Option Patterns

```rust
match option {
    Some(x) => println!("value: {}", x),
    None => println!("no value"),
}

// Shorthand
if let Some(x) = option {
    println!("value: {}", x);
}
```

### Result Patterns

```rust
match result {
    Ok(value) => println!("success: {}", value),
    Err(error) => println!("error: {}", error),
}

// Shorthand
if let Ok(value) = result {
    println!("success: {}", value);
}
```

### Nested Patterns

```rust
match result {
    Ok(Some(value)) => println!("value: {}", value),
    Ok(None) => println!("no value"),
    Err(error) => println!("error: {}", error),
}
```

## Best Practices

1. **Use Exhaustive Matching**: Let the compiler verify all cases are handled
2. **Destructure Early**: Extract values at the top level
3. **Use Binding Patterns**: Create bindings for values you need
4. **Combine Patterns**: Use or patterns to reduce duplication
5. **Document Complex Patterns**: Explain non-obvious patterns

## Related Topics

- [Guards and Conditions](./guards-and-conditions.md) - Match guards and conditions
- [Exhaustiveness Checking](./exhaustiveness-checking.md) - Compiler exhaustiveness verification
- [Pattern Matching Best Practices](../best-practices/pattern-matching.md) - Practical guidance
