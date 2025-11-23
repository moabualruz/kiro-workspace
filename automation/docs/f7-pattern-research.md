# F7 Modern Rust Patterns - Research Document

## Research Date: 2024-11-23

### Sources Consulted
- Rust Book (https://doc.rust-lang.org/book/)
- Rust API Guidelines (https://rust-lang.github.io/api-guidelines/)
- Clippy Documentation (https://doc.rust-lang.org/clippy/)
- Workspace Steering: rust-code-quality.md, rust-module-organization.md

---

## 1. Error Handling Patterns

### Modern Idiom: Result Types and the `?` Operator

**Outdated Pattern**:
```rust
// Manual error handling with match
match some_operation() {
    Ok(value) => {
        // process value
    }
    Err(e) => {
        return Err(e);
    }
}

// Or using unwrap/expect
let value = some_operation().unwrap();
```

**Modern Equivalent**:
```rust
// Using ? operator for early return
let value = some_operation()?;

// Using map/and_then for transformations
let result = some_operation()
    .map(|v| v * 2)
    .and_then(|v| another_operation(v))?;
```

**Rationale**:
- The `?` operator is more concise and idiomatic
- Reduces boilerplate code
- Makes error propagation explicit
- Improves readability

**Clippy Lints**:
- `redundant_pattern_matching`: Use `is_ok()`, `is_err()` instead of `if let Ok(_)` or `if let Err(_)`
- `redundant_closure`: Avoid unnecessary closures in `map_err(|e| SomeError(e))`

**Workspace Reference**: rust-code-quality.md - Error Handling section

---

### Modern Idiom: Custom Error Types

**Outdated Pattern**:
```rust
// Using generic String errors
fn operation() -> Result<Value, String> {
    Err("Something went wrong".to_string())
}
```

**Modern Equivalent**:
```rust
// Using thiserror or anyhow for structured errors
use thiserror::Error;

#[derive(Error, Debug)]
pub enum MyError {
    #[error("Operation failed: {0}")]
    OperationFailed(String),
    #[error("Invalid input")]
    InvalidInput,
}

fn operation() -> Result<Value, MyError> {
    Err(MyError::OperationFailed("details".to_string()))
}
```

**Rationale**:
- Structured errors are more informative
- Better error handling and recovery
- Type-safe error handling
- Integrates well with `?` operator

**Crates**: `thiserror`, `anyhow`

---

## 2. Ownership and Borrowing Patterns

### Modern Idiom: Eliminate Unnecessary Clones

**Outdated Pattern**:
```rust
// Unnecessary clone
let items: Vec<String> = collection
    .iter()
    .map(|item| item.clone())
    .collect();

// Clone on Copy types
let config = override_config.platform.clone();  // platform is Copy
```

**Modern Equivalent**:
```rust
// Use cloned() iterator adapter
let items: Vec<String> = collection
    .iter()
    .cloned()
    .collect();

// Or use copied() for Copy types
let items: Vec<i32> = collection
    .iter()
    .copied()
    .collect();

// For Copy types, just use the value directly
let config = override_config.platform;  // No clone needed
```

**Rationale**:
- Reduces unnecessary allocations
- More idiomatic Rust
- Better performance
- Clearer intent

**Clippy Lints**:
- `map_clone`: Use `.cloned()` instead of `.map(|x| x.clone())`
- `clone_on_copy`: Don't clone Copy types
- `unnecessary_clone`: Avoid unnecessary clones

---

### Modern Idiom: Use References Instead of Owned Values

**Outdated Pattern**:
```rust
fn process_path(path: PathBuf) {
    // Takes ownership of PathBuf
}

fn check_extension(path: &PathBuf) {
    // Unnecessary reference to PathBuf
}
```

**Modern Equivalent**:
```rust
fn process_path(path: &Path) {
    // Borrows the path, more flexible
}

fn check_extension(path: &Path) {
    // Use &Path instead of &PathBuf
}
```

**Rationale**:
- More flexible function signatures
- Allows both owned and borrowed values
- Follows Rust API guidelines
- Reduces unnecessary allocations

**Clippy Lints**:
- `ptr_arg`: Use `&Path` instead of `&PathBuf`, `&str` instead of `&String`

---

### Modern Idiom: Use Cow<T> for Conditional Cloning

**Outdated Pattern**:
```rust
fn process(input: String) -> String {
    if needs_modification(&input) {
        input.to_uppercase()
    } else {
        input.clone()  // Unnecessary clone
    }
}
```

**Modern Equivalent**:
```rust
use std::borrow::Cow;

fn process(input: &str) -> Cow<str> {
    if needs_modification(input) {
        Cow::Owned(input.to_uppercase())
    } else {
        Cow::Borrowed(input)
    }
}
```

**Rationale**:
- Avoids unnecessary allocations
- Only clones when needed
- More efficient for hot paths
- Clear intent about ownership

---

## 3. Iterator Patterns

### Modern Idiom: Replace Manual Loops with Iterator Chains

**Outdated Pattern**:
```rust
// Manual range loop
let mut result = Vec::new();
for i in 0..matrix.len() {
    result.push(matrix[i] * 2);
}

// Manual iteration with index
for (i, item) in items.iter().enumerate() {
    if i > 0 {
        process(item);
    }
}
```

**Modern Equivalent**:
```rust
// Iterator chain
let result: Vec<_> = matrix
    .iter()
    .map(|x| x * 2)
    .collect();

// Use skip() instead of manual index check
let result: Vec<_> = items
    .iter()
    .skip(1)
    .collect();
```

**Rationale**:
- More idiomatic Rust
- Clearer intent
- Better performance (compiler optimizations)
- Functional programming style

**Clippy Lints**:
- `needless_range_loop`: Use iterator instead of range loop
- `iter_kv_map`: Use `.into_values()` instead of `.into_iter().map(|(_, v)| v)`
- `unused_enumerate_index`: Remove `.enumerate()` if index not used

---

### Modern Idiom: Use Appropriate Iterator Methods

**Outdated Pattern**:
```rust
// Using last() on DoubleEndedIterator
let extension = filename.split('.').last()?.to_lowercase();

// Manual map with if let
if let Some(bucket) = buckets.get(identifier) {
    Some(RateLimitStats { ... })
} else {
    None
}
```

**Modern Equivalent**:
```rust
// Use next_back() for DoubleEndedIterator
let extension = filename.split('.').next_back()?.to_lowercase();

// Use map() directly
buckets.get(identifier).map(|bucket| RateLimitStats { ... })
```

**Rationale**:
- More efficient (doesn't iterate entire collection)
- Clearer intent
- Idiomatic Rust

**Clippy Lints**:
- `double_ended_iterator_last`: Use `next_back()` instead of `last()`
- `manual_map`: Use `.map()` instead of `if let Some`

---

### Modern Idiom: Use Collection Methods Instead of or_insert_with

**Outdated Pattern**:
```rust
// Using or_insert_with for default values
map.entry(key)
    .or_insert_with(Vec::new)
    .push(value);

map.entry(key)
    .or_insert_with(HashMap::new)
    .insert(k, v);
```

**Modern Equivalent**:
```rust
// Use or_default() for default values
map.entry(key)
    .or_default()
    .push(value);

map.entry(key)
    .or_default()
    .insert(k, v);
```

**Rationale**:
- More concise
- Clearer intent
- Idiomatic Rust
- Same performance

**Clippy Lints**:
- `unwrap_or_default`: Use `.or_default()` instead of `.or_insert_with(Vec::new)`

---

## 4. Pattern Matching

### Modern Idiom: Use Exhaustive Pattern Matching

**Outdated Pattern**:
```rust
// If-else chain
if condition_type == "if" || condition_type == "unless" {
    if stack.is_empty() || stack.pop() != Some(condition_type.clone()) {
        return Err("Unmatched closing tag".to_string());
    }
}
```

**Modern Equivalent**:
```rust
// Exhaustive pattern matching
match condition_type {
    "if" | "unless" if stack.is_empty() || stack.pop() != Some(condition_type.clone()) => {
        return Err("Unmatched closing tag".to_string());
    }
    _ => {}
}

// Or use guards
if (condition_type == "if" || condition_type == "unless")
    && (stack.is_empty() || stack.pop() != Some(condition_type.clone())) {
    return Err("Unmatched closing tag".to_string());
}
```

**Rationale**:
- More readable
- Compiler ensures exhaustiveness
- Better for complex conditions

**Clippy Lints**:
- `collapsible_if`: Collapse nested if blocks
- `collapsible_else_if`: Use `else if` instead of `else { if ... }`

---

### Modern Idiom: Use is_some_and() Instead of map_or()

**Outdated Pattern**:
```rust
// Using map_or for boolean checks
if name.chars().next().map_or(false, |c| c.is_uppercase()) {
    // ...
}

if path.extension().map_or(false, |ext| ext == "json") {
    // ...
}
```

**Modern Equivalent**:
```rust
// Use is_some_and() (Rust 1.70+)
if name.chars().next().is_some_and(|c| c.is_uppercase()) {
    // ...
}

if path.extension().is_some_and(|ext| ext == "json") {
    // ...
}
```

**Rationale**:
- More readable
- Clearer intent
- Idiomatic Rust (Rust 1.70+)

**Clippy Lints**:
- `unnecessary_map_or`: Use `is_some_and()` instead of `map_or(false, ...)`

---

## 5. String Operations

### Modern Idiom: Use push() for Single Characters

**Outdated Pattern**:
```rust
// Using push_str for single character
doc.push_str("\n");
report.push_str("\n");
csv.push_str("\n");
```

**Modern Equivalent**:
```rust
// Use push() for single character
doc.push('\n');
report.push('\n');
csv.push('\n');
```

**Rationale**:
- More efficient (no string allocation)
- Clearer intent
- Idiomatic Rust

**Clippy Lints**:
- `single_char_add_str`: Use `push()` with character literal

---

### Modern Idiom: Use strip_prefix() Instead of Manual Slicing

**Outdated Pattern**:
```rust
// Manual string slicing
if pattern.starts_with("*.") {
    let ext = &pattern[2..];
    return path.ends_with(&format!(".{}", ext));
}
```

**Modern Equivalent**:
```rust
// Use strip_prefix()
if let Some(ext) = pattern.strip_prefix("*.") {
    return path.ends_with(&format!(".{}", ext));
}
```

**Rationale**:
- Safer (no index out of bounds)
- More idiomatic
- Clearer intent

**Clippy Lints**:
- `manual_strip`: Use `strip_prefix()` instead of manual slicing

---

## 6. Type System Patterns

### Modern Idiom: Implement Default Trait

**Outdated Pattern**:
```rust
impl DocumentCommandHandler {
    pub fn new() -> Self {
        Self
    }
}
```

**Modern Equivalent**:
```rust
impl Default for DocumentCommandHandler {
    fn default() -> Self {
        Self
    }
}

impl DocumentCommandHandler {
    pub fn new() -> Self {
        Self::default()
    }
}
```

**Rationale**:
- Enables use of `unwrap_or_default()`
- Integrates with standard library
- Idiomatic Rust

**Clippy Lints**:
- `new_without_default`: Implement Default trait

---

### Modern Idiom: Use Type Aliases for Complex Types

**Outdated Pattern**:
```rust
// Complex type used multiple times
pub struct Health {
    recoveries: Arc<parking_lot::RwLock<Vec<(String, DateTime<Utc>)>>>,
}
```

**Modern Equivalent**:
```rust
// Define type alias
type RecoveryLog = Arc<parking_lot::RwLock<Vec<(String, DateTime<Utc>)>>>;

pub struct Health {
    recoveries: RecoveryLog,
}
```

**Rationale**:
- Improves readability
- Easier to maintain
- Reduces cognitive load

**Clippy Lints**:
- `type_complexity`: Factor complex types into type definitions

---

## 7. Numeric Operations

### Modern Idiom: Use div_ceil() Instead of Manual Calculation

**Outdated Pattern**:
```rust
// Manual ceiling division
let total_pages = (total + page_size - 1) / page_size;
```

**Modern Equivalent**:
```rust
// Use div_ceil() method (Rust 1.85+)
let total_pages = total.div_ceil(page_size);
```

**Rationale**:
- More readable
- Less error-prone
- Idiomatic Rust

**Clippy Lints**:
- `manual_div_ceil`: Use `.div_ceil()` method

---

### Modern Idiom: Use clamp() Instead of max().min()

**Outdated Pattern**:
```rust
// Manual clamping
let value = ((1.0 - ratio) * 100.0).max(0.0).min(100.0);
```

**Modern Equivalent**:
```rust
// Use clamp() method
let value = ((1.0 - ratio) * 100.0).clamp(0.0, 100.0);
```

**Rationale**:
- More readable
- Clearer intent
- Idiomatic Rust

**Clippy Lints**:
- `manual_clamp`: Use `.clamp()` method

---

### Modern Idiom: Use is_multiple_of() for Divisibility Checks

**Outdated Pattern**:
```rust
// Manual modulo check
if single_quotes % 2 != 0 {
    // odd number
}
```

**Modern Equivalent**:
```rust
// Use is_multiple_of() (Rust 1.85+)
if !single_quotes.is_multiple_of(2) {
    // odd number
}
```

**Rationale**:
- More readable
- Clearer intent
- Idiomatic Rust

**Clippy Lints**:
- `manual_is_multiple_of`: Use `.is_multiple_of()` method

---

### Modern Idiom: Use contains() for Range Checks

**Outdated Pattern**:
```rust
// Manual range check
if confidence < 0.0 || confidence > 1.0 {
    return Err("Invalid confidence");
}
```

**Modern Equivalent**:
```rust
// Use contains() with range
if !(0.0..=1.0).contains(&confidence) {
    return Err("Invalid confidence");
}
```

**Rationale**:
- More readable
- Clearer intent
- Idiomatic Rust

**Clippy Lints**:
- `manual_range_contains`: Use `.contains()` with range

---

## 8. Miscellaneous Patterns

### Modern Idiom: Use Array Literals Instead of vec!

**Outdated Pattern**:
```rust
// Using vec! for static arrays
let valid_standards = vec!["naming-conventions", "formatting", "documentation"];
```

**Modern Equivalent**:
```rust
// Use array literal
let valid_standards = ["naming-conventions", "formatting", "documentation"];
```

**Rationale**:
- No allocation needed
- More efficient
- Clearer intent

**Clippy Lints**:
- `useless_vec`: Use array literal instead of `vec!`

---

### Modern Idiom: Avoid Unnecessary Borrows

**Outdated Pattern**:
```rust
// Unnecessary borrow
cmd.args(&["insta", "review"]);
```

**Modern Equivalent**:
```rust
// Direct array literal
cmd.args(["insta", "review"]);
```

**Rationale**:
- More efficient
- Clearer intent
- Idiomatic Rust

**Clippy Lints**:
- `needless_borrows_for_generic_args`: Remove unnecessary borrows

---

### Modern Idiom: Use as_deref() for Option Transformations

**Outdated Pattern**:
```rust
// Manual as_ref().map()
let reason = result
    .fallback_reason
    .as_ref()
    .map(|r| r.as_str());
```

**Modern Equivalent**:
```rust
// Use as_deref()
let reason = result.fallback_reason.as_deref();
```

**Rationale**:
- More concise
- Clearer intent
- Idiomatic Rust

**Clippy Lints**:
- `option_as_ref_deref`: Use `as_deref()` instead of `as_ref().map()`

---

### Modern Idiom: Use flatten() for Nested Iterators

**Outdated Pattern**:
```rust
// Manual if let in loop
for entry in entries {
    if let Ok(entry) = entry {
        // process entry
    }
}
```

**Modern Equivalent**:
```rust
// Use flatten()
for entry in entries.flatten() {
    // process entry
}
```

**Rationale**:
- More concise
- Clearer intent
- Idiomatic Rust

**Clippy Lints**:
- `manual_flatten`: Use `.flatten()` instead of `if let Ok`

---

## 9. Unicode and String Handling

### Modern Idiom: Use char_indices() for Unicode-Safe Indexing

**Outdated Pattern**:
```rust
// WRONG: Using char position as byte index
for (i, ch) in code.chars().enumerate() {
    if code[i..].starts_with(match_text) {  // ERROR: i is char position, not byte index
        // ...
    }
}
```

**Modern Equivalent**:
```rust
// Use char_indices() for proper Unicode handling
for (i, ch) in code.char_indices() {
    if code[i..].starts_with(match_text) {  // i is now byte index
        // ...
    }
}
```

**Rationale**:
- Handles multi-byte UTF-8 characters correctly
- Prevents panics from invalid indexing
- Idiomatic Rust

**Clippy Lints**:
- `char_indices_as_byte_indices`: Use `char_indices()` instead of `enumerate()`

---

## 10. Numeric Arithmetic

### Modern Idiom: Use saturating_sub() for Safe Subtraction

**Outdated Pattern**:
```rust
// Manual arithmetic check
let context_start = if start > 40 { start - 40 } else { 0 };
```

**Modern Equivalent**:
```rust
// Use saturating_sub()
let context_start = start.saturating_sub(40);
```

**Rationale**:
- More concise
- Clearer intent
- Idiomatic Rust

**Clippy Lints**:
- `implicit_saturating_sub`: Use `.saturating_sub()` method

---

## Summary of Modern Patterns

| Pattern Category | Outdated | Modern | Priority |
|------------------|----------|--------|----------|
| Error Handling | `unwrap()`, `match` | `?` operator, `map_err()` | High |
| Cloning | `.map(\|x\| x.clone())` | `.cloned()` | High |
| Iterators | Manual loops | Iterator chains | High |
| Pattern Matching | `if-else` chains | `match` expressions | Medium |
| Strings | `push_str("\n")` | `push('\n')` | Medium |
| Collections | `or_insert_with(Vec::new)` | `or_default()` | Medium |
| Defaults | Manual `new()` | Implement `Default` | Medium |
| Numerics | Manual calculations | Built-in methods | Low |
| Unicode | `chars().enumerate()` | `char_indices()` | High |

---

## Rust Edition Features

### Rust 2021 Edition Features (Current)
- `const` generics
- Disjunctive patterns in `match` guards
- Relaxed macro naming rules
- Prelude changes

### Rust 1.85+ Features (Available)
- `div_ceil()` method
- `is_multiple_of()` method
- Improved error handling

### Rust 1.70+ Features (Available)
- `is_some_and()` method
- `is_ok_and()` method
- `is_err_and()` method

---

## Implementation Strategy

1. **Phase 1**: Fix compilation errors (char_indices, regex)
2. **Phase 2**: Apply high-priority patterns (error handling, iterators, ownership)
3. **Phase 3**: Apply medium-priority patterns (defaults, collections, strings)
4. **Phase 4**: Apply low-priority patterns (numerics, miscellaneous)
5. **Verification**: Run Clippy to verify 50%+ warning reduction

---

## References

- Rust Book: https://doc.rust-lang.org/book/
- Rust API Guidelines: https://rust-lang.github.io/api-guidelines/
- Clippy Documentation: https://doc.rust-lang.org/clippy/
- Workspace Steering: rust-code-quality.md
