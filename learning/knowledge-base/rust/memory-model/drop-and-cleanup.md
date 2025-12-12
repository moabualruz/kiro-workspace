# Drop and Cleanup

## Overview

The Drop trait is Rust's mechanism for resource cleanup. When a value goes out of scope, its Drop implementation is called automatically. This document explains how Drop works, how to implement it, and how to use it for resource management.

## Key Concepts

- **Drop Trait**: The trait for implementing cleanup logic
- **RAII**: Resource Acquisition Is Initialization pattern
- **Scope**: The region where a value is valid
- **Explicit Drop**: Manually calling drop()
- **Drop Order**: The order in which values are dropped
- **Panic Safety**: Ensuring cleanup happens even during panics

## The Drop Trait

### Basic Drop Implementation

Implement Drop to run cleanup code:

```rust
struct Resource {
    name: String,
}

impl Drop for Resource {
    fn drop(&mut self) {
        println!("Dropping resource: {}", self.name);
    }
}

{
    let _resource = Resource {
        name: String::from("my_resource"),
    };
    // resource is used
}  // drop() is called automatically
```

### Drop is Called Automatically

Drop is called when a value goes out of scope:

```rust
struct Resource {
    name: String,
}

impl Drop for Resource {
    fn drop(&mut self) {
        println!("Dropping: {}", self.name);
    }
}

fn main() {
    let r1 = Resource { name: String::from("r1") };
    {
        let r2 = Resource { name: String::from("r2") };
    }  // r2 is dropped here
    // r1 is dropped here
}
```

## RAII Pattern

### Resource Acquisition Is Initialization

Acquire resources in constructors, release in Drop:

```rust
use std::fs::File;

struct FileHandle {
    file: File,
}

impl FileHandle {
    fn new(path: &str) -> std::io::Result<Self> {
        let file = File::open(path)?;
        Ok(FileHandle { file })
    }
}

impl Drop for FileHandle {
    fn drop(&mut self) {
        println!("Closing file");
        // File is automatically closed when dropped
    }
}

{
    let _handle = FileHandle::new("file.txt").unwrap();
    // File is open
}  // File is closed automatically
```

### Custom Resource Management

Manage custom resources with Drop:

```rust
struct DatabaseConnection {
    connection_id: u32,
}

impl DatabaseConnection {
    fn new() -> Self {
        println!("Opening database connection");
        DatabaseConnection { connection_id: 1 }
    }
}

impl Drop for DatabaseConnection {
    fn drop(&mut self) {
        println!("Closing database connection {}", self.connection_id);
    }
}

{
    let _conn = DatabaseConnection::new();
    // Connection is open
}  // Connection is closed automatically
```

## Drop Order

### Reverse Order of Declaration

Values are dropped in reverse order of declaration:

```rust
struct Resource {
    name: String,
}

impl Drop for Resource {
    fn drop(&mut self) {
        println!("Dropping: {}", self.name);
    }
}

fn main() {
    let r1 = Resource { name: String::from("r1") };
    let r2 = Resource { name: String::from("r2") };
    let r3 = Resource { name: String::from("r3") };
    // Dropped in order: r3, r2, r1
}
```

### Drop Order in Structs

Fields are dropped in declaration order:

```rust
struct Container {
    first: Resource,
    second: Resource,
}

impl Drop for Container {
    fn drop(&mut self) {
        println!("Dropping container");
        // Fields are dropped after this
    }
}

// Drop order: Container, second, first
```

## Explicit Drop

### Calling drop() Explicitly

You can call drop() explicitly:

```rust
let s = String::from("hello");
drop(s);  // Explicitly drop s

// ❌ s is no longer valid
// println!("{}", s);
```

### Early Cleanup

Drop values early to free resources:

```rust
{
    let file = File::open("file.txt").unwrap();
    // Use file
    drop(file);  // Explicitly drop to close file
    // File is closed, can open another
}
```

### Conditional Drop

Drop conditionally:

```rust
let s = String::from("hello");
if some_condition {
    drop(s);  // Conditionally drop
} else {
    println!("{}", s);
}
```

## Panic Safety

### Drop During Panics

Drop is called even during panics:

```rust
struct Resource {
    name: String,
}

impl Drop for Resource {
    fn drop(&mut self) {
        println!("Dropping: {}", self.name);
    }
}

fn main() {
    let _resource = Resource { name: String::from("my_resource") };
    panic!("Something went wrong");
    // resource is still dropped
}
```

### Panic-Safe Drop

Ensure Drop implementations don't panic:

```rust
impl Drop for Resource {
    fn drop(&mut self) {
        // ❌ Don't panic in drop
        // panic!("Error during cleanup");
        
        // ✅ Handle errors gracefully
        if let Err(e) = self.cleanup() {
            eprintln!("Error during cleanup: {}", e);
        }
    }
}
```

## Common Patterns

### Guard Pattern

Use Drop to implement guard patterns:

```rust
struct Guard<'a> {
    value: &'a mut i32,
}

impl<'a> Guard<'a> {
    fn new(value: &'a mut i32) -> Self {
        *value += 1;
        Guard { value }
    }
}

impl<'a> Drop for Guard<'a> {
    fn drop(&mut self) {
        *self.value -= 1;
    }
}

let mut count = 0;
{
    let _guard = Guard::new(&mut count);
    println!("Count: {}", count);  // 1
}  // Guard is dropped
println!("Count: {}", count);  // 0
```

### Scope Guard

Implement scope guards for cleanup:

```rust
struct ScopeGuard<F: FnOnce()> {
    callback: Option<F>,
}

impl<F: FnOnce()> Drop for ScopeGuard<F> {
    fn drop(&mut self) {
        if let Some(callback) = self.callback.take() {
            callback();
        }
    }
}

fn scope_guard<F: FnOnce()>(callback: F) -> ScopeGuard<F> {
    ScopeGuard {
        callback: Some(callback),
    }
}

{
    let _guard = scope_guard(|| println!("Cleanup!"));
}  // Prints "Cleanup!"
```

## Common Pitfalls

### ❌ Panicking in Drop

```rust
// ❌ Don't panic in drop
impl Drop for Resource {
    fn drop(&mut self) {
        panic!("Error!");  // This is bad
    }
}

// ✅ Handle errors gracefully
impl Drop for Resource {
    fn drop(&mut self) {
        if let Err(e) = self.cleanup() {
            eprintln!("Error: {}", e);
        }
    }
}
```

### ❌ Forgetting to Implement Drop

```rust
// ❌ This doesn't clean up resources
struct FileHandle {
    file: File,
}

// ✅ Implement Drop for cleanup
impl Drop for FileHandle {
    fn drop(&mut self) {
        // Cleanup code
    }
}
```

### ❌ Relying on Drop for Critical Cleanup

```rust
// ❌ Don't rely on Drop for critical operations
impl Drop for Database {
    fn drop(&mut self) {
        // This might not be called if the program crashes
        self.save_data();
    }
}

// ✅ Explicitly close when needed
impl Database {
    fn close(&mut self) -> Result<()> {
        self.save_data()?;
        Ok(())
    }
}
```

## Best Practices

1. **Implement Drop for resources** - Ensure cleanup happens
2. **Keep Drop simple** - Avoid complex logic
3. **Don't panic in Drop** - Handle errors gracefully
4. **Use RAII pattern** - Acquire in constructor, release in Drop
5. **Test Drop behavior** - Ensure cleanup happens correctly
6. **Document Drop behavior** - Make it clear what cleanup happens

## Related Topics

- [Ownership System](./ownership-system.md) - How ownership works
- [Borrowing Rules](./borrowing-rules.md) - Temporary access without ownership
- [Lifetime System](./lifetime-system.md) - Tracking reference validity
- [Ownership and Borrowing Best Practices](../../best-practices/rust/ownership-and-borrowing.md) - Practical guidance
