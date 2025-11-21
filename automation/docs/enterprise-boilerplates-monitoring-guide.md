# Enterprise Boilerplates — Monitoring Guide

## Overview

This guide covers setting up and managing monitoring for enterprise boilerplate-generated projects.

## Table of Contents

1. [Monitoring Architecture](#monitoring-architecture)
2. [Metrics](#metrics)
3. [Logging](#logging)
4. [Tracing](#tracing)
5. [Alerting](#alerting)
6. [Dashboards](#dashboards)
7. [Best Practices](#best-practices)

## Monitoring Architecture

### Components

**Application**:

- Generates metrics, logs, traces
- Exposes health endpoints
- Sends telemetry data

**Prometheus**:

- Scrapes metrics from application
- Stores time-series data
- Evaluates alert rules

**Jaeger**:

- Collects distributed traces
- Stores trace data
- Provides trace visualization

**Loki**:

- Collects logs
- Stores log data
- Provides log search

**Grafana**:

- Visualizes metrics
- Displays logs
- Shows traces
- Manages alerts

### Architecture Diagram

```
Application
    ↓
    ├─→ Prometheus (metrics)
    ├─→ Jaeger (traces)
    └─→ Loki (logs)
         ↓
      Grafana (visualization)
```

## Metrics

### Prometheus Integration

**Enable Prometheus**:

```yaml
management:
  endpoints:
    web:
      exposure:
        include: metrics,prometheus
  metrics:
    export:
      prometheus:
        enabled: true
```

**Access Metrics**:

```bash
curl http://localhost:8080/actuator/prometheus
```

### Key Metrics

**HTTP Metrics**:

- `http_requests_total`: Total HTTP requests
- `http_request_duration_seconds`: Request duration
- `http_requests_active`: Active requests

**JVM Metrics**:

- `jvm_memory_used_bytes`: Memory usage
- `jvm_memory_max_bytes`: Max memory
- `jvm_gc_pause_seconds`: GC pause time
- `jvm_threads_live`: Live threads

**Database Metrics**:

- `db_connection_pool_size`: Connection pool size
- `db_connection_pool_active`: Active connections
- `db_query_duration_seconds`: Query duration

**Business Metrics**:

- `users_total`: Total users
- `transactions_total`: Total transactions
- `revenue_total`: Total revenue

### Custom Metrics

**Define Custom Metrics**:

```java
@Component
public class CustomMetrics {
    private final MeterRegistry meterRegistry;
    
    public CustomMetrics(MeterRegistry meterRegistry) {
        this.meterRegistry = meterRegistry;
    }
    
    public void recordUserSignup() {
        Counter.builder("users.signup.total")
            .description("Total user signups")
            .register(meterRegistry)
            .increment();
    }
    
    public void recordTransactionAmount(double amount) {
        Timer.builder("transactions.amount")
            .description("Transaction amount")
            .register(meterRegistry)
            .record(amount, TimeUnit.SECONDS);
    }
}
```

### Prometheus Configuration

**prometheus.yml**:

```yaml
global:
  scrape_interval: 15s
  evaluation_interval: 15s

scrape_configs:
  - job_name: 'my-api'
    static_configs:
      - targets: ['localhost:8080']
    metrics_path: '/actuator/prometheus'
```

## Logging

### Structured Logging

**Enable Structured Logging**:

```yaml
logging:
  pattern:
    console: "%d{yyyy-MM-dd HH:mm:ss} [%thread] %-5level %logger{36} - %msg%n"
  level:
    root: INFO
    com.example: DEBUG
```

**Log Format**:

```json
{
  "timestamp": "2024-11-21T10:30:00Z",
  "level": "INFO",
  "logger": "com.example.UserService",
  "message": "User created",
  "userId": "user-123",
  "traceId": "abc123def456",
  "spanId": "xyz789"
}
```

### Log Levels

**DEBUG**: Detailed debugging information

```java
logger.debug("Processing request: {}", request);
```

**INFO**: General informational messages

```java
logger.info("User {} logged in", userId);
```

**WARN**: Warning messages

```java
logger.warn("Database connection slow: {}ms", duration);
```

**ERROR**: Error messages

```java
logger.error("Failed to process request", exception);
```

### Loki Integration

**Configure Loki**:

```yaml
logging:
  loki:
    enabled: true
    url: http://localhost:3100
    tenant-id: my-app
```

**Loki Query Examples**:

```
# All logs
{job="my-api"}

# Error logs
{job="my-api"} | json | level="ERROR"

# Logs from specific user
{job="my-api"} | json | userId="user-123"

# Logs with duration > 1s
{job="my-api"} | json | duration > 1000
```

## Tracing

### OpenTelemetry Integration

**Enable Tracing**:

```yaml
management:
  tracing:
    sampling:
      probability: 0.1
  otlp:
    tracing:
      endpoint: http://localhost:4317
```

### Trace Context

**Trace Headers**:

```
traceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
tracestate: tenant=my-app
```

**Trace ID**: Unique identifier for entire request
**Span ID**: Unique identifier for operation
**Parent Span ID**: ID of parent operation

### Jaeger Integration

**Access Jaeger UI**:

```
http://localhost:16686
```

**Search Traces**:

1. Select service: `my-api`
2. Select operation: `POST /api/users`
3. Set time range
4. Click "Find Traces"

**Analyze Trace**:

- View request flow
- Check operation duration
- Identify slow operations
- Find errors

## Alerting

### Alert Rules

**Define Alert Rules**:

```yaml
groups:
  - name: application
    interval: 30s
    rules:
      - alert: HighErrorRate
        expr: rate(http_requests_total{status=~"5.."}[5m]) > 0.01
        for: 5m
        labels:
          severity: critical
        annotations:
          summary: "High error rate detected"
          description: "Error rate is {{ $value }} for {{ $labels.instance }}"
      
      - alert: HighLatency
        expr: histogram_quantile(0.95, http_request_duration_seconds) > 1
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: "High latency detected"
          description: "p95 latency is {{ $value }}s"
      
      - alert: HighMemoryUsage
        expr: jvm_memory_used_bytes / jvm_memory_max_bytes > 0.9
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: "High memory usage"
          description: "Memory usage is {{ $value | humanizePercentage }}"
```

### Alert Notification

**Configure Notifications**:

```yaml
alerting:
  alertmanagers:
    - static_configs:
        - targets:
            - localhost:9093

# AlertManager configuration
global:
  resolve_timeout: 5m

route:
  receiver: 'default'
  group_by: ['alertname', 'cluster']
  group_wait: 10s
  group_interval: 10s
  repeat_interval: 12h

receivers:
  - name: 'default'
    slack_configs:
      - api_url: 'https://hooks.slack.com/services/YOUR/WEBHOOK/URL'
        channel: '#alerts'
        title: 'Alert: {{ .GroupLabels.alertname }}'
        text: '{{ range .Alerts }}{{ .Annotations.description }}{{ end }}'
```

## Dashboards

### Grafana Dashboards

**Create Dashboard**:

1. Open Grafana: `http://localhost:3000`
2. Click "+" → "Dashboard"
3. Add panels
4. Configure queries
5. Save dashboard

### Dashboard Panels

**HTTP Requests Panel**:

```
Query: rate(http_requests_total[5m])
Visualization: Graph
Title: HTTP Requests per Second
```

**Error Rate Panel**:

```
Query: rate(http_requests_total{status=~"5.."}[5m])
Visualization: Gauge
Title: Error Rate
Thresholds: 0.01 (yellow), 0.05 (red)
```

**Memory Usage Panel**:

```
Query: jvm_memory_used_bytes / jvm_memory_max_bytes
Visualization: Gauge
Title: Memory Usage
Unit: percentunit
```

**Latency Panel**:

```
Query: histogram_quantile(0.95, http_request_duration_seconds)
Visualization: Graph
Title: p95 Latency
Unit: seconds
```

### Dashboard Examples

**Application Health Dashboard**:

- HTTP requests per second
- Error rate
- p95 latency
- Active requests
- Memory usage
- CPU usage
- Database connections

**Business Metrics Dashboard**:

- User signups
- Transactions
- Revenue
- Active users
- Conversion rate

**Infrastructure Dashboard**:

- CPU usage
- Memory usage
- Disk usage
- Network I/O
- Database connections
- Cache hit rate

## Best Practices

### Metrics

1. **Use Meaningful Names**:
   - `http_requests_total` (good)
   - `requests` (bad)

2. **Add Labels**:
   - `http_requests_total{method="GET", status="200"}`
   - Enables filtering and aggregation

3. **Use Appropriate Units**:
   - Seconds for duration
   - Bytes for size
   - Percentage for ratios

4. **Avoid High Cardinality**:
   - Don't use user ID as label
   - Use categories instead

### Logging

1. **Use Appropriate Log Levels**:
   - DEBUG: Development only
   - INFO: Important events
   - WARN: Potential issues
   - ERROR: Errors

2. **Include Context**:
   - User ID
   - Request ID
   - Trace ID
   - Tenant ID

3. **Avoid Logging Sensitive Data**:
   - Don't log passwords
   - Don't log API keys
   - Don't log credit cards
   - Mask PII

4. **Use Structured Logging**:
   - JSON format
   - Consistent fields
   - Easy to parse

### Tracing

1. **Sample Appropriately**:
   - 100% for errors
   - 10% for normal requests
   - Adjust based on volume

2. **Add Meaningful Spans**:
   - Database queries
   - External API calls
   - Business operations

3. **Include Context**:
   - User ID
   - Tenant ID
   - Request ID

### Alerting

1. **Alert on Symptoms, Not Causes**:
   - Alert on error rate (symptom)
   - Not on CPU usage (cause)

2. **Avoid Alert Fatigue**:
   - Set appropriate thresholds
   - Use alert grouping
   - Implement runbooks

3. **Include Actionable Information**:
   - What is the problem?
   - How to fix it?
   - Who to contact?

## Summary

**Monitoring Components**:

- ✅ Prometheus (metrics)
- ✅ Jaeger (traces)
- ✅ Loki (logs)
- ✅ Grafana (visualization)

**Key Metrics**:

- ✅ HTTP metrics
- ✅ JVM metrics
- ✅ Database metrics
- ✅ Business metrics

**Logging**:

- ✅ Structured logging
- ✅ Appropriate log levels
- ✅ Context inclusion
- ✅ Sensitive data protection

**Tracing**:

- ✅ OpenTelemetry integration
- ✅ Trace context propagation
- ✅ Jaeger visualization

**Alerting**:

- ✅ Alert rules
- ✅ Notifications
- ✅ Runbooks

**Dashboards**:

- ✅ Application health
- ✅ Business metrics
- ✅ Infrastructure metrics

---

**Last Updated**: November 21, 2025
**Version**: 1.0.0

