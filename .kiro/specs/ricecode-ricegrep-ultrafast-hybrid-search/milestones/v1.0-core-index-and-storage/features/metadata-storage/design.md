# Feature Design — metadata-storage

## Overview

This feature implements immutable memory-mapped metadata storage for O(1) chunk metadata access. It stores chunk metadata in compact binary tables that are loaded at startup and accessed via direct memory offsets, eliminating database queries from the query path.

## Architecture

The metadata storage uses a memory-mapped file architecture:

```
Metadata Writer → Binary Table → Memory Mapping → Query Processor → Metadata Records
```

### Key Components
- **MetadataWriter**: Serializes metadata to binary format
- **MemoryMapper**: Manages memory-mapped file access
- **MetadataStore**: Provides O(1) lookup interface
- **IntegrityValidator**: Ensures data consistency and checksums

## Components

### MetadataWriter
```rust
pub struct MetadataWriter {
    buffer: Vec<u8>,
    entries: Vec<MetadataEntry>,
    string_table: StringTable,
}

impl MetadataWriter {
    pub fn add_chunk(&mut self, chunk: &Chunk) -> Result<(), MetadataError> {
        // Serialize chunk metadata
        // Add to string table for deduplication
        // Update internal structures
    }

    pub fn finalize(&self, path: &Path) -> Result<(), MetadataError> {
        // Write binary format to file
        // Include header with version and checksums
        // Create memory-mappable structure
    }
}
```

### MemoryMapper
```rust
pub struct MemoryMapper {
    mapping: memmap2::Mmap,
    header: MetadataHeader,
    string_table_offset: usize,
    entries_offset: usize,
}

impl MemoryMapper {
    pub fn load(path: &Path) -> Result<Self, MetadataError> {
        // Memory map the file
        // Parse header and validate integrity
        // Set up offset calculations
    }

    fn get_entry(&self, chunk_id: u64) -> Result<&MetadataEntry, MetadataError> {
        // Calculate direct offset
        // Return reference to memory-mapped data
    }
}
```

### MetadataStore
```rust
pub struct MetadataStore {
    mapper: MemoryMapper,
    index: HashMap<u64, usize>, // chunk_id -> offset
}

impl MetadataStore {
    pub fn load(path: &Path) -> Result<Self, MetadataError> {
        let mapper = MemoryMapper::load(path)?;
        let index = Self::build_index(&mapper)?;

        Ok(Self { mapper, index })
    }

    pub fn get_metadata(&self, chunk_id: u64) -> Result<&ChunkMetadata, MetadataError> {
        // O(1) lookup via precomputed index
        // Return memory-mapped reference
    }
}
```

### IntegrityValidator
```rust
pub struct IntegrityValidator;

impl IntegrityValidator {
    pub fn validate_file(path: &Path) -> Result<(), ValidationError> {
        // Check file header and version
        // Validate checksums
        // Verify data structure integrity
    }

    pub fn validate_entry(&self, entry: &MetadataEntry) -> Result<(), ValidationError> {
        // Validate field ranges and consistency
        // Check string table references
    }
}
```

## Interfaces

### Core Interface
```rust
#[async_trait]
pub trait MetadataStoreTrait: Send + Sync {
    fn get_metadata(&self, chunk_id: u64) -> Result<&ChunkMetadata, MetadataError>;
    fn validate_integrity(&self) -> Result<(), MetadataError>;
    fn get_stats(&self) -> MetadataStats;
}

#[async_trait]
pub trait MetadataWriterTrait: Send + Sync {
    async fn add_chunk(&mut self, chunk: &Chunk) -> Result<(), MetadataError>;
    async fn finalize(&self, path: &Path) -> Result<(), MetadataError>;
}
```

### Configuration Interface
```rust
#[derive(Serialize, Deserialize)]
pub struct MetadataConfig {
    pub max_memory_mb: usize,
    pub enable_compression: bool,
    pub validate_on_load: bool,
    pub string_deduplication: bool,
}
```

## Data Models

### Core Data Structures
```rust
#[derive(Debug)]
#[repr(C)]  // Ensure C-compatible layout for memory mapping
pub struct ChunkMetadata {
    pub chunk_id: u64,
    pub repository_id: u32,
    pub file_path_offset: u32,    // Offset into string table
    pub language_id: u16,
    pub start_line: u32,
    pub end_line: u32,
    pub token_count: u32,
    pub checksum: u64,
}

#[derive(Debug)]
#[repr(C)]
pub struct MetadataHeader {
    pub version: u32,
    pub entry_count: u64,
    pub string_table_size: u64,
    pub checksum: u64,
    pub created_at: u64,
}

#[derive(Debug)]
pub struct StringTable {
    pub data: Vec<u8>,
    pub offsets: Vec<u32>,
}

#[derive(Debug)]
pub struct MetadataStats {
    pub total_chunks: u64,
    pub total_memory: usize,
    pub avg_chunk_size: f64,
    pub string_table_size: usize,
}
```

### Binary File Format
```rust
// File layout for memory mapping
// +-------------------+
// | MetadataHeader    |  <- Fixed size header
// +-------------------+
// | String Table      |  <- Deduplicated strings
// +-------------------+
// | Metadata Entries  |  <- Array of ChunkMetadata
// +-------------------+
```

## Error Handling

### Error Types
```rust
#[derive(Error, Debug)]
pub enum MetadataError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Memory mapping failed: {0}")]
    Mapping(String),
    #[error("Integrity check failed: {0}")]
    Integrity(String),
    #[error("Version mismatch: expected {expected}, got {actual}")]
    VersionMismatch { expected: u32, actual: u32 },
    #[error("Chunk not found: {0}")]
    ChunkNotFound(u64),
}
```

### Recovery Strategies
- File corruption: Automatic rebuild from source data
- Memory mapping failures: Fallback to heap allocation
- Version mismatches: Migration or error with clear message
- Missing chunks: Return appropriate error for query layer handling

## Performance Optimizations

### Memory Mapping
- Zero-copy access to metadata
- OS-level caching for frequently accessed data
- Lazy loading of string table sections

### Data Layout
- C-compatible structs for direct memory access
- String deduplication to reduce memory footprint
- Precomputed indexes for O(1) lookups

### Compression
- Optional compression for string tables
- Variable-length encoding for integers
- Alignment optimization for cache efficiency

## Testing Strategy

### Unit Tests
- Memory mapping and offset calculations
- Binary serialization/deserialization
- Integrity validation and checksums
- Error handling edge cases

### Integration Tests
- End-to-end metadata pipeline
- Memory usage and performance validation
- File corruption recovery
- Large dataset handling

### Performance Benchmarks
- Lookup latency: <1μs median for metadata access
- Memory usage: Efficient storage with deduplication
- Load time: Fast startup with integrity validation

## Deployment Considerations

### File Management
- Atomic file updates with temporary files
- Backup and versioning support
- Incremental updates without full rebuild

### Memory Management
- Configurable memory limits
- Memory-mapped file size validation
- Cleanup on process termination

### Monitoring
- Memory usage tracking
- Access pattern statistics
- Integrity check timing
- Error rate monitoring
