# Safety Contracts

## Overview

Safety contracts document the invariants that unsafe code must maintain. This document explains how to write and verify safety contracts.

## Key Concepts

- **Safety Contract**: Invariants that unsafe code must maintain
- **Preconditions**: Conditions that must be true before calling unsafe code
- **Postconditions**: Conditions that are true after calling unsafe code
- **Invariants**: Conditions that must always be true

## Documenting Safety Contracts

### Basic Documentation

Document safety requirements:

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

### Detailed Contracts

Provide detailed safety information:

```rust
/// Reads a value from a raw pointer.
///
/// # Safety
///
/// The caller must ensure that:
/// - `ptr` is a valid pointer to an initialized `i32`
/// - `ptr` is properly aligned for `i32`
/// - `ptr` is not null
/// - The memory pointed to by `ptr` is not mutated while this function is executing
///
/// # Example
///
/// ```
/// let x = 42;
/// let ptr = &x as *const i32;
/// let value = unsafe { read_value(ptr) };
/// assert_eq!(value, 42);
/// ```
unsafe fn read_value(ptr: *const i32) -> i32 {
    *ptr
}
```

## Verifying Contracts

### Checking Preconditions

Verify preconditions before calling unsafe code:

```rust
unsafe fn dangerous(ptr: *const i32) -> i32 {
    // Assumes ptr is valid
    *ptr
}

fn safe_wrapper(ptr: *const i32) -> Result<i32, String> {
    if ptr.is_null() {
        return Err("Null pointer".to_string());
    }
    
    // Check alignment
    if ptr as usize % std::mem::align_of::<i32>() != 0 {
        return Err("Misaligned pointer".to_string());
    }
    
    Ok(unsafe { dangerous(ptr) })
}
```

## Common Patterns

### Safe Wrappers

Wrap unsafe code with safety checks:

```rust
pub struct SafeBuffer {
    ptr: *mut u8,
    len: usize,
}

impl SafeBuffer {
    pub fn new(len: usize) -> Self {
        let ptr = unsafe {
            libc::malloc(len) as *mut u8
        };
        SafeBuffer { ptr, len }
    }
    
    pub fn get(&self, index: usize) -> Option<u8> {
        if index >= self.len {
            return None;
        }
        
        unsafe {
            Some(*self.ptr.add(index))
        }
    }
}

impl Drop for SafeBuffer {
    fn drop(&mut self) {
        unsafe {
            libc::free(self.ptr as *mut libc::c_void);
        }
    }
}
```

## Best Practices

1. **Document thoroughly** - Make safety requirements clear
2. **Verify preconditions** - Check conditions before unsafe code
3. **Minimize unsafe** - Keep unsafe blocks small
4. **Test thoroughly** - Test all code paths
5. **Use tools** - Use miri to detect undefined behavior
6. **Review carefully** - Have others review unsafe code

## Related Topics

- [Unsafe Code](./unsafe-code.md) - Using unsafe Rust
- [FFI and Bindings](./ffi-and-bindings.md) - Calling C code
- [When to Use Unsafe](./when-to-use-unsafe.md) - Decision guidance
