# M7 Enterprise Features: Monitoring and Alerting Guide

**Version**: 1.0.0  
**Last Updated**: November 2025

## Overview

This guide provides comprehensive monitoring and alerting configuration for M7 Enterprise Features, including metrics collection, log aggregation, alerting rules, and monitoring dashboards.

## Metrics Collection

### Key Metrics

#### Document Management Metrics

| Metric | Type | Description | Unit |
|--------|------|-------------|------|
| `document_upload_total` | Counter | Total documents uploaded | count |
| `document_upload_bytes` | Histogram | Document upload size distribution | bytes |
| `document_upload_duration_seconds` | Histogram | Document upload duration | seconds |
| `document_upload_errors_total` | Counter | Total upload errors | count |
| `document_retrieve_total` | Counter | Total documents retrieved | count |
| `document_retrieve_duration_seconds` | Histogram | Document retrieval duration | seconds |
| `document_retrieve_errors_total` | Counter | Total retrieval errors | count |
| `document_delete_total` | Counter | Total documents deleted | count |
| `document_storage_bytes` | Gauge | Total storage used | bytes |
| `document_count` | Gauge | Total documents stored | count |

#### Boilerplate Generation Metrics

| Metric | Type | Description | Unit |
|--------|------|-------------|------|
| `boilerplate_generate_total` | Counter | Total projects generated | count |
| `boilerplate_generate_duration_seconds` | Histogram | Generation duration | seconds |
| `boilerplate_generate_errors_total` | Counter | Total generation errors | count |
| `boilerplate_feature_injection_duration_seconds` | Histogram | Feature injection duration | seconds |
| `boilerplate_standards_validation_duration_seconds` | Histogram | Standards validation duration | seconds |
| `boilerplate_documentation_generation_duration_seconds` | Histogram | Documentation generation duration | seconds |
| `boilerplate_list_total` | Counter | Total boilerplate list requests | count |
| `boilerplate_info_total` | Counter | Total boilerplate info requests | count |

#### Audit Logging Metrics

| Metric | Type | Description | Unit |
|--------|------|-------------|------|
| `audit_event_total` | Counter | Total audit events logged | count |
| `audit_event_duration_seconds` | Histogram | Audit event logging duration | seconds |
| `audit_event_errors_total` | Counter | Total audit logging errors | count |
| `audit_log_size_bytes` | Gauge | Total audit log size | bytes |
| `audit_log_entries` | Gauge | Total audit log entries | count |
| `audit_query_duration_seconds` | Histogram | Audit query duration | seconds |

#### System Metrics

| Metric | Type | Description | Unit |
|--------|------|-------------|------|
| `system_cpu_usage_percent` | Gauge | CPU usage | percent |
| `system_memory_usage_bytes` | Gauge | Memory usage | bytes |
| `system_disk_usage_bytes` | Gauge | Disk usage | bytes |
| `system_uptime_seconds` | Gauge | System uptime | seconds |

### Prometheus Configuration

```yaml
# prometheus.yml
global:
  scrape_interval: 15s
  evaluation_interval: 15s

scrape_configs:
  - job_name: 'wst-enterprise-features'
    static_configs:
      - targets: ['localhost:9090']
    metrics_path: '/metrics'
    scrape_interval: 10s
    scrape_timeout: 5s
```

### Metrics Collection Code

```rust
// Example: Collecting document upload metrics
use prometheus::{Counter, Histogram, Registry};

let upload_counter = Counter::new("document_upload_total", "Total documents uploaded")?;
let upload_duration = Histogram::new("document_upload_duration_seconds", "Upload duration")?;

// Record metrics
upload_counter.inc();
upload_duration.observe(duration_seconds);
```

## Log Aggregation

### Log Levels

- **ERROR**: Critical errors requiring immediate attention
- **WARN**: Warnings that may indicate issues
- **INFO**: General informational messages
- **DEBUG**: Detailed debugging information
- **TRACE**: Very detailed trace information

### Log Format

```json
{
  "timestamp": "2025-11-18T10:30:00Z",
  "level": "INFO",
  "component": "document_management",
  "event": "document_uploaded",
  "project_id": "proj-123",
  "document_id": "doc-456",
  "document_size_bytes": 1024,
  "duration_ms": 250,
  "user_id": "user-789",
  "ip_address": "192.168.1.1",
  "correlation_id": "corr-abc-123"
}
```

### Loki Configuration

```yaml
# loki-config.yml
auth_enabled: false

ingester:
  chunk_idle_period: 3m
  max_chunk_age: 1h
  max_streams_per_user: 10000

limits_config:
  enforce_metric_name: false
  reject_old_samples: true
  reject_old_samples_max_age: 168h

schema_config:
  configs:
    - from: 2025-01-01
      store: boltdb-shipper
      object_store: filesystem
      schema: v11
      index:
        prefix: index_
        period: 24h

server:
  http_listen_port: 3100
  log_level: info
```

### Log Aggregation Setup

```bash
# Install Loki
docker run -d --name loki -p 3100:3100 grafana/loki:latest

# Install Promtail
docker run -d --name promtail -v /var/log:/var/log grafana/promtail:latest

# Configure log shipping
cat > /etc/promtail/config.yml << EOF
clients:
  - url: http://localhost:3100/loki/api/v1/push

scrape_configs:
  - job_name: wst-logs
    static_configs:
      - targets:
          - localhost
        labels:
          job: wst
          __path__: /var/log/wst/*.log
EOF
```

## Alerting Rules

### Alert Definitions

#### Document Management Alerts

```yaml
# Document upload errors
- alert: DocumentUploadErrors
  expr: rate(document_upload_errors_total[5m]) > 0.1
  for: 5m
  labels:
    severity: warning
  annotations:
    summary: "High document upload error rate"
    description: "Document upload error rate is {{ $value }} errors/sec"

# Document storage capacity
- alert: DocumentStorageCapacity
  expr: document_storage_bytes / 1099511627776 > 0.8  # 80% of 1TB
  for: 10m
  labels:
    severity: warning
  annotations:
    summary: "Document storage capacity warning"
    description: "Document storage is {{ $value }}% full"

# Document retrieval latency
- alert: DocumentRetrievalLatency
  expr: histogram_quantile(0.95, document_retrieve_duration_seconds) > 5
  for: 5m
  labels:
    severity: warning
  annotations:
    summary: "High document retrieval latency"
    description: "P95 retrieval latency is {{ $value }} seconds"
```

#### Boilerplate Generation Alerts

```yaml
# Boilerplate generation errors
- alert: BoilerplateGenerationErrors
  expr: rate(boilerplate_generate_errors_total[5m]) > 0.05
  for: 5m
  labels:
    severity: warning
  annotations:
    summary: "High boilerplate generation error rate"
    description: "Generation error rate is {{ $value }} errors/sec"

# Boilerplate generation latency
- alert: BoilerplateGenerationLatency
  expr: histogram_quantile(0.95, boilerplate_generate_duration_seconds) > 60
  for: 5m
  labels:
    severity: warning
  annotations:
    summary: "High boilerplate generation latency"
    description: "P95 generation latency is {{ $value }} seconds"

# Standards validation failures
- alert: StandardsValidationFailures
  expr: rate(boilerplate_standards_validation_errors_total[5m]) > 0.1
  for: 5m
  labels:
    severity: critical
  annotations:
    summary: "Standards validation failures"
    description: "Standards validation error rate is {{ $value }} errors/sec"
```

#### Audit Logging Alerts

```yaml
# Audit logging errors
- alert: AuditLoggingErrors
  expr: rate(audit_event_errors_total[5m]) > 0.01
  for: 5m
  labels:
    severity: critical
  annotations:
    summary: "Audit logging errors"
    description: "Audit logging error rate is {{ $value }} errors/sec"

# Audit log storage capacity
- alert: AuditLogStorageCapacity
  expr: audit_log_size_bytes / 107374182400 > 0.9  # 90% of 100GB
  for: 10m
  labels:
    severity: critical
  annotations:
    summary: "Audit log storage capacity critical"
    description: "Audit log storage is {{ $value }}% full"

# Audit query latency
- alert: AuditQueryLatency
  expr: histogram_quantile(0.95, audit_query_duration_seconds) > 10
  for: 5m
  labels:
    severity: warning
  annotations:
    summary: "High audit query latency"
    description: "P95 query latency is {{ $value }} seconds"
```

#### System Alerts

```yaml
# High CPU usage
- alert: HighCPUUsage
  expr: system_cpu_usage_percent > 80
  for: 5m
  labels:
    severity: warning
  annotations:
    summary: "High CPU usage"
    description: "CPU usage is {{ $value }}%"

# High memory usage
- alert: HighMemoryUsage
  expr: system_memory_usage_bytes / 1099511627776 > 0.8  # 80% of 1TB
  for: 5m
  labels:
    severity: warning
  annotations:
    summary: "High memory usage"
    description: "Memory usage is {{ $value }}%"

# Low disk space
- alert: LowDiskSpace
  expr: system_disk_usage_bytes / 1099511627776 > 0.9  # 90% of 1TB
  for: 10m
  labels:
    severity: critical
  annotations:
    summary: "Low disk space"
    description: "Disk usage is {{ $value }}%"

# Service down
- alert: ServiceDown
  expr: up{job="wst-enterprise-features"} == 0
  for: 1m
  labels:
    severity: critical
  annotations:
    summary: "WST service is down"
    description: "WST service has been down for more than 1 minute"
```

### Alertmanager Configuration

```yaml
# alertmanager.yml
global:
  resolve_timeout: 5m

route:
  receiver: 'default'
  group_by: ['alertname', 'cluster', 'service']
  group_wait: 10s
  group_interval: 10s
  repeat_interval: 12h
  routes:
    - match:
        severity: critical
      receiver: 'critical'
      continue: true
    - match:
        severity: warning
      receiver: 'warning'

receivers:
  - name: 'default'
    slack_configs:
      - api_url: 'https://hooks.slack.com/services/YOUR/WEBHOOK/URL'
        channel: '#alerts'

  - name: 'critical'
    slack_configs:
      - api_url: 'https://hooks.slack.com/services/YOUR/WEBHOOK/URL'
        channel: '#critical-alerts'
    pagerduty_configs:
      - service_key: 'YOUR_PAGERDUTY_KEY'

  - name: 'warning'
    slack_configs:
      - api_url: 'https://hooks.slack.com/services/YOUR/WEBHOOK/URL'
        channel: '#warning-alerts'
```

## Monitoring Dashboards

### Grafana Dashboard Configuration

```json
{
  "dashboard": {
    "title": "M7 Enterprise Features Monitoring",
    "panels": [
      {
        "title": "Document Upload Rate",
        "targets": [
          {
            "expr": "rate(document_upload_total[5m])"
          }
        ],
        "type": "graph"
      },
      {
        "title": "Document Upload Errors",
        "targets": [
          {
            "expr": "rate(document_upload_errors_total[5m])"
          }
        ],
        "type": "graph"
      },
      {
        "title": "Boilerplate Generation Rate",
        "targets": [
          {
            "expr": "rate(boilerplate_generate_total[5m])"
          }
        ],
        "type": "graph"
      },
      {
        "title": "Boilerplate Generation Errors",
        "targets": [
          {
            "expr": "rate(boilerplate_generate_errors_total[5m])"
          }
        ],
        "type": "graph"
      },
      {
        "title": "Audit Events Rate",
        "targets": [
          {
            "expr": "rate(audit_event_total[5m])"
          }
        ],
        "type": "graph"
      },
      {
        "title": "System CPU Usage",
        "targets": [
          {
            "expr": "system_cpu_usage_percent"
          }
        ],
        "type": "gauge"
      },
      {
        "title": "System Memory Usage",
        "targets": [
          {
            "expr": "system_memory_usage_bytes / 1099511627776 * 100"
          }
        ],
        "type": "gauge"
      },
      {
        "title": "Document Storage Usage",
        "targets": [
          {
            "expr": "document_storage_bytes / 1099511627776 * 100"
          }
        ],
        "type": "gauge"
      }
    ]
  }
}
```

### Dashboard Setup

```bash
# Create dashboard
curl -X POST http://localhost:3000/api/dashboards/db \
  -H "Content-Type: application/json" \
  -d @dashboard.json

# Import dashboard
curl -X POST http://localhost:3000/api/dashboards/import \
  -H "Content-Type: application/json" \
  -d '{"dashboard": {...}}'
```

## Health Checks

### Health Check Endpoints

```rust
// Health check implementation
#[get("/health")]
pub async fn health_check() -> Result<Json<HealthStatus>> {
    Ok(Json(HealthStatus {
        status: "healthy",
        version: env!("CARGO_PKG_VERSION"),
        uptime_seconds: get_uptime(),
        components: vec![
            ComponentStatus {
                name: "document_storage",
                status: check_document_storage().await,
            },
            ComponentStatus {
                name: "audit_logging",
                status: check_audit_logging().await,
            },
            ComponentStatus {
                name: "boilerplate_registry",
                status: check_boilerplate_registry().await,
            },
        ],
    }))
}
```

### Health Check Monitoring

```bash
# Check health
curl http://localhost:8080/health

# Monitor health continuously
watch -n 5 'curl -s http://localhost:8080/health | jq'

# Set up health check alert
curl -X POST http://localhost:9090/api/v1/alerts \
  -H "Content-Type: application/json" \
  -d '{
    "alert": "HealthCheckFailed",
    "expr": "up{job=\"wst\"} == 0",
    "for": "1m"
  }'
```

## Performance Monitoring

### Performance Metrics

```bash
# Monitor document upload performance
wst metrics --metric document_upload_duration_seconds --interval 60

# Monitor boilerplate generation performance
wst metrics --metric boilerplate_generate_duration_seconds --interval 60

# Monitor audit logging performance
wst metrics --metric audit_event_duration_seconds --interval 60

# Monitor system performance
wst metrics --metric system_cpu_usage_percent --interval 60
```

### Performance Baselines

| Operation | P50 | P95 | P99 |
|-----------|-----|-----|-----|
| Document Upload (1MB) | 100ms | 500ms | 1s |
| Document Retrieve (1MB) | 50ms | 200ms | 500ms |
| Boilerplate Generate | 10s | 30s | 60s |
| Audit Query (1000 events) | 100ms | 500ms | 1s |

## Troubleshooting

### High CPU Usage

**Symptoms**: CPU usage > 80%

**Investigation**:
```bash
# Check running processes
ps aux | grep wst

# Check metrics
wst metrics --metric system_cpu_usage_percent

# Check logs
tail -100 ~/.wst/logs/wst.log | grep ERROR
```

**Resolution**:
- Reduce concurrent operations
- Optimize database queries
- Increase system resources
- Contact support

### High Memory Usage

**Symptoms**: Memory usage > 80%

**Investigation**:
```bash
# Check memory usage
free -h

# Check process memory
ps aux | grep wst | awk '{print $6}'

# Check metrics
wst metrics --metric system_memory_usage_bytes
```

**Resolution**:
- Restart service
- Reduce cache size
- Increase system memory
- Contact support

### Audit Logging Failures

**Symptoms**: Audit events not being logged

**Investigation**:
```bash
# Check audit logging status
wst audit status

# Check audit log directory
ls -la ~/.wst/audit-logs/

# Check logs
tail -100 ~/.wst/logs/wst.log | grep audit
```

**Resolution**:
- Check disk space
- Check permissions
- Restart audit logging
- Contact support

## Support

### Monitoring Support

- **Email**: monitoring@moabualruz.com
- **Slack**: #monitoring
- **GitHub**: https://github.com/moabualruz/automation/issues
- **Phone**: +1-XXX-XXX-XXXX (emergency only)

### Documentation

- **Prometheus**: https://prometheus.io/docs/
- **Grafana**: https://grafana.com/docs/
- **Loki**: https://grafana.com/docs/loki/
- **Alertmanager**: https://prometheus.io/docs/alerting/latest/overview/

---

**Last Updated**: November 2025
