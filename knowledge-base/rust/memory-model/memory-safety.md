# Rust Memory Safety Guarantees

## Overview

Rust's memory safety is its defining feature. Unlike languages like C/C++ that require manual memory management or languages like Java that use garbage collection, Rust uses a compile-time ownership system to guarantee memory safety without runtime overhead. This guide covers the core safety guarantees, how they work, and practical patterns for leveraging them.

## Key Concepts

- **Memory Safety**: Code that prevents buffer overflows, use-after-free, null pointer dereferences, and data races
- **Ownership**: Each value has exactly one owner responsible for cleanup
- **Borrowing**: Temporary access to a value without taking ownership
- **Send**: A type is safe to send to another thread
- **Sync**: A type is safe to share between threads (T is Sync if &T is Send)
- **Undefined Behavior**: Behavior not defined by the language specification (Rust eliminates this in safe code)

## The Four Core Safety Guarantees

### 1. No Buffer Overflows

Rust prevents accessing memory outside array bounds at compile time.

```rust
// ✅ Correct: Bounds checking at compile time
fn access_array() {
    let arr = [1, 2, 3];
    let first = arr[0];  // OK: index is valid
    println!("{}", first);
}

// ❌ Wrong: Compile error - index out of bounds
fn out_of_bounds() {
    let arr = [1, 2, 3];
    let invalid = arr[10];  // ERROR: index out of bounds
}

// ✅ Correct: Runtime bounds checking with get()
fn safe_access(index: usize) {
    let arr = [1, 2, 3];
    match arr.get(index) {
        Some(value) => println!("Value: {}", value),
        None => println!("Index out of bounds"),
    }
}

// ✅ Correct: Iterators prevent bounds errors
fn iterate_safely() {
    let arr = [1, 2, 3];
    for value in &arr {
        println!("{}", value);  // No bounds checking needed
    }
}
```

**Why this matters**: Buffer overflows are one of the most common security vulnerabilities. They allow attackers to read or write arbitrary memory, leading to data theft or code execution. Rust eliminates this entire class of vulnerability.

### 2. No Null Pointer Dereferences

Rust uses `Option<T>` instead of null pointers, forcing explicit handling of missing values.

```rust
// ❌ Wrong: C/C++ style null pointer
// int* ptr = NULL;
// int value = *ptr;  // Undefined behavior!

// ✅ Correct: Rust uses Option<T>
fn find_user(id: u64) -> Option<User> {
    if id == 0 {
        None  // Explicitly represent missing value
    } else {
        Some(User { id, name: "Alice".to_string() })
    }
}

// ✅ Correct: Must handle the Option
fn process_user(id: u64) {
    match find_user(id) {
        Some(user) => println!("Found: {}", user.name),
        None => println!("User not found"),
    }
}

// ✅ Correct: Using if let for convenience
fn process_user_short(id: u64) {
    if let Some(user) = find_user(id) {
        println!("Found: {}", user.name);
    }
}

// ✅ Correct: Using unwrap_or for defaults
fn get_user_name(id: u64) -> String {
    find_user(id)
        .map(|user| user.name)
        .unwrap_or_else(|| "Unknown".to_string())
}
```

**Why this matters**: Null pointer dereferences cause crashes and are exploitable. The Rust compiler forces you to handle the "no value" case explicitly, preventing entire categories of bugs.

### 3. No Use-After-Free

Rust's ownership system prevents accessing memory after it's been freed.

```rust
// ❌ Wrong: C/C++ use-after-free
// int* ptr = malloc(sizeof(int));
// free(ptr);
// int value = *ptr;  // Undefined behavior!

// ✅ Correct: Rust prevents this at compile time
fn no_use_after_free() {
    let s = String::from("hello");
    let s_ref = &s;
    println!("{}", s_ref);  // OK: s is still valid
    // s is automatically freed here when it goes out of scope
}

// ❌ Wrong: Compile error - use after move
fn use_after_move() {
    let s = String::from("hello");
    let s2 = s;  // s is moved to s2
    println!("{}", s);  // ERROR: s has been moved
}

// ✅ Correct: Use borrowing instead of moving
fn borrow_instead() {
    let s = String::from("hello");
    let s_ref = &s;  // Borrow s
    println!("{}", s_ref);
    println!("{}", s);  // OK: s is still valid
}

// ✅ Correct: Lifetime ensures reference validity
fn get_first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

fn main() {
    let s = String::from("hello world");
    let word = get_first_word(&s);
    println!("{}", word);  // OK: s is still valid
}
```

**Why this matters**: Use-after-free bugs are subtle and dangerous. They can cause crashes, data corruption, or security vulnerabilities. Rust's borrow checker prevents them entirely.

### 4. No Data Races

Rust's type system prevents data races through the `Send` and `Sync` traits.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

// ❌ Wrong: Data race in C/C++
// int counter = 0;
// thread1: counter++;  // Race condition!
// thread2: counter++;

// ✅ Correct: Rust prevents data races at compile time
fn no_data_races() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Counter: {}", *counter.lock().unwrap());  // Always 10
}

// ❌ Wrong: Compile error - Rc is not Send
// fn send_rc_to_thread() {
//     let rc = Rc::new(5);
//     thread::spawn(move || {
//         println!("{}", rc);  // ERROR: Rc is not Send
//     });
// }

// ✅ Correct: Use Arc instead of Rc for threads
fn send_arc_to_thread() {
    let arc = Arc::new(5);
    let arc_clone = Arc::clone(&arc);
    thread::spawn(move || {
        println!("{}", arc_clone);  // OK: Arc is Send
    });
}

// ✅ Correct: Send and Sync are automatically derived
struct MyData {
    value: i32,
}

// MyData is Send and Sync because i32 is Send and Sync
fn send_my_data() {
    let data = MyData { value: 42 };
    thread::spawn(move || {
        println!("{}", data.value);  // OK: MyData is Send
    });
}
```

**Why this matters**: Data races are notoriously hard to debug. They cause intermittent failures that are difficult to reproduce. Rust's compile-time checks eliminate them entirely.

## Send and Sync Traits

### Understanding Send

A type is `Send` if it's safe to send it to another thread. This means the type can be moved across thread boundaries.

```rust
use std::thread;
use std::rc::Rc;
use std::sync::Arc;

// ✅ Correct: i32 is Send
fn send_i32() {
    let value = 42;
    thread::spawn(move || {
        println!("{}", value);  // OK: i32 is Send
    });
}

// ❌ Wrong: Rc is not Send
// fn send_rc() {
//     let rc = Rc::new(42);
//     thread::spawn(move || {
//         println!("{}", rc);  // ERROR: Rc is not Send
//     });
// }

// ✅ Correct: Arc is Send
fn send_arc() {
    let arc = Arc::new(42);
    let arc_clone = Arc::clone(&arc);
    thread::spawn(move || {
        println!("{}", arc_clone);  // OK: Arc is Send
    });
}

// ✅ Correct: Custom types are Send if their fields are Send
struct SendableData {
    value: i32,
    text: String,
}

fn send_custom() {
    let data = SendableData {
        value: 42,
        text: "hello".to_string(),
    };
    thread::spawn(move || {
        println!("{}: {}", data.value, data.text);  // OK: SendableData is Send
    });
}
```

### Understanding Sync

A type is `Sync` if it's safe to share between threads. This means `&T` is `Send`.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

// ✅ Correct: i32 is Sync
fn share_i32() {
    let value = Arc::new(42);
    let value_clone = Arc::clone(&value);
    thread::spawn(move || {
        println!("{}", value_clone);  // OK: i32 is Sync
    });
}

// ❌ Wrong: Cell is not Sync
// use std::cell::Cell;
// fn share_cell() {
//     let cell = Arc::new(Cell::new(42));
//     let cell_clone = Arc::clone(&cell);
//     thread::spawn(move || {
//         cell_clone.set(100);  // ERROR: Cell is not Sync
//     });
// }

// ✅ Correct: Mutex is Sync
fn share_mutex() {
    let mutex = Arc::new(Mutex::new(42));
    let mutex_clone = Arc::clone(&mutex);
    thread::spawn(move || {
        let mut value = mutex_clone.lock().unwrap();
        *value = 100;  // OK: Mutex is Sync
    });
}

// ✅ Correct: Custom types are Sync if their fields are Sync
struct SyncableData {
    value: i32,
    mutex: Mutex<String>,
}

fn share_custom() {
    let data = Arc::new(SyncableData {
        value: 42,
        mutex: Mutex::new("hello".to_string()),
    });
    let data_clone = Arc::clone(&data);
    thread::spawn(move || {
        let mut text = data_clone.mutex.lock().unwrap();
        text.push_str(" world");  // OK: SyncableData is Sync
    });
}
```

### Send and Sync Combinations

| Type | Send | Sync | Use Case |
|------|------|------|----------|
| `i32`, `String` | ✅ | ✅ | Primitives and owned types |
| `&T` (where T is Sync) | ✅ | ✅ | Shared references to sync types |
| `&mut T` | ✅ | ❌ | Exclusive mutable references |
| `Rc<T>` | ❌ | ❌ | Single-threaded reference counting |
| `Arc<T>` | ✅ | ✅ | Thread-safe reference counting |
| `Cell<T>` | ✅ | ❌ | Interior mutability (single-threaded) |
| `RefCell<T>` | ✅ | ❌ | Interior mutability (single-threaded) |
| `Mutex<T>` | ✅ | ✅ | Thread-safe interior mutability |
| `RwLock<T>` | ✅ | ✅ | Thread-safe read-write lock |

## Common Patterns for Memory Safety

### Pattern 1: Ownership Transfer

```rust
// ✅ Correct: Clear ownership transfer
fn process_string(s: String) {
    println!("Processing: {}", s);
    // s is dropped here
}

fn main() {
    let s = String::from("hello");
    process_string(s);
    // s is no longer accessible
}
```

### Pattern 2: Borrowing

```rust
// ✅ Correct: Borrowing preserves ownership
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

### Pattern 3: Mutable Borrowing

```rust
// ✅ Correct: Exclusive mutable access
fn append_exclamation(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut s = String::from("hello");
    append_exclamation(&mut s);
    println!("Modified: {}", s);
}
```

### Pattern 4: Thread-Safe Sharing

```rust
use std::sync::{Arc, Mutex};
use std::thread;

// ✅ Correct: Arc + Mutex for thread-safe sharing
fn thread_safe_counter() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final count: {}", *counter.lock().unwrap());
}
```

## Unsafe Code and Safety Invariants

While Rust provides memory safety by default, sometimes you need `unsafe` code for performance or FFI. When you do, document the safety invariants clearly.

```rust
// ✅ Correct: Unsafe code with documented invariants
/// SAFETY: This function assumes the pointer is valid and properly aligned.
/// The caller must ensure:
/// 1. ptr is not null
/// 2. ptr points to a valid i32
/// 3. ptr is properly aligned for i32
unsafe fn read_i32(ptr: *const i32) -> i32 {
    *ptr
}

// ✅ Correct: Safe wrapper around unsafe code
fn safe_read_i32(ptr: *const i32) -> Result<i32, String> {
    if ptr.is_null() {
        return Err("Null pointer".to_string());
    }

    // SAFETY: We've checked that ptr is not null
    Ok(unsafe { *ptr })
}

fn main() {
    let value = 42;
    let ptr = &value as *const i32;

    match safe_read_i32(ptr) {
        Ok(v) => println!("Value: {}", v),
        Err(e) => println!("Error: {}", e),
    }
}
```

## Comparison with Other Languages

### Rust vs C/C++

| Issue | C/C++ | Rust |
|-------|-------|------|
| Buffer overflow | ❌ Runtime error or undefined behavior | ✅ Compile-time error |
| Null pointer dereference | ❌ Runtime crash | ✅ Compile-time error (use Option) |
| Use-after-free | ❌ Undefined behavior | ✅ Compile-time error |
| Data race | ❌ Undefined behavior | ✅ Compile-time error |
| Memory leak | ❌ Possible | ✅ Prevented by ownership |

### Rust vs Java/Python

| Aspect | Java/Python | Rust |
|--------|-------------|------|
| Memory management | Garbage collection | Ownership system |
| Runtime overhead | Yes (GC pauses) | No |
| Null safety | ❌ NullPointerException | ✅ Option<T> |
| Thread safety | ❌ Data races possible | ✅ Compile-time checked |
| Performance | Good | Excellent |

## Best Practices

1. **Prefer Borrowing**: Use `&T` and `&mut T` instead of taking ownership when possible
2. **Use Option<T>**: Never use null; use `Option<T>` for optional values
3. **Use Result<T, E>**: For fallible operations, use `Result<T, E>` instead of exceptions
4. **Use Arc for Sharing**: Use `Arc<T>` for thread-safe reference counting
5. **Use Mutex for Mutable Sharing**: Use `Mutex<T>` or `RwLock<T>` for thread-safe mutable access
6. **Minimize Unsafe**: Use `unsafe` only when necessary and document safety invariants
7. **Leverage the Type System**: Let the compiler catch errors at compile time
8. **Test Edge Cases**: Even with memory safety, test boundary conditions and error cases

## Common Pitfalls to Avoid

### Pitfall 1: Unnecessary Cloning

```rust
// ❌ Wrong: Cloning when borrowing works
fn process(s: String) -> String {
    let s = s.clone();
    s.to_uppercase()
}

// ✅ Correct: Use reference
fn process(s: &str) -> String {
    s.to_uppercase()
}
```

### Pitfall 2: Mixing Mutable and Immutable Borrows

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

### Pitfall 3: Forgetting Send/Sync Bounds

```rust
// ❌ Wrong: Rc in thread
// fn send_rc() {
//     let rc = Rc::new(42);
//     thread::spawn(move || {
//         println!("{}", rc);  // ERROR: Rc is not Send
//     });
// }

// ✅ Correct: Use Arc
fn send_arc() {
    let arc = Arc::new(42);
    let arc_clone = Arc::clone(&arc);
    thread::spawn(move || {
        println!("{}", arc_clone);  // OK: Arc is Send
    });
}
```

## Related Topics

- **[Ownership System](./ownership-system.md)** - Deep dive into ownership
- **[Borrowing Rules](./borrowing-rules.md)** - Borrowing and references
- **[Lifetime System](./lifetime-system.md)** - Understanding reference validity
- **[Drop and Cleanup](./drop-and-cleanup.md)** - Resource management

## Summary

Rust's memory safety guarantees are achieved through:

1. **Compile-time checking**: The borrow checker prevents unsafe patterns before code runs
2. **Ownership system**: Clear responsibility for memory cleanup
3. **Type system**: `Option<T>` and `Result<T, E>` for safe error handling
4. **Send and Sync traits**: Compile-time thread safety verification
5. **Zero-cost abstractions**: Safety without runtime overhead

These guarantees eliminate entire classes of vulnerabilities that plague other languages, making Rust ideal for systems programming, performance-critical code, and security-sensitive applications.

