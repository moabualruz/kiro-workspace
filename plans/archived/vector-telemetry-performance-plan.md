---
name: vector-performance-telemetry
description: Align vector caching, fallback telemetry, and validation with v1.0 performance requirements.
---
# Plan

Deliver the remaining vector performance and resilience work by improving telemetry, caching instrumentation, and hybrid validation without touching the ONNX/Qdrant runtimes.

## Requirements
- F-1.3.8 (embedding caching during index builds)
- F-1.3.10 / F-1.3.16 (performance validation for embedding latency and fallback latency targets)
- F-1.3.12 (embedding quality monitoring and telemetry)
- F-1.3.18 (vector recall/latency tests to back 90% recall)

## Scope
- In: vector observability (cache hits/misses, latency snapshots), fallback PMI/ngram/total latency telemetry, unit/integration tests anchored in the fallback/hybrid pipeline.
- Out: actual Qdrant server tests, ONNX model downloads, API surface expansion beyond telemetry plumbing.

## Files and entry points
- `projects/ricecoder/crates/ricegrep/src/vector/observability.rs`
- `projects/ricecoder/crates/ricegrep/src/vector/embeddings.rs`
- `projects/ricecoder/crates/ricegrep/src/vector/fallback.rs`
- `projects/ricecoder/crates/ricegrep/src/vector/search.rs`
- `projects/ricecoder/crates/ricegrep/tests/integration.rs`

## Data model / API changes
- Extend `VectorTelemetrySnapshot` with cache metrics and expose new telemetry recording helpers for embedding generators.
- Expand `FallbackTelemetry` to include n-gram and total latency so rollup can check against the <50 ms SLA.

## Action items
[ ] Update `VectorTelemetry` to track cache hits/misses and publish them via `snapshot`.
[ ] Wire telemetry through `EmbeddingGenerator`/`ModelManager`, recording cache behavior alongside existing latency/error metrics.
[ ] Instrument `FallbackEngine` to measure PMI, n-gram, and total fallback latency, and expose those numbers on `FallbackResult`.
[ ] Add tests covering the new telemetry outputs (vector telemetry counters, fallback telemetry latencies, hybrid search telemetry state) and keep ONNX/Qdrant stubs out of unit tests.
[ ] Run `cargo test -p ricegrep` (unit/integration/performance) or the relevant subsets to validate the new coverage.

## Testing and validation
- `cargo test -p ricegrep` (units/integration/performance) after the telemetry changes and new tests land.

## Risks and edge cases
- Embedding caching telemetry additions must stay lightweight to avoid contention inside the ONNX-critical path.
- Measuring fallback latencies must not degrade scoring accuracy nor mutate the hits.

## Open questions
- Should telemetry expose any new APIs for downstream consumption, or stay internal (for now)?

## Status
- State: Completed (2025-12-21) – telemetry instrumentation, embedding caching tracking, fallback latency metrics, and the supporting tests landed.
- Notes: Plan archived in `plans/archived/` after completion so future runs skip this telemetry-focused effort.
