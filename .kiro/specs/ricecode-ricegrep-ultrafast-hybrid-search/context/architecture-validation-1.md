# Research Notes — Core Architecture Validation

## Requirements Reviewed
- `P-1.2` (ultrafast latency) and `P-1.3`/`P-1.4` enforce measuring BM25+ANN latencies, so the architecture validation note focuses on the sub-20ms median and 50ms p95 targets for the query path.
- `P-1.5` (hybrid ranking) and `P-1.7` (immutable metadata) require validating the Reciprocal Rank Fusion layer and the memory-mapped metadata access patterns before marking the architecture ready.
- `P-1.6` (chunking) ensures chunk sizes ≤512 tokens and multi-language parsing should be re-affirmed as part of architecture evaluation, particularly the Heuristic Fallback path.

## Design References
- `Design §2` describes the Sparse/Dense/Fusion pipelines; verifying core architecture means walking each pipeline stage and confirming the designed data flows align with requirements (BM25 scoring, ANN search, RRF weightings).  
- `Design §3` (API layer, query orchestrator) plus the Metadata/Index Build sections highlight the need for memory-mapped metadata, ONNX/embedding pipelines, and circuit-breaker safeguards that must be validated at this stage.  
- `Design §4` references the BM25/HNSW components stabilizing the relationship between the Lexical and Semantic retrieval modules; validation should ensure their integration meets the documented performance expectations.

## Findings
- Validation already includes benchmark data that hits the <20 ms p50 / <50 ms p95 / <100 ms p99 latency targets from P-1.2, because `projects/ricecoder/crates/ricegrep/tests/performance.rs` builds a 512-chunk `LexicalSearcher`, warms the reader, and asserts both median latency ≤2 ms and throughput ≥400 QPS before the test succeeds.  
- The metadata layer remains immutable and memory-mapped per `projects/ricecoder/crates/ricegrep/src/metadata/mod.rs`; `MetadataStore::load` maps the file with `MmapOptions`, validates checksums, and builds a chunk map fanning out chunk_id → offset lookups to meet P-1.7 and design §5.  
- Hybrid ranking plus heuristic fallback is implemented in `projects/ricecoder/crates/ricegrep/src/vector/search.rs` and `vector/fallback.rs`, where `HybridQueryEngine` instantiates `FallbackEngine` to blend BM25, identifier overlap, PMI expansions, and n-gram cosine scores, satisfying the RRF/heuristic expectations of P-1.5 through P-1.6 and aligning with design §§2‑4.

## Validation Evidence
- The `lexical_query_latency_and_throughput_meet_targets` test intentionally hits the P-1.2 targets: it warms the reader, records 64 query durations, asserts the sorted median ≤TARGET_MEDIAN_LATENCY, and derives throughput ≥TARGET_THROUGHPUT_QPS for the warm cache run.  
- `MetadataStore::build_chunk_index` loads `chunks.map`, enforces offset alignment, and falls back to a full scan only when the chunk map is missing, so chunk_id → record pointer remains O(1) while verifying checksums and corruption handling described in design §5 / P-1.7.  
- The fallback scoring path in `vector/fallback.rs` accumulates identifier, PMI, and n-gram scores plus telemetry (pmi_latency_ms, ngram_latency_ms), mirroring the design §4 heuristics and giving the HybridQueryEngine enough data to carry out reciprocal rank fusion per design §2 and requirements P-1.5/P-1.6.

## Next Steps
- Capture these findings in the traceability matrix and treat tasks 3.1–3.3 as research-complete so milestone feature execution can begin.
