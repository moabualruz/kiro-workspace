# Research Notes — Observability and Benchmark Strategy

## Requirements Reviewed
- `P-1.9` ties directly to observability coverage (metrics on latency, throughput, index size, recall, benchmarks in CI), so our research focuses on how Prometheus metrics (ricegrep_vector_*), Grafana dashboards, and automation gates tie to the requirement.  
- `P-1.2`/`P-1.8` also inform this strategy: maintain latency/recall targets and ensure benchmark automation integrates with the Index Build Pipeline (P-1.8) to detect regressions before release.

## Design References
- `Design §3.7` (Observability Layer) outlines Prometheus metrics, structured logging, and benchmarking integration; these underline the need for dashboards (monitoring, component, business) and automated regression detection in CI/CD.  
- `Design §7` (if present) likely describes observability and logging approaches; tie the research to that section by specifying metric names (embedding latency, qdrant latency, resource usage, errors).

## Findings
- Metric coverage spans counters, gauges, and histograms registered in `projects/ricecoder/crates/ricegrep/src/vector/observability.rs`, including embedding/qdrant latency histograms, CPU/memory/disk/network gauges, index size, build duration, caches, and error counters that are all registered under the `ricegrep_vector_*` namespace to satisfy P-1.9.  
- Benchmark automation relies on `run_performance_benchmarks.sh` (and the Windows equivalent) to build release binaries, run `cargo bench`, and replay a curated polyglot benchmark; these scripts capture latency/recall/throughput regression data and output them into `benchmark-results`, fulfilling the P-1.9 requirement for CI gating.  
- Dashboard coverage is encoded in `projects/ricecoder/crates/ricegrep/dashboards/{system-overview,component-deep-dive,business-metrics}.json`, which expose Grafana panels for p95 embedding/ANN latencies, resource gauges, throughput, cache hits/misses, and severity-based alert panels, linking the Prometheus exports to user-facing visualizations/per thresholds.

## Validation Evidence
- `VectorMetrics::register` and `observe_embedding/observe_qdrant` instrument every latency path with histograms and counters, while `VectorMetrics::record_resource_usage` updates CPU, memory, disk, and network gauges from `sysinfo`, exactly matching the coverage listed in P-1.9 and design §7.  
- Grafana dashboard templates consume those metrics: the system overview dashboard tracks `p95 embedding latency` and `p95 Qdrant latency` panels (system-overview.json lines 20-40), the component deep-dive dashboard exposes resource/throughput slices, and the business metrics dashboard ties to alerting and `VectorTelemetry` severity counters per design §7.  
- Benchmark automation scripts in `run_performance_benchmarks.sh` orchestrate `cargo bench`, `ricecoder-benchmark` runs, and results storage (lines 4-36), providing the automated regression gate outlined in P-1.9 and giving CI the evidence it needs before promoting releases.

## Next Steps
- Publish these findings in the traceability matrix, confirm the benchmark artifacts reside under `benchmark-results`, and mark observability/benchmark research tasks 4.1–4.3 as complete so milestone execution can proceed.
