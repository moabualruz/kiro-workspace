# Implementation Notes — Task 1.2 (Feature: hybrid-retrieval-and-ranking)

## Key Decisions

- Extended `HybridQueryEngine::search` to accept optional Qdrant filters so inline query filters and API filters can be honored before reranking lexical hits via the fallback engine.
- Built `SearchCoordinator` to unify lexical, vector, and fallback scoring: it converts enriched NLQ terms into hybrid searches, merges repository/language/file filters, and maps `FallbackHit`s into `SearchResult`s used by the API layer.

## Challenges

- Keeping the fallback telemetry meaningful while only having lexical hit metadata required creating a lightweight `ChunkMetadata` stub and deriving highlight tokens from expanded NLQ terms.

## Testing

- `cargo test -p ricegrep` (from `/mnt/f/work/kiro-workspace/projects/ricecoder` with default `CARGO_HOME`) now covers the hybrid search-engine tests plus the new NLQ/fallback regression suite (2025-12-21).
