# F7 Modern Rust Patterns - Comprehensive Documentation

## Overview

This document provides detailed documentation of all modern Rust patterns identified and refactored during Feature F7 (Modern Rust Patterns) in Milestone 2. Each pattern includes before/after code examples, rationale, and implementation guidance.

## Table of Contents

1. [Error Handling Patterns](#error-handling-patterns)
2. [Ownership and Cloning Patterns](#ownership-and-cloning-patterns)
3. [Iterator and Loop Patterns](#iterator-and-loop-patterns)
4. [Collection Operation Patterns](#collection-operation-patterns)
5. [String Operation Patterns](#string-operation-patterns)
6. [Pattern Matching Patterns](#pattern-matching-patterns)
7. [Default Implementation Patterns](#default-implementation-patterns)
8. [Numeric Operation Patterns](#numeric-operation-patterns)
9. [Type System Patterns](#type-system-patterns)
10. [Naming Convention Patterns](#naming-convention-patterns)

---

## Error Handling Patterns

### Pattern 1: Redundant Pattern Matching with `is_err()` and `is_ok()`

**Category**: Error Handling  
**Priority**: High  
**Frequency**: 8 warnings  
**Rust Edition**: 2021+

**Rationale**: Using `is_err()` and `is_ok()` is more idiomatic and concise than pattern matching when you only care about the success/failure state.

**Before**:
```rust
// Redundant pattern matching
if let Err(_) = result {
    eprintln!("Error occurred");
}

// Or using match
match result {
    Err(_) => eprintln!("Error occurred"),
    Ok(_) => {}
}

// Checking for success
if let Ok(_) = result {
    println!("Success");
}
```

**After**:
```rust
// Using is_err()
if result.is_err() {
    eprintln!("Error occurred");
}

// Using is_ok()
if result.is_ok() {
    println!("Success");
}

// Or with negation
if !result.is_ok() {
    eprintln!("Error occurred");
}
```

**Implementation Guidance**:
- Use `is_err()` when checking for error state
- Use `is_ok()` when checking for success state
- Use `is_some()` and `is_none()` for Option types
- Reserve pattern matching for cases where you need to extract values

**Files Affected**:
- `src/infrastructure/document_management/audit_security.rs:304`
- `src/infrastructure/standards/exception_management/approval_workflow.rs:99`

---

### Pattern 2: Simplifiable Error Handling Closures

**Category**: Error Handling  
**Priority**: High  
**Frequency**: 3 warnings  
**Rust Edition**: 2021+

**Rationale**: Closures that simply return a value or call a function can be replaced with method references or simpler constructs.

**Before**:
```rust
// Redundant closure in map_err
result.map_err(|e| Error::new(e))

// Closure that just returns the value
items.map(|item| item.clone())

// Closure that calls a function
values.map(|v| Some(v))
```

**After**:
```rust
// Using Error::new directly
result.map_err(Error::new)

// Using cloned()
items.cloned()

// Using map with direct value
values.map(Some)
```

**Implementation Guidance**:
- Replace `|e| Error::new(e)` with `Error::new`
- Replace `|item| item.clone()` with `.cloned()`
- Replace `|v| Some(v)` with `.map(Some)`
- Use method references when possible

---

## Ownership and Cloning Patterns

### Pattern 3: Unnecessary Clone Operations

**Category**: Ownership  
**Priority**: High  
**Frequency**: 15 warnings  
**Rust Edition**: 2021+

**Rationale**: Cloning is expensive and often unnecessary. Rust's ownership system allows us to avoid clones through borrowing and iterator methods.

**Before**:
```rust
// Cloning in map
let cloned_items: Vec<_> = items.iter().map(|f| f.clone()).collect();

// Cloning Copy type
let value = some_copy_value.clone();

// Explicit clone in transformation
let transformed = data.iter().map(|d| d.clone()).collect::<Vec<_>>();
```

**After**:
```rust
// Using cloned()
let cloned_items: Vec<_> = items.iter().cloned().collect();

// No clone needed for Copy types
let value = some_copy_value;

// Using cloned() for transformation
let transformed = data.iter().cloned().collect::<Vec<_>>();
```

**Implementation Guidance**:
- Use `.cloned()` instead of `.map(|x| x.clone())`
- Remove `.clone()` on Copy types (integers, booleans, etc.)
- Use references instead of cloning when possible
- Consider using `Cow<T>` for conditional cloning

**Files Affected**:
- `src/commands/boilerplate.rs:187`
- `src/infrastructure/llm_integration/config_manager.rs:251`
- `src/infrastructure/learning/pattern_extraction/storage/persistence.rs:81`

---

### Pattern 4: Clone on Copy Types

**Category**: Ownership  
**Priority**: High  
**Frequency**: 5 warnings  
**Rust Edition**: 2021+

**Rationale**: Copy types (integers, booleans, floats, etc.) are automatically copied, so explicit `.clone()` is unnecessary and confusing.

**Before**:
```rust
// Cloning a Copy type
let count = original_count.clone();
let flag = is_enabled.clone();
let value: i32 = some_int.clone();
```

**After**:
```rust
// No clone needed
let count = original_count;
let flag = is_enabled;
let value: i32 = some_int;
```

**Implementation Guidance**:
- Identify Copy types: integers, floats, booleans, chars, unit type
- Remove `.clone()` calls on Copy types
- Let Rust's Copy semantics handle the copying automatically

---

## Iterator and Loop Patterns

### Pattern 5: Needless Range Loops

**Category**: Iterators  
**Priority**: High  
**Frequency**: 12 warnings  
**Rust Edition**: 2021+

**Rationale**: Iterator methods are more idiomatic and often more efficient than manual range loops.

**Before**:
```rust
// Manual range loop
for i in 0..items.len() {
    println!("{}", items[i]);
}

// Using enumerate unnecessarily
for (i, item) in items.iter().enumerate() {
    if i < 5 {
        process(item);
    }
}
```

**After**:
```rust
// Using iterator
for item in items {
    println!("{}", item);
}

// Using take()
for item in items.iter().take(5) {
    process(item);
}
```

**Implementation Guidance**:
- Replace `for i in 0..len()` with `for item in items`
- Use `.enumerate()` only when you need the index
- Use `.take()`, `.skip()`, `.filter()` for conditional iteration
- Prefer iterator chains over manual loops

**Files Affected**:
- `src/cli/error.rs:523`

---

### Pattern 6: Iterator Key-Value Mapping

**Category**: Iterators  
**Priority**: High  
**Frequency**: 3 warnings  
**Rust Edition**: 2021+

**Rationale**: Using `.into_values()` or `.into_keys()` is clearer and more efficient than mapping over key-value pairs.

**Before**:
```rust
// Manual key-value mapping
let values: Vec<_> = map.into_iter().map(|(_, v)| v).collect();

// Mapping over keys
let keys: Vec<_> = map.iter().map(|(k, _)| k).collect();
```

**After**:
```rust
// Using into_values()
let values: Vec<_> = map.into_values().collect();

// Using keys()
let keys: Vec<_> = map.keys().collect();
```

**Implementation Guidance**:
- Use `.into_values()` to extract values from a map
- Use `.values()` for borrowed values
- Use `.keys()` to extract keys
- Use `.into_keys()` to extract owned keys

**Files Affected**:
- `src/infrastructure/governance/trend_analyzer.rs:157`

---

### Pattern 7: Double-Ended Iterator Last

**Category**: Iterators  
**Priority**: High  
**Frequency**: 2 warnings  
**Rust Edition**: 2021+

**Rationale**: DoubleEndedIterators have a `.next_back()` method that's more efficient than `.last()`.

**Before**:
```rust
// Using last() on DoubleEndedIterator
let last_item = items.iter().last();

// Inefficient for large collections
let last_value = expensive_iter.last();
```

**After**:
```rust
// Using next_back() for DoubleEndedIterator
let last_item = items.iter().next_back();

// Or using rev() for clarity
let last_value = expensive_iter.rev().next();
```

**Implementation Guidance**:
- Use `.next_back()` on DoubleEndedIterators
- Use `.rev().next()` for clarity when reversing
- Consider performance implications for large collections

**Files Affected**:
- `src/infrastructure/document_management/validator.rs:119`

---

## Collection Operation Patterns

### Pattern 8: Or Insert With Default

**Category**: Collections  
**Priority**: Medium  
**Frequency**: 28 warnings  
**Rust Edition**: 2021+

**Rationale**: Using `.or_default()` is more concise and idiomatic than `.or_insert_with(Vec::new)` or similar patterns.

**Before**:
```rust
// Using or_insert_with for Vec
let vec = map.entry(key).or_insert_with(Vec::new);

// Using or_insert_with for HashMap
let map = map.entry(key).or_insert_with(HashMap::new);

// Using or_insert_with for String
let string = map.entry(key).or_insert_with(String::new);
```

**After**:
```rust
// Using or_default()
let vec = map.entry(key).or_default();

// Using or_default()
let map = map.entry(key).or_default();

// Using or_default()
let string = map.entry(key).or_default();
```

**Implementation Guidance**:
- Use `.or_default()` for types that implement Default
- This works for Vec, HashMap, String, and custom types with Default
- More concise and idiomatic than `.or_insert_with(Type::new)`

**Files Affected**:
- `src/infrastructure/generation/enterprise_boilerplate_discovery.rs:65`
- Multiple occurrences throughout standards and governance modules

---

### Pattern 9: Manual Map Patterns

**Category**: Pattern Matching  
**Priority**: Medium  
**Frequency**: 5 warnings  
**Rust Edition**: 2021+

**Rationale**: Using `.map()` is more idiomatic than manual `if let Some` patterns.

**Before**:
```rust
// Manual if let Some
let result = if let Some(value) = option {
    Some(transform(value))
} else {
    None
};

// Manual match
let result = match option {
    Some(v) => Some(process(v)),
    None => None
};
```

**After**:
```rust
// Using map()
let result = option.map(transform);

// Using map() with closure
let result = option.map(|v| process(v));
```

**Implementation Guidance**:
- Use `.map()` for Option transformations
- Use `.and_then()` for Option operations that return Option
- Use `.map_err()` for Result error transformations
- Reserve manual patterns for complex logic

**Files Affected**:
- `src/infrastructure/governance/rate_limiter.rs:268`

---

## String Operation Patterns

### Pattern 10: Single Character String Operations

**Category**: String Operations  
**Priority**: Medium  
**Frequency**: 18 warnings  
**Rust Edition**: 2021+

**Rationale**: Using `.push()` with a char is more efficient than `.push_str()` with a single-character string.

**Before**:
```rust
// Using push_str with single character
doc.push_str("\n");
output.push_str(" ");
text.push_str(":");

// Using + operator
let result = string + "\n";
```

**After**:
```rust
// Using push() with char
doc.push('\n');
output.push(' ');
text.push(':');

// Using push() in a loop
let mut result = string;
result.push('\n');
```

**Implementation Guidance**:
- Use `.push(char)` for single characters
- Use `.push_str(&str)` for strings
- Use char literals `'\n'` instead of string literals `"\n"`
- More efficient and clearer intent

**Files Affected**:
- `src/infrastructure/boilerplate_management/architectural_pattern_enforcer.rs:272`
- Multiple occurrences in export_engine.rs and governance modules

---

### Pattern 11: Manual String Strip Operations

**Category**: String Operations  
**Priority**: Low  
**Frequency**: 3 warnings  
**Rust Edition**: 2021+

**Rationale**: Using `.strip_prefix()` and `.strip_suffix()` is clearer than manual string manipulation.

**Before**:
```rust
// Manual strip prefix
let result = if text.starts_with("prefix_") {
    &text[7..]
} else {
    text
};

// Manual strip suffix
let result = if text.ends_with(".rs") {
    &text[..text.len()-3]
} else {
    text
};
```

**After**:
```rust
// Using strip_prefix()
let result = text.strip_prefix("prefix_").unwrap_or(text);

// Using strip_suffix()
let result = text.strip_suffix(".rs").unwrap_or(text);
```

**Implementation Guidance**:
- Use `.strip_prefix()` to remove prefix
- Use `.strip_suffix()` to remove suffix
- Returns Option, so use `.unwrap_or()` for fallback
- Clearer and less error-prone than manual indexing

---

## Pattern Matching Patterns

### Pattern 12: Collapsible If-Else Blocks

**Category**: Pattern Matching  
**Priority**: Medium  
**Frequency**: 7 warnings  
**Rust Edition**: 2021+

**Rationale**: Nested if-else blocks can often be collapsed into a single condition for clarity.

**Before**:
```rust
// Nested if-else
if condition1 {
    if condition2 {
        do_something();
    }
} else {
    do_other();
}

// Nested if-let
if let Some(x) = option1 {
    if let Some(y) = option2 {
        process(x, y);
    }
}
```

**After**:
```rust
// Collapsed condition
if condition1 && condition2 {
    do_something();
} else {
    do_other();
}

// Using and_then()
option1.and_then(|x| option2.map(|y| process(x, y)));
```

**Implementation Guidance**:
- Collapse nested conditions with `&&` operator
- Use `.and_then()` for chained Option operations
- Use `.and()` for combining Option/Result
- Improves readability and reduces nesting

**Files Affected**:
- `src/infrastructure/boilerplate_management/architectural_pattern_enforcer.rs:107`

---

## Default Implementation Patterns

### Pattern 13: Missing Default Trait Implementation

**Category**: Default Implementation  
**Priority**: Medium  
**Frequency**: 13 warnings  
**Rust Edition**: 2021+

**Rationale**: Types with a `new()` method that takes no arguments should implement the Default trait.

**Before**:
```rust
// Type with new() but no Default
pub struct Config {
    timeout: u64,
    retries: u32,
}

impl Config {
    pub fn new() -> Self {
        Config {
            timeout: 30,
            retries: 3,
        }
    }
}

// Usage requires explicit new()
let config = Config::new();
```

**After**:
```rust
// Type with Default implementation
pub struct Config {
    timeout: u64,
    retries: u32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            timeout: 30,
            retries: 3,
        }
    }
}

// Or using derive
#[derive(Default)]
pub struct Config {
    timeout: u64,
    retries: u32,
}

// Usage can use default()
let config = Config::default();
let config = Config { timeout: 60, ..Default::default() };
```

**Implementation Guidance**:
- Implement Default for types with parameterless `new()`
- Use `#[derive(Default)]` when all fields have Default
- Enables use of `..Default::default()` syntax
- Allows use in generic contexts expecting Default

**Files Affected**:
- `src/commands/document.rs:15`
- `src/infrastructure/governance/unified_audit_logger.rs:334`

---

## Numeric Operation Patterns

### Pattern 14: Manual Division Ceiling

**Category**: Numeric Operations  
**Priority**: Low  
**Frequency**: 2 warnings  
**Rust Edition**: 1.73+

**Rationale**: Using `.div_ceil()` is clearer and more efficient than manual calculation.

**Before**:
```rust
// Manual div_ceil
let result = (a + b - 1) / b;
let result = (numerator + denominator - 1) / denominator;
```

**After**:
```rust
// Using div_ceil()
let result = a.div_ceil(b);
let result = numerator.div_ceil(denominator);
```

**Implementation Guidance**:
- Use `.div_ceil()` for ceiling division (Rust 1.73+)
- More readable and less error-prone
- Works on integer types

---

### Pattern 15: Manual Clamp Operations

**Category**: Numeric Operations  
**Priority**: Low  
**Frequency**: 2 warnings  
**Rust Edition**: 1.50+

**Rationale**: Using `.clamp()` is clearer than manual min/max operations.

**Before**:
```rust
// Manual clamp
let result = if value < min {
    min
} else if value > max {
    max
} else {
    value
};

// Using min/max
let result = value.min(max).max(min);
```

**After**:
```rust
// Using clamp()
let result = value.clamp(min, max);
```

**Implementation Guidance**:
- Use `.clamp(min, max)` to constrain values
- More readable than nested if-else
- Works on numeric types

---

### Pattern 16: Manual Range Contains

**Category**: Numeric Operations  
**Priority**: Low  
**Frequency**: 3 warnings  
**Rust Edition**: 2021+

**Rationale**: Using `.contains()` on ranges is clearer than manual comparisons.

**Before**:
```rust
// Manual range check
if value >= min && value <= max {
    process(value);
}

// Using comparison operators
if value > 0 && value < 100 {
    process(value);
}
```

**After**:
```rust
// Using contains()
if (min..=max).contains(&value) {
    process(value);
}

// Using contains()
if (1..100).contains(&value) {
    process(value);
}
```

**Implementation Guidance**:
- Use `(min..=max).contains(&value)` for inclusive range
- Use `(min..max).contains(&value)` for exclusive range
- More readable and idiomatic

---

## Type System Patterns

### Pattern 17: Type Complexity Reduction

**Category**: Type System  
**Priority**: Low  
**Frequency**: 7 warnings  
**Rust Edition**: 2021+

**Rationale**: Complex types should be aliased for readability and maintainability.

**Before**:
```rust
// Complex type in function signature
fn process(data: Vec<HashMap<String, Vec<Result<String, Error>>>>) -> Result<Vec<HashMap<String, String>>, Error> {
    // ...
}

// Complex type in struct
pub struct DataProcessor {
    cache: HashMap<String, Vec<Box<dyn Fn() -> Result<String, Error>>>>,
}
```

**After**:
```rust
// Using type alias
type DataMap = HashMap<String, Vec<Result<String, Error>>>;
type ResultMap = HashMap<String, String>;

fn process(data: Vec<DataMap>) -> Result<Vec<ResultMap>, Error> {
    // ...
}

// Using type alias in struct
type Handler = Box<dyn Fn() -> Result<String, Error>>;

pub struct DataProcessor {
    cache: HashMap<String, Vec<Handler>>,
}
```

**Implementation Guidance**:
- Create type aliases for complex types
- Use `type` keyword at module level
- Improves readability and maintainability
- Makes refactoring easier

**Files Affected**:
- `src/infrastructure/document_management/health.rs:221`

---

### Pattern 18: Reference Parameter Optimization

**Category**: Type System  
**Priority**: Low  
**Frequency**: 5 warnings  
**Rust Edition**: 2021+

**Rationale**: Using `&Path` instead of `&PathBuf` is more flexible and idiomatic.

**Before**:
```rust
// Using &PathBuf
fn read_file(path: &PathBuf) -> Result<String, Error> {
    std::fs::read_to_string(path)
}

// Using &String
fn process_text(text: &String) -> usize {
    text.len()
}
```

**After**:
```rust
// Using &Path
fn read_file(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path)
}

// Using &str
fn process_text(text: &str) -> usize {
    text.len()
}
```

**Implementation Guidance**:
- Use `&Path` instead of `&PathBuf` in function parameters
- Use `&str` instead of `&String` in function parameters
- Use `&[T]` instead of `&Vec<T>` in function parameters
- More flexible and allows deref coercion

**Files Affected**:
- `src/infrastructure/generation/standards_validation_pipeline.rs:47`

---

## Naming Convention Patterns

### Pattern 19: Enum Variant Naming

**Category**: Naming Conventions  
**Priority**: Medium  
**Frequency**: Multiple  
**Rust Edition**: 2021+

**Rationale**: Enum variants should not have redundant postfixes that repeat the enum name.

**Before**:
```rust
// Redundant postfixes
pub enum ErrorType {
    ValidationError,
    ParseError,
    IOError,
}

pub enum ConflictCase {
    MergeConflict,
    DeleteConflict,
    RenameConflict,
}

// Acronyms in wrong case
pub enum FileFormat {
    CSV,
    JSON,
    PDF,
}
```

**After**:
```rust
// Clean variant names
pub enum ErrorType {
    Validation,
    Parse,
    IO,
}

pub enum ConflictCase {
    Merge,
    Delete,
    Rename,
}

// Proper acronym casing
pub enum FileFormat {
    Csv,
    Json,
    Pdf,
}
```

**Implementation Guidance**:
- Remove redundant postfixes from enum variants
- Use PascalCase for acronyms (Json, Csv, Pdf)
- Avoid repeating the enum name in variants
- Improves readability and follows Rust conventions

**Files Affected**:
- `src/infrastructure/governance/`
- `src/infrastructure/standards/`
- `src/infrastructure/workflow/`

---

## Miscellaneous Patterns

### Pattern 20: Unused Imports

**Category**: Miscellaneous  
**Priority**: Low  
**Frequency**: 50+ warnings  
**Rust Edition**: 2021+

**Rationale**: Unused imports clutter the code and should be removed.

**Before**:
```rust
use std::collections::HashMap;
use std::fs;
use std::io;  // Unused
use crate::utils::helper;  // Unused

fn main() {
    let map = HashMap::new();
    let content = fs::read_to_string("file.txt").unwrap();
}
```

**After**:
```rust
use std::collections::HashMap;
use std::fs;

fn main() {
    let map = HashMap::new();
    let content = fs::read_to_string("file.txt").unwrap();
}
```

**Implementation Guidance**:
- Remove all unused imports
- Use `cargo clippy` to identify unused imports
- Keep imports organized and minimal

---

### Pattern 21: Unnecessary Borrows

**Category**: Miscellaneous  
**Priority**: Low  
**Frequency**: 15 warnings  
**Rust Edition**: 2021+

**Rationale**: Unnecessary borrows can be removed through deref coercion.

**Before**:
```rust
// Unnecessary borrow
function_taking_slice(&vec![1, 2, 3]);

// Unnecessary borrow in match
match &some_value {
    value => process(value),
}
```

**After**:
```rust
// Deref coercion handles it
function_taking_slice(&[1, 2, 3]);

// Direct match
match some_value {
    value => process(value),
}
```

**Implementation Guidance**:
- Let deref coercion handle borrowing
- Remove explicit `&` when not needed
- Trust Rust's type system

---

### Pattern 22: Useless Vec Allocations

**Category**: Miscellaneous  
**Priority**: Low  
**Frequency**: 8 warnings  
**Rust Edition**: 2021+

**Rationale**: Using array literals instead of `vec!` when the size is known.

**Before**:
```rust
// Unnecessary vec allocation
let items = vec![1, 2, 3];
let flags = vec![true, false, true];

// Vec that could be array
let data = vec![0; 10];
```

**After**:
```rust
// Using array literals
let items = [1, 2, 3];
let flags = [true, false, true];

// Using array when size is known
let data = [0; 10];
```

**Implementation Guidance**:
- Use array literals `[1, 2, 3]` when size is known
- Use `vec!` only when you need a Vec specifically
- Arrays are stack-allocated and more efficient

---

## Summary of Patterns

| Pattern | Category | Priority | Count | Impact |
|---------|----------|----------|-------|--------|
| Redundant Pattern Matching | Error Handling | High | 8 | High |
| Unnecessary Clone | Ownership | High | 15 | High |
| Needless Range Loops | Iterators | High | 12 | High |
| Or Insert With Default | Collections | Medium | 28 | High |
| Single Char Strings | Strings | Medium | 18 | Medium |
| Missing Default | Default | Medium | 13 | Medium |
| Manual Map | Pattern Matching | Medium | 5 | Medium |
| Collapsible If | Pattern Matching | Medium | 7 | Medium |
| Enum Naming | Naming | Medium | Multiple | Medium |
| Unused Imports | Miscellaneous | Low | 50+ | Low |
| Unnecessary Borrows | Miscellaneous | Low | 15 | Low |
| Useless Vec | Miscellaneous | Low | 8 | Low |
| Type Complexity | Type System | Low | 7 | Low |
| Reference Parameters | Type System | Low | 5 | Low |
| Manual Div Ceil | Numeric | Low | 2 | Low |
| Manual Clamp | Numeric | Low | 2 | Low |
| Manual Range Contains | Numeric | Low | 3 | Low |

---

## Implementation Recommendations

### Phase 1: High Priority (Idiomatic Rust)
1. Fix error handling patterns (8 warnings)
2. Eliminate unnecessary clones (15 warnings)
3. Replace range loops with iterators (12 warnings)

### Phase 2: Medium Priority (Code Quality)
1. Apply `or_default()` for collections (28 warnings)
2. Fix string operations (18 warnings)
3. Implement Default trait (13 warnings)
4. Simplify pattern matching (12 warnings)

### Phase 3: Low Priority (Polish)
1. Fix type system issues (12 warnings)
2. Clean up miscellaneous patterns (73 warnings)
3. Apply numeric operation improvements (7 warnings)

---

## Conclusion

These modern Rust patterns represent best practices and idiomatic Rust code. By systematically applying these patterns, the codebase becomes:

- **More Idiomatic**: Follows Rust conventions and best practices
- **More Efficient**: Eliminates unnecessary allocations and operations
- **More Readable**: Clearer intent and simpler code
- **More Maintainable**: Easier to understand and modify

The patterns documented here should be applied consistently across the codebase and considered in all future development.

---

**Document Version**: 1.0  
**Last Updated**: 2025-01-15  
**Feature**: F7 - Modern Rust Patterns  
**Milestone**: M2 - Code Modernization
