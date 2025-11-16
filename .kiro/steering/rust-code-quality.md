---
inclusion: fileMatch
fileMatchPattern: '**/*.rs'
---

# Rust Code Quality Standards

This steering rule applies when working with Rust code files to ensure high code quality and prevent common warnings.

## Import Management

### Rules
- Only import what you actually use
- Remove unused imports immediately
- Use specific imports rather than glob imports
- Group imports logically: std library, external crates, then internal modules

### Examples
```rust
// ✅ Good - specific imports only
use anyhow::Result;
use std::path::PathBuf;

// ❌ Bad - unused imports
use anyhow::{Context, Result};  // Context not used
use std::collections::HashMap;   // HashMap not used

// ❌ Bad - glob imports
use module::*;
```

## Dead Code Management

### During Incremental Development

When building features incrementally, public APIs may not be immediately used:

1. **Document the Intent**: Add module-level documentation explaining the API's purpose
2. **Write Tests**: Tests use the API and prevent dead code warnings
3. **Use Allow Attributes Sparingly**: Only for module-level exports during development
4. **⚠️ CRITICAL - Remove Attributes**: Once integrated, **ALWAYS** remove `#[allow(dead_code)]` and `#[allow(unused_imports)]` attributes

### ⚠️ IMPORTANT: Temporary Attributes Only

**`#[allow(dead_code)]` and `#[allow(unused_imports)]` are TEMPORARY measures only.**

- These attributes are **ONLY** for code under active development
- They **MUST** be removed once the code is integrated and used
- Create a tracker file (e.g., `ALLOW-ATTRIBUTES-TRACKER.md`) to track removal
- Add removal tasks to your implementation checklist
- Verify zero warnings after removal

### Removal Verification

After removing allow attributes, verify:
```bash
# Should show ZERO warnings
cargo build --target x86_64-pc-windows-gnu
cargo clippy --target x86_64-pc-windows-gnu
```

### Example
```rust
//! Module description
//!
//! Note: This module is part of the public API and will be used by [other module].

pub struct PublicAPI {
    // Fields with clear documentation
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_public_api() {
        // Tests that use the API
    }
}
```

## Module Organization

### Module Documentation
Every module should have:
- Clear description of its purpose
- List of main types and functions
- Usage examples where appropriate
- Status notes if under development

### Example
```rust
//! File scanner module for the Dataset Builder
//!
//! This module provides recursive directory traversal with filtering:
//! - Allowlist/blocklist directory filtering
//! - Unknown directory detection
//! - File extension filtering
//!
//! Note: This module is part of the public API and will be used by the command handler.
```

## Struct and Enum Design

### Field Documentation
- Document every public field
- Explain why fields exist even if not currently used
- Add TODO comments for future usage

### Example
```rust
pub struct DataStructure {
    /// Primary identifier for the entry
    pub id: String,
    
    /// Timestamp of creation
    pub timestamp: String,
    
    /// Error information (used for error reporting)
    /// TODO: Implement error reporting in writer module
    pub errors: Vec<String>,
}
```

## Building and Testing

### Standard Commands

All platforms use standard cargo commands:

```bash
# Navigate to project
cd automation

# Build (debug)
cargo build

# Build (release)
cargo build --release

# Run tests
cargo test

# Run specific module tests
cargo test <module_name>

# Run with output
cargo test -- --nocapture
```

### Environment Setup

**Windows**: Ensure you're running from Visual Studio Developer PowerShell:
```powershell
& "C:\Program Files\Microsoft Visual Studio\2022\Community\Common7\Tools\Launch-VsDevShell.ps1" -Arch amd64
```

Or use "Developer PowerShell for VS 2022" from Start Menu.

**Linux/macOS**: No special setup required after installing Rust.

See `automation/BUILD.md` for detailed environment setup instructions.

## Warning Prevention

### Before Committing

Run these checks:

```bash
# 1. Compile check
cargo check

# 2. Run tests
cargo test

# 3. Clippy linting
cargo clippy

# 4. Auto-fix simple issues
cargo clippy --fix --allow-dirty
```

### Acceptable Warnings

During incremental development, these warnings are acceptable **TEMPORARILY**:
- Dead code warnings for public APIs that will be used in future tasks
- Unused imports in module files with `#[allow(unused_imports)]` attribute

**⚠️ CRITICAL**: These **MUST** be resolved before marking a feature as complete.

### Tracking Temporary Attributes

When adding `#[allow(dead_code)]` or `#[allow(unused_imports)]`:

1. **Create a tracker file** documenting all attributes and when they should be removed
2. **Add removal tasks** to your implementation plan
3. **Set reminders** in task descriptions
4. **Verify removal** with zero-warning builds

Example tracker: `.kiro/specs/<feature-name>/ALLOW-ATTRIBUTES-TRACKER.md`

## Code Review Checklist

Before submitting code:
- [ ] No unused imports
- [ ] All public APIs documented
- [ ] Tests written for new functionality
- [ ] Module documentation updated
- [ ] Warnings reviewed and documented if intentional
- [ ] `cargo clippy` passes without new warnings

### ⚠️ Before Marking Feature Complete

**CRITICAL CHECKS**:
- [ ] All `#[allow(dead_code)]` attributes removed
- [ ] All `#[allow(unused_imports)]` attributes removed
- [ ] Zero warnings in build: `cargo build`
- [ ] Zero warnings in clippy: `cargo clippy`
- [ ] Tracker file updated to COMPLETE status (if exists)
- [ ] All tests passing: `cargo test`

## Error Handling

### Use Appropriate Error Types
```rust
// ✅ Good - specific error context
use anyhow::{Context, Result};

fn read_config(path: &Path) -> Result<Config> {
    std::fs::read_to_string(path)
        .context("Failed to read configuration file")?;
    // ...
}

// ❌ Bad - generic error handling
fn read_config(path: &Path) -> Result<Config> {
    std::fs::read_to_string(path)?;  // No context
    // ...
}
```

## Testing Standards

### Test Coverage
- Write tests for all public APIs
- Test both success and error cases
- Use descriptive test names
- Group related tests in modules

### Example
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_boilerplate() {
        // Arrange
        let config = Arc::new(DatasetConfig::default());
        let classifier = FileClassifier::new(config);
        
        // Act
        let result = classifier.classify_file(test_file);
        
        // Assert
        assert_eq!(result.file_type, FileType::Boilerplate);
    }
}
```

## Performance Considerations

### Avoid Unnecessary Allocations
```rust
// ✅ Good - borrow when possible
fn process_path(path: &str) -> String {
    path.to_lowercase()
}

// ❌ Bad - unnecessary clone
fn process_path(path: String) -> String {
    path.to_lowercase()
}
```

### Use Appropriate Data Structures
- `Vec` for sequential data
- `HashMap` for key-value lookups
- `HashSet` for unique collections
- `Arc` for shared ownership across threads

## Documentation Standards

### Function Documentation
```rust
/// Brief description of what the function does
///
/// More detailed explanation if needed.
///
/// # Arguments
///
/// * `param1` - Description of parameter
/// * `param2` - Description of parameter
///
/// # Returns
///
/// Description of return value
///
/// # Example
///
/// ```no_run
/// let result = my_function("input");
/// ```
pub fn my_function(param1: &str, param2: i32) -> Result<String> {
    // Implementation
}
```

## Common Pitfalls

### Windows: Missing Visual Studio Environment

**Problem**: Build fails with "cannot open input file 'kernel32.lib'"

**Solution**: Run from Visual Studio Developer PowerShell:
```powershell
& "C:\Program Files\Microsoft Visual Studio\2022\Community\Common7\Tools\Launch-VsDevShell.ps1" -Arch amd64
cargo build
```

### Linux/macOS: Missing Rust in PATH

**Problem**: "cargo: command not found"

**Solution**:
```bash
source ~/.cargo/env
# Or restart your terminal
```

### Linux: Missing Build Tools

**Problem**: "error: linker `cc` not found"

**Solution**:
```bash
# Ubuntu/Debian
sudo apt install build-essential

# Fedora/RHEL
sudo dnf install gcc
```

### macOS: Missing Xcode Tools

**Problem**: "xcrun: error: invalid active developer path"

**Solution**:
```bash
xcode-select --install
```

## Allow Attributes Tracker Pattern

### When to Create a Tracker

Create an `ALLOW-ATTRIBUTES-TRACKER.md` file when:
- Adding multiple `#[allow(dead_code)]` or `#[allow(unused_imports)]` attributes
- Building features incrementally over multiple tasks
- Need to track when attributes should be removed

### Tracker File Location

Place in the spec directory: `.kiro/specs/<feature-name>/ALLOW-ATTRIBUTES-TRACKER.md`

### Tracker File Contents

Include:
1. **Status indicator** (IN DEVELOPMENT, PHASE 1 COMPLETE, COMPLETE)
2. **List of all attributes** with file locations
3. **Removal conditions** (which task/milestone triggers removal)
4. **Verification commands** to confirm clean build
5. **Removal checklist** with phases
6. **Status history** tracking progress

### Example Tracker Structure

```markdown
# Allow Attributes Removal Tracker

## Current Status: 🟡 IN DEVELOPMENT

## Attributes to Remove

### Module: `src/module/file.rs`
- `#[allow(dead_code)]` on `MyStruct`
- **Remove When**: Task X complete
- **Why**: Will be used by Task X

## Removal Checklist
- [ ] Phase 1: Remove after Task X
- [ ] Phase 2: Remove after Task Y
- [ ] Verify zero warnings

## Quick Commands
\`\`\`bash
# Find all attributes
grep -r "#\[allow" src/module/

# Verify clean build
cargo build 2>&1 | grep warning
\`\`\`
```

## References

- **Build Instructions**: `automation/BUILD.md` - Environment setup for all platforms
- Project-specific warnings documentation: `.kiro/specs/dataset-builder/context/rust-warnings-fixes.md`
- Example tracker: `.kiro/specs/dataset-builder/ALLOW-ATTRIBUTES-TRACKER.md`
- Rust API Guidelines: https://rust-lang.github.io/api-guidelines/
- Clippy Lints: https://rust-lang.github.io/rust-clippy/master/

## Enforcement

These standards are enforced through:
1. Code review process
2. Automated checks in development workflow
3. Documentation in project context files
4. This steering rule for AI assistance
5. **Tracker files for temporary allow attributes**
