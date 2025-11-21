# Research: File Snapshot Macro Patterns

## Design Sections Reviewed

- **Component 1: Snapshot Test API** - Provides ergonomic macros for snapshot assertions
  - Key insight: Macros should be simple, re-export insta functionality, and provide custom helpers
  - Pattern: Use `#[macro_export]` for public macros, keep implementation minimal
  - Integration: Macros should work seamlessly with insta's `assert_snapshot!`

## Requirements Reviewed

- **Requirement 2: Snapshot Capture for Generated Files**
  - WHEN a test generates files, THE Test Runner SHALL capture all file contents to snapshots
  - WHEN a test generates directories, THE Test Runner SHALL capture the complete directory structure
  - THE Test Runner SHALL preserve file metadata including permissions where relevant
  - THE Test Runner SHALL support selective file capture using glob patterns
  - WHERE binary files are generated, THE Test Runner SHALL capture file hashes instead of contents

- **Requirement 7: Volatile Data Normalization**
  - THE System SHALL apply normalization to stdout, stderr, and file contents
  - THE System SHALL use redaction syntax compatible with `insta`

## Best Practices Researched

### Macro Design Patterns in Rust

1. **Macro Ergonomics**
   - Macros should have simple, intuitive syntax
   - Use `$name:expr` for expressions, `$path:expr` for paths
   - Support multiple invocation patterns (with/without normalization)
   - Provide clear error messages when used incorrectly

2. **Integration with insta**
   - `insta::assert_snapshot!` is the core macro to build upon
   - `insta::Settings` provides configuration for filters and redactions
   - Filters can be applied via `settings.add_filter(pattern, replacement)`
   - Settings are scoped via `settings.bind(closure)`

3. **File System Snapshot Patterns**
   - Use `FileSystemSnapshot::capture()` to capture directory trees
   - Call `to_snapshot_string()` to serialize for snapshot comparison
   - Apply normalization to file paths before snapshotting
   - Handle errors gracefully (file read failures, permission issues)

### Macro Implementation Patterns

From existing `snapshot.rs`:

- Re-export `insta::assert_snapshot` and `insta::Settings` for public use
- Provide `CommandOutput` struct for CLI output formatting
- Use `#[cfg(any(test, feature = "testing"))]` to conditionally compile testing code
- Provide stub implementations when testing feature is not enabled

### File Snapshot Macro Patterns

1. **assert_file_snapshot! macro**
   - Read file contents using `std::fs::read_to_string()`
   - Apply normalization to file contents
   - Call `assert_snapshot!` with normalized contents
   - Handle file read errors with clear messages

2. **assert_dir_snapshot! macro**
   - Use `FileSystemSnapshot::capture()` to capture directory
   - Call `to_snapshot_string()` to serialize
   - Apply normalization to paths in the output
   - Call `assert_snapshot!` with serialized output

3. **Normalization Integration**
   - Use `Normalizer::new()` to get default normalization rules
   - Apply normalization before passing to `assert_snapshot!`
   - Support custom normalization rules per test
   - Preserve readability of snapshots

## Recommended Approach

### Macro Design

1. **assert_file_snapshot!(name, path)** - Simple file snapshot
   - Read file at path
   - Apply default normalization
   - Call `assert_snapshot!(name, content)`

2. **assert_dir_snapshot!(name, dir_path)** - Directory snapshot
   - Capture directory with `FileSystemSnapshot::capture()`
   - Serialize with `to_snapshot_string()`
   - Apply normalization to paths
   - Call `assert_snapshot!(name, snapshot_str)`

3. **with_file_normalization!(normalizer, { ... })** - Custom normalization
   - Apply custom normalization rules
   - Bind insta settings with filters
   - Execute closure with settings applied

### Implementation Strategy

1. Add macros to `src/testing/snapshot.rs`
2. Use `#[macro_export]` for public macros
3. Leverage existing `FileSystemSnapshot` and `Normalizer`
4. Keep macros simple and focused
5. Provide clear error messages
6. Support both simple and advanced use cases

## Implementation Considerations

1. **Error Handling**
   - File read errors should be clear and actionable
   - Directory capture errors should indicate which path failed
   - Normalization errors should show the problematic pattern

2. **Performance**
   - Avoid unnecessary file reads
   - Cache normalization rules where possible
   - Lazy-load file contents only when needed

3. **Usability**
   - Macros should feel natural to use
   - Support common patterns without boilerplate
   - Provide sensible defaults

4. **Testing**
   - Test macros with real files and directories
   - Test normalization integration
   - Test error cases (missing files, permission errors)

## Gaps or Concerns

1. **Macro Invocation Patterns**
   - Need to decide on syntax for optional normalization
   - Should support both `assert_file_snapshot!(name, path)` and `assert_file_snapshot!(name, path, normalizer)`

2. **Path Handling**
   - Need to handle both absolute and relative paths
   - Should normalize paths in snapshots for cross-platform compatibility

3. **Integration with E2ETestWorkspace**
   - Macros should work well with workspace-based tests
   - Need to ensure paths are relative to workspace root

## Sources

- Rust Macro Documentation: <https://doc.rust-lang.org/reference/macros-by-example.html>
- insta Crate Documentation: <https://insta.rs/>
- Existing `snapshot.rs` implementation in automation/src/testing/
- Existing `fs_snapshot.rs` implementation in automation/src/testing/
- Existing `normalization.rs` implementation in automation/src/testing/
