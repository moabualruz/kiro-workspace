# Functional Programming in Rust

## Overview

Rust supports functional programming paradigms through iterators, closures, and higher-order functions. This guide covers iterator adapters, lazy evaluation, function composition, closure patterns, and when to combine functional and imperative styles.

## Key Concepts

- **Iterator**: A lazy sequence of values
- **Iterator Adapter**: Methods that transform iterators (map, filter, etc.)
- **Closure**: Anonymous function that captures its environment
- **Higher-Order Function**: Function that takes or returns functions
- **Lazy Evaluation**: Computation deferred until needed
- **Monadic Patterns**: Option and Result as monads

## Iterators

### Iterator Basics

```rust
// Creating iterators
let vec = vec![1, 2, 3, 4, 5];

// into_iter: consumes the vector
for val in vec.into_iter() {
    println!("{}", val);
}

// iter: borrows the vector
let vec = vec![1, 2, 3, 4, 5];
for val in vec.iter() {
    println!("{}", val);
}

// iter_mut: mutable borrow
let mut vec = vec![1, 2, 3, 4, 5];
for val in vec.iter_mut() {
    *val *= 2;
}
```

### Iterator Adapters

```rust
let numbers = vec![1, 2, 3, 4, 5];

// map: transform each element
let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
// Result: [2, 4, 6, 8, 10]

// filter: keep elements matching predicate
let evens: Vec<i32> = numbers.iter().filter(|x| x % 2 == 0).copied().collect();
// Result: [2, 4]

// filter_map: filter and transform
let results: Vec<i32> = numbers
    .iter()
    .filter_map(|x| if x % 2 == 0 { Some(x * 2) } else { None })
    .collect();
// Result: [4, 8]

// take: take first n elements
let first_three: Vec<i32> = numbers.iter().take(3).copied().collect();
// Result: [1, 2, 3]

// skip: skip first n elements
let skip_two: Vec<i32> = numbers.iter().skip(2).copied().collect();
// Result: [3, 4, 5]

// fold: accumulate values
let sum = numbers.iter().fold(0, |acc, x| acc + x);
// Result: 15

// reduce: like fold but uses first element as initial
let product = numbers.iter().reduce(|acc, x| acc * x);
// Result: Some(120)
```

### Lazy Evaluation

```rust
// Iterators are lazy - nothing happens until consumed
let numbers = vec![1, 2, 3, 4, 5];

let iter = numbers
    .iter()
    .map(|x| {
        println!("Mapping {}", x);
        x * 2
    })
    .filter(|x| {
        println!("Filtering {}", x);
        x % 4 == 0
    });

// Nothing printed yet - iterator not consumed

let result: Vec<i32> = iter.collect();
// Now the operations execute
// Output:
// Mapping 1
// Filtering 2
// Mapping 2
// Filtering 4
// Mapping 3
// Filtering 6
// Mapping 4
// Filtering 8
// Mapping 5
// Filtering 10
```

### Custom Iterators

```rust
// Implement Iterator trait
struct Counter {
    count: u32,
    max: u32,
}

impl Iterator for Counter {
    type Item = u32;
    
    fn next(&mut self) -> Option<Self::Item> {
        if self.count < self.max {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

// Usage
let counter = Counter { count: 0, max: 5 };
for num in counter {
    println!("{}", num);  // Prints 1, 2, 3, 4, 5
}
```

## Closures

### Closure Basics

```rust
// Simple closure
let add = |x, y| x + y;
println!("{}", add(2, 3));  // 5

// Closure with explicit types
let add: fn(i32, i32) -> i32 = |x, y| x + y;

// Closure with block
let multiply = |x, y| {
    let result = x * y;
    result
};

// Closure capturing environment
let factor = 2;
let multiply_by_factor = |x| x * factor;
println!("{}", multiply_by_factor(5));  // 10
```

### Closure Traits

```rust
// Fn: immutable borrow of environment
let x = 5;
let add_x = |y| y + x;  // Captures x immutably
add_x(3);  // 8
add_x(4);  // 9

// FnMut: mutable borrow of environment
let mut count = 0;
let mut increment = || {
    count += 1;
    count
};
increment();  // 1
increment();  // 2

// FnOnce: takes ownership of environment
let s = String::from("hello");
let consume = || {
    println!("{}", s);
    // s is moved here
};
consume();
// consume();  // Error: s was moved

// Specifying trait bounds
fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(f(x))
}

fn apply_twice_mut<F: FnMut(i32) -> i32>(mut f: F, x: i32) -> i32 {
    f(f(x))
}

fn apply_once<F: FnOnce(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x)
}
```

### Returning Closures

```rust
// ✅ Return trait object
fn make_adder(x: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |y| x + y)
}

// ✅ Return impl Trait (Rust 1.26+)
fn make_multiplier(x: i32) -> impl Fn(i32) -> i32 {
    move |y| x * y
}

// Usage
let add_five = make_adder(5);
println!("{}", add_five(3));  // 8

let multiply_by_two = make_multiplier(2);
println!("{}", multiply_by_two(4));  // 8
```

## Function Composition

### Composing Functions

```rust
// Function composition
fn compose<F, G, A, B, C>(f: F, g: G) -> impl Fn(A) -> C
where
    F: Fn(A) -> B,
    G: Fn(B) -> C,
{
    move |x| g(f(x))
}

// Usage
let add_one = |x: i32| x + 1;
let multiply_by_two = |x: i32| x * 2;

let add_then_multiply = compose(add_one, multiply_by_two);
println!("{}", add_then_multiply(5));  // (5 + 1) * 2 = 12

// Chaining with iterators
let numbers = vec![1, 2, 3, 4, 5];
let result: i32 = numbers
    .iter()
    .map(|x| x + 1)
    .filter(|x| x % 2 == 0)
    .map(|x| x * 2)
    .sum();
// Result: 2 + 4 + 8 + 12 = 26
```

### Pipeline Pattern

```rust
// Pipeline using method chaining
fn pipeline(input: i32) -> i32 {
    input
        + 1          // Add 1
        * 2          // Multiply by 2
        - 3          // Subtract 3
}

// More complex pipeline with iterators
fn process_data(data: Vec<i32>) -> Vec<i32> {
    data
        .into_iter()
        .filter(|x| x > &0)
        .map(|x| x * 2)
        .filter(|x| x < &100)
        .collect()
}
```

## Monadic Patterns

### Option as a Monad

```rust
// Option methods for monadic operations
let x = Some(5);

// map: transform the value
let y = x.map(|val| val * 2);  // Some(10)

// and_then: chain operations
let result = Some(5)
    .and_then(|x| Some(x * 2))
    .and_then(|x| Some(x + 1));
// Result: Some(11)

// or_else: provide default
let value = None::<i32>
    .or_else(|| Some(42));
// Result: Some(42)

// Combining multiple Options
let a = Some(5);
let b = Some(3);
let result = a.and_then(|x| b.map(|y| x + y));
// Result: Some(8)
```

### Result as a Monad

```rust
// Result methods for error handling
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("Division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

// map: transform success value
let result = divide(10, 2).map(|x| x * 2);  // Ok(10)

// and_then: chain operations
let result = divide(10, 2)
    .and_then(|x| divide(x, 2))
    .and_then(|x| Ok(x + 1));
// Result: Ok(4)

// or_else: handle error
let result = divide(10, 0)
    .or_else(|_| Ok(0));
// Result: Ok(0)

// ? operator for error propagation
fn process() -> Result<i32, String> {
    let x = divide(10, 2)?;
    let y = divide(x, 2)?;
    Ok(y + 1)
}
```

## Combining Functional and Imperative Styles

### When to Use Functional

```rust
// ✅ Functional: clear intent, composable
let numbers = vec![1, 2, 3, 4, 5];
let result: i32 = numbers
    .iter()
    .filter(|x| x % 2 == 0)
    .map(|x| x * 2)
    .sum();

// ❌ Imperative: more verbose
let mut result = 0;
for num in &numbers {
    if num % 2 == 0 {
        result += num * 2;
    }
}
```

### When to Use Imperative

```rust
// ✅ Imperative: complex logic, early exit
fn find_user(users: &[User], id: u32) -> Option<&User> {
    for user in users {
        if user.id == id {
            return Some(user);
        }
    }
    None
}

// ❌ Functional: less clear
fn find_user(users: &[User], id: u32) -> Option<&User> {
    users.iter().find(|u| u.id == id)
}
// Actually, the functional version is clearer here!
```

### Hybrid Approach

```rust
// Combine functional and imperative
fn process_data(data: Vec<i32>) -> Result<i32, String> {
    let mut sum = 0;
    
    for num in data
        .into_iter()
        .filter(|x| x > &0)
        .map(|x| x * 2)
    {
        if num > 100 {
            return Err("Value too large".to_string());
        }
        sum += num;
    }
    
    Ok(sum)
}
```

## Best Practices

### 1. Prefer Iterators Over Loops

```rust
// ✅ Iterator: clearer intent
let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();

// ❌ Loop: more verbose
let mut doubled = Vec::new();
for num in &numbers {
    doubled.push(num * 2);
}
```

### 2. Use Iterator Methods for Common Operations

```rust
// ✅ Use built-in methods
let sum: i32 = numbers.iter().sum();
let max = numbers.iter().max();
let any_even = numbers.iter().any(|x| x % 2 == 0);

// ❌ Manual implementation
let mut sum = 0;
for num in &numbers {
    sum += num;
}
```

### 3. Chain Operations Clearly

```rust
// ✅ Clear pipeline
let result: Vec<i32> = data
    .into_iter()
    .filter(|x| x > &0)
    .map(|x| x * 2)
    .take(10)
    .collect();

// ❌ Hard to follow
let result: Vec<i32> = data.into_iter().filter(|x| x > &0).map(|x| x * 2).take(10).collect();
```

### 4. Use Closures for Simple Operations

```rust
// ✅ Closure for simple logic
let doubled = numbers.iter().map(|x| x * 2);

// ❌ Named function for simple logic
fn double(x: &i32) -> i32 {
    x * 2
}
let doubled = numbers.iter().map(double);
```

### 5. Document Complex Functional Code

```rust
/// Processes data through a pipeline.
///
/// 1. Filters positive numbers
/// 2. Doubles each value
/// 3. Takes first 10 results
/// 4. Sums the results
fn process_pipeline(data: Vec<i32>) -> i32 {
    data
        .into_iter()
        .filter(|x| x > &0)
        .map(|x| x * 2)
        .take(10)
        .sum()
}
```

## Common Pitfalls

### 1. Collecting Too Early

```rust
// ❌ Collects intermediate results
let numbers = vec![1, 2, 3, 4, 5];
let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
let evens: Vec<i32> = doubled.iter().filter(|x| x % 4 == 0).copied().collect();

// ✅ Chain operations
let evens: Vec<i32> = numbers
    .iter()
    .map(|x| x * 2)
    .filter(|x| x % 4 == 0)
    .copied()
    .collect();
```

### 2. Forgetting to Consume Iterators

```rust
// ❌ Iterator not consumed
let numbers = vec![1, 2, 3, 4, 5];
let _iter = numbers.iter().map(|x| x * 2);  // Does nothing

// ✅ Consume the iterator
let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
```

### 3. Over-Complicating with Closures

```rust
// ❌ Overly complex closure
let result = numbers.iter().map(|x| {
    if x > &0 {
        x * 2
    } else {
        0
    }
}).collect::<Vec<i32>>();

// ✅ Simpler with filter and map
let result: Vec<i32> = numbers
    .iter()
    .filter(|x| x > &0)
    .map(|x| x * 2)
    .collect();
```

## Related Topics

- [Generics and Traits](./generics-and-traits.md) - Generic closures and traits
- [Error Handling](./error-handling.md) - Result and Option monads
- [Async/Concurrency](./async-concurrency.md) - Async iterators
