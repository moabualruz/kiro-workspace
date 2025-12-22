---
name: metadata-fallback-operations-plan
description: Integrate metadata lookups and persist fallback artifacts while sketching the v1.2 observability burst
---
# Plan

Tie the metadata store into the hybrid search flow, persist the PMI/NG controller so fallback artifacts survive restarts, and lay groundwork for the upcoming operations/observability phase in the v1.2 milestone.

## Requirements
- F-1.4.2/F-1.4.7: metadata store must deliver O(1) lookups and sub-microsecond access for chunk metadata.
- F-1.3.14–F-1.3.16: fallback semantics expect PMI/n-gram artifacts with latency telemetry.
- M1-1.5/M3-1.5/M3-1.6: operational readiness includes observability and instrumentation for latency/quality.

## Scope
- In: SearchCoordinator metadata enrichment, metadata writer/store tests, fallback artifact persistence APIs, status/plan updates.
- Out: Full admin tooling or Prometheus dashboard implementation (saved for later v1.2 work).

## Files and entry points
- `search/coordinator.rs` (metadata enrichment logic).
- `metadata/mod.rs` (ChunkMetadataView conversion helpers).
- `vector/fallback.rs` (PMI/ngram persistence API).
- `status.md` for v1.0/v1.2 features and `plans/unblock-hybrid-core-plan.md`.

## Data model / API changes
- Convert `ChunkMetadataView` → `ChunkMetadata` once per hit and expose persistence helpers.
- Serialize PMI counts + n-gram vectors/identifier profiles into JSON summaries for reload.

## Action items
- [x] Add metadata store dependency to `SearchCoordinator` and convert fallback hits into full `ChunkMetadata` by defaulting to stored values when available.
- [x] Expand metadata helper coverage with unit tests that write a metadata file via `MetadataWriter`, load it, and verify fallback hits are enriched.
- [x] Implement persistence helpers on `FallbackArtifacts`/`PmiGraph` that dump `pmi_graph.json`, `ngrams.json`, and `identifiers.json` and reload them on startup.
- [x] Add regression tests proving persistence/restore works and measure fallback score components after reload.
- [x] Update `status.md` entries and `plans/unblock-hybrid-core-plan.md` to describe the current progress boundary and next operations burst.

## Status
- State: Completed – metadata enrichment, persistence, and fallback artifacts are stable; plan archived in `plans/archived/metadata-fallback-operations-plan.md`.

## Testing and validation
- `cargo fmt -p ricegrep` & `cargo fmt` to keep config in sync.
- `cargo test -p ricegrep` to exercise metadata/fallback tests.

## Risks and edge cases
- Metadata load failures must fall back to Qdrant payloads without crashing the API layer.
- PMI persistence may grow large; ensure serialization remains performant and includes only normalized data.

## Open questions
- When is the metadata file written during ingestion (baseline + incremental)?
- How will the operations/observability phase surface these metrics (Prometheus counters, dashboards)?
