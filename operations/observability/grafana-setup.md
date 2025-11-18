# Grafana Setup Guide

## Overview

Grafana is an open-source analytics and monitoring platform that integrates with multiple data sources. This guide covers installation, datasource configuration, dashboard provisioning, and best practices for multi-tenant environments.

**Research Sources:**

- [Grafana Official Documentation](https://grafana.com/docs/grafana/latest/)
- [Grafana Provisioning Tutorial (2024)](https://grafana.com/tutorials/provision-dashboards-and-data-sources/)
- [Grafana v12.0 Features](https://grafana.com/docs/grafana/latest/whatsnew/whats-new-in-v12-0/)

## Installation Methods

### 1. Docker Installation (Recommended for Development)

**Docker Compose:**

```yaml
version: '3.8'

services:
  grafana:
    image: grafana/grafana:11.6.0
    container_name: grafana
    ports:
      - "3000:3000"
    environment:
      - GF_SECURITY_ADMIN_USER=admin
      - GF_SECURITY_ADMIN_PASSWORD=admin_password_change_me
      - GF_INSTALL_PLUGINS=grafana-piechart-panel,grafana-clock-panel
      - GF_SERVER_ROOT_URL=http://localhost:3000
      - GF_AUTH_ANONYMOUS_ENABLED=false
      - GF_USERS_ALLOW_SIGN_UP=false
    volumes:
      - grafana-data:/var/lib/grafana
      - ./grafana/provisioning:/etc/grafana/provisioning
      - ./grafana/dashboards:/var/lib/grafana/dashboards
    restart: unless-stopped
    networks:
      - monitoring

volumes:
  grafana-data:

networks:
  monitoring:
    driver: bridge
```

**Start Grafana:**

```bash
docker-compose up -d grafana
```

**Access Grafana:**

- URL: <http://localhost:3000>
- Default credentials: admin/admin (change on first login)

### 2. Kubernetes Installation (Production)

**Using Helm Chart:**

```bash
# Add Grafana Helm repository
helm repo add grafana https://grafana.github.io/helm-charts
helm repo update

# Install Grafana
helm install grafana grafana/grafana \
  --namespace monitoring \
  --create-namespace \
  --set persistence.enabled=true \
  --set persistence.size=10Gi \
  --set adminPassword=admin_password_change_me
```

**Custom Values (values.yaml):**

```yaml
replicas: 2

persistence:
  enabled: true
  size: 10Gi
  storageClassName: fast-ssd

resources:
  requests:
    cpu: 250m
    memory: 512Mi
  limits:
    cpu: 1000m
    memory: 2Gi

# Admin credentials
adminUser: admin
adminPassword: admin_password_change_me

# Datasource provisioning
datasources:
  datasources.yaml:
    apiVersion: 1
    datasources:
      - name: Prometheus
        type: prometheus
        url: http://prometheus-server:80
        access: proxy
        isDefault: true
        jsonData:
          timeInterval: 15s
      
      - name: Loki
        type: loki
        url: http://loki:3100
        access: proxy
      
      - name: Tempo
        type: tempo
        url: http://tempo:3100
        access: proxy
        jsonData:
          tracesToLogs:
            datasourceUid: loki
            tags: ['job', 'instance', 'pod', 'namespace']
          serviceMap:
            datasourceUid: prometheus

# Dashboard provisioning
dashboardProviders:
  dashboardproviders.yaml:
    apiVersion: 1
    providers:
      - name: 'default'
        orgId: 1
        folder: ''
        type: file
        disableDeletion: false
        updateIntervalSeconds: 10
        allowUiUpdates: true
        options:
          path: /var/lib/grafana/dashboards

# Ingress configuration
ingress:
  enabled: true
  annotations:
    kubernetes.io/ingress.class: nginx
    cert-manager.io/cluster-issuer: letsencrypt-prod
  hosts:
    - grafana.example.com
  tls:
    - secretName: grafana-tls
      hosts:
        - grafana.example.com

# Plugins to install
plugins:
  - grafana-piechart-panel
  - grafana-clock-panel
  - grafana-polystat-panel

# SMTP configuration for alerting
smtp:
  enabled: true
  host: smtp.example.com:587
  user: grafana@example.com
  password: smtp_password
  from_address: grafana@example.com
  from_name: Grafana
```

### 3. Binary Installation (Linux)

```bash
# Download and install
wget https://dl.grafana.com/oss/release/grafana-11.6.0.linux-amd64.tar.gz
tar -zxvf grafana-11.6.0.linux-amd64.tar.gz
cd grafana-11.6.0

# Start Grafana
./bin/grafana-server
```

## Configuration

### grafana.ini Configuration

**Location:** `/etc/grafana/grafana.ini` (or `conf/defaults.ini` for binary)

```ini
[server]
# Protocol (http, https, h2, socket)
protocol = http
http_addr = 0.0.0.0
http_port = 3000
domain = grafana.example.com
root_url = https://grafana.example.com

[database]
# Database type (sqlite3, mysql, postgres)
type = postgres
host = postgres:5432
name = grafana
user = grafana
password = grafana_db_password

[security]
# Admin user credentials
admin_user = admin
admin_password = admin_password_change_me

# Secret key for signing
secret_key = SW2YcwTIb9zpOOhoPsMm

# Disable user signup
allow_sign_up = false

# Cookie settings
cookie_secure = true
cookie_samesite = lax

[auth]
# Disable login form
disable_login_form = false

# OAuth settings
oauth_auto_login = false

[auth.anonymous]
# Enable anonymous access
enabled = false

[auth.basic]
enabled = true

[auth.generic_oauth]
enabled = false
name = OAuth
allow_sign_up = true
client_id = your_client_id
client_secret = your_client_secret
scopes = openid profile email
auth_url = https://auth.example.com/oauth/authorize
token_url = https://auth.example.com/oauth/token
api_url = https://auth.example.com/oauth/userinfo

[smtp]
enabled = true
host = smtp.example.com:587
user = grafana@example.com
password = smtp_password
from_address = grafana@example.com
from_name = Grafana

[log]
mode = console file
level = info

[metrics]
enabled = true
interval_seconds = 10

[alerting]
enabled = true
execute_alerts = true

[unified_alerting]
enabled = true

[feature_toggles]
# Enable new features
enable = publicDashboards
```

## Datasource Provisioning

### Directory Structure

```
/etc/grafana/provisioning/
├── datasources/
│   ├── prometheus.yml
│   ├── loki.yml
│   ├── tempo.yml
│   └── postgres.yml
├── dashboards/
│   └── dashboards.yml
├── notifiers/
│   └── notifiers.yml
└── plugins/
    └── plugins.yml
```

### Prometheus Datasource

**File:** `/etc/grafana/provisioning/datasources/prometheus.yml`

```yaml
apiVersion: 1

datasources:
  - name: Prometheus
    type: prometheus
    access: proxy
    url: http://prometheus:9090
    isDefault: true
    version: 1
    editable: true
    jsonData:
      timeInterval: 15s
      queryTimeout: 60s
      httpMethod: POST
      # Custom headers for multi-tenancy
      customQueryParameters: ''
      # Exemplars configuration
      exemplarTraceIdDestinations:
        - name: trace_id
          datasourceUid: tempo
    secureJsonData:
      # Basic auth if needed
      basicAuthPassword: password
```

### Loki Datasource

**File:** `/etc/grafana/provisioning/datasources/loki.yml`

```yaml
apiVersion: 1

datasources:
  - name: Loki
    type: loki
    access: proxy
    url: http://loki:3100
    version: 1
    editable: true
    jsonData:
      maxLines: 1000
      # Derived fields for trace correlation
      derivedFields:
        - datasourceUid: tempo
          matcherRegex: "trace_id=(\\w+)"
          name: TraceID
          url: '$${__value.raw}'
```

### Tempo Datasource

**File:** `/etc/grafana/provisioning/datasources/tempo.yml`

```yaml
apiVersion: 1

datasources:
  - name: Tempo
    type: tempo
    access: proxy
    url: http://tempo:3100
    version: 1
    editable: true
    jsonData:
      # Trace to logs
      tracesToLogs:
        datasourceUid: loki
        tags: ['job', 'instance', 'pod', 'namespace', 'tenant']
        mappedTags:
          - key: service.name
            value: job
        mapTagNamesEnabled: true
        spanStartTimeShift: '-1h'
        spanEndTimeShift: '1h'
        filterByTraceID: true
        filterBySpanID: false
      
      # Trace to metrics
      tracesToMetrics:
        datasourceUid: prometheus
        tags:
          - key: service.name
            value: job
          - key: tenant
        spanStartTimeShift: '-1h'
        spanEndTimeShift: '1h'
      
      # Service graph
      serviceMap:
        datasourceUid: prometheus
      
      # Node graph
      nodeGraph:
        enabled: true
      
      # Search configuration
      search:
        hide: false
      
      # Loki search
      lokiSearch:
        datasourceUid: loki
```

### PostgreSQL Datasource (for application data)

**File:** `/etc/grafana/provisioning/datasources/postgres.yml`

```yaml
apiVersion: 1

datasources:
  - name: PostgreSQL
    type: postgres
    url: postgres:5432
    database: app_database
    user: grafana_reader
    secureJsonData:
      password: reader_password
    jsonData:
      sslmode: require
      maxOpenConns: 10
      maxIdleConns: 2
      connMaxLifetime: 14400
      postgresVersion: 1600
      timescaledb: false
```

## Dashboard Provisioning

### Dashboard Provider Configuration

**File:** `/etc/grafana/provisioning/dashboards/dashboards.yml`

```yaml
apiVersion: 1

providers:
  # Default dashboards
  - name: 'default'
    orgId: 1
    folder: ''
    type: file
    disableDeletion: false
    updateIntervalSeconds: 10
    allowUiUpdates: true
    options:
      path: /var/lib/grafana/dashboards/default
  
  # Microservices dashboards
  - name: 'microservices'
    orgId: 1
    folder: 'Microservices'
    type: file
    disableDeletion: false
    updateIntervalSeconds: 10
    allowUiUpdates: true
    options:
      path: /var/lib/grafana/dashboards/microservices
  
  # Infrastructure dashboards
  - name: 'infrastructure'
    orgId: 1
    folder: 'Infrastructure'
    type: file
    disableDeletion: false
    updateIntervalSeconds: 10
    allowUiUpdates: true
    options:
      path: /var/lib/grafana/dashboards/infrastructure
  
  # Tenant-specific dashboards
  - name: 'tenants'
    orgId: 1
    folder: 'Tenants'
    type: file
    disableDeletion: false
    updateIntervalSeconds: 10
    allowUiUpdates: true
    options:
      path: /var/lib/grafana/dashboards/tenants
```

### Dashboard JSON Structure

**Example Dashboard:** `/var/lib/grafana/dashboards/default/service-overview.json`

```json
{
  "dashboard": {
    "title": "Service Overview",
    "tags": ["microservices", "overview"],
    "timezone": "browser",
    "schemaVersion": 38,
    "version": 1,
    "refresh": "30s",
    
    "templating": {
      "list": [
        {
          "name": "datasource",
          "type": "datasource",
          "query": "prometheus",
          "current": {
            "text": "Prometheus",
            "value": "Prometheus"
          }
        },
        {
          "name": "job",
          "type": "query",
          "datasource": "${datasource}",
          "query": "label_values(up, job)",
          "refresh": 1,
          "multi": false,
          "includeAll": false
        },
        {
          "name": "tenant",
          "type": "query",
          "datasource": "${datasource}",
          "query": "label_values(http_requests_total{job=\"$job\"}, tenant)",
          "refresh": 1,
          "multi": true,
          "includeAll": true
        }
      ]
    },
    
    "panels": [
      {
        "id": 1,
        "title": "Request Rate",
        "type": "graph",
        "datasource": "${datasource}",
        "targets": [
          {
            "expr": "sum(rate(http_requests_total{job=\"$job\", tenant=~\"$tenant\"}[5m])) by (tenant)",
            "legendFormat": "{{tenant}}"
          }
        ],
        "gridPos": {
          "h": 8,
          "w": 12,
          "x": 0,
          "y": 0
        }
      }
    ]
  },
  "overwrite": true
}
```

## Dashboard Design Best Practices (2024/2025)

### 1. Use Variables for Flexibility

```json
{
  "templating": {
    "list": [
      {
        "name": "environment",
        "type": "custom",
        "options": [
          {"text": "Production", "value": "prod"},
          {"text": "Staging", "value": "staging"},
          {"text": "Development", "value": "dev"}
        ]
      },
      {
        "name": "namespace",
        "type": "query",
        "datasource": "Prometheus",
        "query": "label_values(kube_pod_info{environment=\"$environment\"}, namespace)",
        "refresh": 2,
        "multi": true,
        "includeAll": true
      }
    ]
  }
}
```

### 2. Organize with Rows and Panels

```json
{
  "panels": [
    {
      "type": "row",
      "title": "Service Health",
      "collapsed": false,
      "panels": []
    },
    {
      "type": "stat",
      "title": "Uptime",
      "targets": [
        {
          "expr": "avg(up{job=\"$job\"})"
        }
      ]
    }
  ]
}
```

### 3. Use Appropriate Visualizations

- **Stat Panel**: Single value metrics (uptime, current connections)
- **Time Series**: Trends over time (request rate, latency)
- **Bar Gauge**: Comparisons (resource usage across services)
- **Table**: Detailed data (top endpoints, error breakdown)
- **Heatmap**: Distribution (latency distribution)
- **Logs Panel**: Log exploration (with Loki)

### 4. Multi-Tenant Filtering

```json
{
  "panels": [
    {
      "title": "Requests by Tenant",
      "targets": [
        {
          "expr": "sum(rate(http_requests_total{tenant=~\"$tenant\"}[5m])) by (tenant)",
          "legendFormat": "{{tenant}}"
        }
      ]
    }
  ]
}
```

### 5. Link Dashboards

```json
{
  "links": [
    {
      "title": "Service Details",
      "url": "/d/service-details?var-service=$service&var-tenant=$tenant",
      "type": "dashboards"
    }
  ]
}
```

## Alert Configuration

### Unified Alerting (Grafana 8+)

**Contact Points:**

```yaml
# /etc/grafana/provisioning/alerting/contact-points.yml
apiVersion: 1

contactPoints:
  - orgId: 1
    name: email
    receivers:
      - uid: email-receiver
        type: email
        settings:
          addresses: ops-team@example.com
  
  - orgId: 1
    name: slack
    receivers:
      - uid: slack-receiver
        type: slack
        settings:
          url: https://hooks.slack.com/services/YOUR/SLACK/WEBHOOK
          text: |
            {{ range .Alerts }}
            *Alert:* {{ .Labels.alertname }}
            *Summary:* {{ .Annotations.summary }}
            *Description:* {{ .Annotations.description }}
            {{ end }}
```

**Notification Policies:**

```yaml
# /etc/grafana/provisioning/alerting/policies.yml
apiVersion: 1

policies:
  - orgId: 1
    receiver: email
    group_by: ['alertname', 'tenant']
    group_wait: 30s
    group_interval: 5m
    repeat_interval: 4h
    routes:
      - receiver: slack
        matchers:
          - severity = critical
        continue: true
      - receiver: email
        matchers:
          - severity =~ warning|critical
```

## Multi-Tenant Configuration

### Organization-Based Isolation

**Create Organizations:**

```bash
# Using Grafana API
curl -X POST http://admin:admin@localhost:3000/api/orgs \
  -H "Content-Type: application/json" \
  -d '{"name":"Tenant A"}'

curl -X POST http://admin:admin@localhost:3000/api/orgs \
  -H "Content-Type: application/json" \
  -d '{"name":"Tenant B"}'
```

**Assign Users to Organizations:**

```bash
# Add user to organization
curl -X POST http://admin:admin@localhost:3000/api/orgs/2/users \
  -H "Content-Type: application/json" \
  -d '{"loginOrEmail":"user@example.com","role":"Viewer"}'
```

### Data Source Permissions

```bash
# Set datasource permissions
curl -X POST http://admin:admin@localhost:3000/api/datasources/1/permissions \
  -H "Content-Type: application/json" \
  -d '{
    "permissions": [
      {"orgId": 2, "permission": 1}
    ]
  }'
```

### Dashboard Permissions

```bash
# Set dashboard permissions
curl -X POST http://admin:admin@localhost:3000/api/dashboards/uid/abc123/permissions \
  -H "Content-Type: application/json" \
  -d '{
    "items": [
      {"orgId": 2, "permission": 1}
    ]
  }'
```

## Performance Optimization

### Query Optimization

**1. Use Recording Rules:**

```promql
# Instead of complex query in dashboard
sum(rate(http_requests_total[5m])) by (job, tenant)

# Use pre-computed recording rule
job_tenant:http_requests:rate5m
```

**2. Limit Time Range:**

```json
{
  "time": {
    "from": "now-1h",
    "to": "now"
  }
}
```

**3. Use Query Caching:**

```ini
[caching]
enabled = true
```

### Resource Allocation

```yaml
# Kubernetes resources
resources:
  requests:
    cpu: 250m
    memory: 512Mi
  limits:
    cpu: 1000m
    memory: 2Gi
```

## Security Best Practices

### 1. Enable HTTPS

```ini
[server]
protocol = https
cert_file = /etc/grafana/ssl/grafana.crt
cert_key = /etc/grafana/ssl/grafana.key
```

### 2. Configure Authentication

```ini
[auth.generic_oauth]
enabled = true
name = OAuth
allow_sign_up = true
client_id = your_client_id
client_secret = your_client_secret
scopes = openid profile email
auth_url = https://auth.example.com/oauth/authorize
token_url = https://auth.example.com/oauth/token
api_url = https://auth.example.com/oauth/userinfo
role_attribute_path = contains(groups[*], 'admin') && 'Admin' || 'Viewer'
```

### 3. Set Up RBAC

```bash
# Create team
curl -X POST http://admin:admin@localhost:3000/api/teams \
  -H "Content-Type: application/json" \
  -d '{"name":"DevOps Team"}'

# Add user to team
curl -X POST http://admin:admin@localhost:3000/api/teams/1/members \
  -H "Content-Type: application/json" \
  -d '{"userId":2}'
```

## Monitoring Grafana Itself

### Key Metrics

```promql
# Grafana is up
up{job="grafana"}

# Active users
grafana_stat_active_users

# Dashboard views
grafana_page_response_status_total

# API request duration
grafana_api_response_status_total
```

## Troubleshooting

### Common Issues

**1. Datasource Connection Failed:**

```bash
# Test datasource connectivity
curl http://prometheus:9090/api/v1/query?query=up

# Check Grafana logs
docker logs grafana
```

**2. Dashboard Not Loading:**

```bash
# Check provisioning logs
tail -f /var/log/grafana/grafana.log | grep provisioning

# Validate JSON
cat dashboard.json | jq .
```

**3. High Memory Usage:**

```bash
# Check query performance
# Enable query inspector in Grafana UI
# Optimize queries with recording rules
```

## Next Steps

1. **Create Dashboards**: Use templates from `grafana-dashboards/` directory
2. **Set Up Alerting**: Configure contact points and notification policies
3. **Integrate with Loki**: Set up log exploration (see `loki-setup.md`)
4. **Integrate with Tempo**: Enable distributed tracing (see `tempo-setup.md`)
5. **Configure SSO**: Set up OAuth/SAML authentication

## References

- [Grafana Official Documentation](https://grafana.com/docs/grafana/latest/)
- [Grafana Provisioning Guide](https://grafana.com/tutorials/provision-dashboards-and-data-sources/)
- [Grafana Dashboard Best Practices](https://grafana.com/docs/grafana/latest/dashboards/build-dashboards/best-practices/)
- [Grafana Alerting](https://grafana.com/docs/grafana/latest/alerting/)
- [Grafana API Reference](https://grafana.com/docs/grafana/latest/developers/http_api/)
