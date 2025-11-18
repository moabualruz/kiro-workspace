# Loki Setup Guide

## Overview

Grafana Loki is a horizontally scalable, highly available log aggregation system inspired by Prometheus. This guide covers installation, configuration, log shipping with Promtail (and Grafana Alloy), and log retention strategies.

**Research Sources:**

- [Grafana Loki Official Documentation](https://grafana.com/docs/loki/latest/)
- [Loki Retention with Compactor (2024)](https://medium.com/@aditya.hilman_10961/enabling-log-retention-in-loki-with-compactor-fe3de2002b47)
- [Promtail Deprecation Notice](https://grafana.com/docs/loki/latest/send-data/promtail/) - Promtail enters LTS Feb 2025, EOL March 2026

**Important Note:** Promtail is being deprecated in favor of Grafana Alloy. This guide covers both for transition purposes.

## Installation Methods

### 1. Docker Installation (Development)

**Docker Compose:**

```yaml
version: '3.8'

services:
  loki:
    image: grafana/loki:2.9.3
    container_name: loki
    ports:
      - "3100:3100"
    volumes:
      - ./loki-config.yml:/etc/loki/local-config.yaml
      - loki-data:/loki
    command: -config.file=/etc/loki/local-config.yaml
    restart: unless-stopped
    networks:
      - monitoring

  promtail:
    image: grafana/promtail:2.9.3
    container_name: promtail
    volumes:
      - ./promtail-config.yml:/etc/promtail/config.yml
      - /var/log:/var/log:ro
      - /var/lib/docker/containers:/var/lib/docker/containers:ro
    command: -config.file=/etc/promtail/config.yml
    restart: unless-stopped
    networks:
      - monitoring
    depends_on:
      - loki

volumes:
  loki-data:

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

# Install Loki (Simple Scalable mode)
helm install loki grafana/loki \
  --namespace monitoring \
  --create-namespace \
  --set loki.auth_enabled=false \
  --set loki.commonConfig.replication_factor=3 \
  --set loki.storage.type=s3
```

**Custom Values (values.yaml):**

```yaml
loki:
  auth_enabled: false
  
  commonConfig:
    replication_factor: 3
  
  storage:
    type: s3
    bucketNames:
      chunks: loki-chunks
      ruler: loki-ruler
      admin: loki-admin
    s3:
      endpoint: s3.amazonaws.com
      region: us-east-1
      secretAccessKey: ${S3_SECRET_KEY}
      accessKeyId: ${S3_ACCESS_KEY}
      s3ForcePathStyle: false
      insecure: false
  
  schemaConfig:
    configs:
      - from: 2024-01-01
        store: tsdb
        object_store: s3
        schema: v13
        index:
          prefix: loki_index_
          period: 24h
  
  limits_config:
    retention_period: 30d
    ingestion_rate_mb: 10
    ingestion_burst_size_mb: 20
    max_query_series: 10000
    max_query_parallelism: 32
  
  compactor:
    working_directory: /data/compactor
    shared_store: s3
    compaction_interval: 10m
    retention_enabled: true
    retention_delete_delay: 2h
    retention_delete_worker_count: 150

# Resource allocation
read:
  replicas: 3
  resources:
    requests:
      cpu: 500m
      memory: 1Gi
    limits:
      cpu: 2000m
      memory: 4Gi

write:
  replicas: 3
  resources:
    requests:
      cpu: 500m
      memory: 1Gi
    limits:
      cpu: 2000m
      memory: 4Gi

backend:
  replicas: 3
  resources:
    requests:
      cpu: 500m
      memory: 1Gi
    limits:
      cpu: 2000m
      memory: 4Gi

# Promtail configuration
promtail:
  enabled: true
  config:
    clients:
      - url: http://loki-gateway/loki/api/v1/push
```

## Loki Configuration

### loki-config.yml (Single Binary Mode)

```yaml
auth_enabled: false

server:
  http_listen_port: 3100
  grpc_listen_port: 9096
  log_level: info

common:
  path_prefix: /loki
  storage:
    filesystem:
      chunks_directory: /loki/chunks
      rules_directory: /loki/rules
  replication_factor: 1
  ring:
    instance_addr: 127.0.0.1
    kvstore:
      store: inmemory

schema_config:
  configs:
    - from: 2024-01-01
      store: tsdb
      object_store: filesystem
      schema: v13
      index:
        prefix: index_
        period: 24h

storage_config:
  tsdb_shipper:
    active_index_directory: /loki/tsdb-index
    cache_location: /loki/tsdb-cache
    cache_ttl: 24h
  
  filesystem:
    directory: /loki/chunks

limits_config:
  # Ingestion limits
  ingestion_rate_strategy: global
  ingestion_rate_mb: 10
  ingestion_burst_size_mb: 20
  max_line_size: 256KB
  max_line_size_truncate: false
  
  # Query limits
  max_query_length: 721h  # 30 days
  max_query_parallelism: 32
  max_query_series: 10000
  max_streams_per_user: 0
  max_global_streams_per_user: 0
  
  # Retention
  retention_period: 30d
  
  # Per-tenant limits (if auth_enabled: true)
  per_tenant_override_config: /etc/loki/overrides.yml

compactor:
  working_directory: /loki/compactor
  shared_store: filesystem
  compaction_interval: 10m
  retention_enabled: true
  retention_delete_delay: 2h
  retention_delete_worker_count: 150

query_range:
  align_queries_with_step: true
  max_retries: 5
  cache_results: true
  results_cache:
    cache:
      embedded_cache:
        enabled: true
        max_size_mb: 100

ruler:
  storage:
    type: local
    local:
      directory: /loki/rules
  rule_path: /loki/rules-temp
  alertmanager_url: http://alertmanager:9093
  ring:
    kvstore:
      store: inmemory
  enable_api: true

analytics:
  reporting_enabled: false
```

### loki-config.yml (Distributed Mode - S3 Storage)

```yaml
auth_enabled: false

server:
  http_listen_port: 3100
  grpc_listen_port: 9096
  log_level: info

common:
  path_prefix: /loki
  storage:
    s3:
      endpoint: s3.amazonaws.com
      bucketnames: loki-chunks
      region: us-east-1
      access_key_id: ${S3_ACCESS_KEY}
      secret_access_key: ${S3_SECRET_KEY}
      s3forcepathstyle: false
      insecure: false
  replication_factor: 3
  ring:
    instance_addr: ${POD_IP}
    kvstore:
      store: memberlist

memberlist:
  join_members:
    - loki-memberlist

schema_config:
  configs:
    - from: 2024-01-01
      store: tsdb
      object_store: s3
      schema: v13
      index:
        prefix: loki_index_
        period: 24h

storage_config:
  tsdb_shipper:
    active_index_directory: /loki/tsdb-index
    cache_location: /loki/tsdb-cache
    cache_ttl: 24h
    shared_store: s3
  
  aws:
    s3: s3://us-east-1/loki-chunks
    s3forcepathstyle: false

limits_config:
  ingestion_rate_strategy: global
  ingestion_rate_mb: 10
  ingestion_burst_size_mb: 20
  max_query_length: 721h
  max_query_parallelism: 32
  retention_period: 30d
  split_queries_by_interval: 15m

compactor:
  working_directory: /loki/compactor
  shared_store: s3
  compaction_interval: 10m
  retention_enabled: true
  retention_delete_delay: 2h
  retention_delete_worker_count: 150

query_scheduler:
  max_outstanding_requests_per_tenant: 256

frontend:
  max_outstanding_per_tenant: 256
  compress_responses: true

query_range:
  align_queries_with_step: true
  max_retries: 5
  parallelise_shardable_queries: true
  cache_results: true
```

## Promtail Configuration (Legacy - LTS until March 2026)

### promtail-config.yml

```yaml
server:
  http_listen_port: 9080
  grpc_listen_port: 0
  log_level: info

positions:
  filename: /tmp/positions.yaml

clients:
  - url: http://loki:3100/loki/api/v1/push
    # Optional: Basic auth
    # basic_auth:
    #   username: user
    #   password: pass
    
    # Optional: Tenant ID for multi-tenancy
    # tenant_id: tenant-a
    
    # Batching configuration
    batchwait: 1s
    batchsize: 1048576  # 1MB
    
    # Retry configuration
    backoff_config:
      min_period: 500ms
      max_period: 5m
      max_retries: 10

scrape_configs:
  # Docker container logs
  - job_name: docker
    docker_sd_configs:
      - host: unix:///var/run/docker.sock
        refresh_interval: 5s
    relabel_configs:
      # Extract container name
      - source_labels: ['__meta_docker_container_name']
        regex: '/(.*)'
        target_label: 'container'
      
      # Extract container labels as Loki labels
      - source_labels: ['__meta_docker_container_label_com_docker_compose_service']
        target_label: 'service'
      
      - source_labels: ['__meta_docker_container_label_tenant']
        target_label: 'tenant'
      
      # Set log path
      - source_labels: ['__meta_docker_container_id']
        target_label: '__path__'
        replacement: '/var/lib/docker/containers/$1/*.log'
    
    pipeline_stages:
      # Parse JSON logs from Docker
      - json:
          expressions:
            output: log
            stream: stream
            timestamp: time
      
      # Extract timestamp
      - timestamp:
          source: timestamp
          format: RFC3339Nano
      
      # Set log line
      - output:
          source: output
  
  # System logs
  - job_name: system
    static_configs:
      - targets:
          - localhost
        labels:
          job: varlogs
          __path__: /var/log/*.log
    
    pipeline_stages:
      # Parse syslog format
      - regex:
          expression: '^(?P<timestamp>\S+\s+\d+\s+\d+:\d+:\d+)\s+(?P<hostname>\S+)\s+(?P<app>\S+)(\[(?P<pid>\d+)\])?: (?P<message>.*)$'
      
      - labels:
          hostname:
          app:
      
      - timestamp:
          source: timestamp
          format: 'Jan _2 15:04:05'
      
      - output:
          source: message
  
  # Application logs (Spring Boot)
  - job_name: spring-boot
    static_configs:
      - targets:
          - localhost
        labels:
          job: spring-boot
          app: my-service
          __path__: /var/log/spring-boot/*.log
    
    pipeline_stages:
      # Parse Spring Boot JSON logs
      - json:
          expressions:
            timestamp: timestamp
            level: level
            thread: thread
            logger: logger
            message: message
            tenant: tenant
            trace_id: trace_id
            span_id: span_id
      
      - labels:
          level:
          tenant:
          trace_id:
          span_id:
      
      - timestamp:
          source: timestamp
          format: RFC3339
      
      - output:
          source: message
  
  # Kubernetes pod logs
  - job_name: kubernetes-pods
    kubernetes_sd_configs:
      - role: pod
    
    relabel_configs:
      # Only scrape pods with logging annotation
      - source_labels: [__meta_kubernetes_pod_annotation_prometheus_io_scrape]
        action: keep
        regex: true
      
      # Extract namespace
      - source_labels: [__meta_kubernetes_namespace]
        target_label: namespace
      
      # Extract pod name
      - source_labels: [__meta_kubernetes_pod_name]
        target_label: pod
      
      # Extract container name
      - source_labels: [__meta_kubernetes_pod_container_name]
        target_label: container
      
      # Extract tenant from namespace (if using namespace-per-tenant)
      - source_labels: [__meta_kubernetes_namespace]
        regex: tenant-(.+)
        target_label: tenant
      
      # Set log path
      - source_labels: [__meta_kubernetes_pod_uid, __meta_kubernetes_pod_container_name]
        target_label: __path__
        replacement: /var/log/pods/*$1*/*$2*/*.log
    
    pipeline_stages:
      # Parse Kubernetes log format
      - cri: {}
      
      # Extract JSON from log line if present
      - json:
          expressions:
            level: level
            trace_id: trace_id
            span_id: span_id
      
      - labels:
          level:
          trace_id:
          span_id:
```

## Grafana Alloy Configuration (Recommended Replacement for Promtail)

### alloy-config.alloy

```hcl
// Loki client configuration
loki.write "default" {
  endpoint {
    url = "http://loki:3100/loki/api/v1/push"
    
    // Optional: Multi-tenancy
    // tenant_id = "tenant-a"
    
    // Batching
    batch_wait = "1s"
    batch_size = 1048576  // 1MB
  }
}

// Docker container logs
discovery.docker "containers" {
  host = "unix:///var/run/docker.sock"
}

loki.source.docker "containers" {
  host       = "unix:///var/run/docker.sock"
  targets    = discovery.docker.containers.targets
  forward_to = [loki.process.docker.receiver]
}

loki.process "docker" {
  // Extract JSON fields
  stage.json {
    expressions = {
      output    = "log",
      stream    = "stream",
      timestamp = "time",
    }
  }
  
  // Parse timestamp
  stage.timestamp {
    source = "timestamp"
    format = "RFC3339Nano"
  }
  
  // Extract labels from Docker metadata
  stage.labels {
    values = {
      container = "__meta_docker_container_name",
      service   = "__meta_docker_container_label_com_docker_compose_service",
      tenant    = "__meta_docker_container_label_tenant",
    }
  }
  
  forward_to = [loki.write.default.receiver]
}

// Kubernetes pod logs
discovery.kubernetes "pods" {
  role = "pod"
}

loki.source.kubernetes "pods" {
  targets    = discovery.kubernetes.pods.targets
  forward_to = [loki.process.kubernetes.receiver]
}

loki.process "kubernetes" {
  // Parse CRI format
  stage.cri {}
  
  // Extract JSON if present
  stage.json {
    expressions = {
      level    = "level",
      trace_id = "trace_id",
      span_id  = "span_id",
    }
  }
  
  // Add labels
  stage.labels {
    values = {
      namespace = "__meta_kubernetes_namespace",
      pod       = "__meta_kubernetes_pod_name",
      container = "__meta_kubernetes_pod_container_name",
    }
  }
  
  // Extract tenant from namespace
  stage.regex {
    expression = "tenant-(?P<tenant>.+)"
    source     = "namespace"
  }
  
  stage.labels {
    values = {
      tenant = "tenant",
    }
  }
  
  forward_to = [loki.write.default.receiver]
}

// File-based logs
local.file_match "logs" {
  path_targets = [{
    __path__ = "/var/log/*.log",
    job      = "varlogs",
  }]
}

loki.source.file "logs" {
  targets    = local.file_match.logs.targets
  forward_to = [loki.process.logs.receiver]
}

loki.process "logs" {
  // Parse syslog format
  stage.regex {
    expression = "^(?P<timestamp>\\S+\\s+\\d+\\s+\\d+:\\d+:\\d+)\\s+(?P<hostname>\\S+)\\s+(?P<app>\\S+)(\\[(?P<pid>\\d+)\\])?: (?P<message>.*)$"
  }
  
  stage.labels {
    values = {
      hostname = "hostname",
      app      = "app",
    }
  }
  
  stage.timestamp {
    source = "timestamp"
    format = "Jan _2 15:04:05"
  }
  
  forward_to = [loki.write.default.receiver]
}
```

## Log Retention Strategies

### 1. Compactor-Based Retention (Recommended)

**Enable in Loki Config:**

```yaml
compactor:
  working_directory: /loki/compactor
  shared_store: s3
  compaction_interval: 10m
  retention_enabled: true
  retention_delete_delay: 2h
  retention_delete_worker_count: 150

limits_config:
  retention_period: 30d
```

**Per-Tenant Retention:**

```yaml
# overrides.yml
overrides:
  tenant-a:
    retention_period: 90d
  tenant-b:
    retention_period: 30d
  tenant-c:
    retention_period: 7d
```

### 2. Table Manager Retention (Legacy)

```yaml
table_manager:
  retention_deletes_enabled: true
  retention_period: 720h  # 30 days
```

### 3. Storage-Level Retention

**S3 Lifecycle Policy:**

```json
{
  "Rules": [
    {
      "Id": "DeleteOldLogs",
      "Status": "Enabled",
      "Prefix": "loki/",
      "Expiration": {
        "Days": 30
      }
    }
  ]
}
```

## Multi-Tenant Configuration

### Enable Authentication

```yaml
auth_enabled: true

server:
  http_listen_port: 3100
  grpc_listen_port: 9096

# Use X-Scope-OrgID header for tenant identification
```

**Send Logs with Tenant ID:**

```yaml
# Promtail
clients:
  - url: http://loki:3100/loki/api/v1/push
    tenant_id: tenant-a
```

**Query with Tenant ID:**

```bash
curl -H "X-Scope-OrgID: tenant-a" \
  http://loki:3100/loki/api/v1/query_range \
  --data-urlencode 'query={job="app"}'
```

### Per-Tenant Limits

```yaml
# overrides.yml
overrides:
  tenant-a:
    ingestion_rate_mb: 20
    ingestion_burst_size_mb: 40
    max_query_length: 721h
    max_streams_per_user: 100000
    retention_period: 90d
  
  tenant-b:
    ingestion_rate_mb: 5
    ingestion_burst_size_mb: 10
    max_query_length: 168h
    max_streams_per_user: 10000
    retention_period: 7d
```

## LogQL Query Examples

### Basic Queries

```logql
# All logs from a job
{job="spring-boot"}

# Logs with specific label
{job="spring-boot", level="error"}

# Logs matching regex
{job="spring-boot"} |= "exception"

# Logs NOT matching regex
{job="spring-boot"} != "health check"

# Case-insensitive search
{job="spring-boot"} |~ "(?i)error"
```

### Filtering and Parsing

```logql
# Parse JSON and filter
{job="spring-boot"} 
  | json 
  | level="ERROR" 
  | tenant="tenant-a"

# Extract fields with regex
{job="spring-boot"} 
  | regexp "user=(?P<user>\\w+)" 
  | user="john"

# Line format
{job="spring-boot"} 
  | json 
  | line_format "{{.timestamp}} {{.level}} {{.message}}"
```

### Aggregations

```logql
# Count logs per minute
sum(count_over_time({job="spring-boot"}[1m]))

# Error rate
sum(rate({job="spring-boot", level="error"}[5m])) 
  / 
sum(rate({job="spring-boot"}[5m]))

# Top 10 error messages
topk(10, 
  sum by (message) (
    count_over_time({job="spring-boot", level="error"}[1h])
  )
)

# Logs per tenant
sum by (tenant) (count_over_time({job="spring-boot"}[5m]))
```

### Trace Correlation

```logql
# Find logs for specific trace
{job="spring-boot"} | json | trace_id="abc123def456"

# Find all logs in time range around trace
{job="spring-boot"} 
  | json 
  | trace_id="abc123def456" 
  | __timestamp__ >= 1640000000 
  | __timestamp__ <= 1640003600
```

## Performance Optimization

### 1. Use Appropriate Labels

```yaml
# Good - Low cardinality
{job="spring-boot", level="error", tenant="tenant-a"}

# Bad - High cardinality (avoid)
{job="spring-boot", user_id="12345", request_id="abc-def"}
```

### 2. Limit Query Time Range

```logql
# Good - Limited range
{job="spring-boot"}[1h]

# Bad - Large range
{job="spring-boot"}[30d]
```

### 3. Use Query Caching

```yaml
query_range:
  cache_results: true
  results_cache:
    cache:
      embedded_cache:
        enabled: true
        max_size_mb: 100
```

### 4. Parallelize Queries

```yaml
limits_config:
  max_query_parallelism: 32
  split_queries_by_interval: 15m
```

## Monitoring Loki

### Key Metrics

```promql
# Ingestion rate
sum(rate(loki_distributor_bytes_received_total[5m]))

# Query performance
histogram_quantile(0.99, 
  sum(rate(loki_request_duration_seconds_bucket[5m])) by (le)
)

# Active streams
loki_ingester_streams

# Failed requests
sum(rate(loki_request_duration_seconds_count{status_code=~"5.."}[5m]))
```

## Troubleshooting

### Common Issues

**1. High Memory Usage:**

```bash
# Check stream count
curl http://loki:3100/metrics | grep loki_ingester_streams

# Solution: Reduce label cardinality
```

**2. Slow Queries:**

```bash
# Enable query logging
--log.level=debug

# Solution: Limit time range, use recording rules
```

**3. Ingestion Failures:**

```bash
# Check distributor logs
kubectl logs -n monitoring loki-distributor-0

# Common causes:
# - Rate limits exceeded
# - Invalid labels
# - Timestamp out of order
```

## Next Steps

1. **Integrate with Grafana**: Add Loki as datasource (see `grafana-setup.md`)
2. **Set Up Alerting**: Create LogQL-based alerts
3. **Configure Retention**: Set up compactor and retention policies
4. **Migrate to Alloy**: Plan migration from Promtail to Grafana Alloy
5. **Optimize Queries**: Create common query templates

## References

- [Grafana Loki Documentation](https://grafana.com/docs/loki/latest/)
- [Loki Retention with Compactor (2024)](https://medium.com/@aditya.hilman_10961/enabling-log-retention-in-loki-with-compactor-fe3de2002b47)
- [Promtail Configuration](https://grafana.com/docs/loki/latest/send-data/promtail/configuration/)
- [Grafana Alloy Documentation](https://grafana.com/docs/alloy/latest/)
- [LogQL Query Language](https://grafana.com/docs/loki/latest/query/)
