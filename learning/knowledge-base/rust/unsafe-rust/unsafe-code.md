# Unsafe Rust

## Overview

Unsafe Rust allows you to perform operations that the borrow checker can't verify. This document explains when and how to use unsafe code safely.

## Key Concepts

- **Unsafe Block**: Code that bypasses safety checks
- **Safety Contract**: Invariants that unsafe code must maintain
- **Undefined Behavior**: Behavior that violates Rust's safety guarantees
- **Raw Pointers**: Pointers without safety guarantees
- **Mutable Statics**: Global mutable state

## When to Use Unsafe

### Legitimate Uses

- Interfacing with C code (FFI)
- Performance-critical code
- Implementing low-level abstractions
- Working with hardware

### Avoid Unsafe For

- Convenience
- Avoiding the borrow checker
- Premature optimization

## Unsafe Operations

### Dereferencing Raw Pointers

```rust
let x = 5;
let raw_ptr = &x as *const i32;

unsafe {
    println!("{}", *raw_ptr);
}
```

### Calling Unsafe Functions

```rust
unsafe fn dangerous() {
    println!("Dangerous!");
}

unsafe {
    dangerous();
}
```

### Accessing Mutable Statics

```rust
static mut COUNTER: i32 = 0;

unsafe {
    COUNTER += 1;
    println!("{}", COUNTER);
}
```

### Implementing Unsafe Traits

```rust
unsafe trait UnsafeTrait {
    fn unsafe_method(&self);
}

struct MyType;

unsafe impl UnsafeTrait for MyType {
    fn unsafe_method(&self) {
        println!("Unsafe method");
    }
}
```

## Safety Contracts

### Documenting Unsafe Code

Always document safety contracts:

```rust
/// # Safety
///
/// This function is unsafe because:
/// - The pointer must be valid and properly aligned
/// - The pointer must point to initialized data
unsafe fn read_value(ptr: *const i32) -> i32 {
    *ptr
}
```

### Verifying Contracts

Ensure callers maintain the contract:

```rust
unsafe fn dangerous_operation(ptr: *const i32) -> i32 {
    // Assumes ptr is valid and properly aligned
    *ptr
}

let x = 42;
let result = unsafe {
    dangerous_operation(&x as *const i32)
};
```

## Common Patterns

### Safe Wrappers

Wrap unsafe code in safe abstractions:

```rust
pub struct SafeWrapper {
    ptr: *mut i32,
}

impl SafeWrapper {
    pub fn new(value: i32) -> Self {
        let ptr = Box::into_raw(Box::new(value));
        SafeWrapper { ptr }
    }
    
    pub fn get(&self) -> i32 {
        unsafe { *self.ptr }
    }
}

impl Drop for SafeWrapper {
    fn drop(&mut self) {
        unsafe {
            let _ = Box::from_raw(self.ptr);
        }
    }
}
```

## Common Pitfalls

### ❌ Unnecessary Unsafe

```rust
// ❌ Unnecessary unsafe
unsafe {
    let x = 5;
    println!("{}", x);
}

// ✅ No unsafe needed
let x = 5;
println!("{}", x);
```

### ❌ Violating Safety Contracts

```rust
// ❌ Violating contract
let ptr = std::ptr::null::<i32>();
unsafe {
    println!("{}", *ptr);  // Undefined behavior!
}
```

## Best Practices

1. **Minimize unsafe code** - Use only when necessary
2. **Document safety contracts** - Make it clear what invariants must hold
3. **Wrap in safe abstractions** - Hide unsafe code behind safe APIs
4. **Test thoroughly** - Unsafe code is easy to get wrong
5. **Use tools** - Use miri to detect undefined behavior
6. **Review carefully** - Have others review unsafe code

## Related Topics

- [FFI and Bindings](./ffi-and-bindings.md) - Calling C code
- [Safety Contracts](./safety-contracts.md) - Documenting unsafe code
- [When to Use Unsafe](./when-to-use-unsafe.md) - Decision guidance
