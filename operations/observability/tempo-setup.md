# Tempo Setup Guide

## Overview

Grafana Tempo is an open-source, high-scale distributed tracing backend. It integrates with Grafana, Prometheus, and Loki to provide complete observability. This guide covers installation, configuration, trace ingestion, and storage strategies.

**Research Sources:**

- [Grafana Tempo Official Documentation](https://grafana.com/docs/tempo/latest/)
- [Tempo Setup Guide (Last9, 2025)](https://last9.io/blog/grafana-tempo-setup-configuration-and-best-practices/)
- [Tempo Monolithic Mode (Red Hat, 2024)](https://developers.redhat.com/articles/2024/08/14/introducing-tempo-monolithic-mode)

## Installation Methods

### 1. Docker Installation (Development)

**Docker Compose:**

```yaml
version: '3.8'

services:
  tempo:
    image: grafana/tempo:2.3.1
    container_name: tempo
    command: ["-config.file=/etc/tempo.yaml"]
    ports:
      - "3200:3200"   # Tempo HTTP
      - "4317:4317"   # OTLP gRPC
      - "4318:4318"   # OTLP HTTP
      - "9411:9411"   # Zipkin
      - "14268:14268" # Jaeger ingest
    volumes:
      - ./tempo-config.yaml:/etc/tempo.yaml
      - tempo-data:/var/tempo
    restart: unless-stopped
    networks:
      - monitoring

volumes:
  tempo-data:

networks:
  monitoring:
    driver: bridge
```

### 2. Kubernetes Installation (Production)

**Using Helm Chart:**

```bash
# Add Grafana Helm repository
helm repo add grafana https://grafana.github.io/helm-charts
helm repo update

# Install Tempo (Distributed mode)
helm install tempo grafana/tempo-distributed \
  --namespace monitoring \
  --create-namespace \
  --set storage.trace.backend=s3
```

**Custom Values (values.yaml):**

```yaml
# Distributed mode components
distributor:
  replicas: 3
  resources:
    requests:
      cpu: 500m
      memory: 1Gi
    limits:
      cpu: 2000m
      memory: 4Gi

ingester:
  replicas: 3
  persistence:
    enabled: true
    size: 10Gi
  resources:
    requests:
      cpu: 500m
      memory: 2Gi
    limits:
      cpu: 2000m
      memory: 8Gi

querier:
  replicas: 3
  resources:
    requests:
      cpu: 500m
      memory: 1Gi
    limits:
      cpu: 2000m
      memory: 4Gi

queryFrontend:
  replicas: 2
  resources:
    requests:
      cpu: 250m
      memory: 512Mi
    limits:
      cpu: 1000m
      memory: 2Gi

compactor:
  replicas: 1
  resources:
    requests:
      cpu: 500m
      memory: 2Gi
    limits:
      cpu: 2000m
      memory: 8Gi

# Storage configuration
storage:
  trace:
    backend: s3
    s3:
      bucket: tempo-traces
      endpoint: s3.amazonaws.com
      region: us-east-1
      access_key: ${S3_ACCESS_KEY}
      secret_key: ${S3_SECRET_KEY}

# Tempo configuration
tempo:
  structuredConfig:
    auth_enabled: false
    
    distributor:
      receivers:
        otlp:
          protocols:
            grpc:
              endpoint: 0.0.0.0:4317
            http:
              endpoint: 0.0.0.0:4318
        jaeger:
          protocols:
            thrift_http:
              endpoint: 0.0.0.0:14268
        zipkin:
          endpoint: 0.0.0.0:9411
    
    ingester:
      max_block_duration: 5m
      max_block_bytes: 1073741824  # 1GB
      complete_block_timeout: 10m
    
    compactor:
      compaction:
        block_retention: 720h  # 30 days
    
    storage:
      trace:
        backend: s3
        wal:
          path: /var/tempo/wal
        s3:
          bucket: tempo-traces
          endpoint: s3.amazonaws.com
          region: us-east-1
    
    querier:
      max_concurrent_queries: 20
      search:
        external_hedge_requests_at: 8s
        external_hedge_requests_up_to: 2
    
    query_frontend:
      search:
        max_duration: 0s
      trace_by_id:
        hedge_requests_at: 2s
        hedge_requests_up_to: 2
    
    overrides:
      defaults:
        metrics_generator:
          processors: [service-graphs, span-metrics]
          generate_native_histograms: both
```

## Tempo Configuration

### tempo-config.yaml (Monolithic Mode)

```yaml
server:
  http_listen_port: 3200
  log_level: info

distributor:
  receivers:
    # OTLP (OpenTelemetry Protocol)
    otlp:
      protocols:
        grpc:
          endpoint: 0.0.0.0:4317
        http:
          endpoint: 0.0.0.0:4318
    
    # Jaeger
    jaeger:
      protocols:
        thrift_http:
          endpoint: 0.0.0.0:14268
        grpc:
          endpoint: 0.0.0.0:14250
        thrift_binary:
          endpoint: 0.0.0.0:6832
        thrift_compact:
          endpoint: 0.0.0.0:6831
    
    # Zipkin
    zipkin:
      endpoint: 0.0.0.0:9411

ingester:
  max_block_duration: 5m
  max_block_bytes: 1073741824  # 1GB
  complete_block_timeout: 10m
  flush_check_period: 10s
  trace_idle_period: 10s

compactor:
  compaction:
    block_retention: 720h  # 30 days
    compacted_block_retention: 1h
    compaction_window: 1h
    max_compaction_objects: 1000000
    max_block_bytes: 107374182400  # 100GB
    retention_concurrency: 10

storage:
  trace:
    backend: local
    wal:
      path: /var/tempo/wal
    local:
      path: /var/tempo/blocks
    pool:
      max_workers: 100
      queue_depth: 10000

querier:
  max_concurrent_queries: 20
  frontend_worker:
    frontend_address: localhost:9095

query_frontend:
  search:
    max_duration: 0s
    query_backend_after: 0s
    default_result_limit: 20
    max_result_limit: 100
  trace_by_id:
    query_shards: 50
    hedge_requests_at: 2s
    hedge_requests_up_to: 2

metrics_generator:
  registry:
    external_labels:
      source: tempo
      cluster: primary
  
  storage:
    path: /var/tempo/generator/wal
    remote_write:
      - url: http://prometheus:9090/api/v1/write
        send_exemplars: true
  
  processor:
    service_graphs:
      dimensions:
        - tenant
        - namespace
        - cluster
      histogram_buckets: [0.1, 0.2, 0.4, 0.8, 1.6, 3.2, 6.4, 12.8]
      max_items: 10000
    
    span_metrics:
      dimensions:
        - tenant
        - namespace
        - http.method
        - http.status_code
      histogram_buckets: [0.002, 0.004, 0.008, 0.016, 0.032, 0.064, 0.128, 0.256, 0.512, 1.024, 2.048, 4.096, 8.192, 16.384]
      enable_target_info: true

overrides:
  defaults:
    metrics_generator:
      processors: [service-graphs, span-metrics]
      generate_native_histograms: both
  
  per_tenant_override_config: /etc/tempo/overrides.yaml

usage_report:
  reporting_enabled: false
```

### tempo-config.yaml (Distributed Mode - S3 Storage)

```yaml
auth_enabled: false

server:
  http_listen_port: 3200
  grpc_listen_port: 9095
  log_level: info

distributor:
  receivers:
    otlp:
      protocols:
        grpc:
          endpoint: 0.0.0.0:4317
        http:
          endpoint: 0.0.0.0:4318
    jaeger:
      protocols:
        thrift_http:
          endpoint: 0.0.0.0:14268
    zipkin:
      endpoint: 0.0.0.0:9411
  
  ring:
    kvstore:
      store: memberlist

ingester:
  lifecycler:
    ring:
      kvstore:
        store: memberlist
      replication_factor: 3
    tokens_file_path: /var/tempo/tokens.json
  
  max_block_duration: 5m
  max_block_bytes: 1073741824
  complete_block_timeout: 10m

compactor:
  compaction:
    block_retention: 720h
    compacted_block_retention: 1h
    compaction_window: 1h
    max_compaction_objects: 1000000
    max_block_bytes: 107374182400
  
  ring:
    kvstore:
      store: memberlist

storage:
  trace:
    backend: s3
    wal:
      path: /var/tempo/wal
    s3:
      bucket: tempo-traces
      endpoint: s3.amazonaws.com
      region: us-east-1
      access_key: ${S3_ACCESS_KEY}
      secret_key: ${S3_SECRET_KEY}
      insecure: false
      forcepathstyle: false
    pool:
      max_workers: 100
      queue_depth: 10000

memberlist:
  join_members:
    - tempo-gossip-ring

querier:
  max_concurrent_queries: 20
  frontend_worker:
    frontend_address: tempo-query-frontend:9095

query_frontend:
  search:
    max_duration: 0s
    default_result_limit: 20
    max_result_limit: 100
  trace_by_id:
    query_shards: 50

metrics_generator:
  registry:
    external_labels:
      source: tempo
      cluster: production
  
  storage:
    path: /var/tempo/generator/wal
    remote_write:
      - url: http://prometheus:9090/api/v1/write
        send_exemplars: true
        headers:
          X-Scope-OrgID: tempo
  
  processor:
    service_graphs:
      dimensions:
        - tenant
        - namespace
      histogram_buckets: [0.1, 0.2, 0.4, 0.8, 1.6, 3.2, 6.4, 12.8]
    
    span_metrics:
      dimensions:
        - tenant
        - http.method
        - http.status_code
      histogram_buckets: [0.002, 0.004, 0.008, 0.016, 0.032, 0.064, 0.128, 0.256, 0.512, 1.024, 2.048, 4.096, 8.192]
```

## Trace Ingestion

### OpenTelemetry SDK Configuration

**Spring Boot (Kotlin):**

```kotlin
// build.gradle.kts
dependencies {
    implementation("io.opentelemetry:opentelemetry-api:1.32.0")
    implementation("io.opentelemetry:opentelemetry-sdk:1.32.0")
    implementation("io.opentelemetry:opentelemetry-exporter-otlp:1.32.0")
    implementation("io.opentelemetry.instrumentation:opentelemetry-spring-boot-starter:1.32.0-alpha")
}

// application.yml
otel:
  exporter:
    otlp:
      endpoint: http://tempo:4317
      protocol: grpc
  resource:
    attributes:
      service.name: my-service
      service.version: 1.0.0
      deployment.environment: production
      tenant: tenant-a
  traces:
    sampler:
      probability: 1.0  # 100% sampling for development
```

**Manual Instrumentation:**

```kotlin
import io.opentelemetry.api.trace.Span
import io.opentelemetry.api.trace.Tracer
import io.opentelemetry.context.Context

@Service
class UserService(
    private val tracer: Tracer
) {
    fun getUser(userId: String): User {
        val span = tracer.spanBuilder("getUser")
            .setAttribute("user.id", userId)
            .setAttribute("tenant", getCurrentTenant())
            .startSpan()
        
        return span.makeCurrent().use {
            try {
                // Business logic
                val user = userRepository.findById(userId)
                span.setAttribute("user.found", user != null)
                user
            } catch (e: Exception) {
                span.recordException(e)
                span.setStatus(StatusCode.ERROR, e.message)
                throw e
            } finally {
                span.end()
            }
        }
    }
}
```

### Sampling Strategies

**1. Probabilistic Sampling:**

```yaml
# Sample 10% of traces
otel:
  traces:
    sampler:
      probability: 0.1
```

**2. Rate Limiting Sampling:**

```yaml
# Sample max 100 traces per second
otel:
  traces:
    sampler:
      type: rate_limiting
      arg: 100
```

**3. Parent-Based Sampling:**

```yaml
# Always sample if parent is sampled
otel:
  traces:
    sampler:
      type: parentbased_traceidratio
      arg: 0.1
```

**4. Tail-Based Sampling (Tempo):**

```yaml
# In Tempo config
overrides:
  defaults:
    ingestion:
      rate_strategy: global
      rate_limit_bytes: 15000000  # 15MB/s
      burst_size_bytes: 20000000  # 20MB
```

## Storage Configuration

### Local Storage (Development)

```yaml
storage:
  trace:
    backend: local
    wal:
      path: /var/tempo/wal
    local:
      path: /var/tempo/blocks
```

### S3 Storage (Production)

```yaml
storage:
  trace:
    backend: s3
    wal:
      path: /var/tempo/wal
    s3:
      bucket: tempo-traces
      endpoint: s3.amazonaws.com
      region: us-east-1
      access_key: ${S3_ACCESS_KEY}
      secret_key: ${S3_SECRET_KEY}
```

### GCS Storage

```yaml
storage:
  trace:
    backend: gcs
    wal:
      path: /var/tempo/wal
    gcs:
      bucket_name: tempo-traces
      chunk_buffer_size: 10485760
      endpoint: https://storage.googleapis.com
```

### Azure Blob Storage

```yaml
storage:
  trace:
    backend: azure
    wal:
      path: /var/tempo/wal
    azure:
      container_name: tempo-traces
      storage_account_name: ${AZURE_STORAGE_ACCOUNT}
      storage_account_key: ${AZURE_STORAGE_KEY}
```

## Multi-Tenant Configuration

### Enable Multi-Tenancy

```yaml
auth_enabled: true

distributor:
  receivers:
    otlp:
      protocols:
        grpc:
          endpoint: 0.0.0.0:4317
```

**Send Traces with Tenant ID:**

```kotlin
// Add tenant header in OTLP exporter
val exporter = OtlpGrpcSpanExporter.builder()
    .setEndpoint("http://tempo:4317")
    .addHeader("X-Scope-OrgID", "tenant-a")
    .build()
```

### Per-Tenant Overrides

```yaml
# overrides.yaml
overrides:
  tenant-a:
    ingestion:
      rate_limit_bytes: 50000000  # 50MB/s
      burst_size_bytes: 100000000  # 100MB
    max_bytes_per_trace: 5000000  # 5MB
    max_search_duration: 168h  # 7 days
  
  tenant-b:
    ingestion:
      rate_limit_bytes: 10000000  # 10MB/s
      burst_size_bytes: 20000000  # 20MB
    max_bytes_per_trace: 1000000  # 1MB
    max_search_duration: 24h  # 1 day
```

## Metrics Generator

### Service Graphs

```yaml
metrics_generator:
  processor:
    service_graphs:
      dimensions:
        - tenant
        - namespace
        - cluster
      histogram_buckets: [0.1, 0.2, 0.4, 0.8, 1.6, 3.2, 6.4, 12.8]
      max_items: 10000
      wait: 10s
      workers: 10
```

**Generated Metrics:**

```promql
# Request rate between services
traces_service_graph_request_total

# Request duration
traces_service_graph_request_server_seconds_bucket

# Failed requests
traces_service_graph_request_failed_total
```

### Span Metrics

```yaml
metrics_generator:
  processor:
    span_metrics:
      dimensions:
        - tenant
        - http.method
        - http.status_code
        - db.system
      histogram_buckets: [0.002, 0.004, 0.008, 0.016, 0.032, 0.064, 0.128, 0.256, 0.512, 1.024, 2.048, 4.096]
      enable_target_info: true
```

**Generated Metrics:**

```promql
# Span duration
traces_span_metrics_duration_seconds_bucket

# Span count
traces_span_metrics_calls_total

# Target info
traces_span_metrics_size_total
```

## TraceQL Queries

### Basic Queries

```traceql
# Find all traces
{}

# Find traces for specific service
{service.name="my-service"}

# Find traces with errors
{status=error}

# Find traces for tenant
{tenant="tenant-a"}

# Find slow traces
{duration > 1s}
```

### Advanced Queries

```traceql
# HTTP errors
{span.http.status_code >= 500}

# Database queries
{span.db.system="postgresql"}

# Specific endpoint
{span.http.route="/api/users"}

# Combine conditions
{service.name="my-service" && duration > 500ms && status=error}

# Span attributes
{span.http.method="POST" && span.http.status_code=200}
```

### Aggregations

```traceql
# Count traces
count() by (service.name)

# Average duration
avg(duration) by (service.name)

# Max duration
max(duration) by (service.name, tenant)

# Percentiles
quantile(duration, 0.95) by (service.name)
```

## Performance Optimization

### 1. Adjust Block Size

```yaml
ingester:
  max_block_duration: 5m
  max_block_bytes: 1073741824  # 1GB
```

### 2. Tune Compaction

```yaml
compactor:
  compaction:
    compaction_window: 1h
    max_compaction_objects: 1000000
    max_block_bytes: 107374182400  # 100GB
```

### 3. Query Optimization

```yaml
querier:
  max_concurrent_queries: 20
  search:
    external_hedge_requests_at: 8s
    external_hedge_requests_up_to: 2

query_frontend:
  search:
    max_duration: 0s
  trace_by_id:
    query_shards: 50
    hedge_requests_at: 2s
```

### 4. Sampling

```yaml
# Reduce ingestion volume
overrides:
  defaults:
    ingestion:
      rate_limit_bytes: 15000000
      burst_size_bytes: 20000000
```

## Monitoring Tempo

### Key Metrics

```promql
# Ingestion rate
sum(rate(tempo_distributor_spans_received_total[5m]))

# Query latency
histogram_quantile(0.99,
  sum(rate(tempo_request_duration_seconds_bucket[5m])) by (le)
)

# Block count
tempo_ingester_blocks_per_compactor

# Failed requests
sum(rate(tempo_request_duration_seconds_count{status_code=~"5.."}[5m]))
```

## Troubleshooting

### Common Issues

**1. High Memory Usage:**

```bash
# Check ingester memory
kubectl top pod -n monitoring -l app=tempo-ingester

# Solution: Reduce max_block_duration or max_block_bytes
```

**2. Slow Queries:**

```bash
# Enable query logging
--log.level=debug

# Solution: Increase query_shards, add more queriers
```

**3. Trace Not Found:**

```bash
# Check if trace was ingested
curl http://tempo:3200/api/search?q={traceID="abc123"}

# Common causes:
# - Sampling dropped the trace
# - Trace not yet flushed to storage
# - Retention period expired
```

## Integration with Grafana

### Add Tempo Datasource

```yaml
# datasources.yml
apiVersion: 1

datasources:
  - name: Tempo
    type: tempo
    access: proxy
    url: http://tempo:3200
    jsonData:
      tracesToLogs:
        datasourceUid: loki
        tags: ['job', 'instance', 'pod', 'namespace', 'tenant']
      tracesToMetrics:
        datasourceUid: prometheus
        tags:
          - key: service.name
            value: job
      serviceMap:
        datasourceUid: prometheus
      nodeGraph:
        enabled: true
      search:
        hide: false
      lokiSearch:
        datasourceUid: loki
```

## Next Steps

1. **Instrument Applications**: Add OpenTelemetry SDK to services
2. **Configure Sampling**: Set appropriate sampling rates
3. **Set Up Service Graphs**: Enable metrics generator
4. **Integrate with Grafana**: Add Tempo datasource and explore traces
5. **Configure Retention**: Set block retention policies

## References

- [Grafana Tempo Documentation](https://grafana.com/docs/tempo/latest/)
- [Tempo Setup Guide (Last9)](https://last9.io/blog/grafana-tempo-setup-configuration-and-best-practices/)
- [Tempo Monolithic Mode (Red Hat)](https://developers.redhat.com/articles/2024/08/14/introducing-tempo-monolithic-mode)
- [TraceQL Documentation](https://grafana.com/docs/tempo/latest/traceql/)
- [OpenTelemetry Documentation](https://opentelemetry.io/docs/)
