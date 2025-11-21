# Lifetimes in Rust

## Overview

Lifetimes are Rust's mechanism for tracking reference validity. This guide covers lifetime elision rules, explicit lifetime annotations, common lifetime patterns, and practical usage in CLI applications and async code.

## Key Concepts

- **Lifetime**: A scope during which a reference is valid
- **Lifetime Elision**: Compiler rules that infer lifetimes automatically
- **Lifetime Annotation**: Explicit specification of lifetime relationships
- **Lifetime Bounds**: Constraints on lifetimes in generic code
- **Higher-Ranked Trait Bounds (HRTB)**: Lifetimes in trait bounds

## Lifetime Basics

### Understanding Lifetimes

```rust
// Lifetime annotation syntax: 'a, 'b, 'static
fn borrow<'a>(x: &'a i32) -> &'a i32 {
    x
}

// Multiple lifetimes
fn borrow_two<'a, 'b>(x: &'a i32, y: &'b i32) -> &'a i32 {
    x  // Returns reference with lifetime 'a
}

// Lifetime in struct
struct Borrowed<'a> {
    reference: &'a str,
}

// Lifetime in enum
enum Either<'a, 'b> {
    Left(&'a str),
    Right(&'b str),
}
```

### The 'static Lifetime

```rust
// 'static means the reference lives for the entire program
fn static_ref() -> &'static str {
    "This string is hardcoded in the binary"
}

// 'static trait bound means the type doesn't contain non-'static references
fn requires_static<T: 'static>(val: T) {
    // T can be safely stored indefinitely
}

// Owned types are 'static
fn is_static() {
    let s = String::from("owned");
    requires_static(s);  // OK: String is 'static
}

// References are not 'static
fn not_static() {
    let s = String::from("owned");
    let r = &s;
    // requires_static(r);  // Error: &String is not 'static
}
```

## Lifetime Elision Rules

Rust has three lifetime elision rules that allow omitting explicit annotations:

### Rule 1: Each Parameter Gets Its Own Lifetime

```rust
// ✅ Elided (each parameter gets its own lifetime)
fn first(x: &str, y: &str) -> &str {
    x
}

// Equivalent to:
fn first<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    x
}
```

### Rule 2: Single Input Lifetime Applies to Output

```rust
// ✅ Elided (single input lifetime applies to output)
fn get_first(items: &[&str]) -> &str {
    items[0]
}

// Equivalent to:
fn get_first<'a>(items: &[&'a str]) -> &'a str {
    items[0]
}
```

### Rule 3: Method Receiver Lifetime Applies to Output

```rust
struct Parser<'a> {
    input: &'a str,
}

impl<'a> Parser<'a> {
    // ✅ Elided (self lifetime applies to output)
    fn parse(&self) -> &str {
        self.input
    }
    
    // Equivalent to:
    fn parse_explicit(&'a self) -> &'a str {
        self.input
    }
}
```

### When Elision Fails

```rust
// ❌ Ambiguous: which input lifetime applies to output?
// fn longest(x: &str, y: &str) -> &str {
//     if x.len() > y.len() { x } else { y }
// }

// ✅ Must be explicit
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

## Explicit Lifetime Annotations

### Lifetime in Structs

```rust
// Struct holding a reference
struct Config<'a> {
    name: &'a str,
    value: &'a str,
}

impl<'a> Config<'a> {
    fn new(name: &'a str, value: &'a str) -> Self {
        Config { name, value }
    }
    
    fn name(&self) -> &'a str {
        self.name
    }
}

// Usage
fn demo() {
    let name = String::from("debug");
    let value = String::from("true");
    let config = Config::new(&name, &value);
    println!("{}: {}", config.name(), config.value);
}
```

### Lifetime in Traits

```rust
// Trait with lifetime
trait Parser<'a> {
    fn parse(&mut self, input: &'a str) -> Result<(), String>;
}

// Implementing the trait
struct JsonParser;

impl<'a> Parser<'a> for JsonParser {
    fn parse(&mut self, input: &'a str) -> Result<(), String> {
        // Parse JSON from input
        Ok(())
    }
}
```

### Lifetime Bounds

```rust
// Lifetime bound: 'a must outlive 'b
fn outlives<'a, 'b: 'a>(x: &'a str, y: &'b str) {
    // 'b outlives 'a, so this is safe
}

// Lifetime bound with trait
fn with_trait<'a, T: 'a>(val: &'a T) {
    // T doesn't contain references that outlive 'a
}

// Multiple lifetime bounds
fn complex<'a, 'b, 'c>(x: &'a str, y: &'b str, z: &'c str)
where
    'b: 'a,
    'c: 'a,
{
    // Both 'b and 'c outlive 'a
}
```

## Common Lifetime Patterns

### Pattern 1: Borrowed Data in Structs

```rust
// CLI configuration holding references to command-line arguments
struct CliConfig<'a> {
    input_file: &'a str,
    output_file: &'a str,
    verbose: bool,
}

impl<'a> CliConfig<'a> {
    fn new(input: &'a str, output: &'a str) -> Self {
        CliConfig {
            input_file: input,
            output_file: output,
            verbose: false,
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let config = CliConfig::new(&args[1], &args[2]);
    println!("Input: {}", config.input_file);
}
```

### Pattern 2: Iterator Lifetimes

```rust
// Iterator over borrowed data
struct Lines<'a> {
    data: &'a str,
    pos: usize,
}

impl<'a> Iterator for Lines<'a> {
    type Item = &'a str;
    
    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.data.len() {
            return None;
        }
        
        let start = self.pos;
        if let Some(pos) = self.data[start..].find('\n') {
            self.pos = start + pos + 1;
            Some(&self.data[start..start + pos])
        } else {
            self.pos = self.data.len();
            Some(&self.data[start..])
        }
    }
}
```

### Pattern 3: Callbacks with Lifetimes

```rust
// Callback that borrows data
fn process_with_callback<'a, F>(data: &'a str, callback: F)
where
    F: Fn(&'a str),
{
    for line in data.lines() {
        callback(line);
    }
}

fn demo() {
    let data = "line1\nline2\nline3";
    process_with_callback(data, |line| {
        println!("Processing: {}", line);
    });
}
```

### Pattern 4: Async with Lifetimes

```rust
// Async function with borrowed data
async fn fetch_data<'a>(url: &'a str) -> Result<String, String> {
    // Simulate async operation
    Ok(format!("Data from {}", url))
}

// Async function returning borrowed data (tricky!)
// ❌ This doesn't work well:
// async fn parse_response<'a>(response: &'a str) -> &'a str {
//     // Can't return borrowed data from async function
// }

// ✅ Return owned data instead
async fn parse_response(response: &str) -> String {
    response.to_uppercase()
}

// ✅ Or use a callback
async fn process_response<'a, F>(response: &'a str, callback: F)
where
    F: Fn(&'a str),
{
    callback(response);
}
```

## Lifetime Variance

Lifetimes are covariant, meaning a longer lifetime can be used where a shorter one is expected:

```rust
// Covariance example
fn covariance<'a, 'b>(x: &'a str) -> &'b str
where
    'a: 'b,  // 'a outlives 'b
{
    x  // OK: 'a can be used as 'b
}

// Contravariance in function pointers
fn contravariance() {
    let f: fn(&'static str) = |_| {};
    let g: fn(&str) = f;  // Error: can't use 'static where shorter lifetime expected
}
```

## Best Practices

### 1. Minimize Lifetime Annotations

```rust
// ✅ Let elision rules handle it
fn first(items: &[&str]) -> &str {
    items[0]
}

// ❌ Unnecessary explicit annotations
fn first<'a>(items: &'a [&'a str]) -> &'a str {
    items[0]
}
```

### 2. Use Owned Data When Possible

```rust
// ✅ Simpler: owned data
struct Config {
    name: String,
    value: String,
}

// ⚠️ More complex: borrowed data
struct ConfigRef<'a> {
    name: &'a str,
    value: &'a str,
}
```

### 3. Document Lifetime Relationships

```rust
/// Parses configuration from a string.
///
/// # Lifetimes
/// - `'a`: Lifetime of the input string
///
/// # Example
/// ```
/// let config_str = "key=value";
/// let config = parse_config(config_str);
/// ```
fn parse_config<'a>(input: &'a str) -> Config<'a> {
    // Implementation
}
```

### 4. Use Lifetime Bounds Carefully

```rust
// ✅ Clear lifetime relationship
fn process<'a, 'b: 'a>(x: &'a str, y: &'b str) {
    // 'b outlives 'a
}

// ❌ Confusing without explanation
fn process<'a, 'b>(x: &'a str, y: &'b str) {
    // Unclear relationship
}
```

### 5. Prefer Trait Objects Over Lifetime Complexity

```rust
// ✅ Simpler with trait object
fn process(items: &[Box<dyn std::fmt::Display>]) {
    for item in items {
        println!("{}", item);
    }
}

// ⚠️ More complex with lifetimes
fn process<'a>(items: &[&'a dyn std::fmt::Display]) {
    for item in items {
        println!("{}", item);
    }
}
```

## Common Pitfalls

### 1. Returning References to Local Data

```rust
// ❌ Error: returns reference to local data
// fn get_reference() -> &str {
//     let s = String::from("hello");
//     &s  // s is dropped here
// }

// ✅ Return owned data
fn get_string() -> String {
    String::from("hello")
}
```

### 2. Misunderstanding Lifetime Bounds

```rust
// ❌ Confusing: what does this mean?
fn confusing<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    x
}

// ✅ Clear: 'b must outlive 'a
fn clear<'a, 'b: 'a>(x: &'a str, y: &'b str) -> &'a str {
    x
}
```

### 3. Over-Constraining with Lifetimes

```rust
// ❌ Too restrictive
fn process<'a>(x: &'a str, y: &'a str) -> &'a str {
    x
}

// ✅ More flexible
fn process<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    x
}
```

## Async and Lifetimes

Lifetimes in async code require special consideration:

```rust
// ✅ Async function with owned data
async fn fetch(url: String) -> Result<String, String> {
    Ok(format!("Data from {}", url))
}

// ⚠️ Async function with borrowed data (must be careful)
async fn process<'a>(data: &'a str) -> String {
    // This works, but the future holds a reference to data
    data.to_uppercase()
}

// ❌ Returning borrowed data from async is problematic
// async fn parse<'a>(response: &'a str) -> &'a str {
//     // Can't return borrowed data from async
// }

// ✅ Use callbacks instead
async fn process_response<'a, F>(response: &'a str, callback: F)
where
    F: Fn(&'a str),
{
    callback(response);
}
```

## Related Topics

- [Generics and Traits](./generics-and-traits.md) - Lifetime bounds in generics
- [Ownership and Borrowing](./ownership-and-borrowing.md) - Fundamental concepts
- [Async/Concurrency](./async-concurrency.md) - Lifetimes in async code
