# Feature Requirements — metadata-storage

## Parent Requirements

- Project Requirements: P-1.1 through P-1.12
- Milestone Requirements: M1-1.1 through M1-1.10

## Glossary

- **Feature_System**: The immutable metadata storage system implemented by this Feature.
- **Metadata_Table**: Memory-mapped binary table containing chunk metadata.
- **Chunk_ID**: Unique 64-bit identifier for each chunk.
- **Memory_Mapping**: Operating system feature for zero-copy file access.

## Feature Requirements

### F-1.4.1 Memory-Mapped Tables

THE Feature_System SHALL store chunk metadata in immutable, memory-mapped binary tables.

### F-1.4.2 O(1) Access

THE Feature_System SHALL provide O(1) lookup time for chunk metadata using direct offset calculations.

### F-1.4.3 Metadata Schema

THE Feature_System SHALL store for each chunk:
- chunk_id (u64)
- repository_id (u32)
- file_path (string offset)
- language_id (u16)
- start_line (u32)
- end_line (u32)
- token_count (u32)
- checksum (u64)

### F-1.4.4 Integrity Validation

THE Feature_System SHALL validate metadata table integrity using checksums on startup.

### F-1.4.5 Immutable Design

THE Feature_System SHALL ensure metadata tables are read-only during query operations.

### F-1.4.6 Startup Loading

THE Feature_System SHALL load all metadata tables into memory at system startup.

### F-1.4.7 Sub-Microsecond Latency

THE Feature_System SHALL achieve sub-microsecond latency for metadata lookups in typical workloads.

### F-1.4.8 Incremental Updates

THE Feature_System SHALL support adding new metadata entries without full table rebuilds.

### F-1.4.9 Error Handling

IF metadata tables are corrupted or incompatible, THEN THE Feature_System SHALL prevent system startup with clear error messages.

### F-1.4.10 Size Optimization

THE Feature_System SHALL use compact binary formats to minimize memory footprint.

### F-1.4.11 String Deduplication

THE Feature_System SHALL deduplicate file paths and other string fields to reduce memory usage.

### F-1.4.12 Version Compatibility

THE Feature_System SHALL include version metadata to detect and handle schema changes.

### F-1.4.13 Binary File Layout Implementation

THE Feature_System SHALL implement the memory-mapped binary layout:
- **chunks.map**: chunk_id → offset mappings for O(1) lookup
- **identifiers.bin**: deduplicated identifier tokens with length prefixes
- **offsets.bin**: text blob offsets for memory-mapped access
- **ranges.bin**: start/end line numbers without parsing overhead
- **path_table.bin**: deduplicated file paths with reference indexing

### F-1.4.14 Memory Layout Optimization

THE Feature_System SHALL use C-compatible structs for direct memory access and optimize alignment for cache efficiency.

### F-1.4.15 Deduplication Strategies

THE Feature_System SHALL implement string deduplication for file paths and identifiers to minimize memory footprint.

### F-1.4.16 Integrity Validation

THE Feature_System SHALL validate file integrity using checksums and refuse startup on corruption detection.

### F-1.4.17 Binary File Layout Implementation

THE Feature_System SHALL implement the complete memory-mapped binary layout:
- **chunks.map**: chunk_id → offset mappings for O(1) lookup (chunk_count * 40 bytes)
- **identifiers.bin**: deduplicated identifier tokens with length prefixes (token_count: u32 + utf8 bytes)
- **offsets.bin**: text blob offsets for memory-mapped access (offset starts/ends: u64)
- **ranges.bin**: start/end line numbers (start_line, end_line: u32)
- **path_table.bin**: deduplicated file paths (path_count: u32 + path_len: u16 + utf8 bytes)

### F-1.4.18 Memory Mapping Performance

THE Feature_System SHALL achieve sub-microsecond metadata access latency using direct offset calculations without SQL queries.

### F-1.4.19 Deduplication Optimization

THE Feature_System SHALL implement string deduplication for file paths and identifiers to minimize memory footprint.

### F-1.4.20 C-Compatible Binary Format

THE Feature_System SHALL use C-compatible structs (#[repr(C)]) for direct memory access and cache-efficient alignment.

### F-1.4.21 Incremental Metadata Updates

THE Feature_System SHALL support adding new metadata entries without full table rebuilds while maintaining immutability guarantees.
