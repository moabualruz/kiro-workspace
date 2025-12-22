# Implementation Notes — Task 1.2 (Feature: monitoring-metrics-and-alerting)

## Key Decisions

- Introduced `VectorMetrics` as the Prometheus registry guard for the vector stack, exposing counters (requests, cache hits/misses, errors) and histograms (embedding and Qdrant latency) while respecting the `ricegrep_vector_*` namespace/subsystem naming from the observability steering.
- Hooked the new metrics into `VectorTelemetry` via `attach_metrics`, so every embedding batch, Qdrant call, cache event, and error now updates both the existing atomic snapshot state and the Prometheus counters/histograms.
- `VectorMetrics::register` now registers each collector with customizable buckets (0.5ms–1s span) and exposes the `attach_metrics` entry point for future HTTP exporters.
- Added `sysinfo`-backed resource sampling and new gauges for CPU/memory/disk/network/index health, so system metrics referenced in F-3.2.3/F-3.2.4 flow through the same Prometheus namespace.
- Gave the API gateway ownership of the `Registry`, `VectorMetrics`, and `SystemResourceSampler` so `/metrics` refreshes the sampler, updates gauges, reuses the registry snapshot, and serves the text payload that Prometheus scrapes.
- Lexical ingestion steps now accept `VectorTelemetry` via `with_telemetry`, compute the index directory size with `walkdir`, and call `VectorTelemetry::record_index_stats` so index size/duration appear in both the atomic snapshot and Prometheus gauges.
- Added an `AlertManager` powered by new alert rules (`HighEmbeddingLatency`, `HighCpuUsage`, etc.), wired into `VectorTelemetry` snapshots so `/alerts` and `/health` surface summary states while stub notifiers/remediation handlers log email/Slack/PagerDuty-style output and simulated circuit breaker/restart actions.

## Challenges

- Coordinating `CounterVec` label access from a shared `&self` required `get_metric_with_label_values`, keeping the label set limited to `kind` so cardinality stays bounded.

## Testing

- `cargo test -p ricegrep vector::observability --manifest-path projects/ricecoder/crates/ricegrep/Cargo.toml` verifies both the legacy telemetry snapshot and the new Prometheus helpers, ensuring registry metrics exist and counters/histograms increment as expected.
- The same test suite now also validates resource gauges, index statistics, and the `SystemResourceSampler` helper so the new sysinfo-based instrumentation stays reliable.
- The lexical integration test now wires `VectorTelemetry` through the pipeline so its snapshot confirms index size and build duration were recorded via the new helper.
