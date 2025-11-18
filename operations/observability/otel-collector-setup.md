# OpenTelemetry Collector Setup Guide

## Overview

The OpenTelemetry Collector is a vendor-agnostic way to receive, process, and export telemetry data. This guide covers deployment patterns, configuration, and best practices.

**Research Sources:**

- [OpenTelemetry Collector Official Documentation](https://opentelemetry.io/docs/collector/)
- [Collector Deployment Patterns (2024)](https://opentelemetry.io/docs/collector/deployment/)
- [Collector Configuration Best Practices](https://opentelemetry.io/docs/security/config-best-practices/)
- [Production-Ready Guide (SignOz, 2025)](https://signoz.io/blog/opentelemetry-collector-complete-guide/)

## Deployment Patterns

### 1. Agent Pattern (Sidecar/DaemonSet)

**Use Case:** Collect telemetry from applications on the same host

**Kubernetes DaemonSet:**

```yaml
apiVersion: apps/v1
kind: DaemonSet
metadata:
  name: otel-collector-agent
  namespace: monitoring
spec:
  selector:
    matchLabels:
      app: otel-collector-agent
  template:
    metadata:
      labels:
        app: otel-collector-agent
    spec:
      containers:
        - name: otel-collector
          image: otel/opentelemetry-collector-contrib:0.91.0
          args:
            - --config=/conf/otel-collector-config.yaml
          ports:
            - containerPort: 4317  # OTLP gRPC
            - containerPort: 4318  # OTLP HTTP
            - containerPort: 8888  # Prometheus metrics
          volumeMounts:
            - name: otel-collector-config
              mountPath: /conf
          resources:
            requests:
              cpu: 100m
              memory: 128Mi
            limits:
              cpu: 500m
              memory: 512Mi
      volumes:
        - name: otel-collector-config
          configMap:
            name: otel-collector-agent-config
```

### 2. Gateway Pattern (Deployment)

**Use Case:** Central collection point for multiple agents

**Kubernetes Deployment:**

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: otel-collector-gateway
  namespace: monitoring
spec:
  replicas: 3
  selector:
    matchLabels:
      app: otel-collector-gateway
  template:
    metadata:
      labels:
        app: otel-collector-gateway
    spec:
      containers:
        - name: otel-collector
          image: otel/opentelemetry-collector-contrib:0.91.0
          args:
            - --config=/conf/otel-collector-config.yaml
          ports:
            - containerPort: 4317
            - containerPort: 4318
            - containerPort: 8888
          volumeMounts:
            - name: otel-collector-config
              mountPath: /conf
          resources:
            requests:
              cpu: 500m
              memory: 1Gi
            limits:
              cpu: 2000m
              memory: 4Gi
      volumes:
        - name: otel-collector-config
          configMap:
            name: otel-collector-gateway-config
---
apiVersion: v1
kind: Service
metadata:
  name: otel-collector-gateway
  namespace: monitoring
spec:
  selector:
    app: otel-collector-gateway
  ports:
    - name: otlp-grpc
      port: 4317
      targetPort: 4317
    - name: otlp-http
      port: 4318
      targetPort: 4318
    - name: metrics
      port: 8888
      targetPort: 8888
  type: ClusterIP
```

## Configuration

### Agent Configuration (otel-collector-agent-config.yaml)

```yaml
receivers:
  # OTLP receiver for traces, metrics, and logs
  otlp:
    protocols:
      grpc:
        endpoint: 0.0.0.0:4317
      http:
        endpoint: 0.0.0.0:4318
  
  # Host metrics
  hostmetrics:
    collection_interval: 30s
    scrapers:
      cpu:
      memory:
      disk:
      filesystem:
      network:
      load:
      paging:
      processes:
  
  # Prometheus receiver (scrape metrics)
  prometheus:
    config:
      scrape_configs:
        - job_name: 'otel-collector'
          scrape_interval: 30s
          static_configs:
            - targets: ['localhost:8888']

processors:
  # Batch processor (recommended for performance)
  batch:
    timeout: 10s
    send_batch_size: 1024
    send_batch_max_size: 2048
  
  # Memory limiter (prevent OOM)
  memory_limiter:
    check_interval: 1s
    limit_mib: 512
    spike_limit_mib: 128
  
  # Resource processor (add attributes)
  resource:
    attributes:
      - key: deployment.environment
        value: production
        action: upsert
      - key: service.instance.id
        from_attribute: k8s.pod.uid
        action: insert
  
  # Attributes processor (modify span/log attributes)
  attributes:
    actions:
      - key: tenant
        from_attribute: http.request.header.x-tenant-id
        action: insert
      - key: sensitive_data
        action: delete
  
  # Resource detection (auto-detect cloud/k8s metadata)
  resourcedetection:
    detectors: [env, system, docker, kubernetes]
    timeout: 5s
  
  # Tail sampling (sample based on trace properties)
  tail_sampling:
    decision_wait: 10s
    num_traces: 100000
    expected_new_traces_per_sec: 1000
    policies:
      - name: errors
        type: status_code
        status_code:
          status_codes: [ERROR]
      - name: slow
        type: latency
        latency:
          threshold_ms: 1000
      - name: probabilistic
        type: probabilistic
        probabilistic:
          sampling_percentage: 10

exporters:
  # Export to gateway
  otlp:
    endpoint: otel-collector-gateway:4317
    tls:
      insecure: true
    sending_queue:
      enabled: true
      num_consumers: 10
      queue_size: 1000
    retry_on_failure:
      enabled: true
      initial_interval: 5s
      max_interval: 30s
      max_elapsed_time: 300s
  
  # Prometheus exporter (expose metrics)
  prometheus:
    endpoint: 0.0.0.0:8889
    namespace: otel
    const_labels:
      environment: production
  
  # Logging exporter (debug)
  logging:
    loglevel: info
    sampling_initial: 5
    sampling_thereafter: 200

extensions:
  # Health check
  health_check:
    endpoint: 0.0.0.0:13133
  
  # Performance profiler
  pprof:
    endpoint: 0.0.0.0:1777
  
  # zPages (debug)
  zpages:
    endpoint: 0.0.0.0:55679

service:
  extensions: [health_check, pprof, zpages]
  pipelines:
    traces:
      receivers: [otlp]
      processors: [memory_limiter, resourcedetection, resource, attributes, batch]
      exporters: [otlp, logging]
    
    metrics:
      receivers: [otlp, hostmetrics, prometheus]
      processors: [memory_limiter, resourcedetection, resource, batch]
      exporters: [otlp, prometheus]
    
    logs:
      receivers: [otlp]
      processors: [memory_limiter, resourcedetection, resource, attributes, batch]
      exporters: [otlp, logging]
  
  telemetry:
    logs:
      level: info
    metrics:
      level: detailed
      address: 0.0.0.0:8888
```

### Gateway Configuration (otel-collector-gateway-config.yaml)

```yaml
receivers:
  otlp:
    protocols:
      grpc:
        endpoint: 0.0.0.0:4317
      http:
        endpoint: 0.0.0.0:4318

processors:
  batch:
    timeout: 10s
    send_batch_size: 2048
    send_batch_max_size: 4096
  
  memory_limiter:
    check_interval: 1s
    limit_mib: 2048
    spike_limit_mib: 512
  
  # Multi-tenant routing
  routing:
    from_attribute: tenant
    default_exporters: [otlp/default]
    table:
      - value: tenant-a
        exporters: [otlp/tenant-a]
      - value: tenant-b
        exporters: [otlp/tenant-b]
  
  # Span metrics connector
  spanmetrics:
    metrics_exporter: prometheus
    latency_histogram_buckets: [2ms, 4ms, 8ms, 16ms, 32ms, 64ms, 128ms, 256ms, 512ms, 1s, 2s, 4s, 8s]
    dimensions:
      - name: http.method
      - name: http.status_code
      - name: tenant

exporters:
  # Export to Tempo
  otlp/tempo:
    endpoint: tempo:4317
    tls:
      insecure: true
  
  # Export to Prometheus (via remote write)
  prometheusremotewrite:
    endpoint: http://prometheus:9090/api/v1/write
    tls:
      insecure: true
  
  # Export to Loki
  loki:
    endpoint: http://loki:3100/loki/api/v1/push
    tls:
      insecure: true
  
  # Per-tenant exporters
  otlp/tenant-a:
    endpoint: tempo-tenant-a:4317
    tls:
      insecure: true
    headers:
      X-Scope-OrgID: tenant-a
  
  otlp/tenant-b:
    endpoint: tempo-tenant-b:4317
    tls:
      insecure: true
    headers:
      X-Scope-OrgID: tenant-b
  
  # Default exporter
  otlp/default:
    endpoint: tempo:4317
    tls:
      insecure: true

connectors:
  spanmetrics:

extensions:
  health_check:
    endpoint: 0.0.0.0:13133
  pprof:
    endpoint: 0.0.0.0:1777

service:
  extensions: [health_check, pprof]
  pipelines:
    traces:
      receivers: [otlp]
      processors: [memory_limiter, batch, routing]
      exporters: [otlp/tempo, spanmetrics]
    
    traces/tenant-a:
      receivers: [otlp]
      processors: [memory_limiter, batch]
      exporters: [otlp/tenant-a]
    
    traces/tenant-b:
      receivers: [otlp]
      processors: [memory_limiter, batch]
      exporters: [otlp/tenant-b]
    
    metrics:
      receivers: [otlp, spanmetrics]
      processors: [memory_limiter, batch]
      exporters: [prometheusremotewrite]
    
    logs:
      receivers: [otlp]
      processors: [memory_limiter, batch]
      exporters: [loki]
  
  telemetry:
    logs:
      level: info
    metrics:
      level: detailed
      address: 0.0.0.0:8888
```

## Docker Compose Setup

```yaml
version: '3.8'

services:
  otel-collector:
    image: otel/opentelemetry-collector-contrib:0.91.0
    container_name: otel-collector
    command: ["--config=/etc/otel-collector-config.yaml"]
    ports:
      - "4317:4317"   # OTLP gRPC
      - "4318:4318"   # OTLP HTTP
      - "8888:8888"   # Prometheus metrics
      - "13133:13133" # Health check
    volumes:
      - ./otel-collector-config.yaml:/etc/otel-collector-config.yaml
    restart: unless-stopped
    networks:
      - monitoring

networks:
  monitoring:
    driver: bridge
```

## Best Practices

### 1. Always Use Memory Limiter

```yaml
processors:
  memory_limiter:
    check_interval: 1s
    limit_mib: 512
    spike_limit_mib: 128
```

### 2. Enable Batching

```yaml
processors:
  batch:
    timeout: 10s
    send_batch_size: 1024
```

### 3. Configure Retry Logic

```yaml
exporters:
  otlp:
    endpoint: tempo:4317
    retry_on_failure:
      enabled: true
      initial_interval: 5s
      max_interval: 30s
      max_elapsed_time: 300s
```

### 4. Use Resource Detection

```yaml
processors:
  resourcedetection:
    detectors: [env, system, docker, kubernetes]
    timeout: 5s
```

### 5. Implement Health Checks

```yaml
extensions:
  health_check:
    endpoint: 0.0.0.0:13133
```

## Security Best Practices

### 1. Enable TLS

```yaml
receivers:
  otlp:
    protocols:
      grpc:
        endpoint: 0.0.0.0:4317
        tls:
          cert_file: /certs/server.crt
          key_file: /certs/server.key
          client_ca_file: /certs/ca.crt
```

### 2. Use Authentication

```yaml
extensions:
  bearertokenauth:
    token: "your-secret-token"

receivers:
  otlp:
    protocols:
      grpc:
        endpoint: 0.0.0.0:4317
        auth:
          authenticator: bearertokenauth
```

### 3. Sanitize Sensitive Data

```yaml
processors:
  attributes:
    actions:
      - key: password
        action: delete
      - key: api_key
        action: delete
      - key: credit_card
        action: delete
```

## Monitoring the Collector

### Key Metrics

```promql
# Received spans
rate(otelcol_receiver_accepted_spans[5m])

# Dropped spans
rate(otelcol_processor_dropped_spans[5m])

# Exporter queue size
otelcol_exporter_queue_size

# Memory usage
process_runtime_go_mem_heap_alloc_bytes
```

### Health Check

```bash
curl http://localhost:13133/
```

## Troubleshooting

### High Memory Usage

```yaml
# Increase memory limit
processors:
  memory_limiter:
    limit_mib: 1024
    spike_limit_mib: 256

# Reduce batch size
processors:
  batch:
    send_batch_size: 512
```

### Dropped Data

```bash
# Check logs
docker logs otel-collector

# Check metrics
curl http://localhost:8888/metrics | grep dropped
```

## References

- [OpenTelemetry Collector Documentation](https://opentelemetry.io/docs/collector/)
- [Deployment Patterns](https://opentelemetry.io/docs/collector/deployment/)
- [Configuration Best Practices](https://opentelemetry.io/docs/security/config-best-practices/)
- [Production Guide (SignOz)](https://signoz.io/blog/opentelemetry-collector-complete-guide/)
