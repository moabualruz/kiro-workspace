# Ownership and Borrowing

## Overview

Ownership and borrowing are the foundation of Rust's memory safety guarantees. Understanding these concepts is essential for writing safe, efficient Rust code. This guide covers practical patterns for managing ownership, borrowing strategies, and when to use advanced techniques like `Cow<T>`.

## Key Concepts

- **Ownership**: Each value has a single owner responsible for cleanup
- **Move**: Transferring ownership from one variable to another
- **Borrowing**: Temporary access to a value without taking ownership
- **Mutable Borrowing**: Exclusive access to modify a value
- **Lifetime**: How long a reference is valid
- **Cow<T>**: Copy-on-write for conditional cloning

## Patterns and Examples

### Basic Ownership

The simplest ownership pattern: one owner, one responsibility.

```rust
// ✅ Correct: Clear ownership
fn process_string(s: String) {
    println!("Processing: {}", s);
    // s is dropped here
}

fn main() {
    let s = String::from("hello");
    process_string(s);
    // s is no longer accessible here
}
```

### Borrowing Patterns

Borrowing allows temporary access without transferring ownership.

```rust
// ✅ Correct: Immutable borrowing
fn print_string(s: &String) {
    println!("String: {}", s);
}

fn main() {
    let s = String::from("hello");
    print_string(&s);
    print_string(&s);  // Can borrow multiple times
    println!("Still have: {}", s);
}
```

```rust
// ✅ Correct: Mutable borrowing
fn append_exclamation(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut s = String::from("hello");
    append_exclamation(&mut s);
    println!("Modified: {}", s);
}
```

### Borrowing Rules

Rust enforces strict borrowing rules:

```rust
// ❌ Wrong: Multiple mutable borrows
fn main() {
    let mut s = String::from("hello");
    let r1 = &mut s;
    let r2 = &mut s;  // ERROR: cannot borrow as mutable more than once
    println!("{}, {}", r1, r2);
}
```

```rust
// ❌ Wrong: Mixing immutable and mutable borrows
fn main() {
    let mut s = String::from("hello");
    let r1 = &s;
    let r2 = &s;
    let r3 = &mut s;  // ERROR: cannot borrow as mutable while immutable borrows exist
    println!("{}, {}, {}", r1, r2, r3);
}
```

```rust
// ✅ Correct: Borrows end when last used
fn main() {
    let mut s = String::from("hello");
    let r1 = &s;
    let r2 = &s;
    println!("{}, {}", r1, r2);  // Last use of r1 and r2
    
    let r3 = &mut s;  // OK: r1 and r2 are no longer used
    r3.push('!');
    println!("{}", r3);
}
```

### Cow<T> for Conditional Cloning

`Cow<T>` (Clone-on-Write) is useful when you might or might not need to clone.

```rust
use std::borrow::Cow;

// ✅ Correct: Avoid unnecessary cloning
fn process_string(s: Cow<str>) -> Cow<str> {
    if s.contains("hello") {
        // Modify: clone if borrowed, modify if owned
        let mut owned = s.into_owned();
        owned.push_str(" world");
        Cow::Owned(owned)
    } else {
        // No modification needed: return as-is
        s
    }
}

fn main() {
    // With owned string: no clone needed
    let owned = String::from("hello");
    let result = process_string(Cow::Owned(owned));
    println!("{}", result);
    
    // With borrowed string: clone only if modified
    let borrowed = "hello";
    let result = process_string(Cow::Borrowed(borrowed));
    println!("{}", result);
    
    // With borrowed string that doesn't need modification
    let borrowed = "goodbye";
    let result = process_string(Cow::Borrowed(borrowed));
    println!("{}", result);  // No clone happened
}
```

### Returning Owned vs Borrowed

Choose the right return type based on ownership semantics.

```rust
// ✅ Correct: Return owned when creating new data
fn create_greeting(name: &str) -> String {
    format!("Hello, {}!", name)
}

// ✅ Correct: Return borrowed when returning existing data
fn get_first_word(s: &str) -> &str {
    &s.split_whitespace().next().unwrap_or("")
}

// ✅ Correct: Return Cow for flexibility
fn process_name(name: &str) -> Cow<str> {
    if name.is_empty() {
        Cow::Borrowed("Anonymous")
    } else {
        Cow::Owned(name.to_uppercase())
    }
}

fn main() {
    let greeting = create_greeting("Alice");
    println!("{}", greeting);
    
    let text = "hello world";
    let first = get_first_word(text);
    println!("{}", first);
    
    let name = process_name("bob");
    println!("{}", name);
}
```

### Avoiding Common Mistakes

```rust
// ❌ Wrong: Returning reference to local variable
fn get_string() -> &'static str {
    let s = String::from("hello");
    &s  // ERROR: s is dropped, reference is invalid
}

// ✅ Correct: Return owned string
fn get_string() -> String {
    String::from("hello")
}
```

```rust
// ❌ Wrong: Unnecessary cloning
fn process(s: String) -> String {
    let s = s.clone();  // Unnecessary: already own s
    s.to_uppercase()
}

// ✅ Correct: Use reference when possible
fn process(s: &str) -> String {
    s.to_uppercase()
}
```

### Borrowing in Collections

```rust
// ✅ Correct: Borrowing from collections
fn main() {
    let mut vec = vec![1, 2, 3];
    
    // Immutable borrow
    for item in &vec {
        println!("{}", item);
    }
    
    // Can still modify after immutable borrow ends
    vec.push(4);
    
    // Mutable borrow
    for item in &mut vec {
        *item *= 2;
    }
    
    println!("{:?}", vec);
}
```

### Borrowing in Structs

```rust
// ✅ Correct: Owned data in structs
struct Person {
    name: String,
    age: u32,
}

impl Person {
    fn new(name: String, age: u32) -> Self {
        Person { name, age }
    }
    
    fn greet(&self) -> String {
        format!("Hello, I'm {}", self.name)
    }
}

fn main() {
    let person = Person::new(String::from("Alice"), 30);
    println!("{}", person.greet());
}
```

```rust
// ⚠️ Careful: Borrowed data in structs requires lifetimes
struct PersonRef<'a> {
    name: &'a str,
    age: u32,
}

impl<'a> PersonRef<'a> {
    fn new(name: &'a str, age: u32) -> Self {
        PersonRef { name, age }
    }
    
    fn greet(&self) -> String {
        format!("Hello, I'm {}", self.name)
    }
}

fn main() {
    let name = String::from("Bob");
    let person = PersonRef::new(&name, 25);
    println!("{}", person.greet());
    // person must not outlive name
}
```

## Best Practices

1. **Prefer Borrowing**: Use `&T` and `&mut T` instead of taking ownership when possible
2. **Use `&str` over `&String`**: More flexible for callers
3. **Use `&[T]` over `&Vec<T>`**: More flexible for callers
4. **Avoid Unnecessary Cloning**: Clone only when necessary
5. **Use `Cow<T>` for Conditional Cloning**: When you might or might not need to modify
6. **Return Owned Data When Creating**: Functions that create new data should return owned values
7. **Return Borrowed Data When Returning Existing**: Functions that return parts of input should return references
8. **Document Ownership Transfer**: Make it clear when functions take ownership
9. **Use Lifetimes Explicitly**: When borrowing in structs, use explicit lifetimes
10. **Prefer Owned Data in Structs**: Simpler and more flexible than borrowed data

## Common Pitfalls

### Pitfall 1: Unnecessary Cloning

```rust
// ❌ Wrong: Cloning when not needed
fn process(s: String) -> String {
    let s = s.clone();
    s.to_uppercase()
}

// ✅ Correct: Use reference
fn process(s: &str) -> String {
    s.to_uppercase()
}
```

### Pitfall 2: Returning References to Local Data

```rust
// ❌ Wrong: Reference to local variable
fn get_reference() -> &'static str {
    let s = String::from("hello");
    &s  // ERROR: s is dropped
}

// ✅ Correct: Return owned data
fn get_owned() -> String {
    String::from("hello")
}
```

### Pitfall 3: Mixing Mutable and Immutable Borrows

```rust
// ❌ Wrong: Mixing borrow types
fn main() {
    let mut s = String::from("hello");
    let r1 = &s;
    let r2 = &mut s;  // ERROR: cannot borrow as mutable
    println!("{}", r1);
}

// ✅ Correct: Separate borrow scopes
fn main() {
    let mut s = String::from("hello");
    let r1 = &s;
    println!("{}", r1);  // Last use of r1
    
    let r2 = &mut s;
    r2.push('!');
    println!("{}", r2);
}
```

### Pitfall 4: Over-Using Cow<T>

```rust
// ❌ Wrong: Cow<T> when simple reference works
fn process(s: Cow<str>) -> Cow<str> {
    s  // Just returning as-is, no need for Cow
}

// ✅ Correct: Use reference when not modifying
fn process(s: &str) -> &str {
    s
}
```

## Related Topics

- **[Lifetimes](./lifetimes.md)** - Deep dive into lifetime system
- **[Error Handling](./error-handling.md)** - Handling errors with borrowed data
- **[Generics and Traits](./generics-and-traits.md)** - Generic borrowing patterns
- **[Modular Design](./modular-design.md)** - Ownership in module design

## Summary

Ownership and borrowing are Rust's answer to memory safety without garbage collection. Master these concepts by:

1. Understanding the three rules: one owner, borrowing is temporary, mutable borrows are exclusive
2. Preferring borrowing over ownership transfer
3. Using `Cow<T>` for conditional cloning
4. Returning owned data when creating, borrowed data when returning existing
5. Documenting ownership semantics clearly

With these patterns, you'll write safe, efficient Rust code that leverages the language's unique memory management system.
