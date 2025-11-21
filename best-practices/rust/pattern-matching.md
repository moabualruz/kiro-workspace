# Pattern Matching

## Overview

Pattern matching is one of Rust's most powerful features, enabling expressive and safe code. This guide covers exhaustive matching, guards, destructuring, if-let/while-let patterns, and real-world CLI examples.

## Key Concepts

- **Exhaustive Matching**: Compiler ensures all cases are handled
- **Patterns**: Destructuring values in match expressions
- **Guards**: Additional conditions in match arms
- **Destructuring**: Breaking down complex types
- **if-let/while-let**: Convenient shortcuts for single patterns
- **Match Expressions**: Powerful control flow construct

## Patterns and Examples

### Basic Pattern Matching

```rust
// ✅ Correct: Exhaustive matching on enum
enum Color {
    Red,
    Green,
    Blue,
}

fn describe_color(color: Color) -> &'static str {
    match color {
        Color::Red => "Red",
        Color::Green => "Green",
        Color::Blue => "Blue",
    }
}

fn main() {
    println!("{}", describe_color(Color::Red));
}
```

### Matching with Destructuring

```rust
// ✅ Correct: Destructuring in patterns
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn process_message(msg: Message) {
    match msg {
        Message::Quit => println!("Quit"),
        Message::Move { x, y } => println!("Move to ({}, {})", x, y),
        Message::Write(text) => println!("Write: {}", text),
        Message::ChangeColor(r, g, b) => println!("Color: RGB({}, {}, {})", r, g, b),
    }
}

fn main() {
    process_message(Message::Move { x: 10, y: 20 });
    process_message(Message::Write("Hello".to_string()));
}
```

### Pattern Guards

```rust
// ✅ Correct: Using guards for additional conditions
fn classify_number(n: i32) -> &'static str {
    match n {
        0 => "Zero",
        n if n > 0 && n < 10 => "Small positive",
        n if n >= 10 => "Large positive",
        n if n < 0 => "Negative",
        _ => "Unknown",
    }
}

fn main() {
    println!("{}", classify_number(5));
    println!("{}", classify_number(15));
    println!("{}", classify_number(-3));
}
```

### Matching on Result and Option

```rust
// ✅ Correct: Matching on Result
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("Division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

fn main() {
    match divide(10, 2) {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }
}
```

```rust
// ✅ Correct: Matching on Option
fn find_user(id: u32) -> Option<String> {
    if id == 1 {
        Some("Alice".to_string())
    } else {
        None
    }
}

fn main() {
    match find_user(1) {
        Some(name) => println!("Found: {}", name),
        None => println!("Not found"),
    }
}
```

### if-let Pattern

```rust
// ✅ Correct: Using if-let for single pattern
fn main() {
    let value = Some(42);
    
    if let Some(n) = value {
        println!("Value: {}", n);
    } else {
        println!("No value");
    }
}
```

```rust
// ✅ Correct: if-let with Result
fn main() {
    let result: Result<i32, String> = Ok(42);
    
    if let Ok(n) = result {
        println!("Success: {}", n);
    } else if let Err(e) = result {
        println!("Error: {}", e);
    }
}
```

### while-let Pattern

```rust
// ✅ Correct: Using while-let for iteration
fn main() {
    let mut stack = vec![1, 2, 3];
    
    while let Some(top) = stack.pop() {
        println!("Popped: {}", top);
    }
}
```

### Destructuring Tuples

```rust
// ✅ Correct: Destructuring tuples
fn main() {
    let point = (10, 20);
    
    match point {
        (0, 0) => println!("Origin"),
        (x, 0) => println!("On x-axis at {}", x),
        (0, y) => println!("On y-axis at {}", y),
        (x, y) => println!("At ({}, {})", x, y),
    }
}
```

### Destructuring Structs

```rust
// ✅ Correct: Destructuring structs
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let point = Point { x: 10, y: 20 };
    
    match point {
        Point { x: 0, y: 0 } => println!("Origin"),
        Point { x, y: 0 } => println!("On x-axis at {}", x),
        Point { x: 0, y } => println!("On y-axis at {}", y),
        Point { x, y } => println!("At ({}, {})", x, y),
    }
}
```

### Nested Patterns

```rust
// ✅ Correct: Nested pattern matching
enum Message {
    Move { x: i32, y: i32 },
    Write(String),
}

fn process(msg: Message) {
    match msg {
        Message::Move { x: 0, y: 0 } => println!("At origin"),
        Message::Move { x, y } if x == y => println!("On diagonal at ({}, {})", x, y),
        Message::Move { x, y } => println!("At ({}, {})", x, y),
        Message::Write(text) if text.is_empty() => println!("Empty message"),
        Message::Write(text) => println!("Message: {}", text),
    }
}

fn main() {
    process(Message::Move { x: 0, y: 0 });
    process(Message::Move { x: 5, y: 5 });
    process(Message::Write("Hello".to_string()));
}
```

### Catch-All Patterns

```rust
// ✅ Correct: Using _ for catch-all
fn main() {
    let value = 42;
    
    match value {
        1 => println!("One"),
        2 => println!("Two"),
        _ => println!("Other: {}", value),
    }
}
```

```rust
// ✅ Correct: Using .. for remaining fields
struct Point {
    x: i32,
    y: i32,
    z: i32,
}

fn main() {
    let point = Point { x: 1, y: 2, z: 3 };
    
    match point {
        Point { x, .. } => println!("x: {}", x),
    }
}
```

### CLI Example: Command Parsing

```rust
// ✅ Correct: CLI command pattern matching
enum Command {
    Create { name: String },
    Delete { id: u32 },
    List,
    Help,
}

fn parse_command(args: &[&str]) -> Option<Command> {
    match args {
        ["create", name] => Some(Command::Create { name: name.to_string() }),
        ["delete", id] => id.parse().ok().map(|id| Command::Delete { id }),
        ["list"] => Some(Command::List),
        ["help"] => Some(Command::Help),
        _ => None,
    }
}

fn execute_command(cmd: Command) {
    match cmd {
        Command::Create { name } => println!("Creating: {}", name),
        Command::Delete { id } => println!("Deleting: {}", id),
        Command::List => println!("Listing all items"),
        Command::Help => println!("Available commands: create, delete, list, help"),
    }
}

fn main() {
    if let Some(cmd) = parse_command(&["create", "my-item"]) {
        execute_command(cmd);
    }
}
```

### CLI Example: Error Handling

```rust
// ✅ Correct: Pattern matching for error handling
use std::fs;

fn process_file(path: &str) -> Result<String, String> {
    match fs::read_to_string(path) {
        Ok(content) => {
            match content.trim().parse::<i32>() {
                Ok(n) => Ok(format!("Parsed: {}", n)),
                Err(_) => Err("Failed to parse as integer".to_string()),
            }
        }
        Err(e) => Err(format!("Failed to read file: {}", e)),
    }
}

fn main() {
    match process_file("data.txt") {
        Ok(result) => println!("Success: {}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
}
```

## Best Practices

1. **Ensure Exhaustiveness**: Let the compiler verify all cases are handled
2. **Use Specific Patterns First**: Order patterns from most specific to least specific
3. **Use Guards for Complex Conditions**: Add guards for conditions that don't fit patterns
4. **Destructure Directly**: Destructure in the pattern rather than after matching
5. **Use if-let for Single Patterns**: Simpler than match for single cases
6. **Use while-let for Iteration**: Cleaner than loops with match
7. **Avoid Unnecessary Nesting**: Flatten patterns when possible
8. **Document Complex Patterns**: Add comments for non-obvious patterns
9. **Test All Branches**: Write tests for all match arms
10. **Use Enums for Variants**: Enums are perfect for pattern matching

## Common Pitfalls

### Pitfall 1: Non-Exhaustive Matching

```rust
// ❌ Wrong: Missing cases
enum Color {
    Red,
    Green,
    Blue,
}

fn describe(color: Color) -> &'static str {
    match color {
        Color::Red => "Red",
        Color::Green => "Green",
        // ERROR: missing Color::Blue
    }
}

// ✅ Correct: Handle all cases
fn describe(color: Color) -> &'static str {
    match color {
        Color::Red => "Red",
        Color::Green => "Green",
        Color::Blue => "Blue",
    }
}
```

### Pitfall 2: Unreachable Patterns

```rust
// ❌ Wrong: Unreachable pattern
fn main() {
    let value = 42;
    match value {
        _ => println!("Any value"),
        42 => println!("Forty-two"),  // Unreachable
    }
}

// ✅ Correct: Specific patterns first
fn main() {
    let value = 42;
    match value {
        42 => println!("Forty-two"),
        _ => println!("Any value"),
    }
}
```

### Pitfall 3: Overly Complex Patterns

```rust
// ❌ Wrong: Too complex
fn main() {
    let value = Some(42);
    match value {
        Some(n) if n > 0 && n < 100 && n % 2 == 0 => println!("Even in range"),
        _ => println!("Other"),
    }
}

// ✅ Correct: Simpler with helper function
fn is_even_in_range(n: i32) -> bool {
    n > 0 && n < 100 && n % 2 == 0
}

fn main() {
    let value = Some(42);
    match value {
        Some(n) if is_even_in_range(n) => println!("Even in range"),
        _ => println!("Other"),
    }
}
```

### Pitfall 4: Ignoring Destructured Values

```rust
// ❌ Wrong: Ignoring values
fn main() {
    let point = (10, 20);
    match point {
        (x, _) => println!("x: {}", x),  // Ignoring y
    }
}

// ✅ Correct: Use _ only when intentional
fn main() {
    let point = (10, 20);
    match point {
        (x, y) => println!("x: {}, y: {}", x, y),
    }
}
```

## Related Topics

- **[Error Handling](./error-handling.md)** - Pattern matching with Result and Option
- **[Generics and Traits](./generics-and-traits.md)** - Pattern matching with generic types
- **[CLI Design](./cli-design.md)** - Pattern matching in CLI applications

## Summary

Pattern matching is a powerful tool for writing expressive, safe Rust code:

1. Use exhaustive matching to ensure all cases are handled
2. Destructure directly in patterns
3. Use guards for complex conditions
4. Use if-let and while-let for single patterns
5. Order patterns from specific to general
6. Test all branches
7. Leverage the compiler's exhaustiveness checking

With these patterns, you'll write code that's both safe and expressive, with the compiler helping you catch mistakes.
