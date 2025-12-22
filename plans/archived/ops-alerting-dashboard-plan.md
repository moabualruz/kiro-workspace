---
name: ops-alerting-dashboard-plan
description: Build the alert engine, notification channels, and dashboard exposure needed for the v1.2 monitoring feature once metrics collection is in place.
---
# Plan

Deliver hierarchical alerting, notification channels (email/Slack/PagerDuty), automated remediation, and Grafana-friendly dashboards and health endpoints for the monitoring/metrics feature so F-3.2.5‑F-3.2.20 are satisfied.

## Requirements
- Feature requirements F-3.2.5 through F-3.2.20 (alert evaluation, notification, remediation, dashboards, health, retention).
- Milestone design section 3 (Alert Engine) and 4–5 (Dashboard/Health) as-is; follow the hierarchical alerting and notification architecture described therein.
- Learning: `learning/knowledge-base/observability/prometheus-metrics.md` and `learning/knowledge-base/observability/rust/observability-setup.md` for alert rule patterns, severity categories, and remediation guidance.

## Scope
- In: Alert rule engine implementation, severity hierarchy, email/Slack/PagerDuty notifiers, automation hooks (circuit breakers/restarts), Grafana dashboard templates, health endpoints, alert documentation.
- Out: External alert manager setups, full Grafana screenshots, On-call runbook coverage beyond documenting thresholds.

## Action items
- [x] Implement `AlertRule` evaluation + hierarchical state machine that tracks pending/firing/resolved statuses per F-3.2.16/F-3.2.17.
- [x] Add notification channel adapters for email, Slack, and PagerDuty so F-3.2.7 and F-3.2.12 are met while avoiding alert storms per `tenant-aware-observability` guidance.
- [x] Wire automated remediation (circuit breaker, restart, deduplication) to existing telemetry so severity escalations trigger actions (F-3.2.17, F-3.2.14).
- [x] Build Grafana dashboard templates, health check endpoints, and retention controls aligned with F-3.2.8–F-3.2.11, F-3.2.18–F-3.2.20 (health/retention pieces delivered, dashboards stored under `projects/ricecoder/crates/ricegrep/dashboards/`).
- [x] Update context/docs to describe alert exposure, escalation policy, and dashboard usage for future stakeholders.
- [x] Expose alert acknowledgment and resolution APIs plus metrics history retention+aggregation endpoints to complete F-3.2.12 and F-3.2.11 compliance.

## Status
- State: Completed – alerting engine, notification channels, remediation, acknowledgment/resolution APIs, metrics retention, and Grafana dashboards are live and documented, so this plan can stay archived as long-term reference.

## Testing
- `cargo test -p ricegrep vector::alerting` covers hierarchical rule evaluation, acknowledgment, and notifications.
- `cargo test -p ricegrep vector::metrics_storage` validates retention/aggregation and health endpoint instrumentation before dashboards were finalized.
