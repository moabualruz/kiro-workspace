# Research Notes — Task 1.1 (Feature: vector-index-and-embeddings)

## Design Sections Reviewed

- Project design sections 1–4.
- Milestone design overview for this Feature.

## Requirements Reviewed

- Project requirements P-1.1 through P-1.10.
- Milestone requirements M1-1.1 through M1-1.3.
- Feature requirement F-1.3.1.

## External Research Summary

### Embedding models + ONNX runtime
- Use ONNX Runtime 1.16 with execution providers (CPU first, optional CUDA later). The models listed in the spec—VoyageCode3, CodeSage Large V2, Jina Code Embeddings—expose 256‑2048 dims; we’ll normalize vectors and store dimension metadata per chunk so model switching remains safe.
- Tokenization: leverage each model’s tokenizer via `tokenizers` crate; enforce 512-token max to stay compatible with chunking constraints. Batch sizes: start with 16 (default) and adapt via benchmarking (requirement F‑1.3.3).

### Qdrant / HNSW configuration
- Each repository/language shard gets its own Qdrant collection with `M=32`, `ef_construct=256`, `ef_search=256` to hit recall‑at‑100 target. Payload schema stores `chunk_id`, `file_path`, `language`, `start_line`, `end_line`, `token_count`.
- Use hybrid sparse+dense queries later by attaching sparse payloads (identifier tf-idf). For ingestion speed, buffer embeddings and use `upsert_points` in batches.

### Fallback semantics
- Build PMI graphs incrementally from chunk identifier tokens: maintain `cooccurrences` and `marginals` maps, compute PMI only for positive associations as described in spec §11.2.
- Generate trigram/quadgram vectors using Unicode-aware sliding windows; store them in metadata so fallback reranking is O(1) for query vectors.
- Default fallback weights from spec (γ₁=1.0, γ₂=0.5, γ₃=0.35, γ₄=0.3) will be configurable for benchmarking adjustments.

### Caching + observability
- Cache embeddings per chunk in RocksDB/tempfile to avoid recomputation during rebuilds (F‑1.3.8). Provide metrics for embedding throughput, Qdrant latency, PMI expansion latency, and fallback hit quality so v1.2 benchmarking can enforce thresholds.
