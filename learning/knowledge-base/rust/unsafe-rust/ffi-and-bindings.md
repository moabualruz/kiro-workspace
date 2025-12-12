# FFI and Bindings

## Overview

Foreign Function Interface (FFI) allows Rust to call C code and vice versa. This document explains how to use FFI safely and effectively.

## Key Concepts

- **FFI**: Foreign Function Interface
- **C Interop**: Calling C functions from Rust
- **Bindings**: Rust declarations for C functions
- **Safety**: Ensuring FFI calls are safe
- **ABI**: Application Binary Interface

## Calling C Functions

### Basic FFI

Declare and call C functions:

```rust
extern "C" {
    fn strlen(s: *const u8) -> usize;
}

fn main() {
    let c_string = b"hello\0";
    unsafe {
        let len = strlen(c_string.as_ptr());
        println!("Length: {}", len);
    }
}
```

### Linking Libraries

Link against C libraries:

```toml
[dependencies]
libc = "0.2"

[build]
# In build.rs
println!("cargo:rustc-link-lib=mylib");
```

## Type Mapping

### Rust to C Types

Map Rust types to C types:

```rust
// Rust -> C
// i32 -> int
// u32 -> unsigned int
// f64 -> double
// bool -> bool (C99)
// *const T -> const T*
// *mut T -> T*
```

### Using libc

Use libc for C types:

```rust
use libc::{c_int, c_char};

extern "C" {
    fn printf(format: *const c_char, ...) -> c_int;
}
```

## Safe Wrappers

### Wrapping Unsafe Code

Create safe wrappers around FFI:

```rust
use std::ffi::CStr;

extern "C" {
    fn strlen(s: *const u8) -> usize;
}

pub fn safe_strlen(s: &str) -> usize {
    unsafe {
        strlen(s.as_ptr())
    }
}

fn main() {
    let len = safe_strlen("hello");
    println!("Length: {}", len);
}
```

## Common Patterns

### String Conversion

Convert between Rust and C strings:

```rust
use std::ffi::{CStr, CString};

// Rust to C
let rust_string = "hello";
let c_string = CString::new(rust_string).unwrap();
let c_ptr = c_string.as_ptr();

// C to Rust
let c_str = unsafe { CStr::from_ptr(c_ptr) };
let rust_str = c_str.to_str().unwrap();
```

## Best Practices

1. **Use safe wrappers** - Hide unsafe code
2. **Document safety** - Explain what invariants must hold
3. **Test thoroughly** - FFI code is easy to get wrong
4. **Use tools** - Use valgrind or AddressSanitizer
5. **Keep FFI minimal** - Limit the amount of FFI code
6. **Use bindings generators** - Use bindgen for complex libraries

## Related Topics

- [Unsafe Code](./unsafe-code.md) - Using unsafe Rust
- [Safety Contracts](./safety-contracts.md) - Documenting unsafe code
- [When to Use Unsafe](./when-to-use-unsafe.md) - Decision guidance
