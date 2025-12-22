# Implementation Notes — Task 3.1/Task 4.0 (Feature: monitoring-metrics-and-alerting)

## Feature Trace
- _Requirements covered_: F-3.2.5, F-3.2.6, F-3.2.7, F-3.2.11, F-3.2.12, F-3.2.16, F-3.2.17, F-3.2.18, F-3.2.20
- _Design sections referenced_: 3 (AlertEngine), 4 (DashboardGenerator), 5 (Health/Retention)

## Key Changes
- Implemented alert acknowledgment and resolution flows on top of the existing `AlertEngine` so every rule tracks `acknowledged`, `resolved_at`, and `resolution_note` metadata; `AlertManager` now exposes `/alerts/{name}/ack` and `/alerts/{name}/resolve` endpoints, mirrors Prometheus-style severity evaluation, and keeps notifiers/remediators in the loop for manual actions (F-3.2.12, design §3/§4).
- Expanded Alert events to carry notes/actors, extended `AlertSummary` to surface the new fields in the API models/openapi schema, and wired the state/query bindings so `HealthStatus` and `/alerts` responses remain truthful while acknowledging/resolving manually (design §3, openapi).
- Added a retention-aware `MetricsStorage` guard that records every telemetry snapshot, prunes entries older than 90 days, and buckets history into aggregated entries exposed via the new `/metrics/history` endpoint; the router accepts `minutes` and optional `bucket_minutes`, enforces ceilings, and relies on the same Prometheus/instrumentation stack built earlier (requirements F-3.2.11, F-3.2.18, F-3.2.20; design §4/§5).
- Created Grafana dashboard templates for system overview, component deep dive, and business metrics (see `projects/ricecoder/crates/ricegrep/dashboards/`), giving operators ready-made JSON imports that spotlight latency, resource usage, throughput, cache behavior, and alert/error trends without requiring manual construction.
- Documented the new endpoints in `openapi.json`, updated the archived plan `plans/archived/ops-alerting-dashboard-plan.md`, and logged the research history in `context/research-2.md` so downstream work knows the alerting/retention surface is complete.

## Learning and Context
- Leverage `learning/knowledge-base/observability/prometheus-metrics.md` for alerting best practices, `learning/knowledge-base/observability/tenant-aware-observability.md` for multi-actor acknowledgments, and `learning/knowledge-base/observability/rust/observability-setup.md` for Grafana/health integrations.

## Testing
- `cargo test -p ricegrep vector::alerting` now covers manual acknowledgment/resolution paths.
- `cargo test -p ricegrep vector::metrics_storage` validates bucket aggregation averages (embedding latency, cache miss rate, CPU/memory) and retention trimming.
