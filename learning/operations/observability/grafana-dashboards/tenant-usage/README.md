# Tenant Usage Observability Dashboards

Comprehensive Grafana dashboards for monitoring multi-tenant usage metrics, cost allocation, quota tracking, and anomaly detection.

## Overview

This directory contains production-ready Grafana dashboards designed for SaaS platforms with multi-tenant architectures. The dashboards provide visibility into:

- **Usage Metrics**: API requests, storage, active users, latency
- **Cost Allocation**: Total costs, breakdown by category, trends
- **Quota Management**: Utilization tracking, violation alerts, headroom analysis
- **Anomaly Detection**: Spike detection, baseline comparisons, anomaly scoring
- **Billing Trends**: Daily/weekly/monthly cost trends, revenue analysis

## Dashboards

### 1. Tenant Overview Dashboard (`tenant-overview-dashboard.json`)

**Purpose**: Real-time overview of tenant usage metrics

**Panels**:
- API Requests per Tenant (5m rate)
- Storage Usage by Tenant
- Active Users by Tenant
- API Latency p95 by Tenant

**Time Range**: Last 6 hours (default)
**Refresh Rate**: 30 seconds
**Variables**: Tenant ID (multi-select)

**Use Cases**:
- Monitor current tenant activity
- Identify high-usage tenants
- Track API performance
- Quick health check

### 2. Cost Breakdown Dashboard (`cost-breakdown-dashboard.json`)

**Purpose**: Detailed cost analysis and allocation

**Panels**:
- Total Cost by Tenant (pie chart)
- Cost Breakdown by Category (pie chart)
- Hourly Cost Trend by Category (stacked bar)

**Time Range**: Last 30 days (default)
**Refresh Rate**: 1 minute
**Variables**: Tenant ID (multi-select)

**Use Cases**:
- Billing and invoicing
- Cost optimization analysis
- Category-level cost tracking
- Revenue reporting

### 3. Quota Usage Dashboard (`quota-usage-dashboard.json`)

**Purpose**: Monitor quota utilization and violations

**Panels**:
- API Requests Quota Usage (gauge)
- Storage Quota Usage (gauge)
- User Quota Usage (gauge)
- Cost Quota Usage (gauge)
- Quota Usage Trends (line chart)

**Time Range**: Last 7 days (default)
**Refresh Rate**: 5 minutes
**Variables**: Tenant ID (multi-select)

**Use Cases**:
- Quota compliance monitoring
- Overage detection
- Capacity planning
- SLA tracking

### 4. Anomaly Detection Dashboard (`anomaly-detection-dashboard.json`)

**Purpose**: Identify unusual usage patterns

**Panels**:
- API Request Rate Anomalies (with 7-day baseline)
- Storage Usage Anomalies (with 7-day baseline)
- Cost Anomalies (with 7-day baseline)
- Anomaly Detection Score

**Time Range**: Last 14 days (default)
**Refresh Rate**: 5 minutes
**Variables**: Tenant ID (multi-select)

**Use Cases**:
- Spike detection
- Unusual activity identification
- Security monitoring
- Performance issue detection

### 5. Billing Trends Dashboard (`billing-trends-dashboard.json`)

**Purpose**: Long-term cost and usage trends

**Panels**:
- Daily Cost Trend
- Weekly Cost Trend
- Daily Cost by Category (stacked)
- Daily API Request Volume

**Time Range**: Last 90 days (default)
**Refresh Rate**: 1 hour
**Variables**: Tenant ID (multi-select)

**Use Cases**:
- Revenue forecasting
- Trend analysis
- Growth tracking
- Budget planning

## Installation

### 1. Import Dashboards into Grafana

**Option A: Using Grafana UI**

1. Go to Grafana → Dashboards → Import
2. Upload each JSON file
3. Select Prometheus data source
4. Click Import

**Option B: Using Grafana API**

```bash
#!/bin/bash

GRAFANA_URL="http://grafana:3000"
GRAFANA_API_TOKEN="your-api-token"
DASHBOARD_DIR="."

for dashboard in *.json; do
  curl -X POST "$GRAFANA_URL/api/dashboards/db" \
    -H "Authorization: Bearer $GRAFANA_API_TOKEN" \
    -H "Content-Type: application/json" \
    -d @"$dashboard"
done
```

**Option C: Using Grafana Provisioning**

1. Copy JSON files to Grafana provisioning directory:
   ```bash
   cp *.json /etc/grafana/provisioning/dashboards/
   ```

2. Create provisioning config (`/etc/grafana/provisioning/dashboards/dashboards.yml`):
   ```yaml
   apiVersion: 1
   providers:
     - name: 'Tenant Usage'
       orgId: 1
       folder: 'Observability'
       type: file
       disableDeletion: false
       updateIntervalSeconds: 10
       allowUiUpdates: true
       options:
         path: /etc/grafana/provisioning/dashboards
   ```

### 2. Configure Prometheus Data Source

Ensure Prometheus is configured as a data source in Grafana:

1. Go to Grafana → Configuration → Data Sources
2. Add Prometheus data source
3. Set URL to your Prometheus instance
4. Click Save & Test

### 3. Create Required Metrics

Ensure your application exports the following metrics:

```
# Counter metrics
tenant_api_requests_total{tenant_id="...", method="...", endpoint="..."}
tenant_cost_total{tenant_id="..."}
tenant_cost_by_category{tenant_id="...", category="compute|storage|network|database"}

# Histogram metrics
tenant_api_latency_seconds_bucket{tenant_id="...", le="..."}
tenant_api_latency_seconds_sum{tenant_id="..."}
tenant_api_latency_seconds_count{tenant_id="..."}

# Gauge metrics
tenant_storage_bytes{tenant_id="..."}
tenant_active_users{tenant_id="..."}
tenant_quota_api_requests{tenant_id="..."}
tenant_quota_storage_bytes{tenant_id="..."}
tenant_quota_users{tenant_id="..."}
tenant_quota_monthly_cost{tenant_id="..."}
tenant_anomaly_score{tenant_id="..."}
```

## Configuration

### Customizing Dashboards

1. **Change Time Ranges**: Edit dashboard JSON and modify `time.from` and `time.to`
2. **Adjust Refresh Rates**: Modify `refresh` field in dashboard JSON
3. **Add/Remove Panels**: Edit dashboard in Grafana UI and export JSON
4. **Customize Thresholds**: Modify threshold values in panel configurations

### Customizing Alerts

Edit `alerting-rules/quota-violation-alerts.yml` to:
- Adjust alert thresholds
- Change alert severity levels
- Modify alert conditions
- Add custom annotations

## Alerting

### Setting Up Alerts

1. **Import Alert Rules**:
   ```bash
   # Copy alert rules to Prometheus
   cp alerting-rules/*.yml /etc/prometheus/rules/
   ```

2. **Configure Prometheus** (`prometheus.yml`):
   ```yaml
   rule_files:
     - '/etc/prometheus/rules/*.yml'
   
   alerting:
     alertmanagers:
       - static_configs:
           - targets:
               - 'alertmanager:9093'
   ```

3. **Configure AlertManager** for notification routing

### Alert Types

- **Quota Violations**: Critical alerts when quotas are exceeded
- **Quota Warnings**: Warning alerts at 70-90% utilization
- **Anomalies**: Alerts for unusual activity patterns
- **Spikes**: Alerts for sudden usage increases
- **Trends**: Alerts for concerning growth patterns

## Usage Examples

### Monitoring a Specific Tenant

1. Open any dashboard
2. Select tenant from "Tenant" dropdown
3. View metrics for that tenant
4. Adjust time range as needed

### Comparing Multiple Tenants

1. Open dashboard
2. Select multiple tenants from "Tenant" dropdown
3. Compare metrics across tenants
4. Identify outliers and patterns

### Investigating Anomalies

1. Open Anomaly Detection Dashboard
2. Identify high anomaly scores
3. Check corresponding metrics in other dashboards
4. Review alerting rules for context

### Generating Reports

See `TENANT-USAGE-REPORTS.md` for:
- Daily usage reports
- Weekly summaries
- Monthly billing reports
- Anomaly reports
- Quota compliance reports

## Prometheus Queries

See `PROMETHEUS-QUERIES.md` for comprehensive PromQL patterns:
- Usage metrics queries
- Cost allocation queries
- Quota tracking queries
- Anomaly detection queries
- Comparative analysis queries

## Best Practices

1. **Dashboard Organization**:
   - Group related dashboards in folders
   - Use consistent naming conventions
   - Document dashboard purposes

2. **Alert Configuration**:
   - Set appropriate thresholds for your use case
   - Use severity levels consistently
   - Include actionable annotations

3. **Performance**:
   - Use recording rules for expensive queries
   - Limit time ranges for large datasets
   - Monitor Prometheus resource usage

4. **Maintenance**:
   - Review and update dashboards quarterly
   - Archive old dashboards
   - Document custom modifications

5. **Security**:
   - Restrict dashboard access by role
   - Audit dashboard changes
   - Encrypt sensitive data in annotations

## Troubleshooting

### No Data in Dashboards

1. Verify Prometheus is running and accessible
2. Check metric names match your application exports
3. Verify tenant_id labels are present
4. Check time range includes data points

### Slow Dashboard Performance

1. Reduce time range
2. Enable recording rules for expensive queries
3. Increase Prometheus scrape interval
4. Check Prometheus resource usage

### Missing Metrics

1. Verify application exports required metrics
2. Check Prometheus scrape configuration
3. Verify metric labels are correct
4. Check for metric cardinality issues

## Integration with Other Tools

### Grafana Alerting

Dashboards integrate with Grafana's native alerting:
- Create alerts directly from panels
- Route alerts to multiple channels
- Use dashboard variables in alert conditions

### External Monitoring

Export metrics to external systems:
- Datadog
- New Relic
- Splunk
- CloudWatch

### Custom Integrations

Use Grafana API to:
- Programmatically create dashboards
- Export dashboard data
- Integrate with billing systems
- Trigger custom workflows

## References

- [Grafana Dashboard Documentation](https://grafana.com/docs/grafana/latest/dashboards/)
- [Prometheus Query Language](https://prometheus.io/docs/prometheus/latest/querying/basics/)
- [Grafana Alerting](https://grafana.com/docs/grafana/latest/alerting/)
- [Multi-Tenant Observability Patterns](../../../knowledge-base/observability/)

## Support

For issues or questions:
1. Check troubleshooting section above
2. Review Prometheus queries in `PROMETHEUS-QUERIES.md`
3. Consult Grafana documentation
4. Review alert rules in `alerting-rules/`

## Version History

- **v1.0** (2024-12-15): Initial release with 5 dashboards, alerting rules, and documentation
