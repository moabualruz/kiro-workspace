# Implementation Notes — Feature: bm25-index-engine Tests

## Key Decisions
- Added a dedicated `tests/performance.rs` benchmark to measure median latency and throughput over a synthetic index, keeping the request from F-1.2.8 explicit in the assertions.
- Added integration-level validation in `tests/integration.rs` to exercise the chunking pipeline, lexical ingestion flow, and search query path end-to-end before committing, supporting the stability goals in design section 7.
- Added an error-path test that attempts to open a missing index path so that `LexicalError::Io` or `LexicalError::Tantivy` surfaces when files are missing, satisfying F-1.2.9’s structured error requirement.
- Locked `tantivy` to 0.25.0 so the resolver consistently installs the `zstd` 0.13.3 / `zstd-safe` 7.2.4 stack mandated by the hybrid index requirements, and documented the upgrade path for future readers.

## Challenges
- Ensuring the performance assertion was strong enough to reflect the `<2 ms` median target while remaining fast in a CI friendly test suite. The synthetic dataset keeps the cost low while still hitting the requirement.

## Testing
- Added a benchmark test that runs 64 queries against a 512-chunk index and asserts both median latency (< 2 ms) and throughput (> 400 qps).
- Added `tokio::test` integration cover for the full ingestion pipeline plus a synchronous test for the structured-error path.
- Reran `cargo test -p ricegrep` from `/mnt/f/work/kiro-workspace/projects/ricecoder` (default `CARGO_HOME`) after verifying `tantivy 0.25.0` / `zstd 0.13.3` dependencies to keep the verification loop aligned with the specification.
