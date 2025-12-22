# Implementation Notes — Task 1.2 (Feature: vector-index-and-embeddings)

## Implementation Plan (per SSD Phase 5)

1. **Configuration + wiring**
   - Extend `EmbeddingConfig` to load from workspace config and expose runtime model switching hooks.
   - Add `VectorService` facade that wires chunk stream → embeddings → Qdrant → fallback artifacts so other crates only talk to one interface.
2. **Embedding + batching**
   - Implement streaming batcher that pulls chunks from the `ChunkProducer` channel, slices into batches of 8–32, and feeds them through the active `EmbeddingGenerator`.
   - Normalize vectors, enforce dimension checks, and push caching metrics required by F-1.3.8 / F-1.3.10.
3. **Qdrant indexer**
   - Flesh out collection creation (HNSW params, payload schema, sparse payload placeholder) plus upsert batching, retry/backoff, and health checks.
   - Implement semantic search entry points that wrap the Qdrant client so the fusion/ranking layer does not speak to the client directly.
4. **Fallback artifacts**
   - Persist PMI graphs + n-gram vectors to metadata files (aligned with metadata feature) and expose expansion / scoring APIs for the query orchestrator.
   - Emit telemetry for latency buckets as mandated by `hybrid-fallback-specification.md`.
5. **Error handling + resilience**
   - Define `VectorError` / `FallbackError` enums, wrap external errors, and provide retries for transient Qdrant/network/ONNX faults.
6. **Testing + benchmarks**
   - Add unit tests for tokenizer splitting, PMI graphs, batch planner, and similarity scoring.
   - Provide integration tests that mock Qdrant via the `qdrant-client` in-memory fixture to validate indexing + semantic search.

## Challenges to Monitor

- Balancing ONNX batch size vs. memory footprint when chunk size distribution spikes.
- Ensuring PMI graph + n-gram artifacts stay in sync with metadata updates (depends on Feature 1.4).
- WSL environment lacks write access to `$HOME/.cargo/git`; set `CARGO_HOME` override before running checks.

## Testing Strategy

- Unit tests live under `vector::embeddings` / `vector::fallback` covering tokenization, normalization, PMI math, and weight composition.
- Add async integration test `vector::pipeline::tests::roundtrip_index_and_search` that mocks chunk stream and asserts Qdrant payload content + fallback scoring.
- Bench harness under `benches/vector_embedding.rs` measuring batch throughput (target ≥ 400 chunks/s CPU-only) and ANN latency (< 3 ms median simulated via in-memory Qdrant).

## Work Completed — 2025-12-21

- Implemented the ONNX-backed `EmbeddingGenerator` with batch inference, tokenizer-driven padding, configurable tensor names, and normalization aligned to spec weights (Tasks 2.1 / 3.1).
- Rebuilt the Qdrant integration to provision HNSW collections (`m=32`, `ef_construct=256`, `ef_search=256`) and expose typed search responses for downstream fusion (Task 2.2).
- Introduced `FallbackArtifacts` + `FallbackEngine` to persist PMI graphs, identifier profiles, and n-gram vectors during ingestion; reranking now computes identifier/PMI/ngram scores with telemetry scaffolding.
- Updated the ingestion pipeline to process chunk batches, reuse cached embeddings, persist fallback artifacts, and write structured payload metadata for hybrid filtering.
- Added locking-aware `ModelManager::switch_model` plus `VectorPipeline::switch_embedding_model` so embedding models can change at runtime without rebuilding the pipeline (Task 2.3).
- Added `BatchProcessor` to concurrently embed chunks via `tokio::task::spawn_blocking`, enabling optimized batches of 8–32 samples with parallelism (Task 3.2).

## Follow-ups

- Flesh out `ModelManager` hot swapping (Task 2.3) and add asynchronous batch planner (Task 3.2) once GPU/CPU benchmarking data is available.
- Extend `VectorIndexer::search` consumers to integrate dense hits with lexical fusion plus fallback orchestrator.
