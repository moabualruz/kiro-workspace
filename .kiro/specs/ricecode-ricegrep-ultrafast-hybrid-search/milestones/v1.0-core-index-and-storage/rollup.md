# Milestone Rollup: v1.0-core-index-and-storage

## Overall Progress: ~78% (core ingestion and lexical pieces coded; vector/metadata optimizations still in progress)

## Features Status

| Feature | Requirements | Design | Tasks | Overall | Blockers |
|---------|-------------|--------|-------|---------|----------|
| code-chunking-and-ingestion | 100% | 100% | 100% | 100% | None |
| bm25-index-engine | 100% | 100% | ~85% | ~88% | System test blocked by Axum 0.8 vs. tonic 0.12.3 / qdrant-client anchoring axum 0.7.9 |
| vector-index-and-embeddings | 100% | 100% | ~70% | ~74% | Performance/monitoring instrumentation and resilience tests pending |
| metadata-storage | 100% | 100% | ~45% | ~55% | O(1) lookup, incremental updates, and performance benchmarks remain to be implemented |

## Milestone Health: ⚠️ Implementation code exists, but integration verification is blocked until the Axum dependency tree can agree on 0.8; metadata/vector instrumentation still need completion.

## Risks
- `tonic 0.12.3` (and downstream consumers such as `ricecoder-monitoring` / `qdrant-client`) currently depends on `axum 0.7.9`, preventing the Axum 0.8 `Handler`/`Server` entry points from compiling; this blocks the `cargo test -p ricegrep` verification that triggers the benchmark/integration suites.
- Metadata lookup performance (Task 3.2/4) currently performs a linear scan, so it doesn't yet meet the sub-microsecond O(1) target.

## Dependencies
- See `dependencies.md` for Milestone-level dependencies.

## Timeline
- Start: TBD
- Target: TBD
- Updated: 2025-12-21

## Progress Notes
- code-chunking is production-ready (Task 1–7 completed with parsing, semantics, fallbacks, and tests).
- bm25 modules still compile and the feature has been wired into Axum/GQL, but the automated validation step fails until Axum 0.8 is aligned across the workspace (`projects/ricecoder/crates/ricegrep/src/api/gateway.rs` and `src/api/http.rs` show the modern router/handler usage that currently cannot coexist with `tonic`’s pin on Axum 0.7.9).
- Vector modules (`vector::embeddings`, `vector::batch`, `vector::qdrant`, and `vector::fallback`) already run inference, indexing, and fallback rescoring; remaining work centers on dedicated caches, monitoring signals, performance benchmarks, and resilience tests.
- Metadata storage already writes/reads the binary layout with checksum validation (`projects/ricecoder/crates/ricegrep/src/metadata/mod.rs`) but still lacks the direct offset lookup, incremental update, and benchmarking paths outlined in Tasks 3–8.
