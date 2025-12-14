# Path Validation and Directory Traversal Prevention Guide

## Overview

Path validation is critical for preventing directory traversal attacks, where attackers attempt to access files outside the intended directory. This guide explains path canonicalization, boundary checking, traversal detection, and provides practical examples and best practices.

## Core Principle: Canonicalize First, Check Boundaries Second

The foundation of secure path validation is a two-step process:

1. **Canonicalize**: Convert the path to its absolute, normalized form
2. **Check Boundaries**: Verify the canonical path is within the allowed directory

This order is critical because relative paths, symlinks, and other path tricks can bypass boundary checks if done in the wrong order.

### Why Canonicalization Matters

**Without Canonicalization**:
```rust
// INCORRECT: Check boundaries without canonicalization
if user_path.starts_with("/allowed/directory") {
    let contents = std::fs::read_to_string(user_path)?;
}

// Attack: /allowed/directory/../../etc/passwd
// Check: Does "/allowed/directory/../../etc/passwd" start with "/allowed/directory"? YES
// Result: Reads /etc/passwd (SECURITY BREACH)
```

**With Canonicalization**:
```rust
// CORRECT: Canonicalize first, then check boundaries
let canonical_path = std::fs::canonicalize(user_path)?;
let base_dir = std::fs::canonicalize("/allowed/directory")?;

if canonical_path.starts_with(&base_dir) {
    let contents = std::fs::read_to_string(&canonical_path)?;
}

// Attack: /allowed/directory/../../etc/passwd
// Canonicalize: /etc/passwd
// Check: Does "/etc/passwd" start with "/allowed/directory"? NO
// Result: Rejected (SECURE)
```

## Path Canonicalization

Path canonicalization converts a path to its absolute, normalized form by:
- Resolving relative path components (`..`, `.`)
- Resolving symbolic links
- Removing redundant separators
- Converting to absolute path

### Using `std::fs::canonicalize()`

Rust's `std::fs::canonicalize()` function performs full canonicalization:

```rust
use std::path::PathBuf;

let user_path = "/allowed/directory/../../etc/passwd";
let canonical = std::fs::canonicalize(user_path)?;
// Result: /etc/passwd (absolute path with symlinks resolved)
```

**Important**: `std::fs::canonicalize()` requires the path to exist. For non-existent paths, use manual canonicalization:

```rust
use std::path::{Path, PathBuf};

fn canonicalize_path(path: &str) -> Result<PathBuf> {
    let path = Path::new(path);
    
    // If path exists, use std::fs::canonicalize
    if path.exists() {
        return Ok(std::fs::canonicalize(path)?);
    }
    
    // For non-existent paths, manually canonicalize
    let mut canonical = PathBuf::new();
    
    // Start with root if absolute, or current directory if relative
    if path.is_absolute() {
        canonical.push("/");
    } else {
        canonical = std::env::current_dir()?;
    }
    
    // Process each component
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                canonical.pop();
            }
            std::path::Component::CurDir => {
                // Skip current directory references
            }
            std::path::Component::Normal(name) => {
                canonical.push(name);
            }
            _ => {}
        }
    }
    
    Ok(canonical)
}
```

## Boundary Checking

After canonicalization, verify the path is within the allowed directory:

```rust
use std::path::{Path, PathBuf};

fn is_within_boundaries(path: &Path, base_dir: &Path) -> bool {
    // Both paths must be absolute and canonical
    path.starts_with(base_dir)
}

// Usage
let canonical_path = std::fs::canonicalize(user_path)?;
let base_dir = std::fs::canonicalize("/allowed/directory")?;

if !is_within_boundaries(&canonical_path, &base_dir) {
    return Err("Path is outside allowed directory".into());
}
```

### Edge Cases in Boundary Checking

**Case 1: Exact Match**
```
Base directory: /allowed/directory
Path: /allowed/directory
Result: Within boundaries (exact match is allowed)
```

**Case 2: Subdirectory**
```
Base directory: /allowed/directory
Path: /allowed/directory/file.txt
Result: Within boundaries (subdirectory is allowed)
```

**Case 3: Parent Directory**
```
Base directory: /allowed/directory
Path: /allowed
Result: Outside boundaries (parent directory is not allowed)
```

**Case 4: Similar Name**
```
Base directory: /allowed/directory
Path: /allowed/directory-2/file.txt
Result: Outside boundaries (different directory with similar name)
```

## Traversal Detection

Traversal detection identifies attempts to escape the allowed directory using various techniques:

### Relative Path Traversal

**Patterns**:
- `../` (Unix/Linux)
- `..\\` (Windows)
- `..` (without separator)

**Detection**:
```rust
fn has_traversal_sequences(path: &str) -> bool {
    path.contains("../") || 
    path.contains("..\\") || 
    path.contains("..") && !path.contains("../") && !path.contains("..\\"")
}

// Examples
assert!(has_traversal_sequences("../../etc/passwd"));
assert!(has_traversal_sequences("..\\..\\windows\\system32"));
assert!(!has_traversal_sequences("./file.txt"));
assert!(!has_traversal_sequences("file.txt"));
```

### Absolute Path Traversal

**Pattern**: Absolute paths that escape the intended directory

**Detection**:
```rust
fn is_absolute_path(path: &str) -> bool {
    path.starts_with("/") || 
    (path.len() > 2 && path.chars().nth(1) == Some(':'))  // Windows drive letter
}

// Examples
assert!(is_absolute_path("/etc/passwd"));
assert!(is_absolute_path("C:\\Windows\\System32"));
assert!(!is_absolute_path("file.txt"));
assert!(!is_absolute_path("./file.txt"));
```

### Symbolic Link Escapes

**Pattern**: Symbolic links that point outside the allowed directory

**Detection**:
```rust
use std::path::Path;

fn is_symlink_escape(path: &Path, base_dir: &Path) -> Result<bool> {
    // Check if path is a symlink
    let metadata = std::fs::symlink_metadata(path)?;
    if !metadata.is_symlink() {
        return Ok(false);
    }
    
    // Resolve the symlink target
    let target = std::fs::read_link(path)?;
    let canonical_target = std::fs::canonicalize(&target)?;
    
    // Check if target is within boundaries
    Ok(!canonical_target.starts_with(base_dir))
}

// Usage
if is_symlink_escape(&path, &base_dir)? {
    return Err("Symlink escapes allowed directory".into());
}
```

## Using the PathValidator Component

The `PathValidator` component provides a complete solution for path validation:

```rust
use automation::infrastructure::security::PathValidator;
use std::path::PathBuf;

// Create validator with allowed base directory
let validator = PathValidator::new(PathBuf::from("/allowed/directory"))?;

// Validate a user-provided path
let safe_path = validator.validate_path(user_path)?;

// Use the validated path
let contents = std::fs::read_to_string(&safe_path)?;
```

### PathValidator Methods

**`validate_path(path: &str) -> Result<PathBuf>`**

Validates and canonicalizes a path:
- Canonicalizes the path to absolute form
- Checks that the path is within allowed boundaries
- Detects and rejects traversal attempts
- Returns the canonical path if valid

```rust
let safe_path = validator.validate_path("../file.txt")?;
// Returns: Err("Path traversal detected")

let safe_path = validator.validate_path("file.txt")?;
// Returns: Ok(/allowed/directory/file.txt)
```

**`is_within_boundaries(path: &Path) -> bool`**

Checks if a path is within allowed boundaries:

```rust
let path = PathBuf::from("/allowed/directory/file.txt");
if validator.is_within_boundaries(&path) {
    println!("Path is safe");
}
```

**`detect_traversal_attempt(path: &str) -> bool`**

Detects traversal sequences in a path:

```rust
if validator.detect_traversal_attempt("../../etc/passwd") {
    eprintln!("Traversal attempt detected");
}
```

**`resolve_symlinks(path: &Path) -> Result<PathBuf>`**

Safely resolves symbolic links:

```rust
let resolved = validator.resolve_symlinks(&path)?;
// Returns: Err if symlink escapes boundaries
// Returns: Ok(canonical_path) if symlink is safe
```

## Practical Examples

### Example 1: Reading a User-Specified File

```rust
use automation::infrastructure::security::PathValidator;
use std::path::PathBuf;

fn read_user_file(user_path: &str, base_dir: &str) -> Result<String> {
    // Validate input
    if user_path.is_empty() {
        return Err("Path cannot be empty".into());
    }
    
    // Create validator
    let validator = PathValidator::new(PathBuf::from(base_dir))?;
    
    // Validate path
    let safe_path = validator.validate_path(user_path)?;
    
    // Read file
    let contents = std::fs::read_to_string(&safe_path)?;
    
    Ok(contents)
}

// Usage
match read_user_file("../../../etc/passwd", "/allowed/directory") {
    Ok(contents) => println!("{}", contents),
    Err(e) => eprintln!("Error: {}", e),
}
// Output: Error: Path traversal detected
```

### Example 2: Listing Directory Contents

```rust
use automation::infrastructure::security::PathValidator;
use std::path::PathBuf;

fn list_directory(user_path: &str, base_dir: &str) -> Result<Vec<String>> {
    // Validate input
    if user_path.is_empty() {
        return Err("Path cannot be empty".into());
    }
    
    // Create validator
    let validator = PathValidator::new(PathBuf::from(base_dir))?;
    
    // Validate path
    let safe_path = validator.validate_path(user_path)?;
    
    // List directory
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(&safe_path)? {
        let entry = entry?;
        let path = entry.path();
        if let Some(name) = path.file_name() {
            if let Some(name_str) = name.to_str() {
                entries.push(name_str.to_string());
            }
        }
    }
    
    Ok(entries)
}

// Usage
match list_directory("subdir", "/allowed/directory") {
    Ok(entries) => {
        for entry in entries {
            println!("{}", entry);
        }
    }
    Err(e) => eprintln!("Error: {}", e),
}
```

### Example 3: Writing to a User-Specified File

```rust
use automation::infrastructure::security::PathValidator;
use std::path::PathBuf;

fn write_user_file(user_path: &str, content: &str, base_dir: &str) -> Result<()> {
    // Validate inputs
    if user_path.is_empty() {
        return Err("Path cannot be empty".into());
    }
    
    if content.len() > 1_000_000 {
        return Err("Content exceeds maximum size".into());
    }
    
    // Create validator
    let validator = PathValidator::new(PathBuf::from(base_dir))?;
    
    // Validate path
    let safe_path = validator.validate_path(user_path)?;
    
    // Write file
    std::fs::write(&safe_path, content)?;
    
    Ok(())
}

// Usage
match write_user_file("output.txt", "Hello, World!", "/allowed/directory") {
    Ok(()) => println!("File written successfully"),
    Err(e) => eprintln!("Error: {}", e),
}
```

### Example 4: Handling Symbolic Links

```rust
use automation::infrastructure::security::PathValidator;
use std::path::PathBuf;

fn read_file_with_symlink_check(user_path: &str, base_dir: &str) -> Result<String> {
    // Validate input
    if user_path.is_empty() {
        return Err("Path cannot be empty".into());
    }
    
    // Create validator
    let validator = PathValidator::new(PathBuf::from(base_dir))?;
    
    // Validate path (includes symlink resolution)
    let safe_path = validator.validate_path(user_path)?;
    
    // Check if original path was a symlink
    let metadata = std::fs::symlink_metadata(&safe_path)?;
    if metadata.is_symlink() {
        eprintln!("Warning: Path is a symbolic link");
    }
    
    // Read file
    let contents = std::fs::read_to_string(&safe_path)?;
    
    Ok(contents)
}

// Usage
match read_file_with_symlink_check("link_to_file.txt", "/allowed/directory") {
    Ok(contents) => println!("{}", contents),
    Err(e) => eprintln!("Error: {}", e),
}
```

## Attack Vectors and Defenses

### Attack 1: Relative Path Traversal

**Attack**:
```
User input: ../../etc/passwd
Intended directory: /allowed/directory
Attempted access: /etc/passwd
```

**Defense**:
```rust
let canonical = std::fs::canonicalize("../../etc/passwd")?;
// Result: /etc/passwd
let base = std::fs::canonicalize("/allowed/directory")?;
// Result: /allowed/directory
if !canonical.starts_with(&base) {
    return Err("Path outside allowed directory");
}
// Result: Rejected
```

### Attack 2: Absolute Path Escape

**Attack**:
```
User input: /etc/passwd
Intended directory: /allowed/directory
Attempted access: /etc/passwd
```

**Defense**:
```rust
let canonical = std::fs::canonicalize("/etc/passwd")?;
// Result: /etc/passwd
let base = std::fs::canonicalize("/allowed/directory")?;
// Result: /allowed/directory
if !canonical.starts_with(&base) {
    return Err("Path outside allowed directory");
}
// Result: Rejected
```

### Attack 3: Symbolic Link Escape

**Attack**:
```
User input: link (where link -> /etc/passwd)
Intended directory: /allowed/directory
Attempted access: /etc/passwd
```

**Defense**:
```rust
let canonical = std::fs::canonicalize("link")?;
// Result: /etc/passwd (symlink resolved)
let base = std::fs::canonicalize("/allowed/directory")?;
// Result: /allowed/directory
if !canonical.starts_with(&base) {
    return Err("Path outside allowed directory");
}
// Result: Rejected
```

### Attack 4: Double Encoding

**Attack**:
```
User input: %2e%2e%2fetc%2fpasswd (URL-encoded ../../etc/passwd)
Intended directory: /allowed/directory
Attempted access: /etc/passwd (after URL decoding)
```

**Defense**:
```rust
// Decode URL encoding first
let decoded = urlencoding::decode(user_input)?;
// Result: ../../etc/passwd

// Then validate
let canonical = std::fs::canonicalize(&decoded)?;
// Result: /etc/passwd
let base = std::fs::canonicalize("/allowed/directory")?;
// Result: /allowed/directory
if !canonical.starts_with(&base) {
    return Err("Path outside allowed directory");
}
// Result: Rejected
```

## Best Practices

### 1. Always Canonicalize Before Checking Boundaries

```rust
// GOOD
let canonical = std::fs::canonicalize(user_path)?;
let base = std::fs::canonicalize(base_dir)?;
if !canonical.starts_with(&base) {
    return Err("Path outside allowed directory");
}

// BAD
if !user_path.starts_with(base_dir) {
    return Err("Path outside allowed directory");
}
```

### 2. Use PathValidator for Consistency

```rust
// GOOD: Use PathValidator component
let validator = PathValidator::new(base_dir)?;
let safe_path = validator.validate_path(user_path)?;

// BAD: Manual validation (error-prone)
let canonical = std::fs::canonicalize(user_path)?;
if !canonical.starts_with(&base_dir) {
    return Err("Path outside allowed directory");
}
```

### 3. Log Path Validation Failures

```rust
// GOOD: Log with context
match validator.validate_path(user_path) {
    Ok(safe_path) => { /* use safe_path */ }
    Err(e) => {
        eprintln!(
            "Path validation failed: user_path='{}', error='{}', timestamp='{}'",
            user_path, e, chrono::Local::now()
        );
        return Err(e);
    }
}

// BAD: No logging
let safe_path = validator.validate_path(user_path)?;
```

### 4. Validate Path Format Before Canonicalization

```rust
// GOOD: Validate format first
if user_path.is_empty() {
    return Err("Path cannot be empty".into());
}

if user_path.len() > 4096 {
    return Err("Path exceeds maximum length".into());
}

let canonical = std::fs::canonicalize(user_path)?;

// BAD: No format validation
let canonical = std::fs::canonicalize(user_path)?;
```

### 5. Handle Non-Existent Paths Carefully

```rust
// GOOD: Handle non-existent paths
if !path.exists() {
    // For non-existent paths, use manual canonicalization
    let canonical = canonicalize_path(path)?;
    if !canonical.starts_with(&base_dir) {
        return Err("Path outside allowed directory".into());
    }
} else {
    // For existing paths, use std::fs::canonicalize
    let canonical = std::fs::canonicalize(path)?;
    if !canonical.starts_with(&base_dir) {
        return Err("Path outside allowed directory".into());
    }
}

// BAD: Assume path exists
let canonical = std::fs::canonicalize(path)?;
```

## Testing Path Validation

### Unit Tests

```rust
#[test]
fn test_path_traversal_detection() {
    let validator = PathValidator::new(PathBuf::from("/allowed")).unwrap();
    
    // Should reject traversal attempts
    assert!(validator.validate_path("../../etc/passwd").is_err());
    assert!(validator.validate_path("../../../etc/passwd").is_err());
    
    // Should accept valid paths
    assert!(validator.validate_path("file.txt").is_ok());
    assert!(validator.validate_path("subdir/file.txt").is_ok());
}

#[test]
fn test_absolute_path_rejection() {
    let validator = PathValidator::new(PathBuf::from("/allowed")).unwrap();
    
    // Should reject absolute paths outside boundaries
    assert!(validator.validate_path("/etc/passwd").is_err());
    assert!(validator.validate_path("/root/.ssh/id_rsa").is_err());
}

#[test]
fn test_boundary_checking() {
    let validator = PathValidator::new(PathBuf::from("/allowed/directory")).unwrap();
    
    // Should accept paths within boundaries
    assert!(validator.validate_path("file.txt").is_ok());
    assert!(validator.validate_path("subdir/file.txt").is_ok());
    
    // Should reject paths outside boundaries
    assert!(validator.validate_path("../other/file.txt").is_err());
}
```

### Property-Based Tests

```rust
#[test]
fn prop_no_traversal_escapes_boundaries() {
    // Generate random paths with traversal sequences
    // Verify none escape the allowed directory
    for _ in 0..1000 {
        let path = generate_random_path_with_traversal();
        let result = validator.validate_path(&path);
        
        if let Ok(safe_path) = result {
            assert!(safe_path.starts_with(&base_dir));
        }
    }
}
```

## Common Mistakes to Avoid

| Mistake | Problem | Solution |
|---------|---------|----------|
| **Check boundaries without canonicalization** | Relative paths and symlinks bypass checks | Always canonicalize first |
| **Use `std::fs::canonicalize()` for non-existent paths** | Function fails if path doesn't exist | Use manual canonicalization for non-existent paths |
| **Trust user input without validation** | Vulnerable to traversal attacks | Always validate with PathValidator |
| **Forget to resolve symlinks** | Symlinks can escape boundaries | Use `std::fs::canonicalize()` which resolves symlinks |
| **No logging of validation failures** | Can't audit or debug security issues | Log all validation failures with context |
| **Validate only on input, not on use** | Validation can be bypassed | Validate at the point of use |
| **Allow absolute paths** | Absolute paths can escape boundaries | Reject absolute paths or validate them strictly |

## Conclusion

Path validation is critical for preventing directory traversal attacks. By following the canonicalize-first, check-boundaries-second approach and using the `PathValidator` component, you can ensure that all file operations are restricted to the intended directory.

Key takeaways:
1. Always canonicalize paths to absolute form
2. Always check that canonical paths are within allowed boundaries
3. Resolve symlinks and verify they don't escape boundaries
4. Use the `PathValidator` component for consistency
5. Log all validation failures for audit trails
6. Test with both unit tests and property-based tests
7. Handle edge cases (empty paths, non-existent paths, etc.)

For more information, see:
- [Input Validation Architecture Guide](./input-validation-architecture-guide.md)
- [Sanitization Guide](./input-validation-sanitization-guide.md)
- [CLI Security Guide](./input-validation-cli-security-guide.md)
