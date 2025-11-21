# When to Use Unsafe

## Overview

This document provides guidance on when to use unsafe code and when to avoid it.

## Decision Matrix

| Scenario | Use Unsafe? | Reason |
|----------|-----------|--------|
| Interfacing with C | Yes | Necessary for FFI |
| Performance-critical code | Maybe | Profile first |
| Avoiding borrow checker | No | Find safe alternative |
| Implementing low-level abstractions | Yes | Necessary for some abstractions |
| Working with hardware | Yes | Necessary for hardware access |
| Convenience | No | Use safe alternatives |

## When to Use Unsafe

### Legitimate Uses

1. **FFI (Foreign Function Interface)**
   - Calling C functions
   - Implementing C interfaces

2. **Performance-Critical Code**
   - After profiling shows it's necessary
   - When safe alternatives are too slow

3. **Low-Level Abstractions**
   - Memory allocators
   - Collections
   - Synchronization primitives

4. **Hardware Access**
   - Device drivers
   - Embedded systems
   - Memory-mapped I/O

### Example: Memory Allocator

```rust
pub struct Arena {
    ptr: *mut u8,
    capacity: usize,
    used: usize,
}

impl Arena {
    pub fn new(capacity: usize) -> Self {
        let ptr = unsafe {
            libc::malloc(capacity) as *mut u8
        };
        Arena { ptr, capacity, used: 0 }
    }
    
    pub fn allocate(&mut self, size: usize) -> Option<*mut u8> {
        if self.used + size > self.capacity {
            return None;
        }
        
        let result = unsafe { self.ptr.add(self.used) };
        self.used += size;
        Some(result)
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        unsafe {
            libc::free(self.ptr as *mut libc::c_void);
        }
    }
}
```

## When NOT to Use Unsafe

### Avoid Unsafe For

1. **Convenience**
   - Use safe alternatives
   - Refactor if needed

2. **Avoiding Borrow Checker**
   - The borrow checker is your friend
   - Find a safe solution

3. **Premature Optimization**
   - Profile first
   - Optimize only if necessary

4. **Unclear Code**
   - If you're not sure, don't use unsafe
   - Ask for help

### Example: Don't Do This

```rust
// ❌ Unnecessary unsafe
unsafe {
    let x = 5;
    println!("{}", x);
}

// ✅ Just use safe code
let x = 5;
println!("{}", x);
```

## Decision Process

1. **Is there a safe alternative?**
   - Yes → Use the safe alternative
   - No → Consider unsafe

2. **Is the performance difference significant?**
   - No → Use the safe alternative
   - Yes → Consider unsafe

3. **Can you document the safety contract clearly?**
   - No → Don't use unsafe
   - Yes → Use unsafe with documentation

4. **Can you test it thoroughly?**
   - No → Don't use unsafe
   - Yes → Use unsafe with tests

## Best Practices

1. **Minimize unsafe code** - Use only when necessary
2. **Wrap in safe abstractions** - Hide unsafe behind safe APIs
3. **Document thoroughly** - Explain safety requirements
4. **Test thoroughly** - Test all code paths
5. **Use tools** - Use miri, valgrind, AddressSanitizer
6. **Review carefully** - Have others review unsafe code

## Related Topics

- [Unsafe Code](./unsafe-code.md) - Using unsafe Rust
- [FFI and Bindings](./ffi-and-bindings.md) - Calling C code
- [Safety Contracts](./safety-contracts.md) - Documenting unsafe code
