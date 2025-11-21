# Exhaustiveness Checking

## Overview

Rust's compiler performs exhaustiveness checking to ensure all possible values are handled in match expressions. This document explains how exhaustiveness checking works and how to work with it effectively.

## Key Concepts

- **Exhaustiveness**: All possible values are handled in a match expression
- **Catch-All Pattern**: A pattern that matches any remaining values
- **Unreachable Pattern**: A pattern that can never be matched
- **Non-Exhaustive Patterns**: Missing cases that the compiler detects

## Exhaustive Matching

### Complete Enum Matching

```rust
enum Color {
    Red,
    Green,
    Blue,
}

// ✅ Exhaustive: all variants handled
match color {
    Color::Red => println!("red"),
    Color::Green => println!("green"),
    Color::Blue => println!("blue"),
}

// ❌ Non-exhaustive: missing Blue
match color {
    Color::Red => println!("red"),
    Color::Green => println!("green"),
}
```

### Using Catch-All Patterns

```rust
// ✅ Exhaustive: catch-all handles remaining cases
match color {
    Color::Red => println!("red"),
    _ => println!("other"),
}

// ✅ Exhaustive: underscore ignores value
match color {
    Color::Red => println!("red"),
    _ => println!("other"),
}

// ✅ Exhaustive: binding catch-all
match color {
    Color::Red => println!("red"),
    other => println!("other: {:?}", other),
}
```

## Compiler Exhaustiveness Checking

### Error Messages

```rust
// ❌ Compiler error: non-exhaustive patterns
match color {
    Color::Red => println!("red"),
    Color::Green => println!("green"),
}
// error[E0004]: non-exhaustive patterns: `Color::Blue` not covered
```

### Fixing Non-Exhaustive Patterns

```rust
// ❌ Non-exhaustive
match color {
    Color::Red => println!("red"),
    Color::Green => println!("green"),
}

// ✅ Add missing pattern
match color {
    Color::Red => println!("red"),
    Color::Green => println!("green"),
    Color::Blue => println!("blue"),
}

// ✅ Or use catch-all
match color {
    Color::Red => println!("red"),
    Color::Green => println!("green"),
    _ => println!("other"),
}
```

## Unreachable Patterns

### Detecting Unreachable Code

```rust
// ❌ Unreachable pattern
match value {
    1..=5 => println!("one to five"),
    3 => println!("three"),  // Never reached
    _ => println!("other"),
}

// ✅ Reorder patterns
match value {
    3 => println!("three"),
    1..=5 => println!("one to five"),
    _ => println!("other"),
}
```

### Compiler Warnings

```rust
// ⚠️ Compiler warning: unreachable pattern
match value {
    _ => println!("any"),
    1 => println!("one"),  // Unreachable
}
// warning: unreachable pattern
```

## Complex Exhaustiveness

### Nested Patterns

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

// ✅ Exhaustive: all variants handled
match message {
    Message::Quit => println!("quit"),
    Message::Move { x, y } => println!("move"),
    Message::Write(text) => println!("write"),
}

// ❌ Non-exhaustive: missing Write
match message {
    Message::Quit => println!("quit"),
    Message::Move { x, y } => println!("move"),
}
```

### Option and Result

```rust
// ✅ Exhaustive: both Some and None handled
match option {
    Some(x) => println!("value: {}", x),
    None => println!("no value"),
}

// ❌ Non-exhaustive: missing None
match option {
    Some(x) => println!("value: {}", x),
}

// ✅ Exhaustive: both Ok and Err handled
match result {
    Ok(value) => println!("success: {}", value),
    Err(error) => println!("error: {}", error),
}

// ❌ Non-exhaustive: missing Err
match result {
    Ok(value) => println!("success: {}", value),
}
```

## Exhaustiveness with Guards

### Guards and Exhaustiveness

```rust
// ✅ Exhaustive: guard doesn't affect exhaustiveness
match value {
    x if x > 0 => println!("positive"),
    _ => println!("non-positive"),
}

// ❌ Non-exhaustive: missing catch-all
match value {
    x if x > 0 => println!("positive"),
    x if x < 0 => println!("negative"),
}

// ✅ Exhaustive: catch-all handles zero
match value {
    x if x > 0 => println!("positive"),
    x if x < 0 => println!("negative"),
    _ => println!("zero"),
}
```

## Exhaustiveness with Or Patterns

### Or Patterns

```rust
// ✅ Exhaustive: or pattern covers multiple cases
match value {
    1 | 2 | 3 => println!("one, two, or three"),
    _ => println!("other"),
}

// ❌ Non-exhaustive: missing cases
match value {
    1 | 2 | 3 => println!("one, two, or three"),
}
```

## Exhaustiveness with Ranges

### Range Patterns

```rust
// ✅ Exhaustive: ranges cover all values
match value {
    1..=5 => println!("one to five"),
    6..=10 => println!("six to ten"),
    _ => println!("other"),
}

// ❌ Non-exhaustive: gap between ranges
match value {
    1..=5 => println!("one to five"),
    7..=10 => println!("seven to ten"),
}
```

## Best Practices

### ✅ Always Handle All Cases

```rust
// ✅ Exhaustive
match option {
    Some(x) => println!("value: {}", x),
    None => println!("no value"),
}

// ❌ Non-exhaustive
match option {
    Some(x) => println!("value: {}", x),
}
```

### ✅ Use Catch-All Patterns

```rust
// ✅ Clear intent
match value {
    1 => println!("one"),
    2 => println!("two"),
    _ => println!("other"),
}

// ❌ Verbose
match value {
    1 => println!("one"),
    2 => println!("two"),
    3 => println!("three"),
    4 => println!("four"),
    5 => println!("five"),
    // ... many more cases
}
```

### ✅ Order Patterns Correctly

```rust
// ✅ Specific patterns first
match value {
    3 => println!("three"),
    1..=5 => println!("one to five"),
    _ => println!("other"),
}

// ❌ Unreachable pattern
match value {
    1..=5 => println!("one to five"),
    3 => println!("three"),  // Never reached
    _ => println!("other"),
}
```

## Common Pitfalls

### ❌ Forgetting Catch-All

```rust
// ❌ Non-exhaustive
match value {
    1 => println!("one"),
    2 => println!("two"),
}

// ✅ Add catch-all
match value {
    1 => println!("one"),
    2 => println!("two"),
    _ => println!("other"),
}
```

### ❌ Unreachable Patterns

```rust
// ❌ Unreachable pattern
match value {
    _ => println!("any"),
    1 => println!("one"),  // Never reached
}

// ✅ Reorder patterns
match value {
    1 => println!("one"),
    _ => println!("any"),
}
```

### ❌ Incomplete Enum Matching

```rust
// ❌ Non-exhaustive
match message {
    Message::Quit => println!("quit"),
    Message::Move { x, y } => println!("move"),
}

// ✅ Handle all variants
match message {
    Message::Quit => println!("quit"),
    Message::Move { x, y } => println!("move"),
    Message::Write(text) => println!("write"),
}
```

## Related Topics

- [Pattern Syntax](./pattern-syntax.md) - All pattern types and syntax
- [Guards and Conditions](./guards-and-conditions.md) - Match guards and conditions
- [Pattern Matching Best Practices](../best-practices/pattern-matching.md) - Practical guidance
