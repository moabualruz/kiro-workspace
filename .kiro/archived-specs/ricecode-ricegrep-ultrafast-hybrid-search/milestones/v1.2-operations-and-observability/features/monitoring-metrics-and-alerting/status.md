# Feature Status: monitoring-metrics-and-alerting

## Progress
- Requirements: 100% complete
- Design: 100% complete
- Tasks: 100% complete—telemetry, alerting, retention, dashboards, and notification hooks are implemented and traceable via the `start = [-], completion = [x], reverts reset to [ ]` tracking law.

## Task Breakdown
- `/metrics` now refreshes `SystemResourceSampler` gauges, records snapshots through `VectorMetrics` (prometheus families registered in `vector/observability.rs`), and persistently stores each telemetry snapshot with `MetricsStorage` before exposing the Prometheus payload in `projects/ricecoder/crates/ricegrep/src/api/http.rs`.
- `/metrics/history` supports `minutes` and `bucket_minutes` queries, prunes entries older than 90 days, and exposes aggregated buckets for long-term trends, satisfying F-3.2.11/F-3.2.18/F-3.2.20.
- `/alerts`, `/alerts/{name}/ack`, `/alerts/{name}/resolve`, and `/health` bind to `AlertManager` (`vector/alerting.rs`), surface `AlertSummary` metadata (acknowledged_by/note), and fire `Notifier`/`RemediationHandler` sequences for critical/warning events (F-3.2.5–F-3.2.17).
- Grafana dashboard templates (system overview, component deep dive, business metrics) reside in `projects/ricecoder/crates/ricegrep/dashboards/` and target the `ricegrep_vector_*` metrics described in the feature design.
- `cargo test -p ricegrep vector::observability`, `cargo test -p ricegrep vector::alerting`, and API-level smoke tests validate the new telemetry, alerting workflows, and metric retention paths.

## Blockers
- None recorded.

## Dependencies
- See `dependencies.md` for task-level dependencies.

## Updated: 2025-12-22
