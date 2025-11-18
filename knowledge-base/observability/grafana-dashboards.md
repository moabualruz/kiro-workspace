# Grafana Dashboard Design and Provisioning

## Overview

This guide covers Grafana dashboard design principles, provisioning strategies, variables, templating, and multi-tenant filtering based on 2024 best practices.

## Dashboard Design Principles

### 1. The Golden Signals (RED Method)

Every service dashboard should include:

- **Rate**: Requests per second
- **Errors**: Error rate/count
- **Duration**: Latency (p50, p95, p99)

**Additional Signals**:

- **Saturation**: Resource utilization (CPU, memory, connections)

### 2. Dashboard Hierarchy

**Level 1: Overview Dashboard**

- High-level metrics across all services
- Quick health check
- Links to detailed dashboards

**Level 2: Service Dashboard**

- Detailed metrics for specific service
- RED metrics
- Resource utilization
- Error breakdown

**Level 3: Deep Dive Dashboard**

- Specific component analysis
- Database queries
- Cache performance
- External API calls

### 3. Layout Best Practices

**Top Row**: Most important metrics (SLOs, error rates)
**Middle Rows**: Detailed breakdowns
**Bottom Rows**: Resource utilization, logs

**Panel Sizing**:

- Full width for time series (24 units)
- Half width for stats (12 units)
- Quarter width for single stats (6 units)

## Dashboard Structure Example

```json
{
  "dashboard": {
    "title": "API Service Overview",
    "tags": ["api", "microservices"],
    "timezone": "browser",
    "refresh": "30s",
    "time": {
      "from": "now-1h",
      "to": "now"
    },
    "panels": [
      {
        "id": 1,
        "title": "Request Rate",
        "type": "graph",
        "gridPos": {"h": 8, "w": 12, "x": 0, "y": 0},
        "targets": [
          {
            "expr": "sum(rate(http_requests_total{job=\"$service\"}[5m])) by (endpoint)",
            "legendFormat": "{{endpoint}}"
          }
        ]
      },
      {
        "id": 2,
        "title": "Error Rate",
        "type": "graph",
        "gridPos": {"h": 8, "w": 12, "x": 12, "y": 0},
        "targets": [
          {
            "expr": "sum(rate(http_requests_total{job=\"$service\",status=~\"5..\"}[5m])) / sum(rate(http_requests_total{job=\"$service\"}[5m]))",
            "legendFormat": "Error Rate"
          }
        ]
      }
    ]
  }
}
```

## Variables and Templating

### Dashboard Variables

Variables make dashboards reusable across services, environments, and tenants.

**Common Variables**:

```json
{
  "templating": {
    "list": [
      {
        "name": "datasource",
        "type": "datasource",
        "query": "prometheus"
      },
      {
        "name": "environment",
        "type": "query",
        "datasource": "$datasource",
        "query": "label_values(up, environment)",
        "multi": false,
        "includeAll": false
      },
      {
        "name": "service",
        "type": "query",
        "datasource": "$datasource",
        "query": "label_values(up{environment=\"$environment\"}, job)",
        "multi": false,
        "includeAll": false
      },
      {
        "name": "tenant_id",
        "type": "query",
        "datasource": "$datasource",
        "query": "label_values(tenant_requests_total, tenant_id)",
        "multi": true,
        "includeAll": true,
        "allValue": ".*"
      },
      {
        "name": "interval",
        "type": "interval",
        "query": "1m,5m,10m,30m,1h",
        "auto": true,
        "auto_count": 30,
        "auto_min": "10s"
      }
    ]
  }
}
```

### Using Variables in Queries

```promql
# Single service
sum(rate(http_requests_total{job="$service"}[5m]))

# Multiple tenants (regex)
sum(rate(tenant_requests_total{tenant_id=~"$tenant_id"}[5m])) by (tenant_id)

# With interval variable
rate(http_requests_total{job="$service"}[$__rate_interval])

# Environment filter
up{environment="$environment", job="$service"}
```

### Advanced Variable Chaining

```json
{
  "templating": {
    "list": [
      {
        "name": "cluster",
        "query": "label_values(up, cluster)"
      },
      {
        "name": "namespace",
        "query": "label_values(up{cluster=\"$cluster\"}, namespace)"
      },
      {
        "name": "pod",
        "query": "label_values(up{cluster=\"$cluster\", namespace=\"$namespace\"}, pod)"
      }
    ]
  }
}
```

## Multi-Tenant Filtering

### Tenant Selector Variable

```json
{
  "name": "tenant_id",
  "type": "query",
  "datasource": "Prometheus",
  "query": "label_values(tenant_requests_total, tenant_id)",
  "multi": true,
  "includeAll": true,
  "allValue": ".*",
  "current": {
    "text": "All",
    "value": "$__all"
  }
}
```

### Tenant-Aware Panels

**Request Rate by Tenant**:

```promql
sum(rate(tenant_requests_total{tenant_id=~"$tenant_id"}[5m])) by (tenant_id)
```

**Top 10 Tenants by Request Volume**:

```promql
topk(10, sum(rate(tenant_requests_total[5m])) by (tenant_id))
```

**Tenant Resource Usage**:

```promql
sum(tenant_resource_usage{tenant_id=~"$tenant_id"}) by (tenant_id, resource_type)
```

### Row-Level Tenant Filtering

Create separate rows for each tenant:

```json
{
  "panels": [
    {
      "type": "row",
      "title": "Tenant: $tenant_id",
      "repeat": "tenant_id",
      "panels": [
        {
          "title": "Request Rate",
          "targets": [
            {
              "expr": "sum(rate(tenant_requests_total{tenant_id=\"$tenant_id\"}[5m]))"
            }
          ]
        }
      ]
    }
  ]
}
```

## Dashboard Provisioning

### Directory Structure

```
grafana/
├── provisioning/
│   ├── datasources/
│   │   └── prometheus.yml
│   ├── dashboards/
│   │   └── dashboards.yml
│   └── notifiers/
│       └── alerting.yml
└── dashboards/
    ├── overview.json
    ├── api-service.json
    ├── database.json
    └── tenant-metrics.json
```

### Datasource Provisioning

`provisioning/datasources/prometheus.yml`:

```yaml
apiVersion: 1

datasources:
  - name: Prometheus
    type: prometheus
    access: proxy
    url: http://prometheus:9090
    isDefault: true
    editable: false
    jsonData:
      timeInterval: 30s
      queryTimeout: 60s
      httpMethod: POST
    
  - name: Loki
    type: loki
    access: proxy
    url: http://loki:3100
    editable: false
    jsonData:
      maxLines: 1000
    
  - name: Tempo
    type: tempo
    access: proxy
    url: http://tempo:3200
    editable: false
    jsonData:
      tracesToLogs:
        datasourceUid: loki
        tags: ['trace_id']
      serviceMap:
        datasourceUid: prometheus
```

### Dashboard Provisioning

`provisioning/dashboards/dashboards.yml`:

```yaml
apiVersion: 1

providers:
  - name: 'Default'
    orgId: 1
    folder: ''
    type: file
    disableDeletion: false
    updateIntervalSeconds: 10
    allowUiUpdates: true
    options:
      path: /etc/grafana/dashboards
  
  - name: 'Microservices'
    orgId: 1
    folder: 'Microservices'
    type: file
    disableDeletion: false
    updateIntervalSeconds: 10
    options:
      path: /etc/grafana/dashboards/microservices
  
  - name: 'Tenant Dashboards'
    orgId: 1
    folder: 'Tenants'
    type: file
    disableDeletion: true  # Prevent deletion
    updateIntervalSeconds: 30
    options:
      path: /etc/grafana/dashboards/tenants
```

### Docker Compose Example

```yaml
version: '3.8'

services:
  grafana:
    image: grafana/grafana:11.6.0
    ports:
      - "3000:3000"
    environment:
      - GF_SECURITY_ADMIN_PASSWORD=admin
      - GF_USERS_ALLOW_SIGN_UP=false
      - GF_SERVER_ROOT_URL=http://localhost:3000
    volumes:
      - ./grafana/provisioning:/etc/grafana/provisioning
      - ./grafana/dashboards:/etc/grafana/dashboards
      - grafana-data:/var/lib/grafana
    depends_on:
      - prometheus
      - loki
      - tempo

volumes:
  grafana-data:
```

## Panel Types and Use Cases

### Time Series (Graph)

Best for: Trends over time

```json
{
  "type": "timeseries",
  "title": "Request Rate",
  "targets": [
    {
      "expr": "sum(rate(http_requests_total[5m])) by (endpoint)",
      "legendFormat": "{{endpoint}}"
    }
  ],
  "fieldConfig": {
    "defaults": {
      "unit": "reqps",
      "custom": {
        "drawStyle": "line",
        "lineInterpolation": "smooth",
        "fillOpacity": 10
      }
    }
  }
}
```

### Stat Panel

Best for: Single value metrics

```json
{
  "type": "stat",
  "title": "Total Requests (24h)",
  "targets": [
    {
      "expr": "sum(increase(http_requests_total[24h]))"
    }
  ],
  "fieldConfig": {
    "defaults": {
      "unit": "short",
      "thresholds": {
        "mode": "absolute",
        "steps": [
          {"value": 0, "color": "green"},
          {"value": 1000000, "color": "yellow"},
          {"value": 5000000, "color": "red"}
        ]
      }
    }
  }
}
```

### Gauge

Best for: Percentage/ratio metrics

```json
{
  "type": "gauge",
  "title": "CPU Usage",
  "targets": [
    {
      "expr": "avg(rate(process_cpu_seconds_total[5m])) * 100"
    }
  ],
  "fieldConfig": {
    "defaults": {
      "unit": "percent",
      "min": 0,
      "max": 100,
      "thresholds": {
        "steps": [
          {"value": 0, "color": "green"},
          {"value": 70, "color": "yellow"},
          {"value": 90, "color": "red"}
        ]
      }
    }
  }
}
```

### Table

Best for: Multi-dimensional data

```json
{
  "type": "table",
  "title": "Top Endpoints by Request Count",
  "targets": [
    {
      "expr": "topk(10, sum by (endpoint, method) (rate(http_requests_total[5m])))",
      "format": "table",
      "instant": true
    }
  ],
  "transformations": [
    {
      "id": "organize",
      "options": {
        "excludeByName": {"Time": true},
        "indexByName": {"endpoint": 0, "method": 1, "Value": 2},
        "renameByName": {"Value": "Requests/sec"}
      }
    }
  ]
}
```

### Heatmap

Best for: Latency distribution

```json
{
  "type": "heatmap",
  "title": "Request Duration Distribution",
  "targets": [
    {
      "expr": "sum(rate(http_request_duration_seconds_bucket[5m])) by (le)",
      "format": "heatmap",
      "legendFormat": "{{le}}"
    }
  ],
  "fieldConfig": {
    "defaults": {
      "custom": {
        "hideFrom": {
          "tooltip": false,
          "viz": false,
          "legend": false
        }
      }
    }
  }
}
```

## Alert Integration

### Link Panels to Alerts

```json
{
  "type": "timeseries",
  "title": "Error Rate (with alert)",
  "targets": [
    {
      "expr": "sum(rate(http_requests_total{status=~\"5..\"}[5m])) / sum(rate(http_requests_total[5m]))"
    }
  ],
  "alert": {
    "name": "High Error Rate",
    "conditions": [
      {
        "evaluator": {
          "params": [0.05],
          "type": "gt"
        },
        "operator": {
          "type": "and"
        },
        "query": {
          "params": ["A", "5m", "now"]
        },
        "reducer": {
          "params": [],
          "type": "avg"
        },
        "type": "query"
      }
    ],
    "executionErrorState": "alerting",
    "for": "5m",
    "frequency": "1m",
    "message": "Error rate is above 5%",
    "noDataState": "no_data",
    "notifications": []
  }
}
```

## Best Practices

### 1. Use Consistent Time Ranges

```json
{
  "time": {
    "from": "now-1h",
    "to": "now"
  },
  "refresh": "30s"
}
```

### 2. Add Panel Descriptions

```json
{
  "description": "Shows the rate of HTTP requests per second, grouped by endpoint. Uses a 5-minute rate calculation."
}
```

### 3. Use Appropriate Units

```json
{
  "fieldConfig": {
    "defaults": {
      "unit": "reqps"  // requests per second
    }
  }
}
```

Common units:

- `reqps`: requests per second
- `percent`: percentage (0-100)
- `percentunit`: ratio (0-1)
- `bytes`: bytes
- `ms`: milliseconds
- `s`: seconds

### 4. Set Meaningful Thresholds

```json
{
  "thresholds": {
    "mode": "absolute",
    "steps": [
      {"value": 0, "color": "green"},
      {"value": 0.01, "color": "yellow"},  // 1% error rate
      {"value": 0.05, "color": "red"}      // 5% error rate
    ]
  }
}
```

### 5. Use Links for Navigation

```json
{
  "links": [
    {
      "title": "View Logs",
      "url": "/explore?left={\"datasource\":\"Loki\",\"queries\":[{\"expr\":\"{job=\\\"$service\\\"}\"}]}"
    },
    {
      "title": "View Traces",
      "url": "/explore?left={\"datasource\":\"Tempo\",\"queries\":[{\"query\":\"$trace_id\"}]}"
    }
  ]
}
```

### 6. Organize with Rows

```json
{
  "panels": [
    {
      "type": "row",
      "title": "Request Metrics",
      "collapsed": false
    },
    // Panels for request metrics
    {
      "type": "row",
      "title": "Error Metrics",
      "collapsed": true
    }
    // Panels for error metrics
  ]
}
```

## Troubleshooting

### Dashboard Not Loading

1. Check datasource connectivity
2. Verify query syntax
3. Check time range (ensure data exists)
4. Review Grafana logs

### Variables Not Populating

1. Verify datasource is selected
2. Check query syntax
3. Ensure labels exist in metrics
4. Test query in Explore view

### Slow Dashboard Performance

1. Reduce time range
2. Use recording rules for complex queries
3. Limit number of series
4. Increase refresh interval

## References

- [Grafana Dashboard Best Practices](https://grafana.com/docs/grafana/latest/dashboards/build-dashboards/best-practices/)
- [Grafana Provisioning](https://grafana.com/docs/grafana/latest/administration/provisioning/)
- [Grafana Variables](https://grafana.com/docs/grafana/latest/dashboards/variables/)
- [Grafana Panel Types](https://grafana.com/docs/grafana/latest/panels-visualizations/)
