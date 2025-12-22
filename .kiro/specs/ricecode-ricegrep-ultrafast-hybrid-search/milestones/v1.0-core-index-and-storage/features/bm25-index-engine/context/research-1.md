# Research Notes — Task 1.1 (Feature: bm25-index-engine)

## Design Sections Reviewed

- Project design sections 1–4.
- Milestone design overview for this Feature.

### Requirements Reviewed

- Project requirements P-1.1 through P-1.10.
- Milestone requirements M1-1.1 through M1-1.3.
- Feature requirement F-1.2.1.

## External Research Summary

### Tantivy configuration
- Use Tantivy 0.21 in “create_in_dir” mode so the index is persisted as mmap-able segments, fulfilling the memory-mapped read-path requirement (P‑1.7).  
- Define three text fields (`identifier_terms`, `comment_terms`, `code_terms`) plus stored metadata fields (`chunk_id`, `file_path`, `language`). Each text field uses `TextFieldIndexing::default().set_index_option(WithFreqsAndPositions)` to enable BM25 scoring, and we apply field boosts via `QueryParser::set_field_boost` (3.0 / 2.0 / 1.0) to align with identifier weighting rules in the hybrid spec.

### Index writer behavior
- Tantivy writers default to 8 MB buffers; for 10 M chunks we should raise this (e.g., 256 MB) and commit in batches to avoid OOM while still keeping ingestion throughput high.  
- Index commits produce immutable segment files that Tantivy memory-maps when opening a reader, so runtime queries stay lock-free and satisfy the sub-10 ms lexical latency goal.

### Query parser strategy
- Use `QueryParser::for_index` with our three fields + `chunk_id` as a default filter.  
- Apply field boosts rather than manual `BoostQuery` per term to keep parsing simple while still satisfying F‑1.2.12 weighting rules.  
- For phrase searches, Tantivy’s default parser already supports quoted strings; we’ll expose that path directly.

### Metadata access
- Store `chunk_id` as `u64` (using `i64` field) and `file_path`/`language` as stored text so downstream features can hydrate metadata quickly.  
- Provide helper conversions to `ChunkMetadata` by looking up the doc’s stored fields, which keeps BM25 search results traceable to the chunk stream.

### Error handling / observability
- Wrap Tantivy errors with `thiserror` for consistent propagation to higher layers.  
- Log commit/merge timings and writer buffer flush metrics so v1.2 performance benchmarking can incorporate lexical index health.

## Dependency Upgrade Research (2025-12-21)

### Requirements Reviewed
- F-1.2.11 (Tantivy integration) to ensure the selected library version matches the lexical engine requirements.
- F-1.2.12 (Weighted field indexing) to confirm field boosts remain supported after the dependency update.

### Design Sections Reviewed
- Design sections 2–4 for the BM25 engine architecture, schema, and query processor dependencies.

### Learning References
- `learning/knowledge-base/specification-driven-development/spec-workflow-guide.md` guided how to document dependency changes inside the feature's context so traceability stays intact.

### Findings
- `Cargo.lock` already reports `tantivy 0.25.0`, `zstd 0.13.3`, and `zstd-safe 7.2.4`, satisfying the requested minima; updating `Cargo.toml` to pin `tantivy = "0.25.0"` preserves that alignment while letting the resolver keep the desired zstd stack.
- `zstd-sys 2.0.16+zstd.1.5.7` brings the native compression library up to date; this crate pulls in `cc` and `pkg-config`, so the build environment must still provide those tools for cross-platform compatibility (noted as a risk).
- Leaving `zstd-safe` at 7.2.4 also keeps the feature set that `tantivy` expects and avoids downgrading or removing the compression pipeline that yields the `<2 ms` lexicon latency targets.
