# Guards and Conditions

## Overview

Match guards allow you to add additional conditions to match arms, enabling more sophisticated pattern matching. This document explains how to use guards effectively.

## Key Concepts

- **Match Guard**: An additional condition in a match arm
- **Guard Expression**: A boolean expression that must be true for the arm to match
- **Shadowing**: Creating new bindings in guard expressions
- **Side Effects**: Avoiding side effects in guards

## Basic Match Guards

### Simple Guards

```rust
match value {
    x if x > 0 => println!("positive"),
    x if x < 0 => println!("negative"),
    _ => println!("zero"),
}

// With destructuring
match point {
    Point { x, y } if x == y => println!("on diagonal"),
    Point { x, y } => println!("({}, {})", x, y),
}
```

### Multiple Conditions

```rust
match value {
    x if x > 0 && x < 10 => println!("small positive"),
    x if x >= 10 && x < 100 => println!("medium positive"),
    x if x >= 100 => println!("large positive"),
    _ => println!("non-positive"),
}
```

## Guard Patterns

### Guards with Enums

```rust
enum Message {
    Move { x: i32, y: i32 },
    Write(String),
}

match message {
    Message::Move { x, y } if x == 0 => println!("vertical: {}", y),
    Message::Move { x, y } if y == 0 => println!("horizontal: {}", x),
    Message::Move { x, y } => println!("diagonal: ({}, {})", x, y),
    Message::Write(text) if text.is_empty() => println!("empty message"),
    Message::Write(text) => println!("message: {}", text),
}
```

### Guards with Tuples

```rust
match tuple {
    (x, y) if x == y => println!("equal"),
    (x, y) if x > y => println!("first greater"),
    (x, y) => println!("second greater"),
}
```

### Guards with Arrays

```rust
match array {
    [x, y, z] if x + y + z == 0 => println!("sum is zero"),
    [x, y, z] if x + y + z > 0 => println!("sum is positive"),
    [x, y, z] => println!("sum is negative"),
    _ => println!("not three elements"),
}
```

## Guard Expressions

### Using Variables in Guards

```rust
let threshold = 10;

match value {
    x if x > threshold => println!("above threshold"),
    x if x == threshold => println!("at threshold"),
    _ => println!("below threshold"),
}
```

### Calling Functions in Guards

```rust
fn is_even(n: i32) -> bool {
    n % 2 == 0
}

match value {
    x if is_even(x) => println!("even"),
    _ => println!("odd"),
}
```

### Complex Guard Expressions

```rust
match value {
    x if x > 0 && x < 10 && x % 2 == 0 => println!("small even positive"),
    x if x > 0 && x < 10 => println!("small positive"),
    _ => println!("other"),
}
```

## Guard Patterns with Binding

### Creating Bindings in Guards

```rust
match value {
    x @ 1..=5 if x % 2 == 0 => println!("even: {}", x),
    x @ 1..=5 => println!("odd: {}", x),
    x => println!("other: {}", x),
}
```

### Shadowing in Guards

```rust
let x = 5;

match value {
    x if x > 10 => println!("x is {}", x),  // Shadows outer x
    _ => println!("x is {}", x),  // Still refers to outer x
}
```

## Common Patterns

### Range Guards

```rust
match value {
    x if (1..=5).contains(&x) => println!("one to five"),
    x if (6..=10).contains(&x) => println!("six to ten"),
    _ => println!("other"),
}
```

### String Guards

```rust
match text {
    s if s.is_empty() => println!("empty"),
    s if s.len() < 10 => println!("short"),
    s if s.len() < 100 => println!("medium"),
    _ => println!("long"),
}
```

### Collection Guards

```rust
match vec {
    v if v.is_empty() => println!("empty"),
    v if v.len() == 1 => println!("single element"),
    v if v.len() < 10 => println!("small"),
    _ => println!("large"),
}
```

### Type Guards

```rust
match value {
    x if std::mem::size_of_val(&x) < 8 => println!("small type"),
    x if std::mem::size_of_val(&x) < 64 => println!("medium type"),
    _ => println!("large type"),
}
```

## Best Practices

### ✅ Keep Guards Simple

```rust
// ✅ Simple and clear
match value {
    x if x > 0 => println!("positive"),
    _ => println!("non-positive"),
}

// ❌ Too complex
match value {
    x if x > 0 && x < 100 && x % 2 == 0 && is_prime(x) && has_special_property(x) => {
        println!("complex condition");
    }
    _ => println!("other"),
}
```

### ✅ Avoid Side Effects

```rust
// ✅ No side effects
match value {
    x if x > 0 => println!("positive"),
    _ => println!("non-positive"),
}

// ❌ Side effects in guard
match value {
    x if { println!("checking"); x > 0 } => println!("positive"),
    _ => println!("non-positive"),
}
```

### ✅ Use Exhaustive Matching

```rust
// ✅ Exhaustive
match value {
    x if x > 0 => println!("positive"),
    x if x < 0 => println!("negative"),
    _ => println!("zero"),
}

// ❌ Non-exhaustive
match value {
    x if x > 0 => println!("positive"),
    x if x < 0 => println!("negative"),
}
```

## Common Pitfalls

### ❌ Forgetting Catch-All Arm

```rust
// ❌ Non-exhaustive
match value {
    x if x > 0 => println!("positive"),
    x if x < 0 => println!("negative"),
}

// ✅ Add catch-all
match value {
    x if x > 0 => println!("positive"),
    x if x < 0 => println!("negative"),
    _ => println!("zero"),
}
```

### ❌ Overlapping Guards

```rust
// ❌ Overlapping conditions
match value {
    x if x > 0 => println!("positive"),
    x if x > 5 => println!("large positive"),  // Never reached
    _ => println!("other"),
}

// ✅ Non-overlapping
match value {
    x if x > 5 => println!("large positive"),
    x if x > 0 => println!("small positive"),
    _ => println!("non-positive"),
}
```

### ❌ Complex Guard Expressions

```rust
// ❌ Too complex
match value {
    x if x > 0 && x < 100 && x % 2 == 0 && x % 3 == 0 && x % 5 == 0 => {
        println!("complex");
    }
    _ => println!("other"),
}

// ✅ Extract to function
fn is_special(x: i32) -> bool {
    x > 0 && x < 100 && x % 2 == 0 && x % 3 == 0 && x % 5 == 0
}

match value {
    x if is_special(x) => println!("special"),
    _ => println!("other"),
}
```

## Related Topics

- [Pattern Syntax](./pattern-syntax.md) - All pattern types and syntax
- [Exhaustiveness Checking](./exhaustiveness-checking.md) - Compiler exhaustiveness verification
- [Pattern Matching Best Practices](../best-practices/pattern-matching.md) - Practical guidance
