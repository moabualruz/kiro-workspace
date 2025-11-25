# Breaking Change Detection Guide

## Overview

Breaking changes are modifications to a dependency that require code changes to maintain compatibility. The Dependency Updates module automatically detects and documents these changes, providing migration guidance to help you update your code.

## Breaking Change Categories

### 1. API Changes

API changes occur when the public interface of a dependency changes. This includes:

- **Function signature changes**: Parameters, return types, or generics changed
- **Trait definition changes**: Methods added, removed, or modified
- **Type changes**: Public types renamed, moved, or restructured
- **Visibility changes**: Public items made private or vice versa

#### Examples

**Function Signature Change**:
```rust
// Before (v1.0.0)
pub fn serialize(value: &T) -> String

// After (v2.0.0)
pub fn serialize(value: &T) -> Result<String, Error>
```

**Migration**:
```rust
// Old code
let json = serde::serialize(&value);

// New code
let json = serde::serialize(&value)?;
```

**Trait Method Addition**:
```rust
// Before (v1.0.0)
pub trait Serializer {
    fn serialize(&mut self, value: &T) -> Result<()>;
}

// After (v2.0.0)
pub trait Serializer {
    fn serialize(&mut self, value: &T) -> Result<()>;
    fn serialize_with_options(&mut self, value: &T, options: Options) -> Result<()>;
}
```

**Migration**:
```rust
// If you implement the trait, add the new method
impl Serializer for MySerializer {
    fn serialize(&mut self, value: &T) -> Result<()> {
        // existing implementation
    }
    
    fn serialize_with_options(&mut self, value: &T, options: Options) -> Result<()> {
        // implement new method
    }
}
```

### 2. Behavior Changes

Behavior changes occur when a function or type behaves differently without changing its signature. This includes:

- **Return value changes**: Different values returned for the same input
- **Side effect changes**: Different side effects or state modifications
- **Error handling changes**: Different errors thrown or error types
- **Performance changes**: Significant performance degradation or improvement

#### Examples

**Return Value Change**:
```rust
// Before (v1.0.0)
pub fn parse(input: &str) -> Option<Value>

// After (v2.0.0)
pub fn parse(input: &str) -> Option<Value>
// But now returns None for previously valid inputs
```

**Migration**:
```rust
// Old code
if let Some(value) = parse(input) {
    // handle value
}

// New code - may need to handle more cases
if let Some(value) = parse(input) {
    // handle value
} else {
    // handle new None case
}
```

**Error Type Change**:
```rust
// Before (v1.0.0)
pub fn connect(url: &str) -> Result<Connection, io::Error>

// After (v2.0.0)
pub fn connect(url: &str) -> Result<Connection, ConnectionError>
```

**Migration**:
```rust
// Old code
match connect(url) {
    Ok(conn) => { /* ... */ },
    Err(e) => eprintln!("IO error: {}", e),
}

// New code
match connect(url) {
    Ok(conn) => { /* ... */ },
    Err(e) => eprintln!("Connection error: {}", e),
}
```

### 3. Feature Removals

Feature removals occur when functionality is removed entirely. This includes:

- **Function removal**: Public functions deleted
- **Type removal**: Public types deleted
- **Module removal**: Public modules deleted
- **Feature flag removal**: Cargo features removed

#### Examples

**Function Removal**:
```rust
// Before (v1.0.0)
pub fn deprecated_function() -> String

// After (v2.0.0)
// Function removed entirely
```

**Migration**:
```rust
// Old code
let result = deprecated_function();

// New code - use replacement function
let result = new_function();
```

**Feature Flag Removal**:
```toml
# Before (v1.0.0)
serde = { version = "1.0", features = ["derive", "json"] }

# After (v2.0.0)
# "json" feature removed, use separate crate
serde = { version = "2.0", features = ["derive"] }
serde_json = "1.0"
```

**Migration**:
```rust
// Old code
use serde::json;

// New code
use serde_json;
```

### 4. Dependency Changes

Dependency changes occur when a dependency's own dependencies change in breaking ways. This includes:

- **Transitive dependency updates**: A dependency updated its own dependencies
- **Minimum version changes**: Minimum required version of a transitive dependency increased
- **Feature changes**: A transitive dependency's features changed

#### Examples

**Transitive Dependency Update**:
```
Before (v1.0.0):
  my-crate
    └── tokio 0.2
        └── bytes 0.5

After (v2.0.0):
  my-crate
    └── tokio 1.0
        └── bytes 1.0  (breaking changes)
```

**Migration**:
```rust
// May need to update code that uses bytes types
// Check the bytes changelog for breaking changes
```

## Detection Process

The module detects breaking changes through:

### 1. Version Comparison

Compares semantic versions to identify potential breaking changes:

```
1.0.0 → 1.1.0  (minor update, likely no breaking changes)
1.0.0 → 2.0.0  (major update, likely breaking changes)
```

### 2. Changelog Analysis

Fetches and analyzes the dependency's changelog:

```
# Changelog for serde v2.0.0

## Breaking Changes

- Removed deprecated `serialize_with_options` function
- Changed `Serializer::serialize` return type from `()` to `Result<()>`
- Renamed `SerializationError` to `Error`
```

### 3. Documentation Review

Reviews the dependency's documentation for migration guides:

```
# Migration Guide: serde 1.0 → 2.0

## Breaking Changes

### 1. Serializer trait changes

The `Serializer` trait now returns `Result<()>` instead of `()`.

Update your implementations:

```rust
// Before
impl Serializer for MySerializer {
    fn serialize(&mut self, value: &T) {
        // ...
    }
}

// After
impl Serializer for MySerializer {
    fn serialize(&mut self, value: &T) -> Result<()> {
        // ...
        Ok(())
    }
}
```
```

### 4. Semantic Analysis

Analyzes the dependency's code to detect:

- Function signature changes
- Type changes
- Trait modifications
- Module reorganizations

## Severity Levels

Each breaking change is assigned a severity level:

### Low Severity

**Characteristics**:
- Easy to fix (usually one-line changes)
- Affects few parts of your code
- No logic changes needed
- Examples: Renamed function, moved module

**Example**:
```rust
// Before
use serde::serialize;

// After
use serde::serialization::serialize;
```

**Effort**: < 5 minutes per occurrence

### Medium Severity

**Characteristics**:
- Moderate effort to fix (several changes needed)
- Affects multiple parts of your code
- Some logic changes may be needed
- Examples: Return type change, new required parameter

**Example**:
```rust
// Before
let result = parse(input);

// After
let result = parse(input)?;  // Now returns Result
```

**Effort**: 15-30 minutes per occurrence

### High Severity

**Characteristics**:
- Significant effort to fix (many changes needed)
- Affects large parts of your code
- Substantial logic changes needed
- Examples: Trait redesign, major API restructuring

**Example**:
```rust
// Before
impl Serializer for MySerializer {
    fn serialize(&mut self, value: &T) { /* ... */ }
}

// After
impl Serializer for MySerializer {
    fn serialize(&mut self, value: &T) -> Result<()> { /* ... */ }
    fn serialize_with_options(&mut self, value: &T, options: Options) -> Result<()> { /* ... */ }
}
```

**Effort**: 1-2 hours per occurrence

### Critical Severity

**Characteristics**:
- Very difficult to fix (major refactoring needed)
- Affects entire codebase
- Complete redesign of affected code needed
- Examples: Complete API redesign, major architectural changes

**Example**:
```rust
// Before
pub struct Connection {
    // ...
}

// After
pub trait Connection {
    // ...
}
// All code using Connection must be rewritten
```

**Effort**: 4+ hours per occurrence

## Migration Strategies

### Strategy 1: Direct Update

Update the dependency and fix all issues immediately.

**When to use**:
- Low or medium severity breaking changes
- Few occurrences in your code
- Good test coverage

**Steps**:
1. Update the dependency in `Cargo.toml`
2. Run `cargo build` to identify issues
3. Fix each compilation error
4. Run `cargo test` to verify functionality
5. Commit changes

### Strategy 2: Gradual Migration

Update the dependency gradually, fixing issues over time.

**When to use**:
- High or critical severity breaking changes
- Many occurrences in your code
- Large codebase

**Steps**:
1. Create a feature branch
2. Update the dependency
3. Fix issues in batches
4. Test after each batch
5. Merge when all issues are fixed

### Strategy 3: Wrapper Pattern

Create a wrapper around the dependency to ease migration.

**When to use**:
- Very high severity breaking changes
- Need to maintain compatibility with old code
- Large team working on the codebase

**Example**:
```rust
// Old API
pub fn serialize(value: &T) -> String

// New API
pub fn serialize(value: &T) -> Result<String, Error>

// Wrapper to ease migration
pub fn serialize_compat(value: &T) -> String {
    serialize(value).unwrap_or_default()
}

// Use wrapper in old code
let result = serialize_compat(&value);

// Update to new API gradually
let result = serialize(&value)?;
```

### Strategy 4: Dependency Pinning

Pin the dependency to the current version while you plan migration.

**When to use**:
- Very high severity breaking changes
- Need time to plan migration
- Other dependencies don't require the new version

**Steps**:
1. Pin the dependency: `serde = "=1.0.0"`
2. Plan migration strategy
3. Schedule migration work
4. Update when ready

## Common Breaking Changes by Dependency

### serde

**Common breaking changes**:
- Serializer/Deserializer trait changes
- Error type changes
- Feature flag changes

**Migration resources**:
- [serde changelog](https://github.com/serde-rs/serde/blob/master/CHANGELOG.md)
- [serde migration guide](https://serde.rs/upgrade.html)

### tokio

**Common breaking changes**:
- Runtime API changes
- Task spawning changes
- Error type changes

**Migration resources**:
- [tokio changelog](https://github.com/tokio-rs/tokio/blob/master/CHANGELOG.md)
- [tokio migration guide](https://tokio.rs/tokio/tutorial)

### hyper

**Common breaking changes**:
- Request/Response API changes
- Client/Server API changes
- Error handling changes

**Migration resources**:
- [hyper changelog](https://github.com/hyperium/hyper/blob/master/CHANGELOG.md)
- [hyper upgrade guide](https://hyper.rs/)

## Best Practices

### 1. Review Before Updating

Always review breaking changes before updating:

```bash
# Audit only, no changes
cargo run -- dependency-updates --audit

# Review the report
cat report.json | jq '.details[].breaking_changes'
```

### 2. Test Thoroughly

Run comprehensive tests after updating:

```bash
cargo test --all
cargo test --all --release
cargo test --doc
cargo clippy -- -D warnings
```

### 3. Update One at a Time

For multiple breaking changes, update one dependency at a time:

```bash
# Update serde
cargo update serde
cargo test --all

# Update tokio
cargo update tokio
cargo test --all
```

### 4. Document Changes

Document why you made each change:

```rust
// Updated for serde 2.0: serialize now returns Result
let json = serde::serialize(&value)?;
```

### 5. Keep Migration Guides

Save migration guides for future reference:

```bash
# Save the report
cargo run -- dependency-updates --audit > migration-guide.md
```

## Troubleshooting

### Q: How do I know if a change is really breaking?

**A**: Check:
1. The dependency's changelog
2. The migration guide in the report
3. The dependency's documentation
4. Try updating and see if it compiles

### Q: What if I disagree with the breaking change classification?

**A**: You can:
1. Review the dependency's changelog
2. Check if your code actually needs changes
3. Report issues to the dependency maintainers
4. Adjust the classification in your own analysis

### Q: How do I handle breaking changes in transitive dependencies?

**A**: You can:
1. Update the direct dependency that depends on it
2. Check if the direct dependency has a newer version that handles it
3. Use dependency pinning if needed
4. Contact the dependency maintainers

### Q: Can I skip a breaking change?

**A**: Yes, but not recommended:
1. Pin the dependency to the current version
2. Plan migration for later
3. Remember to migrate eventually

## See Also

- [User Guide](./m2-dependency-updates-user-guide.md)
- [Error Handling and Recovery](./m2-dependency-updates-error-handling.md)
- [Example Reports](./m2-dependency-updates-examples.md)
- [API Reference](./m2-api-reference.md)
