# Implementation Notes — Task 1.3 (Feature: metadata-storage)

## Implementation Plan (per SSD Phase 5)

1. **Binary layout design**
   - Define `MetadataHeader` and `ChunkRecord` structs with fixed-size Rust representations.
   - Use little-endian serialization to keep files portable and inspectable.
2. **Writer & integrity**
   - Build `MetadataWriter` that deduplicates file paths/languages into a string table and writes the header, table, and records.
   - Compute a SHA-256-based checksum (first 8 bytes) over the layout to satisfy `F-1.4.4` and `F-1.4.16`.
3. **Memory mapping & store**
   - Map files via `memmap2`, parse the header, validate lengths, verify checksum, and expose a `MetadataStore::get` API that returns `ChunkMetadataView`.
   - Provide helper decoding for string offsets so lookups stay O(1) per chunk.
4. **Error handling**
   - Wrap IO and integrity problems in `MetadataError`, expose descriptive diagnostics, and keep builder/store interfaces ergonomic.
5. **Testing**
   - Unit tests will exercise writer/reader round trips, checksum mismatch detection, and bad formats.
   - Integrations will plug the store into vector pipelines once metadata is built.

## Challenges to Monitor

- Ensuring the string table offsets stay within 4 GB (u32) when dealing with long paths.
- Delivering meaningful checksum errors during incremental updates.
- Keeping memmap layout consistent with the Rolling `MetadataHeader` spec (size/offset alignment).

## Testing Strategy

- Add `metadata::tests` verifying writer → store round trips, corrupted headers, and missing chunks.
- Use a temporary file via `tempfile::NamedTempFile` to simulate ingestion and map/unmap cycles.
