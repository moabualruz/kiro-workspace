# Grafana Dashboard Examples

This directory contains example Grafana dashboards for microservices observability.

## Dashboards

1. **service-health.json** - Service health overview (RED metrics)
2. **service-latency.json** - Latency analysis and percentiles
3. **service-errors.json** - Error tracking and analysis
4. **service-throughput.json** - Request throughput and capacity

## Usage

### Import via Grafana UI

1. Open Grafana
2. Go to Dashboards → Import
3. Upload JSON file or paste JSON content
4. Select Prometheus datasource
5. Click Import

### Provision via Configuration

Add to `grafana/provisioning/dashboards/dashboards.yml`:

```yaml
apiVersion: 1

providers:
  - name: 'Microservices'
    orgId: 1
    folder: 'Microservices'
    type: file
    options:
      path: /etc/grafana/dashboards/microservices
```

Copy dashboard JSON files to the configured path.

## Variables

All dashboards use these common variables:

- `$datasource`: Prometheus datasource
- `$service`: Service name (from `job` label)
- `$instance`: Service instance
- `$interval`: Time interval for rate calculations

## Customization

### Update Service Label

If your metrics use a different label for service name, update queries:

```json
// Change from:
{job="$service"}

// To:
{service_name="$service"}
```

### Add Tenant Filtering

Add tenant variable and update queries:

```json
{
  "name": "tenant_id",
  "type": "query",
  "query": "label_values(http_requests_total, tenant_id)"
}
```

```promql
sum by (endpoint) (
  rate(http_requests_total{job="$service", tenant_id=~"$tenant_id"}[5m])
)
```

## References

- [Grafana Dashboard Best Practices](https://grafana.com/docs/grafana/latest/dashboards/build-dashboards/best-practices/)
- [Prometheus Query Examples](https://prometheus.io/docs/prometheus/latest/querying/examples/)
