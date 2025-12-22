# Plan: Unblock Ultrafast Hybrid Search Implementation

1. Verified and documented that Axum 0.8 / headers-core blockers are resolved (`cargo test -p ricegrep` now passes), so the REST/GraphQL + hybrid stack can continue building atop an aligned dependency tree.
2. Close out the remaining v1.0 feature work:
   - Metadata storage: deliver chunk maps, supplemental binary tables, and incremental delta append support so chunk_id lookups are O(1) and new entries can be added without rebuilding tables (F-1.4.* trace).
   - Vector/ANN telemetry & resilience (next focus): finish instrumentation, caching, and health checks so the v1.0 milestone can drop its ⚠️ status in `rollup.md`.
3. Prepare v1.2 operations/observability execution (define implementation order, gather required artifacts, and coordinate metrics/benchmark integrations) once M1/M2 dependencies are stable.

Plan stored per plan persistence requirements.

## Status
- State: In progress – metadata store & vector telemetry components done for v1.0, and the v1.2 operations/observability burst now builds on the new Prometheus hooks.
- Notes: Keep plan active until remaining metadata validation, fallback persistence, and operations telemetry complete; SearchCoordinator metadata enrichment and PMI/ngram persistence remain stable for the next monitoring rollout.
