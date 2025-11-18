# Prometheus Setup Guide

## Overview

Prometheus is an open-source monitoring and alerting toolkit designed for reliability and scalability. This guide covers installation, configuration, scrape targets, and alerting rules for multi-tenant enterprise environments.

**Research Sources:**

- [Prometheus Official Documentation](https://prometheus.io/docs/)
- [Prometheus Best Practices - Better Stack (2025)](https://betterstack.com/community/guides/monitoring/prometheus-best-practices/)
- [Prometheus Best Practices - CloudRaft (2024)](https://www.cloudraft.io/blog/prometheus-best-practices)

## Installation Methods

### 1. Binary Installation (Development/Testing)

**Download and Install:**

```bash
# Download latest version
wget https://github.com/prometheus/prometheus/releases/download/v2.48.0/prometheus-2.48.0.linux-amd64.tar.gz

# Extract
tar xvfz prometheus-2.48.0.linux-amd64.tar.gz
cd prometheus-2.48.0.linux-amd64

# Run Prometheus
./prometheus --config.file=prometheus.yml
```

**Pros:**

- Quick setup for development
- Easy to test configurations
- No container overhead

**Cons:**

- Manual updates required
- Not suitable for production
- No automatic restart on failure

### 2. Docker Installation (Recommended for Development)

**Docker Compose:**

```yaml
version: '3.8'

services:
  prometheus:
    image: prom/prometheus:v2.48.0
    container_name: prometheus
    ports:
      - "9090:9090"
    volumes:
      - ./prometheus.yml:/etc/prometheus/prometheus.yml
      - ./alerts:/etc/prometheus/alerts
      - prometheus-data:/prometheus
    command:
      - '--config.file=/etc/prometheus/prometheus.yml'
      - '--storage.tsdb.path=/prometheus'
      - '--storage.tsdb.retention.time=30d'
      - '--web.enable-lifecycle'
      - '--web.enable-admin-api'
    restart: unless-stopped
    networks:
      - monitoring

volumes:
  prometheus-data:

networks:
  monitoring:
    driver: bridge
```

**Start Prometheus:**

```bash
docker-compose up -d prometheus
```

### 3. Kubernetes Installation (Production)

**Using Helm Chart:**

```bash
# Add Prometheus community Helm repository
helm repo add prometheus-community https://prometheus-community.github.io/helm-charts
helm repo update

# Install Prometheus
helm install prometheus prometheus-community/prometheus \
  --namespace monitoring \
  --create-namespace \
  --set server.retention=30d \
  --set server.persistentVolume.size=50Gi \
  --set alertmanager.enabled=true
```

**Custom Values (values.yaml):**

```yaml
server:
  retention: 30d
  persistentVolume:
    enabled: true
    size: 50Gi
    storageClass: fast-ssd
  
  resources:
    requests:
      cpu: 500m
      memory: 2Gi
    limits:
      cpu: 2000m
      memory: 8Gi
  
  global:
    scrape_interval: 15s
    scrape_timeout: 10s
    evaluation_interval: 15s

alertmanager:
  enabled: true
  persistentVolume:
    enabled: true
    size: 10Gi

nodeExporter:
  enabled: true

pushgateway:
  enabled: false
```

## Configuration Best Practices

### prometheus.yml Structure

```yaml
# Global configuration
global:
  scrape_interval: 15s      # Default scrape interval
  scrape_timeout: 10s       # Scrape timeout
  evaluation_interval: 15s  # Rule evaluation interval
  
  # Attach labels to all time series
  external_labels:
    cluster: 'production'
    region: 'us-east-1'
    environment: 'prod'

# Alertmanager configuration
alerting:
  alertmanagers:
    - static_configs:
        - targets:
            - alertmanager:9093
      timeout: 10s

# Load alerting rules
rule_files:
  - '/etc/prometheus/alerts/*.yml'

# Scrape configurations
scrape_configs:
  # Prometheus self-monitoring
  - job_name: 'prometheus'
    static_configs:
      - targets: ['localhost:9090']
  
  # Spring Boot applications
  - job_name: 'spring-boot-apps'
    metrics_path: '/actuator/prometheus'
    scrape_interval: 15s
    static_configs:
      - targets:
          - 'app-service-1:8080'
          - 'app-service-2:8080'
    relabel_configs:
      # Add tenant label from target labels
      - source_labels: [__address__]
        target_label: instance
      - source_labels: [tenant_id]
        target_label: tenant
  
  # Kubernetes service discovery
  - job_name: 'kubernetes-pods'
    kubernetes_sd_configs:
      - role: pod
    relabel_configs:
      # Only scrape pods with prometheus.io/scrape annotation
      - source_labels: [__meta_kubernetes_pod_annotation_prometheus_io_scrape]
        action: keep
        regex: true
      # Use custom metrics path if specified
      - source_labels: [__meta_kubernetes_pod_annotation_prometheus_io_path]
        action: replace
        target_label: __metrics_path__
        regex: (.+)
      # Use custom port if specified
      - source_labels: [__address__, __meta_kubernetes_pod_annotation_prometheus_io_port]
        action: replace
        regex: ([^:]+)(?::\d+)?;(\d+)
        replacement: $1:$2
        target_label: __address__
      # Add namespace label
      - source_labels: [__meta_kubernetes_namespace]
        target_label: kubernetes_namespace
      # Add pod name label
      - source_labels: [__meta_kubernetes_pod_name]
        target_label: kubernetes_pod_name
      # Extract tenant from namespace (if using namespace-per-tenant)
      - source_labels: [__meta_kubernetes_namespace]
        regex: tenant-(.+)
        target_label: tenant
  
  # Node Exporter for system metrics
  - job_name: 'node-exporter'
    static_configs:
      - targets:
          - 'node-exporter:9100'
  
  # PostgreSQL Exporter
  - job_name: 'postgres-exporter'
    static_configs:
      - targets:
          - 'postgres-exporter:9187'
    relabel_configs:
      - source_labels: [tenant_id]
        target_label: tenant
  
  # Kafka Exporter
  - job_name: 'kafka-exporter'
    static_configs:
      - targets:
          - 'kafka-exporter:9308'
  
  # Redis Exporter
  - job_name: 'redis-exporter'
    static_configs:
      - targets:
          - 'redis-exporter:9121'
```

## Metric Naming Conventions

### Best Practices (2024/2025)

**1. Follow Standard Naming Pattern:**

```
<namespace>_<subsystem>_<name>_<unit>
```

**Examples:**

```
# Good
http_requests_total
http_request_duration_seconds
database_connections_active
kafka_consumer_lag_messages

# Bad
httpRequests          # Use snake_case, not camelCase
request_time          # Missing unit
total_http_requests   # Wrong order
```

**2. Use Appropriate Metric Types:**

- **Counter**: Monotonically increasing values (requests, errors)
- **Gauge**: Values that can go up or down (memory, connections)
- **Histogram**: Distribution of values (latency, request size)
- **Summary**: Similar to histogram but with quantiles

**3. Label Best Practices:**

```yaml
# Good - Low cardinality labels
http_requests_total{method="GET", status="200", endpoint="/api/users"}

# Bad - High cardinality labels (avoid)
http_requests_total{user_id="12345", request_id="abc-def-ghi"}
```

**Key Rules:**

- Keep label cardinality low (< 10 values per label)
- Never use user IDs, request IDs, or timestamps as labels
- Use tenant_id for multi-tenancy (limited number of tenants)
- Avoid labels with unbounded values

## Scrape Target Configuration

### Service Discovery Methods

**1. Static Configuration:**

```yaml
scrape_configs:
  - job_name: 'static-services'
    static_configs:
      - targets:
          - 'service-1:8080'
          - 'service-2:8080'
        labels:
          environment: 'production'
          tenant: 'tenant-a'
```

**2. File-Based Service Discovery:**

```yaml
scrape_configs:
  - job_name: 'file-sd'
    file_sd_configs:
      - files:
          - '/etc/prometheus/targets/*.json'
        refresh_interval: 30s
```

**Target File (targets/services.json):**

```json
[
  {
    "targets": ["service-1:8080", "service-2:8080"],
    "labels": {
      "job": "api-services",
      "environment": "production",
      "tenant": "tenant-a"
    }
  }
]
```

**3. Kubernetes Service Discovery:**

```yaml
scrape_configs:
  - job_name: 'kubernetes-services'
    kubernetes_sd_configs:
      - role: service
    relabel_configs:
      - source_labels: [__meta_kubernetes_service_annotation_prometheus_io_scrape]
        action: keep
        regex: true
```

**Service Annotation:**

```yaml
apiVersion: v1
kind: Service
metadata:
  name: my-service
  annotations:
    prometheus.io/scrape: "true"
    prometheus.io/port: "8080"
    prometheus.io/path: "/actuator/prometheus"
```

## Multi-Tenant Configuration

### Tenant Isolation Strategies

**1. Namespace-Based (Kubernetes):**

```yaml
scrape_configs:
  - job_name: 'tenant-services'
    kubernetes_sd_configs:
      - role: pod
        namespaces:
          names:
            - tenant-a
            - tenant-b
            - tenant-c
    relabel_configs:
      - source_labels: [__meta_kubernetes_namespace]
        regex: tenant-(.+)
        target_label: tenant
```

**2. Label-Based:**

```yaml
scrape_configs:
  - job_name: 'multi-tenant-apps'
    static_configs:
      - targets: ['app:8080']
    relabel_configs:
      - source_labels: [__param_tenant]
        target_label: tenant
```

**3. Federation (Separate Prometheus per Tenant):**

```yaml
# Central Prometheus federates from tenant Prometheus instances
scrape_configs:
  - job_name: 'federate-tenants'
    honor_labels: true
    metrics_path: '/federate'
    params:
      'match[]':
        - '{job="tenant-metrics"}'
    static_configs:
      - targets:
          - 'tenant-a-prometheus:9090'
          - 'tenant-b-prometheus:9090'
```

## Storage and Retention

### TSDB Configuration

```yaml
# Command-line flags
--storage.tsdb.path=/prometheus
--storage.tsdb.retention.time=30d
--storage.tsdb.retention.size=50GB
--storage.tsdb.wal-compression
```

**Retention Strategies:**

- **Short-term (7-15 days)**: High-resolution metrics for recent analysis
- **Medium-term (30-90 days)**: Standard retention for most use cases
- **Long-term (1+ year)**: Use remote storage (Thanos, Cortex, Mimir)

### Remote Storage Integration

**Thanos Integration:**

```yaml
# prometheus.yml
global:
  external_labels:
    cluster: 'prod-cluster'
    replica: 'prometheus-1'

# Add Thanos sidecar
# docker-compose.yml
services:
  thanos-sidecar:
    image: thanosio/thanos:v0.32.0
    command:
      - 'sidecar'
      - '--tsdb.path=/prometheus'
      - '--prometheus.url=http://prometheus:9090'
      - '--objstore.config-file=/etc/thanos/bucket.yml'
    volumes:
      - prometheus-data:/prometheus
      - ./thanos-bucket.yml:/etc/thanos/bucket.yml
```

## Performance Tuning

### Resource Allocation

**Memory Calculation:**

```
Memory = (ingested_samples_per_second * scrape_interval * retention_time * 2 bytes) + overhead
```

**Example:**

- 1M samples/sec
- 15s scrape interval
- 30 days retention
- Memory needed: ~5-8 GB

### Query Optimization

**1. Use Recording Rules for Expensive Queries:**

```yaml
groups:
  - name: aggregation_rules
    interval: 30s
    rules:
      - record: job:http_requests:rate5m
        expr: sum(rate(http_requests_total[5m])) by (job)
      
      - record: tenant:http_requests:rate5m
        expr: sum(rate(http_requests_total[5m])) by (tenant)
```

**2. Limit Query Range:**

```promql
# Good - Limited time range
rate(http_requests_total[5m])

# Bad - Unbounded query
http_requests_total
```

## Security Best Practices

### Authentication and Authorization

**1. Basic Auth:**

```yaml
# web-config.yml
basic_auth_users:
  admin: $2y$10$hashed_password_here
```

**Start with auth:**

```bash
prometheus --config.file=prometheus.yml --web.config.file=web-config.yml
```

**2. TLS Configuration:**

```yaml
# web-config.yml
tls_server_config:
  cert_file: /etc/prometheus/tls/server.crt
  key_file: /etc/prometheus/tls/server.key
  client_auth_type: RequireAndVerifyClientCert
  client_ca_file: /etc/prometheus/tls/ca.crt
```

### Network Security

**1. Firewall Rules:**

```bash
# Allow only specific IPs to access Prometheus
iptables -A INPUT -p tcp --dport 9090 -s 10.0.0.0/8 -j ACCEPT
iptables -A INPUT -p tcp --dport 9090 -j DROP
```

**2. Kubernetes Network Policies:**

```yaml
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: prometheus-access
  namespace: monitoring
spec:
  podSelector:
    matchLabels:
      app: prometheus
  policyTypes:
    - Ingress
  ingress:
    - from:
        - namespaceSelector:
            matchLabels:
              name: monitoring
        - podSelector:
            matchLabels:
              app: grafana
      ports:
        - protocol: TCP
          port: 9090
```

## Monitoring Prometheus Itself

### Key Metrics to Watch

```promql
# Prometheus is up
up{job="prometheus"}

# Scrape duration
prometheus_target_scrape_duration_seconds

# Failed scrapes
rate(prometheus_target_scrapes_failed_total[5m])

# TSDB size
prometheus_tsdb_storage_blocks_bytes

# Memory usage
process_resident_memory_bytes{job="prometheus"}

# Query duration
prometheus_engine_query_duration_seconds
```

### Health Checks

```bash
# Check Prometheus health
curl http://localhost:9090/-/healthy

# Check readiness
curl http://localhost:9090/-/ready

# Reload configuration
curl -X POST http://localhost:9090/-/reload
```

## Troubleshooting

### Common Issues

**1. High Memory Usage:**

```bash
# Check cardinality
curl http://localhost:9090/api/v1/status/tsdb | jq .

# Identify high-cardinality metrics
promtool tsdb analyze /prometheus/data
```

**Solution:**

- Reduce label cardinality
- Decrease retention time
- Use recording rules
- Increase memory allocation

**2. Slow Queries:**

```bash
# Enable query logging
--query.log-file=/var/log/prometheus/queries.log
```

**Solution:**

- Use recording rules for complex queries
- Limit query time range
- Optimize PromQL expressions
- Add more resources

**3. Scrape Failures:**

```promql
# Check failed scrapes
up == 0

# Check scrape duration
prometheus_target_scrape_duration_seconds > 10
```

**Solution:**

- Increase scrape timeout
- Check network connectivity
- Verify target endpoints
- Review target configuration

## Next Steps

1. **Set up Alerting**: Configure Alertmanager and alert rules (see `prometheus-alerting-rules/`)
2. **Integrate with Grafana**: Connect Prometheus as a data source (see `../grafana-setup.md`)
3. **Configure Recording Rules**: Create aggregation rules for common queries
4. **Set up Remote Storage**: Implement long-term storage with Thanos or Mimir
5. **Enable Federation**: Set up multi-cluster monitoring if needed

## References

- [Prometheus Official Documentation](https://prometheus.io/docs/)
- [Prometheus Best Practices (2025)](https://betterstack.com/community/guides/monitoring/prometheus-best-practices/)
- [Prometheus Configuration Best Practices](https://prometheus.io/docs/practices/)
- [PromQL Basics](https://prometheus.io/docs/prometheus/latest/querying/basics/)
- [Prometheus Operator for Kubernetes](https://github.com/prometheus-operator/prometheus-operator)
