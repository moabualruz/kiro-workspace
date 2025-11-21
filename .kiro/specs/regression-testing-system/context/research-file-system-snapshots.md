# Research Summary: File System Snapshot Strategies

## Design Sections Reviewed

- **Component 3: File System Snapshot Handler** - Capture and compare directory structures
- **Architecture**: Hybrid solution combining insta for value snapshots with custom file system handling
- **Data Models**: FileSystemSnapshot struct with SnapshotEntry enum (File, Directory)

## Requirements Reviewed

- **Requirement 2**: Snapshot Capture for Generated Files
  - Capture all file contents to snapshots
  - Capture complete directory structure
  - Preserve file metadata including permissions
  - Support selective file capture using glob patterns
  - Capture file hashes instead of contents for binary files

- **Requirement 24**: Binary File Handling
  - Capture file hashes for binary files
  - Compare binary files by hash
  - Report binary file changes clearly
  - Support excluding binary files from snapshots
  - Warn about large binary files

## Best Practices Researched

### 1. Directory Tree Capture Approaches

**Recursive Traversal Pattern**:

- Use `std::fs::read_dir()` for directory iteration
- Recursively process subdirectories
- Sort entries for consistent ordering (critical for snapshots)
- Handle permission errors gracefully with `?` operator

**Key Insight**: Consistent ordering is essential for snapshot comparison. Always sort entries by path before processing.

### 2. File Content Handling (Text vs. Binary)

**Text File Detection**:

- Check file extension against known text formats (rs, toml, md, txt, json, yaml, yml, js, ts)
- This is more reliable than checking for null bytes
- Allows capturing text file contents for inspection

**Binary File Handling**:

- Small binary files (< 1MB): Store as bytes or hash
- Large binary files (> 1MB): Store only SHA256 hash
- Hashing avoids snapshot bloat while maintaining integrity checking

**Source**: Stack Overflow and Rust documentation confirm SHA256 is standard for file integrity verification.

### 3. File Metadata Capture

**Metadata to Capture**:

- File size (always available via `metadata().len()`)
- Permissions (platform-specific, optional)
- Modification time (can be volatile, should normalize)

**Implementation Strategy**:

- Use `std::fs::metadata()` for file information
- Store size as u64 for accurate representation
- Permissions as Option<u32> for cross-platform compatibility

### 4. Binary File Hashing

**SHA256 Implementation**:

- Use `sha2` crate (already in dependencies)
- Implement `Digest` trait from `sha2`
- Stream large files to avoid memory issues
- Format hash as hex string for readability

**Code Pattern**:

```rust
use sha2::{Sha256, Digest};
let mut file = std::fs::File::open(path)?;
let mut hasher = Sha256::new();
std::io::copy(&mut file, &mut hasher)?;
let hash = format!("{:x}", hasher.finalize());
```

### 5. Error Handling

**Graceful Degradation**:

- Use `?` operator for Result propagation
- Handle permission errors without panicking
- Report errors clearly to user
- Continue processing other files on error

**Key Pattern**: Use `std::io::Error` for file system operations, convert to custom error type if needed.

### 6. Snapshot Serialization

**Format Strategy**:

- Use indentation to show directory hierarchy
- Include file sizes for context
- Show first 20 lines of text files
- Indicate binary content with `[binary content]`
- Show hashes for large files with `[hash: ...]`

**Readability**: Use emoji (📁 for directories, 📄 for files) for visual clarity in snapshots.

## Recommended Approach

1. **Recursive Directory Traversal**: Walk directory tree with sorted entries
2. **Smart File Detection**: Use extension-based text detection
3. **Tiered Binary Handling**:
   - Small binaries: Store bytes
   - Large binaries: Store SHA256 hash
   - Threshold: 1MB
4. **Metadata Preservation**: Capture size and optional permissions
5. **Readable Serialization**: Format with indentation, emoji, and line limits
6. **Error Resilience**: Gracefully handle permission errors

## Implementation Considerations

- **Performance**: Recursive traversal is O(n) where n is number of files
- **Memory**: Streaming file hashing avoids loading large files into memory
- **Consistency**: Sorting entries ensures deterministic snapshots
- **Compatibility**: Extension-based detection works across platforms

## Sources

- Rust std::fs documentation
- Stack Overflow: SHA256 file hashing in Rust
- Compile7.org: SHA-256 implementation guide
- Design document: Components 3, Data Models section

## Next Steps

Implement FileSystemSnapshot struct with:

1. Recursive capture_recursive() method
2. is_text_file() detection
3. hash_file() using sha2
4. to_snapshot_string() serialization
5. Unit tests for each component
