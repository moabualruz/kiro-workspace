# Research Notes — Monitoring Metrics and Alerting

## Requirements Reviewed
- `F-3.2.1`–`F-3.2.4` specify Prometheus metrics for latency, throughput, error rates, and system resource usage; `F-3.2.5`–`F-3.2.7` cover hierarchical alerting, automation, and notification channels; `F-3.2.8`–`F-3.2.11` focus on dashboards, health endpoints, and retention while `F-3.2.12` ensures alert acknowledgment/resolution is trackable.  
- `F-3.2.13`–`F-3.2.17` describe the alert rule selectors, severity levels, remediation actions, and auto-remediation circuits.  
- The milestone requirements `M3-1.5` through `M3-1.10` require full observability coverage, alert response SLAs, Prometheus integration, and rapid benchmarking evidence, so the monitoring feature must feed data into the observability pipeline described in `Design §7`.

## Design References
- `Design §3.7` (Observability Layer) outlines the Prometheus metrics, tracing, and logging that instrumentation must emit; `Design §5` describes the monitoring aggregator exposing `/metrics`/`/metrics/history`, which the dashboards and alert rule engine consume.  
- `Design §4` (Alert Engine + Notification) adds hierarchical alert rules and severity classification; the implementation should align with `AlertRule` evaluation and `AlertManager` concepts in vector/alerting.  
- Milestone Design §7 (Monitoring and Observability) describes the metrics hierarchy and alerting strategy (critical/warning/info) that this feature must implement to satisfy `M3-1.5`–`M3-1.9`.

## Findings
- `projects/ricecoder/crates/ricegrep/src/vector/observability.rs` registers counters/histograms (embedding/qdrant latency, cache hits/misses) and gauges (CPU/memory/disk/network, index size/build duration) under the `ricegrep_vector_*` namespace, covering the metrics required by F-3.2.1–F-3.2.4.  
- Grafana dashboard templates (`dashboards/system-overview.json`, `component-deep-dive.json`, `business-metrics.json`) already visualize p95 latencies, resource gauges, throughput, and alert panels, giving operators visibility into F-3.2.8/9/10; the `plans/archived/ops-alerting-dashboard-plan.md` history documents the dashboard imports and alert contexts.  
- Alerting flows (acknowledgment, resolution, automated remediation) are captured in `vector/alerting.rs` and the implementation notes (context/implementation-2) that describe `/alerts/{name}/ack`, `/alerts/{name}/resolve`, and the `MetricsStorage` retention guard, satisfying F-3.2.12–F-3.2.18.

## Next Steps
- Frame the monitoring implementation plan (F-3.2.1–F-3.2.17) by recording the required metrics, alert rules, notification channels, health endpoints, retention policies, and approval flows; capture these details in the feature context for operations traceability.  
- Align the Prometheus metrics exposer with the existing `VectorMetrics` registry (Counters, Gauges, Histograms) so dashboards and alert rules can scrape the instrumentation with minimal overhead.  
- Map alerts to severity levels, configure hierarchical rules (critical/warning/info), and ensure the alert engine feeds notification channels + automated remediation circuits while logging acknowledgments/resolutions.  
- Document the monitoring implementation plan inside the feature context so task 1.2 can flip from `[-]` to `[x]` once the plan is validated and ready for implementation.
