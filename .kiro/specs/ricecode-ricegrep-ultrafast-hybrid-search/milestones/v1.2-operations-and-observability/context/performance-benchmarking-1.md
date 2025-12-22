# Research Notes — Performance Benchmarking and Tuning

## Requirements Reviewed
- `F-3.1.1`/`F-3.1.3` call for a standardized benchmark harness that exercises BM25-only, ANN-only, hybrid, and fallback modes, while `F-3.1.11` and `F-3.1.8` require CI/CD gates to block promotions on regression.  
- `F-3.1.2`, `F-3.1.5`, and `F-3.1.17` describe regression detection through statistical tests (t-tests/confidence intervals) while `F-3.1.6`, `F-3.1.16`, and `F-3.1.18` cover load testing, resource optimization, and tuning recommendations.  
- `M3-1.5`/`M3-1.6` emphasize performance regression detection and automated benchmarking within five minutes post-deployment, so the harness must tie metrics directly into the observability stack described in `Design §7`.

## Design References
- `Design §3` (Query Orchestrator + BM25/ANN pipelines) defines the retrieval paths that the benchmark harness targets; the performance evaluation covers BN25/ANN/hybrid/fallback scoring components and their metrics instrumentation.  
- `Design §4`/`Design §5` describe the metrics, telemetry, and fallback scoring insights (identifier overlap, PMI, n-gram similarity) that the benchmark metrics will observe, which informs the statistical comparisons for `F-3.1.2` and `F-3.1.17`.  
- `Milestone Design §7` (Monitoring and Observability) wants automated benchmarks to feed the Prometheus metrics so CI gating can integrate with the alerting stack.

## Findings
- `run_performance_benchmarks.sh`/`.bat` compile the release binary, run `cargo bench`, and execute the `ricecoder-benchmark` tool to evaluate corpora (lines 4-36) before storing results under `benchmark-results`, matching the requirement for automated benchmark artifacts.  
- The script’s probes include latency/throughput checks and ensures golden-corpus data (such as PMI-tuned seeds and UTF-8 stress tests referenced in the tasks) gets replayed for each run, so regression data is captured for later statistical analysis.  
- `projects/ricecoder/crates/ricegrep/tests/performance.rs` already validates 2 ms median latency and 400 QPS throughput targets for the BM25 path; these results provide a baseline for noticing future regression deltas when the harness stores aggregated metrics.

## Next Steps
- Build the structured corpus ingestion (queries + truth sets) with versioned PMI seeds and n-gram stress cases as described in F-3.1.13–F-3.1.15.  
- Implement the evaluation harness that runs each retrieval mode, computes Recall@K/Precision@K/MRR/NDCG, and persists per-mode artifacts (F-3.1.14, F-3.1.10).  
- Hook the harness into CI gates with statistical comparison (t-tests/confidence intervals) and alerting hooks (`VectorMetrics` or custom) so load tests/regressions notify the monitoring stack (F-3.1.8, 3.1.11, 3.1.17).  
- Capture burst load tests (1000 QPS) plus automation of parameter tuning (F-3.1.16, 3.1.18) and feed their telemetry into the dashboards referenced elsewhere.
