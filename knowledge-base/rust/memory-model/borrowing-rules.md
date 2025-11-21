# Borrowing Rules

## Overview

Borrowing allows temporary access to values without taking ownership. This document explains the borrowing rules, how references work, and how Rust prevents data races and use-after-free bugs through compile-time checking.

## Key Concepts

- **Reference**: A pointer to a value without ownership
- **Immutable Reference**: Read-only access to a value
- **Mutable Reference**: Exclusive read-write access to a value
- **Borrow**: Temporarily lending a value
- **Borrow Checker**: The compiler component that enforces borrowing rules
- **Aliasing**: Multiple references to the same value

## The Borrowing Rules

### Rule 1: You Can Have Many Immutable References

Multiple immutable references can exist simultaneously:

```rust
let s = String::from("hello");
let r1 = &s;
let r2 = &s;
let r3 = &s;

println!("{}, {}, {}", r1, r2, r3);  // All valid
```

### Rule 2: You Can Have One Mutable Reference

Only one mutable reference can exist at a time:

```rust
let mut s = String::from("hello");
let r1 = &mut s;
// ❌ Can't have another mutable reference
// let r2 = &mut s;

r1.push_str(" world");
println!("{}", r1);
```

### Rule 3: You Can't Mix Mutable and Immutable References

You can't have immutable references while a mutable reference exists:

```rust
let mut s = String::from("hello");
let r1 = &s;
let r2 = &s;
// ❌ Can't have mutable reference while immutable references exist
// let r3 = &mut s;

println!("{}, {}", r1, r2);
```

## Immutable References

### Creating Immutable References

Immutable references allow read-only access:

```rust
let s = String::from("hello");
let r = &s;  // Immutable reference

println!("{}", r);  // Can read
// ❌ Can't modify through immutable reference
// r.push_str(" world");
```

### Multiple Immutable References

You can have many immutable references:

```rust
let s = String::from("hello");
let r1 = &s;
let r2 = &s;
let r3 = &s;

println!("{}, {}, {}", r1, r2, r3);
```

### Immutable References in Functions

Pass immutable references to functions:

```rust
fn print_string(s: &String) {
    println!("{}", s);
}

let s = String::from("hello");
print_string(&s);
print_string(&s);  // Can call multiple times
```

## Mutable References

### Creating Mutable References

Mutable references allow read-write access:

```rust
let mut s = String::from("hello");
let r = &mut s;  // Mutable reference

r.push_str(" world");  // Can modify
println!("{}", r);
```

### Exclusive Access

Only one mutable reference can exist:

```rust
let mut s = String::from("hello");
let r1 = &mut s;
// ❌ Can't have another mutable reference
// let r2 = &mut s;

r1.push_str(" world");
println!("{}", r1);
```

### Mutable References in Functions

Pass mutable references to functions:

```rust
fn append_string(s: &mut String) {
    s.push_str(" world");
}

let mut s = String::from("hello");
append_string(&mut s);
println!("{}", s);
```

## Reference Scope

### Scope of References

References are valid only within their scope:

```rust
let mut s = String::from("hello");
{
    let r = &mut s;
    r.push_str(" world");
}  // r goes out of scope

// ✅ Can create new mutable reference
let r2 = &mut s;
r2.push_str("!");
println!("{}", r2);
```

### Last Use of References

References end at their last use:

```rust
let mut s = String::from("hello");
let r1 = &s;
let r2 = &s;
println!("{}, {}", r1, r2);  // Last use of r1 and r2

// ✅ Can create mutable reference after last use
let r3 = &mut s;
r3.push_str(" world");
println!("{}", r3);
```

## Dereferencing

### Dereferencing References

Access the value through a reference:

```rust
let s = String::from("hello");
let r = &s;

println!("{}", *r);  // Dereference to get the value
```

### Automatic Dereferencing

Rust automatically dereferences in many cases:

```rust
let s = String::from("hello");
let r = &s;

// ✅ Automatic dereferencing
println!("{}", r);  // Equivalent to println!("{}", *r);

// ✅ Method calls automatically dereference
println!("{}", r.len());  // Equivalent to (*r).len()
```

## Mutable Dereferencing

### Modifying Through References

Modify values through mutable references:

```rust
let mut s = String::from("hello");
let r = &mut s;

*r = String::from("world");  // Dereference and assign
println!("{}", r);
```

### Method Calls on Mutable References

Call methods on mutable references:

```rust
let mut s = String::from("hello");
let r = &mut s;

r.push_str(" world");  // Automatically dereferences
println!("{}", r);
```

## Borrowing and Collections

### Borrowing Vector Elements

Borrow elements from vectors:

```rust
let v = vec![1, 2, 3];
let r = &v[0];  // Borrow first element

println!("{}", r);
```

### Mutable Borrowing of Collections

Mutably borrow collections:

```rust
let mut v = vec![1, 2, 3];
let r = &mut v[0];  // Mutable borrow of first element

*r = 10;
println!("{:?}", v);
```

## Common Patterns

### Borrowing in Loops

Borrow values in loops:

```rust
let v = vec![1, 2, 3];
for r in &v {
    println!("{}", r);  // r is a reference
}

// ✅ v is still valid
println!("{:?}", v);
```

### Mutable Borrowing in Loops

Mutably borrow in loops:

```rust
let mut v = vec![1, 2, 3];
for r in &mut v {
    *r *= 2;
}

println!("{:?}", v);
```

## Common Pitfalls

### ❌ Mixing Mutable and Immutable References

```rust
// ❌ This doesn't compile
let mut s = String::from("hello");
let r1 = &s;
let r2 = &mut s;  // Error: can't have mutable reference with immutable references
println!("{}", r1);
```

### ❌ Holding References Across Modifications

```rust
// ❌ This doesn't compile
let mut v = vec![1, 2, 3];
let r = &v[0];
v.push(4);  // Error: can't modify while reference exists
println!("{}", r);
```

### ❌ Returning References to Local Variables

```rust
// ❌ This doesn't compile
fn bad() -> &'static str {
    let s = String::from("hello");
    &s  // Error: s is dropped when function returns
}
```

## Best Practices

1. **Prefer immutable references** - Use &T by default
2. **Use mutable references when needed** - Use &mut T only when necessary
3. **Keep references short-lived** - Drop them as soon as possible
4. **Understand the borrow checker** - It's your friend
5. **Use interior mutability when needed** - Cell, RefCell, Mutex
6. **Document borrowing requirements** - Make it clear what references are needed

## Related Topics

- [Ownership System](./ownership-system.md) - How ownership works
- [Lifetime System](./lifetime-system.md) - Tracking reference validity
- [Drop and Cleanup](./drop-and-cleanup.md) - Resource cleanup
- [Ownership and Borrowing Best Practices](../../best-practices/rust/ownership-and-borrowing.md) - Practical guidance
