---
name: ops-monitoring-telemetry-plan
description: Add Prometheus-friendly metrics and alerting scaffolding for the hybrid search observability burst
---
# Plan

Add Prometheus instrumentation to the vector stack and expose the telemetry snapshots needed for the v1.2 operations/observability milestone so alerts, dashboards, and CI checks can rely on real numbers.

## Requirements
- M3-1.5 / M3-1.6: provide 100% observability coverage and <5-minute regression detection for latency/recall.
- M3-1.11 / F-3.2.1–F-3.2.4: export metrics in Prometheus format for query latency, throughput, resource usage, and health indicators (see the milestone requirements and v1.2 design sections 2‑4).
- F-3.2.13 / learning/knowledge-base/observability/rust/metrics-collection.md: prefer `prometheus` + `prometheus-client` idioms when instrumenting Rust components.

## Scope
- In: Vector telemetry counters/histograms, fallback persistence telemetry (PMI/ngram/identifier latency), Prometheus registry registration, and unit tests plus registry snapshot helpers.
- Out: Full dashboard/alert design or external dashboards (those live later under monitoring-metrics-and-alerting feature context).

## Files and entry points
- `projects/ricecoder/crates/ricegrep/src/vector/observability.rs` (register counters/hist, attach them to existing telemetry, expose snapshot/health helpers).
- `projects/ricecoder/crates/ricegrep/src/vector/qdrant.rs` + `vector/embeddings.rs` (ensure recording hooks call the enhanced telemetry and mark timing markers). 
- `plans/unblock-hybrid-core-plan.md` / `plans/archived/metadata-fallback-operations-plan.md` (track progress for the v1.0/v1.2 transition).

## Data model / API changes
- Introduce a `VectorMetrics` wrapper (Prometheus counters, histograms, gauges) that attaches to `VectorTelemetry` and can be registered with any `prometheus::Registry` for scraping.
- Add snapshot structs for alerting (embedding latency, cache-local metrics) that extend the telemetry snapshot used in fallback reporting.

## Action items
[x] Register Prometheus metrics (counters, histograms, gauges) inside `VectorTelemetry` and expose a `VectorMetrics::register(registry)` helper.
[x] Wire the new metrics into embedding/qdrant recorders and fallback instrumentation to capture PMI/ngram latency, cache behavior, and metadata load timings.
[x] Update telemetry snapshot helpers to include Prometheus-friendly stats and add unit tests that verify counter/hist increments.
[x] Introduce sysinfo-based resource sampling and gauges for CPU/memory/disk/network/index metrics, and document the updated collection helpers.
[x] Document the registry usage and telemetry exposure in the monitoring feature `context/` notes and update the ongoing plan/status entries.

## Status
- State: Completed – all telemetry wiring, resource sampling notes, and documentation updates are in place, plan moving to `plans/archived` for traceability.

## Testing and validation
- `cargo fmt -p ricegrep` 
- `cargo test -p ricegrep vector::observability` (unit tests for counters and registry registration).
- `cargo test -p ricegrep vector::fallback` to ensure fallback persistence tests still pass.

## Risks and edge cases
- Registering metrics multiple times across retries needs deduplication or will panic; centralize registration in a single helper and guard duplicates.
- Prometheus histogram bucket choices must balance resolution vs noise; choose buckets tuned to the <50ms telemetry target from the hybrid fallback spec.

## Open questions
- Will the HTTP server that scrapes metrics live inside ricegrep or upstream monitoring service? For now expose the registry and let the gateway hook it in later.
- Should alerting/CI use the serialized snapshots (PMI/NG persistence) or raw Prometheus counters? Starting with both ensures coverage.
