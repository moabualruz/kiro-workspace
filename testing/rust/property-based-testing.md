# Property-Based Testing in Rust

Comprehensive guide to property-based testing in Rust using proptest and quickcheck, covering generators, shrinking, and property definition.

## Overview

Property-based testing (PBT) generates random inputs to verify that properties hold across a wide range of values. Instead of writing specific test cases, you define properties that should be true for all valid inputs.

## Proptest vs Quickcheck

### Proptest

**Advantages**:
- Modern, actively maintained
- Excellent shrinking algorithm
- Composable strategies
- Better error messages
- More features and flexibility

**When to use**: New projects, complex generators, advanced testing

### Quickcheck

**Advantages**:
- Simpler API
- Smaller dependency
- Good for learning PBT concepts

**When to use**: Simple properties, learning PBT

## Getting Started with Proptest

### Basic Property Test

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_addition_is_commutative(a in any::<i32>(), b in any::<i32>()) {
        assert_eq!(a + b, b + a);
    }
}
```

### Running Property Tests

```bash
# Run property tests
cargo test

# Run with specific number of cases
PROPTEST_CASES=1000 cargo test

# Run with verbose output
PROPTEST_VERBOSE=1 cargo test
```

## Defining Generators

### Built-in Generators

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_with_integers(x in any::<i32>()) {
        // x is a random i32
    }

    #[test]
    fn test_with_strings(s in any::<String>()) {
        // s is a random String
    }

    #[test]
    fn test_with_vectors(v in any::<Vec<i32>>()) {
        // v is a random Vec<i32>
    }

    #[test]
    fn test_with_options(opt in any::<Option<i32>>()) {
        // opt is a random Option<i32>
    }
}
```

### Range Generators

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_with_range(x in 0i32..100) {
        assert!(x >= 0 && x < 100);
    }

    #[test]
    fn test_with_inclusive_range(x in 0i32..=100) {
        assert!(x >= 0 && x <= 100);
    }
    
    #[test]
    fn test_with_float_range(x in 0.0f64..1.0) {
        assert!(x >= 0.0 && x < 1.0);
    }
}
```

### String Generators

```rust
use proptest::prelude::*;
use proptest::string::string_regex;

proptest! {
    #[test]
    fn test_with_ascii_string(s in "[a-z]+") {
        // s contains only lowercase letters
        assert!(s.chars().all(|c| c.is_ascii_lowercase()));
    }

    #[test]
    fn test_with_regex(s in string_regex("[0-9]{3}-[0-9]{4}").unwrap()) {
        // s matches phone number pattern
        assert_eq!(s.len(), 8);
    }
}
```

### Custom Generators

```rust
use proptest::prelude::*;

#[derive(Debug, Clone)]
struct User {
    name: String,
    age: u32,
}

fn user_strategy() -> impl Strategy<Tree = impl ValueTree<Value = User>, Error = String> {
    (
        "[a-z]+",
        18u32..100,
    )
        .prop_map(|(name, age)| User { name, age })
}

proptest! {
    #[test]
    fn test_with_custom_generator(user in user_strategy()) {
        assert!(!user.name.is_empty());
        assert!(user.age >= 18 && user.age < 100);
    }
}
```

### Combining Generators

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_with_combined_generators(
        x in 0i32..100,
        y in 0i32..100,
        s in "[a-z]+"
    ) {
        assert!(x >= 0 && x < 100);
        assert!(y >= 0 && y < 100);
        assert!(!s.is_empty());
    }
}
```

## Defining Properties

### Invariant Properties

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_sorted_list_length_unchanged(v in any::<Vec<i32>>()) {
        let original_len = v.len();
        let mut sorted = v.clone();
        sorted.sort();
        
        // Property: sorting doesn't change length
        assert_eq!(sorted.len(), original_len);
    }
}
```

### Round-Trip Properties

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_serialize_deserialize_roundtrip(value in any::<i32>()) {
        let serialized = serde_json::to_string(&value).unwrap();
        let deserialized: i32 = serde_json::from_str(&serialized).unwrap();
        
        // Property: deserialize(serialize(x)) == x
        assert_eq!(value, deserialized);
    }
}
```

### Idempotence Properties

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_distinct_is_idempotent(v in any::<Vec<i32>>()) {
        let distinct_once: Vec<i32> = v.iter()
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .copied()
            .collect();
        
        let distinct_twice: Vec<i32> = distinct_once.iter()
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .copied()
            .collect();
        
        // Property: distinct(distinct(x)) == distinct(x)
        assert_eq!(distinct_once, distinct_twice);
    }
}
```

### Metamorphic Properties

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_filter_reduces_size(v in any::<Vec<i32>>()) {
        let filtered: Vec<i32> = v.iter()
            .filter(|x| *x % 2 == 0)
            .copied()
            .collect();
        
        // Property: filter(x) <= len(x)
        assert!(filtered.len() <= v.len());
    }
}
```

## Shrinking

### Understanding Shrinking

When a property test fails, proptest automatically shrinks the failing input to find the minimal example:

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_with_shrinking(v in any::<Vec<i32>>()) {
        // If this fails with v = [1, 2, 3, 4, 5],
        // proptest will shrink to find the minimal failing case
        assert!(v.is_empty() || v[0] > 0);
    }
}
```

### Custom Shrinking

```rust
use proptest::prelude::*;

#[derive(Debug, Clone)]
struct User {
    name: String,
    age: u32,
}

fn user_strategy() -> impl Strategy<Tree = impl ValueTree<Value = User>, Error = String> {
    (
        "[a-z]{1,20}",
        18u32..100,
    )
        .prop_map(|(name, age)| User { name, age })
}

proptest! {
    #[test]
    fn test_user_validation(user in user_strategy()) {
        // If this fails, proptest will shrink to minimal failing case
        assert!(!user.name.is_empty());
        assert!(user.age >= 18);
    }
}
```

## Configuration

### Configuring Test Cases

```rust
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10000))]
    
    #[test]
    fn test_with_many_cases(x in any::<i32>()) {
        // Runs 10000 test cases instead of default 256
    }
}
```

### Configuring Timeout

```rust
use proptest::prelude::*;
use std::time::Duration;

proptest! {
    #![proptest_config(ProptestConfig::with_timeout(Duration::from_secs(60).as_millis() as u32))]
    
    #[test]
    fn test_with_timeout(x in any::<i32>()) {
        // Test times out after 60 seconds
    }
}
```

## Testing with Quickcheck

### Basic Quickcheck Test

```rust
use quickcheck::{quickcheck, TestResult};

quickcheck! {
    fn test_addition_is_commutative(a: i32, b: i32) -> bool {
        a + b == b + a
    }
}
```

### Quickcheck with Conditions

```rust
use quickcheck::{quickcheck, TestResult};

quickcheck! {
    fn test_division_by_nonzero(a: i32, b: i32) -> TestResult {
        if b == 0 {
            return TestResult::discard();
        }
        
        TestResult::from_bool((a / b) * b + (a % b) == a)
    }
}
```

## Real-World Examples

### Testing Parser Roundtrip

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_parse_format_roundtrip(value in any::<i32>()) {
        let formatted = format!("{}", value);
        let parsed: i32 = formatted.parse().unwrap();
        
        assert_eq!(value, parsed);
    }
}
```

### Testing Collection Operations

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_reverse_twice_is_identity(v in any::<Vec<i32>>()) {
        let mut reversed = v.clone();
        reversed.reverse();
        reversed.reverse();
        
        assert_eq!(v, reversed);
    }
}
```

### Testing String Operations

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_trim_removes_whitespace(s in r"[ \t\n]*[a-z]+[ \t\n]*") {
        let trimmed = s.trim();
        
        assert!(!trimmed.starts_with(' '));
        assert!(!trimmed.ends_with(' '));
    }
}
```

## Best Practices

### 1. Define Clear Properties

```rust
// Good - clear property
proptest! {
    #[test]
    fn test_sorted_list_is_ordered(v in any::<Vec<i32>>()) {
        let mut sorted = v.clone();
        sorted.sort();
        
        for i in 0..sorted.len() - 1 {
            assert!(sorted[i] <= sorted[i + 1]);
        }
    }
}

// Bad - unclear property
proptest! {
    #[test]
    fn test_sort(v in any::<Vec<i32>>()) {
        let mut sorted = v.clone();
        sorted.sort();
        // What are we testing?
    }
}
```

### 2. Constrain Input Space

```rust
// Good - constrained generator
proptest! {
    #[test]
    fn test_division(a in any::<i32>(), b in 1i32..100) {
        // b is never zero
        let _ = a / b;
    }
}

// Bad - unconstrained generator
proptest! {
    #[test]
    fn test_division(a in any::<i32>(), b in any::<i32>()) {
        // b could be zero, causing panic
        let _ = a / b;
    }
}
```

### 3. Use Meaningful Assertions

```rust
// Good - clear assertion
proptest! {
    #[test]
    fn test_list_length(v in any::<Vec<i32>>()) {
        let len = v.len();
        assert!(len >= 0);
    }
}

// Bad - unclear assertion
proptest! {
    #[test]
    fn test_list(v in any::<Vec<i32>>()) {
        assert!(v.len() >= 0 && v.len() < 1000000);
    }
}
```

### 4. Combine with Unit Tests

```rust
// Property test for general behavior
proptest! {
    #[test]
    fn test_parse_any_number(s in "[0-9]+") {
        let result = parse_number(&s);
        assert!(result.is_ok());
    }
}

// Unit test for specific edge cases
#[test]
fn test_parse_zero() {
    assert_eq!(parse_number("0"), Ok(0));
}

#[test]
fn test_parse_max_value() {
    assert_eq!(parse_number("2147483647"), Ok(i32::MAX));
}
```

## Related Documentation

- [Unit Testing](./unit-testing.md) - Unit test patterns
- [Snapshot Testing](./snapshot-testing.md) - Snapshot testing patterns
- [Test Organization](./test-organization.md) - Project structure for tests

